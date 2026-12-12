//! Shared tenant-scope helpers.
//!
//! OWASP A01:2021 / CWE-639 / BOLA: a client-supplied `workspace_id` is a
//! *selector*, never proof of authorization. Every handler that accepts one must
//! verify that the workspace belongs to the organization derived from the verified
//! session (`AuthExtractor::require_org()`). RLS is defense in depth, not a
//! replacement for this check (ADR-0005, OWASP Multi-Tenant Cheat Sheet).

use sqlx::PgConnection;
use uuid::Uuid;

use flora_core::error::{Error, Result};
use flora_core::models::Permission;
use flora_core::repositories::{
    PgMembershipRepository, PgOrganizationRepository, PgRoleRepository, PgWorkspaceRepository,
};
use flora_core::traits::{MembershipRepository, OrganizationRepository, WorkspaceRepository};

use crate::state::AppState;

/// Ensure the verified session's organization is one the user really belongs to.
///
/// The `organization_id` carried by the JWT is a *selector*: it is only trusted
/// after the DB session (`jti`) matches and the membership row exists. This
/// guard is the proof step used before opening a tenant transaction with that
/// organization's GUC.
///
/// # Errors
///
/// Returns `Forbidden` for a nil organization or a missing membership, and the
/// database error when the membership lookup itself fails.
pub async fn ensure_session_member(state: &AppState, org_id: Uuid, user_id: Uuid) -> Result<()> {
    if org_id.is_nil() {
        return Err(Error::Forbidden(
            "Organization context required".to_string(),
        ));
    }
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let membership = membership_repo
        .find_by_user_and_organization(user_id, org_id)
        .await?;
    if membership.is_none() {
        return Err(Error::Forbidden(
            "Not a member of this organization".to_string(),
        ));
    }
    Ok(())
}

/// Resolve a verified IdP organization id to a Flora tenant the user belongs to.
///
/// The IdP org id is a *selector*, never proof: it only resolves when an
/// organization maps it (`organizations.idp_org_id`) **and** a membership row
/// proves the user belongs to that organization. Unmapped, blank, and
/// non-member cases all return `None` without disclosing which condition
/// failed, so the caller falls back to a pre-selection session.
///
/// # Errors
///
/// Returns the database error when either lookup itself fails.
pub async fn resolve_idp_tenant_org(
    state: &AppState,
    user_id: Uuid,
    idp_org_id: &str,
) -> Result<Option<Uuid>> {
    let idp_org_id = idp_org_id.trim();
    if idp_org_id.is_empty() {
        return Ok(None);
    }
    let org_repo = PgOrganizationRepository::new((*state.db_pool).clone());
    let Some(org) = org_repo.find_by_idp_org_id(idp_org_id).await? else {
        return Ok(None);
    };
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let membership = membership_repo
        .find_by_user_and_organization(user_id, org.id)
        .await?;
    Ok(membership.is_some().then_some(org.id))
}

/// Ensure `workspace_id` belongs to `org_id` (the session-verified organization).
///
/// Returns a validation error on a missing or cross-org workspace. Lookup is scoped
/// by id and then the owner org is compared — fail closed, never an unscoped write.
///
/// # Errors
///
/// Returns an error when the workspace cannot be found, the database query fails,
/// or the workspace belongs to an organization other than `org_id`.
pub async fn ensure_workspace_in_org(
    state: &AppState,
    org_id: Uuid,
    workspace_id: Uuid,
) -> Result<()> {
    let workspace_repo = PgWorkspaceRepository::new((*state.db_pool).clone());
    let workspace = workspace_repo
        .find_by_id(workspace_id)
        .await?
        .ok_or_else(|| Error::Validation {
            field: "workspace_id".to_string(),
            message: "workspace not found".to_string(),
        })?;
    if workspace.organization_id != org_id {
        return Err(Error::Validation {
            field: "workspace_id".to_string(),
            message: "workspace not found".to_string(),
        });
    }
    Ok(())
}

/// Ensure `user_id` is a member of `org_id` (the session-verified organization).
///
/// Guards `assignee_id` supplied in task create/update bodies: assigning a task to
/// a user from another organization is BOLA (OWASP A01:2021 / CWE-639). The error
/// deliberately does not disclose whether the user exists.
///
/// # Errors
///
/// Returns an error when the database query fails or the user is not a member of
/// `org_id` (including when the user does not exist).
pub async fn ensure_user_in_org(state: &AppState, org_id: Uuid, user_id: Uuid) -> Result<()> {
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let membership = membership_repo
        .find_by_user_and_organization(user_id, org_id)
        .await?;
    if membership.is_none() {
        return Err(Error::Validation {
            field: "assignee_id".to_string(),
            message: "assignee not found".to_string(),
        });
    }
    Ok(())
}

/// Ensure `workspace_id` belongs to `org_id` using an already tenant-bound transaction.
///
/// Mirrors [`ensure_workspace_in_org`] but issues the lookup on `conn`, so the
/// guard observes the same transaction and tenant GUC as the guarded writes.
/// The pool is used only to build the repository handle, never for the query.
///
/// # Errors
///
/// Returns an error when the query fails, the workspace is missing, or the
/// workspace belongs to another organization.
pub async fn ensure_workspace_in_org_in_tx(
    state: &AppState,
    conn: &mut PgConnection,
    org_id: Uuid,
    workspace_id: Uuid,
) -> Result<()> {
    let workspace_repo = PgWorkspaceRepository::new((*state.db_pool).clone());
    let workspace = workspace_repo
        .find_by_id_in_tx(conn, workspace_id)
        .await?
        .ok_or_else(|| Error::Validation {
            field: "workspace_id".to_string(),
            message: "workspace not found".to_string(),
        })?;
    if workspace.organization_id != org_id {
        return Err(Error::Validation {
            field: "workspace_id".to_string(),
            message: "workspace not found".to_string(),
        });
    }
    Ok(())
}

/// Ensure `user_id` is a member of `org_id` using an already tenant-bound transaction.
///
/// Mirrors [`ensure_user_in_org`] but issues the lookup on `conn`. The error
/// deliberately does not disclose whether the user exists.
///
/// # Errors
///
/// Returns an error when the query fails or the user is not a member of `org_id`.
pub async fn ensure_user_in_org_in_tx(
    state: &AppState,
    conn: &mut PgConnection,
    org_id: Uuid,
    user_id: Uuid,
) -> Result<()> {
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let membership = membership_repo
        .find_by_user_and_organization_in_tx(conn, user_id, org_id)
        .await?;
    if membership.is_none() {
        return Err(Error::Validation {
            field: "assignee_id".to_string(),
            message: "assignee not found".to_string(),
        });
    }
    Ok(())
}

/// Ensure the caller's membership role holds at least one of `any_of` permissions.
///
/// Resolves membership → role inside the tenant transaction and fails closed:
/// no membership, no role, or no matching permission yields `Error::Forbidden`.
/// Membership checks (`ensure_user_in_org_in_tx`) remain separate so error
/// semantics for assignee guards stay unchanged.
///
/// # Errors
///
/// Returns `Error::Forbidden` when the caller lacks every listed permission,
/// or the underlying database error.
pub async fn ensure_any_permission_in_tx(
    state: &AppState,
    conn: &mut PgConnection,
    org_id: Uuid,
    user_id: Uuid,
    any_of: &[Permission],
) -> Result<()> {
    let membership_repo = PgMembershipRepository::new((*state.db_pool).clone());
    let membership = membership_repo
        .find_by_user_and_organization_in_tx(conn, user_id, org_id)
        .await?
        .ok_or_else(|| Error::Forbidden("Not a member".to_string()))?;
    let role_repo = PgRoleRepository::new((*state.db_pool).clone());
    let role = role_repo
        .find_by_id_and_organization_in_tx(conn, membership.role_id, org_id)
        .await?
        .ok_or_else(|| Error::Forbidden("Insufficient permissions".to_string()))?;
    if any_of.iter().any(|perm| role.has_permission(*perm)) {
        Ok(())
    } else {
        Err(Error::Forbidden("Insufficient permissions".to_string()))
    }
}
