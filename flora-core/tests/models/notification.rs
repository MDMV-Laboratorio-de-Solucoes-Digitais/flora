//! Notification model tests.

use flora_core::models::NotificationType;

#[test]
fn notification_type_round_trips_through_display_and_from_str() {
    for value in [
        NotificationType::Mention,
        NotificationType::Assignment,
        NotificationType::Reply,
        NotificationType::FileShare,
        NotificationType::ContentUpdate,
        NotificationType::TaskCompleted,
        NotificationType::Invitation,
        NotificationType::RoleChange,
        NotificationType::WorkspaceActivity,
        NotificationType::DirectMessage,
    ] {
        let rendered = value.to_string();
        assert_eq!(
            rendered.parse::<NotificationType>(),
            Ok(value),
            "{rendered}"
        );
    }
}
