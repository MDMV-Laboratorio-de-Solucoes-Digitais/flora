//! Repository traits for Flora Workspace.
//!
//! These define the data access layer interfaces that concrete implementations must satisfy.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::models::{
    Channel, DmConversation, DmConversationSummary, DmMessage, File, Membership, Message,
    Notification, Organization, Page, Pagination, Role, Session, Task, TaskStatus,
    UpdateOrganizationInput, UpdateUserInput, User, Workspace,
};

/// Repository trait for User operations.
#[async_trait]
pub trait UserRepository: Send + Sync + std::fmt::Debug {
    /// Find a user by email.
    async fn find_by_email(&self, email: &str) -> crate::Result<Option<User>>;

    /// Find a user by OIDC subject.
    async fn find_by_oidc_subject(&self, subject: &str) -> crate::Result<Option<User>>;

    /// Find a user (including password hash) for local password authentication.
    ///
    /// Only the password-login path may call this; OIDC/bootstrap paths use
    /// the hash-free `find_by_email` (spec 213).
    async fn find_for_password_auth_by_email(&self, email: &str) -> crate::Result<Option<User>>;

    /// Find a user by ID including the password hash, for the
    /// password-change path only (spec 214). Goes through the SECURITY
    /// DEFINER lookup so it works with no tenant GUC under FORCE RLS.
    async fn find_by_id_for_password_auth(&self, id: Uuid) -> crate::Result<Option<User>>;

    /// Find a user by ID.
    async fn find_by_id(&self, id: Uuid) -> crate::Result<Option<User>>;

    /// Find multiple users by IDs in a single batch query.
    async fn find_by_ids(&self, ids: &[Uuid]) -> crate::Result<Vec<User>>;

    /// Create a new user.
    async fn create(&self, user: User) -> crate::Result<User>;

    /// Update a user.
    async fn update(&self, id: Uuid, updates: UpdateUserInput) -> crate::Result<User>;

    /// Deactivate a user (soft delete).
    async fn deactivate(&self, id: Uuid) -> crate::Result<()>;

    /// Stores an Argon2id hash only when the user has no local password yet.
    ///
    /// Returns `true` when the hash was stored; `false` when the user is
    /// unknown or already has a password.
    async fn set_password_hash_if_absent(
        &self,
        id: Uuid,
        password_hash: &str,
        updated_at: DateTime<Utc>,
    ) -> crate::Result<bool>;

    /// Replaces the local password hash and clears `must_change_password`,
    /// but only when the stored hash still equals `expected_current_hash`
    /// (compare-and-swap against a concurrent rotation, spec 193).
    ///
    /// Returns `true` when a row was updated; `false` when the user is
    /// unknown or the stored hash no longer matches the expected one.
    async fn replace_password_hash(
        &self,
        id: Uuid,
        expected_current_hash: &str,
        password_hash: &str,
        updated_at: DateTime<Utc>,
    ) -> crate::Result<bool>;

    /// Definer-backed variant of `replace_password_hash` for the
    /// password-change path (spec 214): same CAS semantics, callable with
    /// no tenant GUC under FORCE RLS. Returns `true` when a row updated.
    async fn replace_password_hash_via_definer(
        &self,
        id: Uuid,
        expected_current_hash: &str,
        password_hash: &str,
        updated_at: DateTime<Utc>,
    ) -> crate::Result<bool>;

    /// Binds an OIDC subject to an existing active user only when `oidc_subject` is currently `NULL`.
    ///
    /// Returns `true` when the subject was bound; `false` if the user does not exist,
    /// is inactive, or already has an `oidc_subject`.
    async fn set_oidc_subject_if_absent(
        &self,
        id: Uuid,
        oidc_subject: &str,
        updated_at: DateTime<Utc>,
    ) -> crate::Result<bool>;
}

/// Repository trait for Organization operations.
#[async_trait]
pub trait OrganizationRepository: Send + Sync + std::fmt::Debug {
    /// Find an organization by ID.
    async fn find_by_id(&self, id: Uuid) -> crate::Result<Option<Organization>>;

    /// Find an organization by slug.
    async fn find_by_slug(&self, slug: &str) -> crate::Result<Option<Organization>>;

    /// Find an organization by its external `IdP` organization id.
    ///
    /// The mapping is unique: at most one Flora tenant owns an `idp_org_id`.
    async fn find_by_idp_org_id(&self, idp_org_id: &str) -> crate::Result<Option<Organization>>;

    /// List organizations with pagination.
    async fn list(&self, pagination: Pagination) -> crate::Result<Page<Organization>>;

    /// Create a new organization.
    async fn create(&self, org: Organization) -> crate::Result<Organization>;

    /// Update an organization.
    async fn update(
        &self,
        id: Uuid,
        updates: UpdateOrganizationInput,
    ) -> crate::Result<Organization>;

    /// Delete an organization (cascade delete all related data).
    async fn delete(&self, id: Uuid) -> crate::Result<()>;
}

/// Repository trait for Membership operations.
#[async_trait]
pub trait MembershipRepository: Send + Sync + std::fmt::Debug {
    /// Find memberships for a user.
    async fn find_by_user_id(&self, user_id: Uuid) -> crate::Result<Vec<Membership>>;

    /// Find memberships for an organization.
    async fn find_by_organization_id(
        &self,
        organization_id: Uuid,
    ) -> crate::Result<Vec<Membership>>;

    /// Find a specific membership (user + organization).
    async fn find_by_user_and_organization(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> crate::Result<Option<Membership>>;

    /// Create a new membership.
    async fn create(&self, membership: Membership) -> crate::Result<Membership>;

    /// Atomically update a member's role within an existing organization membership.
    async fn update_role(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
        role_id: Uuid,
    ) -> crate::Result<Membership>;

    /// Atomically delete a membership only when it currently holds `role_id`.
    /// Returns `true` if a row was deleted, `false` otherwise.
    async fn delete_with_role(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
        role_id: Uuid,
    ) -> crate::Result<bool>;

    /// Delete a membership.
    async fn delete(&self, user_id: Uuid, organization_id: Uuid) -> crate::Result<()>;
}

/// Repository trait for Role operations.
#[async_trait]
pub trait RoleRepository: Send + Sync + std::fmt::Debug {
    /// Find a role by ID.
    async fn find_by_id(&self, id: Uuid) -> crate::Result<Option<Role>>;

    /// Find a role by ID, restricted to one organization (tenant boundary).
    async fn find_by_id_and_organization(
        &self,
        id: Uuid,
        organization_id: Uuid,
    ) -> crate::Result<Option<Role>>;

    /// Find roles for an organization.
    async fn find_by_organization_id(&self, organization_id: Uuid) -> crate::Result<Vec<Role>>;

    /// Find a role by name within an organization.
    async fn find_by_name_and_organization(
        &self,
        name: &str,
        organization_id: Uuid,
    ) -> crate::Result<Option<Role>>;

    /// Create a new role.
    async fn create(&self, role: Role) -> crate::Result<Role>;

    /// Update a role.
    async fn update(&self, id: Uuid, role: Role) -> crate::Result<Role>;

    /// Delete a role.
    async fn delete(&self, id: Uuid) -> crate::Result<()>;
}

/// Repository trait for Workspace operations.
#[async_trait]
pub trait WorkspaceRepository: Send + Sync + std::fmt::Debug {
    /// Find a workspace by ID.
    async fn find_by_id(&self, id: Uuid) -> crate::Result<Option<Workspace>>;

    /// Find workspaces for an organization.
    async fn find_by_organization_id(&self, organization_id: Uuid)
    -> crate::Result<Vec<Workspace>>;

    /// Create a new workspace.
    async fn create(&self, workspace: Workspace) -> crate::Result<Workspace>;

    /// Update a workspace.
    async fn update(&self, id: Uuid, workspace: Workspace) -> crate::Result<Workspace>;

    /// Delete a workspace.
    async fn delete(&self, id: Uuid) -> crate::Result<()>;
}

/// Repository trait for Channel operations.
#[async_trait]
pub trait ChannelRepository: Send + Sync + std::fmt::Debug {
    /// Find a channel by ID.
    async fn find_by_id(&self, id: Uuid) -> crate::Result<Option<Channel>>;

    /// Find channels for a workspace.
    async fn find_by_workspace_id(&self, workspace_id: Uuid) -> crate::Result<Vec<Channel>>;

    /// Create a new channel.
    async fn create(&self, channel: Channel) -> crate::Result<Channel>;

    /// Update a channel.
    async fn update(&self, id: Uuid, channel: Channel) -> crate::Result<Channel>;

    /// Delete a channel.
    async fn delete(&self, id: Uuid) -> crate::Result<()>;
}

/// Repository trait for Message operations.
#[async_trait]
pub trait MessageRepository: Send + Sync + std::fmt::Debug {
    /// Find a message by ID.
    async fn find_by_id(&self, id: Uuid) -> crate::Result<Option<Message>>;

    /// Find messages for a channel with pagination.
    async fn find_by_channel_id(
        &self,
        channel_id: Uuid,
        pagination: Pagination,
    ) -> crate::Result<Page<Message>>;

    /// Find messages in a channel after a cursor message (keyset catch-up), in ascending timeline order.
    async fn find_by_channel_id_after(
        &self,
        channel_id: Uuid,
        after_id: Uuid,
        limit: usize,
    ) -> crate::Result<Vec<Message>>;

    /// Find messages for a user (for notifications/mentions).
    async fn find_by_sender_id(
        &self,
        sender_id: Uuid,
        pagination: Pagination,
    ) -> crate::Result<Page<Message>>;

    /// Create a new message.
    async fn create(&self, message: Message) -> crate::Result<Message>;

    /// Update a message.
    async fn update(&self, id: Uuid, message: Message) -> crate::Result<Message>;

    /// Soft-delete a message.
    async fn soft_delete(&self, id: Uuid) -> crate::Result<()>;

    /// Restore a soft-deleted message.
    async fn restore(&self, id: Uuid) -> crate::Result<()>;
}

/// Repository trait for direct-message conversation operations.
///
/// Conversations are strictly one-to-one within a single organization: the
/// participant pair is stored in canonical (ordered) form so that a pair can
/// only ever own one conversation.
#[async_trait]
pub trait DmRepository: Send + Sync + std::fmt::Debug {
    /// Returns the conversation for the given participant pair, creating it if needed.
    ///
    /// The pair is normalized internally (`participant_a < participant_b`) so both
    /// call orders resolve to the same row. The boolean is `true` only when this
    /// call inserted the conversation.
    async fn find_or_create(
        &self,
        org_id: Uuid,
        self_id: Uuid,
        peer_id: Uuid,
    ) -> crate::Result<(DmConversation, bool)>;

    /// Finds a conversation by ID only when the given user participates in it.
    async fn find_for_participant(
        &self,
        org_id: Uuid,
        conversation_id: Uuid,
        user_id: Uuid,
    ) -> crate::Result<Option<DmConversation>>;

    /// Lists a user's conversations with their peer and latest message, newest activity first.
    async fn list_for_user(
        &self,
        org_id: Uuid,
        user_id: Uuid,
    ) -> crate::Result<Vec<DmConversationSummary>>;

    /// Lists a conversation's messages in ascending timeline order.
    async fn list_messages(
        &self,
        org_id: Uuid,
        conversation_id: Uuid,
        limit: i64,
    ) -> crate::Result<Vec<DmMessage>>;

    /// Persists a direct message and returns the stored row.
    async fn create_message(&self, message: DmMessage) -> crate::Result<DmMessage>;
}

/// Repository trait for Task operations.
#[async_trait]
pub trait TaskRepository: Send + Sync + std::fmt::Debug {
    /// Find a task by ID.
    async fn find_by_id(&self, id: Uuid) -> crate::Result<Option<Task>>;

    /// Find tasks for a workspace with pagination and filters.
    async fn find_by_workspace_id(
        &self,
        workspace_id: Uuid,
        pagination: Pagination,
        status: Option<TaskStatus>,
        assignee_id: Option<Uuid>,
    ) -> crate::Result<Page<Task>>;

    /// Find tasks assigned to a user.
    async fn find_by_assignee_id(
        &self,
        assignee_id: Uuid,
        pagination: Pagination,
    ) -> crate::Result<Page<Task>>;

    /// Create a new task.
    async fn create(&self, task: Task) -> crate::Result<Task>;

    /// Update a task.
    async fn update(&self, id: Uuid, task: Task) -> crate::Result<Task>;

    /// Soft-delete a task.
    async fn soft_delete(&self, id: Uuid) -> crate::Result<()>;

    /// Restore a soft-deleted task.
    async fn restore(&self, id: Uuid) -> crate::Result<()>;

    /// Purge soft-deleted tasks older than the given date.
    async fn purge_old(&self, older_than: DateTime<Utc>) -> crate::Result<usize>;
}

/// Repository trait for File operations.
#[async_trait]
pub trait FileRepository: Send + Sync + std::fmt::Debug {
    /// Find a file by ID.
    async fn find_by_id(&self, id: Uuid) -> crate::Result<Option<File>>;

    /// Find a file by ID on an existing tenant-bound connection.
    async fn find_by_id_in_tx(
        &self,
        conn: &mut PgConnection,
        id: Uuid,
    ) -> crate::Result<Option<File>>;

    /// Find files for a workspace with pagination.
    async fn find_by_workspace_id(
        &self,
        organization_id: Uuid,
        workspace_id: Uuid,
        pagination: Pagination,
    ) -> crate::Result<Page<File>>;

    /// Find files for a workspace on an existing tenant-bound connection.
    async fn find_by_workspace_id_in_tx(
        &self,
        conn: &mut PgConnection,
        organization_id: Uuid,
        workspace_id: Uuid,
        pagination: Pagination,
    ) -> crate::Result<Page<File>>;

    /// Find files owned by a user.
    async fn find_by_owner_id(
        &self,
        owner_id: Uuid,
        pagination: Pagination,
    ) -> crate::Result<Page<File>>;

    /// Create a new file record.
    async fn create(&self, file: File) -> crate::Result<File>;

    /// Create a new file record while enforcing aggregate org/workspace quotas.
    ///
    /// The usage check and the insert run in one transaction under advisory
    /// locks, so concurrent creates cannot both spend the same free bytes.
    /// Active usage is the sum of non-deleted `files.size_bytes` for the
    /// organization and, when present, for the `(organization_id, workspace_id)`
    /// pair. On overflow the incoming size is reported as `size` and the
    /// configured limit as `max`.
    ///
    /// # Errors
    ///
    /// Returns `Error::FileTooLarge` when the new file would exceed either
    /// configured limit, or a database error mapped by `Error::from_sqlx`.
    async fn create_with_quota(
        &self,
        file: File,
        org_limit_bytes: u64,
        workspace_limit_bytes: u64,
    ) -> crate::Result<File>;

    /// Create a file with quota enforcement on an existing tenant-bound connection.
    ///
    /// The caller owns the transaction, including commit/rollback and the
    /// `reassert()` before commit. The advisory locks are transaction-scoped.
    async fn create_with_quota_in_tx(
        &self,
        conn: &mut PgConnection,
        file: File,
        org_limit_bytes: u64,
        workspace_limit_bytes: u64,
    ) -> crate::Result<File>;

    /// Update a file.
    async fn update(&self, id: Uuid, file: File) -> crate::Result<File>;

    /// Soft-delete a file.
    async fn soft_delete(&self, id: Uuid) -> crate::Result<()>;

    /// Soft-delete a file on an existing tenant-bound connection.
    async fn soft_delete_in_tx(&self, conn: &mut PgConnection, id: Uuid) -> crate::Result<()>;

    /// Restore a soft-deleted file.
    async fn restore(&self, id: Uuid) -> crate::Result<()>;

    /// Purge soft-deleted files older than the given date.
    async fn purge_old(&self, older_than: DateTime<Utc>) -> crate::Result<usize>;
}

/// Repository trait for Notification operations.
#[async_trait]
pub trait NotificationRepository: Send + Sync + std::fmt::Debug {
    /// Find a notification by ID.
    async fn find_by_id(&self, id: Uuid) -> crate::Result<Option<Notification>>;

    /// Find unread notifications for a user with pagination.
    async fn find_unread_by_user_id(
        &self,
        user_id: Uuid,
        pagination: Pagination,
    ) -> crate::Result<Page<Notification>>;

    /// Find unread notifications for a user scoped to one organization.
    async fn find_unread_by_user_and_organization(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
        pagination: Pagination,
    ) -> crate::Result<Page<Notification>>;

    /// Find notifications for a user (all) with pagination.
    async fn find_by_user_id(
        &self,
        user_id: Uuid,
        pagination: Pagination,
    ) -> crate::Result<Page<Notification>>;

    /// Find notifications for a user scoped to one organization.
    async fn find_by_user_and_organization(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
        pagination: Pagination,
    ) -> crate::Result<Page<Notification>>;

    /// Create a new notification.
    ///
    /// Returns `Ok(None)` when suppressed by an idempotent unread-dedup conflict
    /// (same `user_id`, `event_type`, `target_id`, unread). Suppression is not an error.
    async fn create(&self, notification: Notification) -> crate::Result<Option<Notification>>;

    /// Returns `true` if an unread notification of `event_type` exists for
    /// the same user and target (021: simple best-effort dedup guard).
    async fn has_unread_for_target(
        &self,
        user_id: Uuid,
        event_type: crate::models::NotificationType,
        target_id: Uuid,
    ) -> crate::Result<bool>;

    /// Mark a notification as read.
    async fn mark_as_read(&self, id: Uuid) -> crate::Result<()>;

    /// Mark all notifications as read for a user.
    async fn mark_all_as_read(&self, user_id: Uuid) -> crate::Result<()>;

    /// Mark all notifications as read for a user within one organization.
    async fn mark_all_as_read_in_organization(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> crate::Result<()>;

    /// Delete old notifications (retention policy).
    async fn delete_old(&self, older_than: DateTime<Utc>) -> crate::Result<usize>;
}

/// Repository trait for Session operations.
#[async_trait]
pub trait SessionRepository: Send + Sync + std::fmt::Debug {
    /// Find a session by ID.
    async fn find_by_id(&self, id: Uuid) -> crate::Result<Option<Session>>;

    /// Find a session by JTI (JWT ID).
    async fn find_by_jti(&self, jti: &str) -> crate::Result<Option<Session>>;

    /// Find active sessions for a user.
    async fn find_active_by_user_id(&self, user_id: Uuid) -> crate::Result<Vec<Session>>;

    /// Create a new session.
    async fn create(&self, session: Session) -> crate::Result<Session>;

    /// Update a session (last activity).
    async fn update_last_activity(&self, id: Uuid) -> crate::Result<()>;

    /// Revoke a session.
    async fn revoke(&self, id: Uuid) -> crate::Result<()>;

    /// Revoke a session by JTI.
    async fn revoke_by_jti(&self, jti: &str) -> crate::Result<bool>;

    /// Revoke all sessions for a user.
    async fn revoke_all_for_user(&self, user_id: Uuid) -> crate::Result<()>;

    /// Revoke every active session of a user except the one with `except_jti`.
    ///
    /// Returns how many sessions were revoked (spec 193).
    async fn revoke_all_for_user_except_jti(
        &self,
        user_id: Uuid,
        except_jti: &str,
    ) -> crate::Result<u64>;

    /// Revoke all sessions for a user scoped to a single organization.
    async fn revoke_for_user_and_organization(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> crate::Result<()>;

    /// Clean up expired sessions.
    async fn clean_expired(&self) -> crate::Result<usize>;
}
