//! Role and permission management endpoints.
//!
//! Per T055: RBAC role assignment and permission management.
//! Cycle 042: `GET /roles` is backed by the real role repository.
//! Cycle 066: the remaining handlers are real — authority is `RoleWrite || OrgAdmin`
//! and built-in roles are immutable (see `.specify/memory/STATE.md`).

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::str::FromStr;
use uuid::Uuid;

use crate::extractors::auth::AuthExtractor;
use crate::state::AppState;
use flora_core::error::{Error, Result};
use flora_core::models::{Membership, Permission, Role, User};
use flora_core::repositories::{
    PgMembershipRepository, PgRoleRepository, PgSessionRepository, PgUserRepository,
};
use flora_core::rls::{TenantTx, begin_tenant};
use flora_core::services::PasswordService;
use sqlx::{PgConnection, PgPool};

/// Creates the RBAC (role-based access control) router.
pub fn create_rbac_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_roles).post(create_role))
        .route("/members", get(list_members).post(add_member))
        // 183: `/me` must precede `/{id}` or axum reads "me" as a role id.
        .route("/me", get(get_my_role))
        .route(
            "/{id}",
            get(get_role).patch(update_role).delete(delete_role),
        )
        .route("/{id}/assign", post(assign_role))
        .route("/{id}/revoke", post(revoke_role))
}

/// Request body for creating a custom role.
#[derive(Debug, Deserialize)]
pub struct CreateRoleRequest {
    /// Role name.
    pub name: String,
    /// Optional human-readable description.
    pub description: Option<String>,
    /// Permission strings in canonical `role:write` form.
    pub permissions: Vec<String>,
}

/// Request body for updating a custom role. All fields are optional.
#[derive(Debug, Deserialize)]
pub struct UpdateRoleRequest {
    /// New role name, when provided.
    pub name: Option<String>,
    /// New description, when provided.
    pub description: Option<String>,
    /// Replacement permission list, when provided.
    pub permissions: Option<Vec<String>>,
}

/// Request body for assigning or revoking a role on a user.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserRoleRequest {
    /// Target user identifier.
    pub user_id: Uuid,
}

/// Request body for adding an existing active user or provisioning a new local user.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddMemberRequest {
    /// User's email address (trimmed and lowercased server-side).
    pub email: String,
    /// Organization role identifier to assign on membership creation.
    pub role_id: Uuid,
    /// Optional display name used when provisioning a new local account.
    pub display_name: Option<String>,
    /// Optional initial password; when present, provisions a new local user atomically
    /// and rejects already-registered emails with `409 Conflict`.
    pub password: Option<String>,
}

impl std::fmt::Debug for AddMemberRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AddMemberRequest")
            .field("email", &self.email)
            .field("role_id", &self.role_id)
            .field("display_name", &self.display_name)
            .field("password", &self.password.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

/// Public view of an organization member (omits password hash, OIDC subject and profile).
#[derive(Debug, Serialize)]
pub struct OrganizationMemberResponse {
    /// Member user identifier.
    pub user_id: Uuid,
    /// Member email address.
    pub email: String,
    /// Member display name.
    pub display_name: String,
    /// Assigned role identifier in the active organization.
    pub role_id: Uuid,
    /// Assigned role name in the active organization.
    pub role_name: String,
    /// Timestamp when the membership started.
    pub joined_at: DateTime<Utc>,
}

/// Validates and converts permission strings from a request body.
fn parse_permissions(raw: &[String]) -> Result<Vec<Permission>> {
    raw.iter()
        .map(|value| {
            Permission::from_str(value)
                .map_err(|_| Error::InvalidInput(format!("Unknown permission: {value}")))
        })
        .collect()
}

/// Public view of a role — omits `organization_id` and timestamps.
#[derive(Debug, Serialize)]
pub struct RoleResponse {
    /// Role identifier.
    pub id: Uuid,
    /// Role name (e.g. "Owner", "Admin", "Member").
    pub name: String,
    /// Human-readable description, when present.
    pub description: Option<String>,
    /// JSONB array of permission strings.
    pub permissions: serde_json::Value,
    /// Whether this is a built-in role that cannot be deleted.
    pub is_builtin: bool,
}

impl From<Role> for RoleResponse {
    fn from(role: Role) -> Self {
        Self {
            id: role.id,
            name: role.name,
            description: role.description,
            permissions: role.permissions,
            is_builtin: role.is_builtin,
        }
    }
}

/// Pure authorization check for listing roles. Extracted so the decision is
/// verifiable without a database (the `cargo test --workspace` gate).
fn can_list_roles(role: &Role) -> bool {
    role.has_permission(Permission::OrgRead) || role.has_permission(Permission::OrgAdmin)
}

/// Pure authorization check for mutating roles (create/update/delete/assign/revoke).
/// `RoleWrite` is the dedicated permission; `OrgAdmin` keeps it enabled by default
/// for the built-in Admin/Owner roles. `OrgRead` alone is not enough.
fn can_manage_roles(role: &Role) -> bool {
    role.has_permission(Permission::RoleWrite) || role.has_permission(Permission::OrgAdmin)
}

/// Pure guard for modifying/deleting a role: built-ins are immutable by SE decision.
const fn can_modify_role(role: &Role) -> bool {
    !role.is_builtin
}

/// Every canonical permission, for wildcard expansion (183).
const ALL_PERMISSIONS: &[Permission] = &[
    Permission::OrgRead,
    Permission::OrgWrite,
    Permission::OrgAdmin,
    Permission::WorkspaceRead,
    Permission::WorkspaceWrite,
    Permission::WorkspaceAdmin,
    Permission::ChannelRead,
    Permission::ChannelWrite,
    Permission::ChannelDelete,
    Permission::MessageRead,
    Permission::MessageWrite,
    Permission::MessageEdit,
    Permission::MessageDelete,
    Permission::TaskRead,
    Permission::TaskWrite,
    Permission::TaskAssign,
    Permission::TaskDelete,
    Permission::FileRead,
    Permission::FileWrite,
    Permission::FileDelete,
    Permission::SearchGlobal,
    Permission::NotificationRead,
    Permission::RoleRead,
    Permission::RoleWrite,
    Permission::MemberRead,
    Permission::MemberInvite,
    Permission::MemberRemove,
];

/// Canonicalizes a stored permission list for `/roles/me` (183): wildcard
/// expands to the full canonical set, legacy `PascalCase` seed names map to
/// canonical via `Permission::from_str` fallbacks in `has_permission`
/// (mirrored here by checking each candidate), unknown strings drop.
fn canonical_permissions(role: &Role) -> Vec<String> {
    let stored: Vec<String> = role.permissions.as_array().map_or_else(Vec::new, |arr| {
        arr.iter()
            .filter_map(serde_json::Value::as_str)
            .map(str::to_owned)
            .collect()
    });
    if stored.iter().any(|value| value == "*") {
        return ALL_PERMISSIONS
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>();
    }
    ALL_PERMISSIONS
        .iter()
        .copied()
        .filter(|perm| role.has_permission(*perm))
        .map(|perm| perm.to_string())
        .collect()
}

/// Response for `GET /api/v1/roles/me` (183): the caller's own role.
#[derive(Debug, Serialize)]
pub struct MyRoleResponse {
    /// Role ID.
    pub role_id: Uuid,
    /// Role name.
    pub role_name: String,
    /// Canonical permission strings (wildcards expanded, legacy mapped).
    pub permissions: Vec<String>,
}

/// `GET /api/v1/roles/me` — The caller's own role and canonical permissions.
///
/// Authorization is membership-only (any member may read their OWN role):
/// deliberately not `require_org_reader_in_tx`, which demands
/// org:read|org:admin and would leave a read-minimal Viewer without the
/// very answer the UI needs to hide write affordances.
///
/// # Errors
///
/// Returns `Error::Forbidden` when the caller is not a member of the
/// session organization, or `Error::RoleNotFound` when the membership's
/// role is missing.
async fn get_my_role(
    State(state): State<AppState>,
    auth: AuthExtractor,
) -> Result<Json<MyRoleResponse>> {
    let org_id = auth
        .require_org()
        .map_err(|_| Error::OrganizationContextRequired)?;
    let mut tx = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let membership = membership_repo
            .find_by_user_and_organization_in_tx(tx.executor(), auth.user_id, org_id)
            .await?
            .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let role = role_repo
            .find_by_id_and_organization_in_tx(tx.executor(), membership.role_id, org_id)
            .await?
            .ok_or_else(|| Error::RoleNotFound(membership.role_id.to_string()))?;
        Ok(Json(MyRoleResponse {
            role_id: role.id,
            role_name: role.name.clone(),
            permissions: canonical_permissions(&role),
        }))
    }
    .await;
    let response = finish_tenant_tx(tx, outcome).await?;
    Ok(response)
}

/// Normalizes and validates an email address for adding an existing user as member.
fn validate_member_email(raw: &str) -> Result<String> {
    let normalized = raw.trim().to_lowercase();
    if normalized.is_empty() || !normalized.contains('@') {
        return Err(Error::Validation {
            field: "email".to_string(),
            message: "Valid email is required".to_string(),
        });
    }
    Ok(normalized)
}

/// Prevents self-demotion through member role reassignment.
fn can_change_member_role(actor_user_id: Uuid, target_user_id: Uuid) -> bool {
    actor_user_id != target_user_id
}

/// Prevents self-revocation through member removal.
fn can_revoke_member(actor_user_id: Uuid, target_user_id: Uuid) -> bool {
    actor_user_id != target_user_id
}

async fn finish_tenant_tx<T>(mut tx: TenantTx<'_>, outcome: Result<T>) -> Result<T> {
    match outcome {
        Ok(value) => {
            tx.reassert().await?;
            tx.commit().await?;
            Ok(value)
        }
        Err(err) => {
            let _ = tx.rollback().await;
            Err(err)
        }
    }
}

/// Require an active membership with read access inside an existing tenant transaction.
async fn require_org_reader_in_tx(
    pool: &PgPool,
    conn: &mut PgConnection,
    user_id: Uuid,
    org_id: Uuid,
) -> Result<()> {
    let membership_repo = PgMembershipRepository::new(pool.clone());
    let membership = membership_repo
        .find_by_user_and_organization_in_tx(conn, user_id, org_id)
        .await?
        .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;
    let role_repo = PgRoleRepository::new(pool.clone());
    let role = role_repo
        .find_by_id_and_organization_in_tx(conn, membership.role_id, org_id)
        .await?
        .ok_or_else(|| Error::RoleNotFound(membership.role_id.to_string()))?;
    if !can_list_roles(&role) {
        return Err(Error::Forbidden("Insufficient permissions".to_string()));
    }
    Ok(())
}

/// Require an admin membership role inside an existing tenant transaction.
async fn require_org_admin_in_tx(
    pool: &PgPool,
    conn: &mut PgConnection,
    user_id: Uuid,
    org_id: Uuid,
) -> Result<()> {
    let membership_repo = PgMembershipRepository::new(pool.clone());
    let membership = membership_repo
        .find_by_user_and_organization_in_tx(conn, user_id, org_id)
        .await?
        .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;
    let role_repo = PgRoleRepository::new(pool.clone());
    let role = role_repo
        .find_by_id_and_organization_in_tx(conn, membership.role_id, org_id)
        .await?
        .ok_or_else(|| Error::RoleNotFound(membership.role_id.to_string()))?;
    if !can_manage_roles(&role) {
        return Err(Error::Forbidden("Insufficient permissions".to_string()));
    }
    Ok(())
}

/// `GET /api/v1/roles` — List roles in the caller's organization.
///
/// Tenancy comes exclusively from the verified session (`auth.require_org()`),
/// never from a header or path. The caller must be an org member with
/// `OrgRead` or `OrgAdmin`; organizations with no roles return `[]`.
async fn list_roles(
    State(state): State<AppState>,
    auth: AuthExtractor,
) -> Result<Json<Vec<RoleResponse>>> {
    let org_id = auth
        .require_org()
        .map_err(|_| Error::OrganizationContextRequired)?;
    let mut tx = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        require_org_reader_in_tx(&state.db_pool, tx.executor(), auth.user_id, org_id).await?;
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        role_repo
            .find_by_organization_id_in_tx(tx.executor(), org_id)
            .await
    }
    .await;
    let roles = finish_tenant_tx(tx, outcome).await?;
    Ok(Json(roles.into_iter().map(RoleResponse::from).collect()))
}

/// `POST /api/v1/roles` — Create a custom role in the caller's organization.
async fn create_role(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<CreateRoleRequest>,
) -> Result<(StatusCode, Json<RoleResponse>)> {
    let org_id = auth
        .require_org()
        .map_err(|_| Error::OrganizationContextRequired)?;
    let mut tx = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        require_org_admin_in_tx(&state.db_pool, tx.executor(), auth.user_id, org_id).await?;
        if req.name.trim().is_empty() {
            return Err(Error::InvalidInput("Role name is required".to_string()));
        }
        let permissions = parse_permissions(&req.permissions)?;
        let mut role = Role::new(org_id, req.name.trim());
        for permission in permissions {
            role.add_permission(permission);
        }
        role.description = req.description;
        let repo = PgRoleRepository::new((*state.db_pool).clone());
        repo.create_in_tx(tx.executor(), role).await
    }
    .await;
    let created = finish_tenant_tx(tx, outcome).await?;
    Ok((StatusCode::CREATED, Json(RoleResponse::from(created))))
}

/// `GET /api/v1/roles/{id}` — Get a role in the caller's organization.
async fn get_role(
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
    auth: AuthExtractor,
) -> Result<Json<RoleResponse>> {
    let org_id = auth
        .require_org()
        .map_err(|_| Error::OrganizationContextRequired)?;
    let mut tx = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        require_org_reader_in_tx(&state.db_pool, tx.executor(), auth.user_id, org_id).await?;
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        role_repo
            .find_by_id_and_organization_in_tx(tx.executor(), id, org_id)
            .await?
            .ok_or_else(|| Error::RoleNotFound(id.to_string()))
    }
    .await;
    let role = finish_tenant_tx(tx, outcome).await?;
    Ok(Json(RoleResponse::from(role)))
}

/// `PATCH /api/v1/roles/{id}` — Update a custom role. Built-in roles are immutable.
async fn update_role(
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<UpdateRoleRequest>,
) -> Result<Json<RoleResponse>> {
    let org_id = auth
        .require_org()
        .map_err(|_| Error::OrganizationContextRequired)?;
    let mut tx = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        require_org_admin_in_tx(&state.db_pool, tx.executor(), auth.user_id, org_id).await?;
        let repo = PgRoleRepository::new((*state.db_pool).clone());
        let mut role = repo
            .find_by_id_and_organization_in_tx(tx.executor(), id, org_id)
            .await?
            .ok_or_else(|| Error::RoleNotFound(id.to_string()))?;
        if !can_modify_role(&role) {
            return Err(Error::Forbidden("Cannot modify built-in role".to_string()));
        }
        if let Some(name) = req.name {
            if name.trim().is_empty() {
                return Err(Error::InvalidInput("Role name is required".to_string()));
            }
            role.name = String::from(name.trim());
        }
        if let Some(description) = req.description {
            role.description = Some(description);
        }
        if let Some(raw) = req.permissions {
            role.permissions = serde_json::Value::Array(
                parse_permissions(&raw)?
                    .into_iter()
                    .map(|p| serde_json::Value::String(p.to_string()))
                    .collect(),
            );
        }
        repo.update_in_tx(tx.executor(), id, role).await
    }
    .await;
    let updated = finish_tenant_tx(tx, outcome).await?;
    Ok(Json(RoleResponse::from(updated)))
}

/// `DELETE /api/v1/roles/{id}` — Delete a custom role. Built-in roles are immutable.
async fn delete_role(
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
    auth: AuthExtractor,
) -> Result<StatusCode> {
    let org_id = auth
        .require_org()
        .map_err(|_| Error::OrganizationContextRequired)?;
    let mut tx = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        require_org_admin_in_tx(&state.db_pool, tx.executor(), auth.user_id, org_id).await?;
        let repo = PgRoleRepository::new((*state.db_pool).clone());
        let role = repo
            .find_by_id_and_organization_in_tx(tx.executor(), id, org_id)
            .await?
            .ok_or_else(|| Error::RoleNotFound(id.to_string()))?;
        if !can_modify_role(&role) {
            return Err(Error::Forbidden("Cannot delete built-in role".to_string()));
        }
        repo.delete_in_tx(tx.executor(), id).await
    }
    .await;
    finish_tenant_tx(tx, outcome).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/v1/roles/members` — List members and their assigned roles in the caller's organization.
async fn list_members(
    State(state): State<AppState>,
    auth: AuthExtractor,
) -> Result<Json<Vec<OrganizationMemberResponse>>> {
    let org_id = auth
        .require_org()
        .map_err(|_| Error::OrganizationContextRequired)?;
    let mut tx = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = list_members_in_tx(&state.db_pool, tx.executor(), auth.user_id, org_id).await;
    let response = finish_tenant_tx(tx, outcome).await?;
    Ok(Json(response))
}

async fn list_members_in_tx(
    pool: &PgPool,
    conn: &mut PgConnection,
    user_id: Uuid,
    org_id: Uuid,
) -> Result<Vec<OrganizationMemberResponse>> {
    require_org_reader_in_tx(pool, conn, user_id, org_id).await?;
    let membership_repo = PgMembershipRepository::new(pool.clone());
    let memberships = membership_repo
        .find_by_organization_id_in_tx(conn, org_id)
        .await?;
    if memberships.is_empty() {
        return Ok(Vec::new());
    }

    let role_repo = PgRoleRepository::new(pool.clone());
    let roles = role_repo
        .find_by_organization_id_in_tx(conn, org_id)
        .await?;
    let role_names: HashMap<Uuid, String> =
        roles.into_iter().map(|role| (role.id, role.name)).collect();

    let user_ids: Vec<Uuid> = memberships.iter().map(|m| m.user_id).collect();
    let user_repo = PgUserRepository::new(pool.clone());
    let users = user_repo.find_by_ids_in_tx(conn, &user_ids).await?;
    let users_by_id: HashMap<Uuid, User> = users.into_iter().map(|user| (user.id, user)).collect();

    let mut response = Vec::with_capacity(memberships.len());
    for membership in memberships {
        if let Some(user) = users_by_id.get(&membership.user_id) {
            let role_name = role_names
                .get(&membership.role_id)
                .cloned()
                .unwrap_or_else(|| "Member".to_string());
            response.push(OrganizationMemberResponse {
                user_id: membership.user_id,
                email: user.email.clone(),
                display_name: user.display_name.clone(),
                role_id: membership.role_id,
                role_name,
                joined_at: membership.joined_at,
            });
        }
    }

    response.sort_by(|a, b| {
        a.display_name
            .cmp(&b.display_name)
            .then_with(|| a.email.cmp(&b.email))
            .then_with(|| a.user_id.cmp(&b.user_id))
    });

    Ok(response)
}

fn resolve_provisioned_display_name(raw_name: Option<&str>, email: &str) -> String {
    if let Some(name) = raw_name.map(str::trim).filter(|n| !n.is_empty()) {
        return name.to_string();
    }
    email
        .split('@')
        .next()
        .filter(|part| !part.is_empty())
        .unwrap_or("Usuário Flora")
        .to_string()
}

struct PreparedMemberPassword {
    password_hash: String,
    display_name: String,
}

fn prepare_member_password(
    raw_password: &str,
    raw_display_name: Option<&str>,
    email: &str,
) -> Result<PreparedMemberPassword> {
    PasswordService::validate_password(raw_password, "password")?;
    if let Some(name) = raw_display_name.map(str::trim)
        && name.chars().count() > 255
    {
        return Err(Error::Validation {
            field: "display_name".to_string(),
            message: "display_name must be at most 255 characters".to_string(),
        });
    }
    let password_hash = PasswordService::shared().hash(raw_password)?;
    let display_name = resolve_provisioned_display_name(raw_display_name, email);
    Ok(PreparedMemberPassword {
        password_hash,
        display_name,
    })
}

/// Provisions a new local user with a pre-hashed Argon2id password and organization membership
/// inside an already tenant-bound transaction, rejecting already-registered emails with 409.
async fn provision_new_member_user_in_tx(
    pool: &PgPool,
    conn: &mut PgConnection,
    org_id: Uuid,
    email: &str,
    prepared: PreparedMemberPassword,
    role: &Role,
) -> Result<OrganizationMemberResponse> {
    let user_repo = PgUserRepository::new(pool.clone());
    if user_repo.find_by_email_in_tx(conn, email).await?.is_some() {
        return Err(Error::DuplicateEntry(
            "A user with this email already exists".to_string(),
        ));
    }

    let mut new_user = User::new(email, &prepared.display_name);
    new_user.password_hash = Some(prepared.password_hash);
    new_user.password_updated_at = Some(Utc::now());

    let user = user_repo.create_in_tx(conn, new_user).await?;
    let membership_repo = PgMembershipRepository::new(pool.clone());
    let created = membership_repo
        .create_in_tx(conn, Membership::new(user.id, org_id, role.id))
        .await?;

    Ok(OrganizationMemberResponse {
        user_id: user.id,
        email: user.email,
        display_name: user.display_name,
        role_id: role.id,
        role_name: role.name.clone(),
        joined_at: created.joined_at,
    })
}

async fn add_member_in_tx(
    pool: &PgPool,
    conn: &mut PgConnection,
    actor_user_id: Uuid,
    org_id: Uuid,
    req: &AddMemberRequest,
    precomputed_password: Option<Result<PreparedMemberPassword>>,
) -> Result<OrganizationMemberResponse> {
    require_org_admin_in_tx(pool, conn, actor_user_id, org_id).await?;
    let email = validate_member_email(&req.email)?;

    let role_repo = PgRoleRepository::new(pool.clone());
    let role = role_repo
        .find_by_id_and_organization_in_tx(conn, req.role_id, org_id)
        .await?
        .ok_or_else(|| Error::RoleNotFound(req.role_id.to_string()))?;

    if let Some(prepared_result) = precomputed_password {
        let prepared = prepared_result?;
        return provision_new_member_user_in_tx(pool, conn, org_id, &email, prepared, &role).await;
    }

    let user_repo = PgUserRepository::new(pool.clone());
    let user = user_repo
        .find_by_email_in_tx(conn, &email)
        .await?
        .filter(|candidate| candidate.is_active)
        .ok_or_else(|| Error::UserNotFound(email.clone()))?;

    let membership_repo = PgMembershipRepository::new(pool.clone());
    if membership_repo
        .find_by_user_and_organization_in_tx(conn, user.id, org_id)
        .await?
        .is_some()
    {
        return Err(Error::DuplicateEntry(
            "User is already a member of this organization".to_string(),
        ));
    }

    let created = membership_repo
        .create_in_tx(conn, Membership::new(user.id, org_id, role.id))
        .await?;

    Ok(OrganizationMemberResponse {
        user_id: user.id,
        email: user.email,
        display_name: user.display_name,
        role_id: role.id,
        role_name: role.name,
        joined_at: created.joined_at,
    })
}

/// `POST /api/v1/roles/members` — Add an existing active user or provision a new local user
/// in the caller's organization.
async fn add_member(
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<AddMemberRequest>,
) -> Result<(StatusCode, Json<OrganizationMemberResponse>)> {
    let org_id = auth
        .require_org()
        .map_err(|_| Error::OrganizationContextRequired)?;
    // Validate & Argon2id-hash outside the DB transaction so CPU hashing never holds a connection.
    let precomputed_password = req.password.as_deref().map(|raw_password| {
        let email = req.email.trim().to_lowercase();
        prepare_member_password(raw_password, req.display_name.as_deref(), &email)
    });
    let mut tx = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = add_member_in_tx(
        &state.db_pool,
        tx.executor(),
        auth.user_id,
        org_id,
        &req,
        precomputed_password,
    )
    .await;
    let member = finish_tenant_tx(tx, outcome).await?;
    Ok((StatusCode::CREATED, Json(member)))
}

/// `POST /api/v1/roles/{id}/assign` — Reassign an existing organization member's role atomically.
async fn assign_role(
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<UserRoleRequest>,
) -> Result<StatusCode> {
    let org_id = auth
        .require_org()
        .map_err(|_| Error::OrganizationContextRequired)?;
    let mut tx = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        require_org_admin_in_tx(&state.db_pool, tx.executor(), auth.user_id, org_id).await?;
        if !can_change_member_role(auth.user_id, req.user_id) {
            return Err(Error::Forbidden("Cannot change own role".to_string()));
        }
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let _target_role = role_repo
            .find_by_id_and_organization_in_tx(tx.executor(), id, org_id)
            .await?
            .ok_or_else(|| Error::RoleNotFound(id.to_string()))?;

        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let _updated = membership_repo
            .update_role_in_tx(tx.executor(), req.user_id, org_id, id)
            .await?;
        Ok(())
    }
    .await;
    finish_tenant_tx(tx, outcome).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/v1/roles/{id}/revoke` — Remove an organization member holding the specified role.
async fn revoke_role(
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
    auth: AuthExtractor,
    Json(req): Json<UserRoleRequest>,
) -> Result<StatusCode> {
    let org_id = auth
        .require_org()
        .map_err(|_| Error::OrganizationContextRequired)?;
    let mut tx = begin_tenant(&state.db_pool, org_id).await?;
    let outcome = async {
        require_org_admin_in_tx(&state.db_pool, tx.executor(), auth.user_id, org_id).await?;
        if !can_revoke_member(auth.user_id, req.user_id) {
            return Err(Error::Forbidden("Cannot revoke own membership".to_string()));
        }
        let role_repo = PgRoleRepository::new((*state.db_pool).clone());
        let _target_role = role_repo
            .find_by_id_and_organization_in_tx(tx.executor(), id, org_id)
            .await?
            .ok_or_else(|| Error::RoleNotFound(id.to_string()))?;

        let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
        let deleted = membership_repo
            .delete_with_role_in_tx(tx.executor(), req.user_id, org_id, id)
            .await?;
        if !deleted {
            if membership_repo
                .find_by_user_and_organization_in_tx(tx.executor(), req.user_id, org_id)
                .await?
                .is_some()
            {
                return Err(Error::InvalidInput(
                    "User does not hold the specified role".to_string(),
                ));
            }
            return Err(Error::MembershipNotFound);
        }
        PgSessionRepository::new((*state.db_pool).clone())
            .revoke_for_user_and_organization_in_tx(tx.executor(), req.user_id, org_id)
            .await
    }
    .await;
    finish_tenant_tx(tx, outcome).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Role;

    fn role_with(perms: &[&str]) -> Role {
        let mut role = Role::new(Uuid::now_v7(), "Test");
        role.permissions = serde_json::json!(perms);
        role
    }

    #[test]
    fn can_list_roles_accepts_org_read_and_org_admin() {
        assert!(can_list_roles(&role_with(&["org:read"])));
        assert!(can_list_roles(&role_with(&["org:admin"])));
        assert!(can_list_roles(&role_with(&["*"])));
    }

    #[test]
    fn can_list_roles_rejects_unrelated_and_empty_permissions() {
        assert!(!can_list_roles(&role_with(&[])));
        assert!(!can_list_roles(&role_with(&["task:write"])));
        assert!(!can_list_roles(&role_with(&["workspace:read"])));
    }

    #[test]
    fn can_manage_roles_accepts_role_write_or_org_admin() {
        assert!(can_manage_roles(&role_with(&["role:write"])));
        assert!(can_manage_roles(&role_with(&["org:admin"])));
        assert!(can_manage_roles(&role_with(&["*"])));
        assert!(!can_manage_roles(&role_with(&["org:read"])));
        assert!(!can_manage_roles(&role_with(&["workspace:admin"])));
        assert!(!can_manage_roles(&role_with(&[])));
    }

    #[test]
    fn can_modify_role_rejects_builtins() {
        let mut builtin = role_with(&["role:write"]);
        builtin.is_builtin = true;
        assert!(!can_modify_role(&builtin));
        assert!(can_modify_role(&role_with(&["role:write"])));
    }

    #[test]
    fn role_response_omits_organization_id_and_timestamps() {
        let role = role_with(&["org:read"]);
        let resp = RoleResponse::from(role);
        let serialized = serde_json::to_value(&resp);
        let leaked = serialized.ok().and_then(|v| {
            v.as_object().map(|obj| {
                (
                    obj.contains_key("organization_id"),
                    obj.contains_key("created_at"),
                    obj.contains_key("updated_at"),
                    obj.contains_key("id"),
                    obj.contains_key("permissions"),
                )
            })
        });
        assert_eq!(
            leaked,
            Some((false, false, false, true, true)),
            "RoleResponse must omit tenant/timestamps and keep id/permissions"
        );
    }

    #[test]
    fn validate_member_email_normalizes_and_rejects_invalid() {
        assert_eq!(
            validate_member_email("  Alice@Acme.Test  ").ok().as_deref(),
            Some("alice@acme.test")
        );
        assert!(matches!(
            validate_member_email("   "),
            Err(Error::Validation { .. })
        ));
        assert!(matches!(
            validate_member_email("not-an-email"),
            Err(Error::Validation { .. })
        ));
    }

    #[test]
    fn self_demotion_and_self_revocation_are_blocked() {
        let actor = Uuid::now_v7();
        let other = Uuid::now_v7();
        assert!(!can_change_member_role(actor, actor));
        assert!(can_change_member_role(actor, other));
        assert!(!can_revoke_member(actor, actor));
        assert!(can_revoke_member(actor, other));
    }
}
