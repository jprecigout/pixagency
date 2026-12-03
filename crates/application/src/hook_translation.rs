//! Translation of Claude Code hook events into domain statuses (ADR 0005).
//!
//! Implements the **Anti-Corruption Layer** pattern: Claude Code's vocabulary
//! (event names, notification types, working directories) stops here and
//! never leaks into the domain. If Claude Code renames or adds events, only
//! this module changes.

use pixagency_domain::SessionStatus;

/// Number of characters of the session id appended to the display name.
const SHORT_ID_LEN: usize = 8;

/// Maximum number of characters kept from the working directory name.
const MAX_FOLDER_LEN: usize = 120;

/// Name used when the hook carries no usable working directory.
const FALLBACK_FOLDER: &str = "session";

/// Returns the status implied by a hook event, or `None` when the event does
/// not change the status (it is then ignored).
pub(crate) fn status_for(
    event_name: &str,
    notification_type: Option<&str>,
) -> Option<SessionStatus> {
    match event_name {
        "SessionStart" => Some(SessionStatus::Starting),
        "UserPromptSubmit" | "PostToolUse" | "PostToolUseFailure" => Some(SessionStatus::Running),
        // `Stop` ends Claude's turn: the session stays open and waits for the user.
        "PermissionRequest" | "Stop" => Some(SessionStatus::Waiting),
        "Notification" => match notification_type {
            Some("permission_prompt" | "idle_prompt" | "elicitation_dialog") => {
                Some(SessionStatus::Waiting)
            }
            _ => None,
        },
        "StopFailure" => Some(SessionStatus::Failed),
        "SessionEnd" => Some(SessionStatus::Completed),
        _ => None,
    }
}

/// Builds the display name `"<folder> · <first 8 chars of the id>"`, so two
/// sessions in the same project stay distinguishable.
pub(crate) fn display_name(session_id: &str, cwd: Option<&str>) -> String {
    // Accept both Unix and Windows separators and ignore trailing ones.
    let folder = cwd
        .map(|path| path.trim_end_matches(['/', '\\']))
        .and_then(|path| path.rsplit(['/', '\\']).next())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(FALLBACK_FOLDER);
    let folder: String = folder.chars().take(MAX_FOLDER_LEN).collect();
    let short_id: String = session_id.chars().take(SHORT_ID_LEN).collect();
    format!("{folder} · {short_id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_map_to_expected_statuses() {
        assert_eq!(
            status_for("SessionStart", None),
            Some(SessionStatus::Starting)
        );
        assert_eq!(
            status_for("UserPromptSubmit", None),
            Some(SessionStatus::Running)
        );
        assert_eq!(
            status_for("PostToolUse", None),
            Some(SessionStatus::Running)
        );
        assert_eq!(
            status_for("PermissionRequest", None),
            Some(SessionStatus::Waiting)
        );
        assert_eq!(status_for("Stop", None), Some(SessionStatus::Waiting));
        assert_eq!(status_for("StopFailure", None), Some(SessionStatus::Failed));
        assert_eq!(
            status_for("SessionEnd", None),
            Some(SessionStatus::Completed)
        );
    }

    #[test]
    fn only_blocking_notifications_mean_waiting() {
        assert_eq!(
            status_for("Notification", Some("permission_prompt")),
            Some(SessionStatus::Waiting)
        );
        assert_eq!(status_for("Notification", Some("auth_success")), None);
        assert_eq!(status_for("Notification", None), None);
    }

    #[test]
    fn unknown_events_are_ignored() {
        assert_eq!(status_for("PreCompact", None), None);
        assert_eq!(status_for("SomethingNew", None), None);
    }

    #[test]
    fn display_name_uses_folder_and_short_id() {
        let id = "1a2b3c4d-5e6f";
        assert_eq!(
            display_name(id, Some("/home/me/pixagency")),
            "pixagency · 1a2b3c4d"
        );
        assert_eq!(
            display_name(id, Some("/home/me/pixagency/")),
            "pixagency · 1a2b3c4d"
        );
        assert_eq!(
            display_name(id, Some(r"C:\dev\cyward")),
            "cyward · 1a2b3c4d"
        );
        assert_eq!(display_name(id, Some("/")), "session · 1a2b3c4d");
        assert_eq!(display_name(id, None), "session · 1a2b3c4d");
    }
}
