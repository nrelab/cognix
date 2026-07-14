use super::*;

/// The serialized shape of `CognixEvent` is a hard contract with the TypeScript host
/// (`web/src/bridge/cognix-events.ts`, `docs/web-app/CONTRACT.md`). This test pins the
/// exact JSON so the contract cannot drift silently.
#[test]
fn event_serializes_to_documented_json() {
    let cases = [
        (
            CognixEvent::LoggedOut,
            serde_json::json!({"kind": "LOGGED_OUT"}),
        ),
        (
            CognixEvent::SessionJoined,
            serde_json::json!({"kind": "SESSION_JOINED"}),
        ),
        (
            CognixEvent::ErrorLogged {
                error: "boom".to_string(),
            },
            serde_json::json!({"kind": "ERROR_LOGGED", "error": "boom"}),
        ),
        (
            CognixEvent::OpenOnNative {
                url: "cognix://session/abc".to_string(),
            },
            serde_json::json!({"kind": "OPEN_ON_NATIVE", "url": "cognix://session/abc"}),
        ),
        (
            CognixEvent::ThemeBackgroundChanged {
                color: "#000000".to_string(),
            },
            serde_json::json!({"kind": "THEME_BACKGROUND_CHANGED", "color": "#000000"}),
        ),
    ];

    for (event, expected) in cases {
        assert_eq!(serde_json::to_value(&event).unwrap(), expected);
    }
}
