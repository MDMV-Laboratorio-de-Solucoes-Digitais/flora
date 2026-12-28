//! Role model — customizable RBAC within an organization.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// A role defines a set of permissions within an organization.
///
/// Roles are scoped to an organization. The `permissions` field is a JSONB
/// array of permission strings (e. g., [`channel:read`, `task:write`]).
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Role {
    /// Unique identifier.
    pub id: Uuid,
    /// The organization this role belongs to.
    pub organization_id: Uuid,
    /// Role name (e. g., "Owner", "Admin", "Member").
    pub name: String,
    /// JSONB array of permission strings.
    pub permissions: serde_json::Value,
    /// Description for UI display.
    pub description: Option<String>,
    /// Whether this is a built-in role (cannot be deleted).
    pub is_builtin: bool,
    /// When the role was created.
    pub created_at: DateTime<Utc>,
    /// When the role was last updated.
    pub updated_at: DateTime<Utc>,
}

impl Role {
    /// Creates a new role.
    #[must_use]
    pub fn new(organization_id: Uuid, name: &str) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::now_v7(),
            organization_id,
            name: name.to_owned(),
            permissions: serde_json::json!([]),
            description: None,
            is_builtin: false,
            created_at: now,
            updated_at: now,
        }
    }

    /// Adds a permission to the role.
    pub fn add_permission(&mut self, permission: Permission) {
        let perm_str = permission.to_string();
        if let Some(arr) = self.permissions.as_array_mut()
            && !arr.iter().any(|v| v.as_str() == Some(perm_str.as_str()))
        {
            arr.push(serde_json::json!(perm_str));
        }
        self.updated_at = Utc::now();
    }

    /// Checks if this role has a specific permission.
    ///
    /// Accepts both the canonical kebab-case form (`org:read`) and the legacy
    /// `PascalCase` form seeded by `dev-seed.sql` (`OrganizationRead`), so the
    /// canonical Seed dataset works without a data migration.
    #[must_use]
    pub fn has_permission(&self, permission: Permission) -> bool {
        let canonical = permission.to_string();
        let legacy = legacy_permission_name(permission);
        self.permissions.as_array().is_some_and(|arr| {
            arr.iter().any(|v| {
                v.as_str()
                    .is_some_and(|s| s == "*" || s == canonical || s == legacy)
            })
        })
    }
}

/// Legacy `PascalCase` permission names used by the canonical `dev-seed.sql`.
/// Returns the canonical form's legacy alias (empty when there is no legacy alias).
const fn legacy_permission_name(permission: Permission) -> &'static str {
    match permission {
        Permission::OrgRead => "OrganizationRead",
        Permission::OrgWrite => "OrganizationWrite",
        Permission::OrgAdmin => "OrganizationAdmin",
        Permission::WorkspaceRead => "WorkspaceRead",
        Permission::WorkspaceWrite => "WorkspaceWrite",
        Permission::WorkspaceAdmin => "WorkspaceAdmin",
        Permission::ChannelRead => "ChannelRead",
        Permission::ChannelWrite => "ChannelWrite",
        Permission::ChannelDelete => "ChannelDelete",
        Permission::MessageRead => "MessageRead",
        Permission::MessageWrite => "MessageWrite",
        Permission::MessageEdit => "MessageEdit",
        Permission::MessageDelete => "MessageDelete",
        Permission::TaskRead => "TaskRead",
        Permission::TaskWrite => "TaskWrite",
        Permission::TaskAssign => "TaskAssign",
        Permission::TaskDelete => "TaskDelete",
        Permission::FileRead => "FileRead",
        Permission::FileWrite => "FileWrite",
        Permission::FileDelete => "FileDelete",
        Permission::SearchGlobal => "SearchGlobal",
        Permission::NotificationRead => "NotificationRead",
        Permission::RoleRead => "RoleRead",
        Permission::RoleWrite => "RoleWrite",
        Permission::MemberRead => "MemberRead",
        Permission::MemberInvite => "MemberInvite",
        Permission::MemberRemove => "MemberRemove",
        Permission::FactoryRead => "FactoryRead",
    }
}

/// Well-known permissions in Flora.
///
/// These are the granular permissions that can be assigned to roles.
/// Wildcard (`*`) means all permissions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Permission {
    // Organization
    /// Read organization-level data.
    OrgRead,
    /// Write organization-level data.
    OrgWrite,
    /// Full organization administration.
    OrgAdmin,
    // Workspace
    /// Read workspace data.
    WorkspaceRead,
    /// Write workspace data.
    WorkspaceWrite,
    /// Full workspace administration.
    WorkspaceAdmin,
    // Channels & Messaging
    /// Read messages in channels.
    ChannelRead,
    /// Post messages to channels.
    ChannelWrite,
    /// Delete messages or channels.
    ChannelDelete,
    /// Read messages.
    MessageRead,
    /// Write messages.
    MessageWrite,
    /// Edit messages.
    MessageEdit,
    /// Delete messages.
    MessageDelete,
    // Tasks
    /// Read tasks.
    TaskRead,
    /// Write tasks.
    TaskWrite,
    /// Assign tasks to users.
    TaskAssign,
    /// Delete tasks.
    TaskDelete,
    // Files
    /// Read files.
    FileRead,
    /// Upload and modify files.
    FileWrite,
    /// Delete files.
    FileDelete,
    // Search
    /// Perform global searches.
    SearchGlobal,
    // Notifications
    /// Read notifications.
    NotificationRead,
    // RBAC
    /// Read roles.
    RoleRead,
    /// Create and modify roles.
    RoleWrite,
    /// Read memberships.
    MemberRead,
    /// Invite members.
    MemberInvite,
    /// Remove members.
    MemberRemove,
    // Factory
    /// Read factory jobs monitor data.
    FactoryRead,
}

impl std::fmt::Display for Permission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::OrgRead => "org:read",
            Self::OrgWrite => "org:write",
            Self::OrgAdmin => "org:admin",
            Self::WorkspaceRead => "workspace:read",
            Self::WorkspaceWrite => "workspace:write",
            Self::WorkspaceAdmin => "workspace:admin",
            Self::ChannelRead => "channel:read",
            Self::ChannelWrite => "channel:write",
            Self::ChannelDelete => "channel:delete",
            Self::MessageRead => "message:read",
            Self::MessageWrite => "message:write",
            Self::MessageEdit => "message:edit",
            Self::MessageDelete => "message:delete",
            Self::TaskRead => "task:read",
            Self::TaskWrite => "task:write",
            Self::TaskAssign => "task:assign",
            Self::TaskDelete => "task:delete",
            Self::FileRead => "file:read",
            Self::FileWrite => "file:write",
            Self::FileDelete => "file:delete",
            Self::SearchGlobal => "search:global",
            Self::NotificationRead => "notification:read",
            Self::RoleRead => "role:read",
            Self::RoleWrite => "role:write",
            Self::MemberRead => "member:read",
            Self::MemberInvite => "member:invite",
            Self::MemberRemove => "member:remove",
            Self::FactoryRead => "factory:read",
        };
        write!(f, "{s}")
    }
}

impl std::str::FromStr for Permission {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "org:read" => Ok(Self::OrgRead),
            "org:write" => Ok(Self::OrgWrite),
            "org:admin" => Ok(Self::OrgAdmin),
            "workspace:read" => Ok(Self::WorkspaceRead),
            "workspace:write" => Ok(Self::WorkspaceWrite),
            "workspace:admin" => Ok(Self::WorkspaceAdmin),
            "channel:read" => Ok(Self::ChannelRead),
            "channel:write" => Ok(Self::ChannelWrite),
            "channel:delete" => Ok(Self::ChannelDelete),
            "message:read" => Ok(Self::MessageRead),
            "message:write" => Ok(Self::MessageWrite),
            "message:edit" => Ok(Self::MessageEdit),
            "message:delete" => Ok(Self::MessageDelete),
            "task:read" => Ok(Self::TaskRead),
            "task:write" => Ok(Self::TaskWrite),
            "task:assign" => Ok(Self::TaskAssign),
            "task:delete" => Ok(Self::TaskDelete),
            "file:read" => Ok(Self::FileRead),
            "file:write" => Ok(Self::FileWrite),
            "file:delete" => Ok(Self::FileDelete),
            "search:global" => Ok(Self::SearchGlobal),
            "notification:read" => Ok(Self::NotificationRead),
            "role:read" => Ok(Self::RoleRead),
            "role:write" => Ok(Self::RoleWrite),
            "member:read" => Ok(Self::MemberRead),
            "member:invite" => Ok(Self::MemberInvite),
            "member:remove" => Ok(Self::MemberRemove),
            "factory:read" => Ok(Self::FactoryRead),
            _ => Err(format!("unknown permission: {s}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exact `permissions` JSONB of the canonical `Admin` role in `dev-seed.sql`.
    /// Guards the legacy `PascalCase` compatibility that `has_permission` relies on:
    /// without it every seeded user — including Admin — gets 403 on `GET /roles`.
    fn seeded_admin_permissions() -> serde_json::Value {
        serde_json::json!([
            "OrganizationRead",
            "OrganizationWrite",
            "OrganizationAdmin",
            "WorkspaceRead",
            "WorkspaceWrite",
            "WorkspaceAdmin",
            "ChannelRead",
            "ChannelWrite",
            "ChannelAdmin",
            "MessageRead",
            "MessageWrite",
            "MessageAdmin",
            "TaskRead",
            "TaskWrite",
            "TaskAdmin",
            "FileRead",
            "FileWrite",
            "FileAdmin",
            "SearchRead",
            "SearchAdmin",
            "NotificationRead",
            "NotificationWrite",
            "NotificationAdmin",
            "UserRead",
            "UserWrite",
            "UserAdmin",
            "RoleRead",
            "RoleWrite",
            "RoleAdmin",
            "MembershipRead",
            "MembershipWrite",
            "MembershipAdmin",
            "factory:read"
        ])
    }

    #[test]
    fn seeded_admin_role_satisfies_org_permission_gate() {
        let mut role = Role::new(Uuid::now_v7(), "Admin");
        role.permissions = seeded_admin_permissions();
        assert!(role.has_permission(Permission::OrgRead));
        assert!(role.has_permission(Permission::OrgAdmin));
        assert!(role.has_permission(Permission::FactoryRead));
    }

    #[test]
    fn factory_read_permission_is_canonical_and_legacy() {
        let mut role = Role::new(Uuid::now_v7(), "SWE");
        role.permissions = serde_json::json!(["FactoryRead"]);
        assert!(role.has_permission(Permission::FactoryRead));
        role.permissions = serde_json::json!(["factory:read"]);
        assert!(role.has_permission(Permission::FactoryRead));
        role.permissions = serde_json::json!(["org:admin"]);
        assert!(!role.has_permission(Permission::FactoryRead));
    }

    #[test]
    fn canonical_kebab_case_still_works() {
        let mut role = Role::new(Uuid::now_v7(), "Admin");
        role.permissions = serde_json::json!(["org:read", "org:admin"]);
        assert!(role.has_permission(Permission::OrgRead));
        assert!(role.has_permission(Permission::OrgAdmin));
    }

    #[test]
    fn wildcard_and_negative_cases() {
        let mut role = Role::new(Uuid::now_v7(), "Test");
        role.permissions = serde_json::json!(["*"]);
        assert!(role.has_permission(Permission::OrgRead));
        role.permissions = serde_json::json!(["task:write"]);
        assert!(!role.has_permission(Permission::OrgRead));
    }

    #[test]
    fn add_permission_is_idempotent() {
        let mut role = Role::new(Uuid::now_v7(), "Test");
        role.add_permission(Permission::TaskWrite);
        role.add_permission(Permission::TaskWrite);
        assert_eq!(role.permissions.as_array().map(Vec::len), Some(1));
        assert!(role.has_permission(Permission::TaskWrite));
    }
}

#[cfg(test)]
mod proptests {
    use proptest::prelude::*;
    use std::str::FromStr;

    use super::{Permission, Role, legacy_permission_name};
    use uuid::Uuid;

    // 186: sample from the canonical set so a future variant cannot escape.
    const PERMISSIONS: &[Permission] = Permission::ALL;

    proptest! {
        #[test]
        fn permission_display_fromstr_roundtrip(
            permission in prop::sample::select(PERMISSIONS.to_vec())
        ) {
            prop_assert_eq!(Permission::from_str(&permission.to_string()), Ok(permission));
        }

        #[test]
        fn arbitrary_string_never_grants_permission(
            permission in prop::sample::select(PERMISSIONS.to_vec()),
            junk in any::<String>(),
        ) {
            prop_assume!(junk != "*"
                && junk != permission.to_string()
                && junk != legacy_permission_name(permission));
            let mut role = Role::new(Uuid::now_v7(), "Proptest");
            role.permissions = serde_json::json!([junk]);
            prop_assert!(!role.has_permission(permission));
        }
    }
}

/// Canonical any-of permission policies (186): single source for every
/// mutation guard list; route modules import these slices.
pub mod policy {
    use super::Permission;

    /// Task creation/update/import (177).
    pub const TASK_WRITE: &[Permission] = &[
        Permission::TaskWrite,
        Permission::WorkspaceAdmin,
        Permission::OrgAdmin,
    ];

    /// Task deletion (177).
    pub const TASK_DELETE: &[Permission] = &[
        Permission::TaskDelete,
        Permission::WorkspaceAdmin,
        Permission::OrgAdmin,
    ];

    /// Assigning a task to another user (178). Self-assign/unassign stay
    /// at plain write level (enforced at the call sites, not here).
    pub const TASK_ASSIGN: &[Permission] = &[
        Permission::TaskAssign,
        Permission::WorkspaceAdmin,
        Permission::OrgAdmin,
    ];

    /// Channel creation and rename (181/185).
    pub const CHANNEL_WRITE: &[Permission] = &[
        Permission::ChannelWrite,
        Permission::WorkspaceAdmin,
        Permission::OrgAdmin,
    ];

    /// Channel deletion (185).
    pub const CHANNEL_DELETE: &[Permission] = &[
        Permission::ChannelDelete,
        Permission::WorkspaceAdmin,
        Permission::OrgAdmin,
    ];

    /// Message posting — channels, WebSocket sends, and DMs share this list.
    pub const MESSAGE_WRITE: &[Permission] = &[
        Permission::MessageWrite,
        Permission::ChannelWrite,
        Permission::WorkspaceAdmin,
        Permission::OrgAdmin,
    ];

    /// Message editing (authorship additionally required at call sites).
    pub const MESSAGE_EDIT: &[Permission] = &[
        Permission::MessageEdit,
        Permission::MessageWrite,
        Permission::WorkspaceAdmin,
        Permission::OrgAdmin,
    ];

    /// Message deletion (authorship additionally required in DMs; channel
    /// admins may moderate others' messages at the call site).
    pub const MESSAGE_DELETE: &[Permission] = &[
        Permission::MessageDelete,
        Permission::WorkspaceAdmin,
        Permission::OrgAdmin,
    ];

    /// Note creation/update (177).
    pub const NOTE_WRITE: &[Permission] = &[
        Permission::WorkspaceWrite,
        Permission::WorkspaceAdmin,
        Permission::OrgAdmin,
    ];

    /// Note deletion (177): workspace or org admins only.
    pub const NOTE_DELETE: &[Permission] = &[Permission::WorkspaceAdmin, Permission::OrgAdmin];

    /// File upload (181) and DM attachments (184).
    pub const FILE_WRITE: &[Permission] = &[
        Permission::FileWrite,
        Permission::WorkspaceAdmin,
        Permission::OrgAdmin,
    ];

    /// File deletion (181): owner rule is enforced at the call site.
    pub const FILE_DELETE: &[Permission] = &[
        Permission::FileDelete,
        Permission::WorkspaceAdmin,
        Permission::OrgAdmin,
    ];
}

impl Permission {
    /// Every permission in enum order — the wildcard expansion set (186:
    /// single source replacing the copy that lived in the RBAC routes).
    pub const ALL: &[Self] = &[
        Self::OrgRead,
        Self::OrgWrite,
        Self::OrgAdmin,
        Self::WorkspaceRead,
        Self::WorkspaceWrite,
        Self::WorkspaceAdmin,
        Self::ChannelRead,
        Self::ChannelWrite,
        Self::ChannelDelete,
        Self::MessageRead,
        Self::MessageWrite,
        Self::MessageEdit,
        Self::MessageDelete,
        Self::TaskRead,
        Self::TaskWrite,
        Self::TaskAssign,
        Self::TaskDelete,
        Self::FileRead,
        Self::FileWrite,
        Self::FileDelete,
        Self::SearchGlobal,
        Self::NotificationRead,
        Self::RoleRead,
        Self::RoleWrite,
        Self::MemberRead,
        Self::MemberInvite,
        Self::MemberRemove,
        Self::FactoryRead,
    ];
}
