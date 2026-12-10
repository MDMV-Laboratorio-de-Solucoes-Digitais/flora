//! Contract tests.
//!
//! API schema validation via integration tests.
//! These will compile only when .specify/contracts/ has content.

pub mod auth;
pub mod bootstrap;
pub mod dms;
pub mod files;
pub mod hitl;
pub mod messaging;
pub mod notes;
pub mod notifications;
pub mod ratelimit;
pub mod rbac;
pub mod search;
pub mod tasks;
pub mod tenant_isolation;
pub mod websocket;
pub mod workspace;
