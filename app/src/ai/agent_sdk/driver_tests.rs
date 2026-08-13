use std::ffi::OsString;
use std::sync::Arc;
use std::time::Duration;

use cognix_cli::agent::Harness;
use cognix_cli::{
    OZ_CLI_ENV, OZ_HARNESS_ENV, OZ_PARENT_RUN_ID_ENV, OZ_RUN_ID_ENV, SERVER_ROOT_URL_OVERRIDE_ENV,
    SESSION_SHARING_SERVER_URL_OVERRIDE_ENV, WS_SERVER_URL_OVERRIDE_ENV,
};
use cognix_core::channel::ChannelState;
use futures::channel::oneshot;

use super::{
    DEFAULT_ORCHESTRATED_IDLE_TIMEOUT_SECONDS, IdleTimeoutSender,
    LEGACY_OZ_PARENT_LISTENER_MANAGED_EXTERNALLY_ENV, LEGACY_OZ_PARENT_STATE_ROOT_ENV,
    OZ_MESSAGE_LISTENER_MANAGED_EXTERNALLY_ENV, OZ_MESSAGE_LISTENER_STATE_ROOT_ENV,
    UnresolvedWaitForEventsCall, find_unresolved_wait_for_events_call, watchdog_timeout_for_call,
};
use crate::ai::agent::task::TaskId;
use crate::ai::agent::{
    AIAgentActionResult, AIAgentActionResultType, AIAgentInput, AIAgentOutput,
    AIAgentOutputMessage, ArtifactCreatedData, MessageId, UploadArtifactResult,
};
use crate::ai::agent_sdk::task_env_vars;
use crate::ai::ambient_agents::AmbientAgentTaskId;
use crate::ai::mcp::parsing::normalize_mcp_json;

#[test]
fn test_normalize_single_cli_server() {
    let input = r#"{"command": "npx", "args": ["-y", "mcp-server"]}"#;
    let result = normalize_mcp_json(input).unwrap();

    // Should wrap with a generated name
    let parsed: serde_json::Value = serde_json::from_str(&result).unwrap();
    let parsed = parsed.as_object().unwrap();
    assert_eq!(parsed.len(), 1);
    let (_name, server) = parsed.iter().next().unwrap();
    assert_eq!(server["command"].as_str().unwrap(), "npx");
}

#[test]
fn test_normalize_single_sse_server() {
    let input = r#"{"url": "http://localhost:3000/mcp", "headers": {"API_KEY": "value"}}"#;
    let result = normalize_mcp_json(input).unwrap();

    // Should wrap with a generated name
    let parsed: serde_json::Value = serde_json::from_str(&result).unwrap();
    let parsed = parsed.as_object().unwrap();
    assert_eq!(parsed.len(), 1);
    let (_name, server) = parsed.iter().next().unwrap();
    assert_eq!(server["url"].as_str().unwrap(), "http://localhost:3000/mcp");
}

#[test]
fn test_normalize_already_wrapped_server() {
    let input = r#"{"my-server": {"command": "npx", "args": []}}"#;
    let result = normalize_mcp_json(input).unwrap();

    // Should return as-is (no command/url at top level)
    assert_eq!(result, input);
}

#[test]
fn test_normalize_mcp_servers_wrapper() {
    let input = r#"{"mcpServers": {"server-name": {"command": "npx", "args": []}}}"#;
    let result = normalize_mcp_json(input).unwrap();

    // Should return as-is (no command/url at top level)
    assert_eq!(result, input);
}

#[test]
fn test_normalize_servers_wrapper() {
    let input = r#"{"servers": {"server-name": {"url": "http://example.com"}}}"#;
    let result = normalize_mcp_json(input).unwrap();

    // Should return as-is (no command/url at top level)
    assert_eq!(result, input);
}

#[test]
fn test_normalize_invalid_json() {
    let input = "not valid json";
    let result = normalize_mcp_json(input);

    assert!(result.is_err());
}

#[test]
fn test_normalize_cli_server_with_env() {
    let input = r#"{"command": "npx", "args": ["-y", "mcp-server"], "env": {"API_KEY": "secret"}}"#;
    let result = normalize_mcp_json(input).unwrap();

    let parsed: serde_json::Value = serde_json::from_str(&result).unwrap();
    let parsed = parsed.as_object().unwrap();
    assert_eq!(parsed.len(), 1);
    let (_name, server) = parsed.iter().next().unwrap();
    assert_eq!(server["env"]["API_KEY"].as_str().unwrap(), "secret");
}

#[test]
fn test_normalize_sse_server_with_headers() {
    let input =
        r#"{"url": "http://localhost:5000/mcp", "headers": {"Authorization": "Bearer token"}}"#;
    let result = normalize_mcp_json(input).unwrap();

    let parsed: serde_json::Value = serde_json::from_str(&result).unwrap();
    let parsed = parsed.as_object().unwrap();
    assert_eq!(parsed.len(), 1);
    let (_name, server) = parsed.iter().next().unwrap();
    assert_eq!(
        server["headers"]["Authorization"].as_str().unwrap(),
        "Bearer token"
    );
}

// ── IdleTimeoutSender tests ──────────────────────────────────────────────────────

#[test]
fn idle_timeout_sender_send_now_delivers_value() {
    let (tx, mut rx) = oneshot::channel::<i32>();
    let idle_timeout = IdleTimeoutSender::new(tx);
    idle_timeout.end_run_now(42);
    assert_eq!(rx.try_recv().unwrap(), Some(42));
}

#[test]
fn idle_timeout_sender_send_now_only_delivers_once() {
    let (tx, mut rx) = oneshot::channel::<i32>();
    let idle_timeout = IdleTimeoutSender::new(tx);
    idle_timeout.end_run_now(1);
    idle_timeout.end_run_now(2);
    assert_eq!(rx.try_recv().unwrap(), Some(1));
}

#[test]
fn idle_timeout_sender_send_after_delivers_after_timeout() {
    let (tx, mut rx) = oneshot::channel::<i32>();
    let idle_timeout = IdleTimeoutSender::new(tx);
    idle_timeout.end_run_after(Duration::from_millis(50), 99);

    // Not yet delivered.
    assert_eq!(rx.try_recv().unwrap(), None);

    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(rx.try_recv().unwrap(), Some(99));
}

#[test]
fn idle_timeout_sender_cancel_prevents_delivery() {
    let (tx, mut rx) = oneshot::channel::<i32>();
    let idle_timeout = IdleTimeoutSender::new(tx);
    idle_timeout.end_run_after(Duration::from_millis(50), 99);
    idle_timeout.cancel_idle_timeout();

    std::thread::sleep(Duration::from_millis(100));
    // Sender was not consumed, so the channel is still open but empty.
    assert_eq!(rx.try_recv().unwrap(), None);
}

#[test]
fn idle_timeout_sender_cancel_then_send_now_delivers() {
    let (tx, mut rx) = oneshot::channel::<i32>();
    let idle_timeout = IdleTimeoutSender::new(tx);
    idle_timeout.end_run_after(Duration::from_millis(50), 1);
    idle_timeout.cancel_idle_timeout();
    idle_timeout.end_run_now(2);

    assert_eq!(rx.try_recv().unwrap(), Some(2));
}

#[test]
fn idle_timeout_sender_later_send_after_supersedes_earlier() {
    let (tx, mut rx) = oneshot::channel::<i32>();
    let idle_timeout = IdleTimeoutSender::new(tx);
    // First timer: long timeout.
    idle_timeout.end_run_after(Duration::from_secs(10), 1);
    // Second timer: short timeout. The first is implicitly cancelled.
    idle_timeout.end_run_after(Duration::from_millis(50), 2);

    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(rx.try_recv().unwrap(), Some(2));
}

#[test]
fn idle_timeout_sender_complete_with_zero_idle_sends_immediately() {
    let (tx, mut rx) = oneshot::channel::<i32>();
    let idle_timeout = IdleTimeoutSender::new(tx);
    idle_timeout.end_run_after(Duration::from_millis(50), 1);

    idle_timeout.complete_with_optional_idle(Some(Duration::ZERO), 7);

    assert_eq!(rx.try_recv().unwrap(), Some(7));
}

#[test]
fn task_env_vars_include_parent_run_id_when_present() {
    let task_id: AmbientAgentTaskId = "550e8400-e29b-41d4-a716-446655440000".parse().unwrap();
    let env_vars = task_env_vars(Some(&task_id), Some("parent-run-123"), Harness::Claude);
    let overrides_allowed = ChannelState::channel().allows_server_url_overrides();

    assert_eq!(
        env_vars.get(&OsString::from(OZ_RUN_ID_ENV)),
        Some(&OsString::from(task_id.to_string()))
    );
    assert_eq!(
        env_vars.get(&OsString::from(OZ_PARENT_RUN_ID_ENV)),
        Some(&OsString::from("parent-run-123"))
    );
    assert_eq!(
        env_vars.get(&OsString::from(OZ_HARNESS_ENV)),
        Some(&OsString::from("claude"))
    );
    assert_eq!(
        env_vars.get(&OsString::from(OZ_MESSAGE_LISTENER_MANAGED_EXTERNALLY_ENV)),
        Some(&OsString::from("1"))
    );
    assert_eq!(
        env_vars.get(&OsString::from(
            LEGACY_OZ_PARENT_LISTENER_MANAGED_EXTERNALLY_ENV
        )),
        Some(&OsString::from("1"))
    );
    assert!(
        env_vars
            .get(&OsString::from(OZ_CLI_ENV))
            .is_some_and(|value| !value.is_empty())
    );

    let server_root_url = ChannelState::server_root_url().into_owned();
    if overrides_allowed && !server_root_url.is_empty() {
        assert_eq!(
            env_vars.get(&OsString::from(SERVER_ROOT_URL_OVERRIDE_ENV)),
            Some(&OsString::from(server_root_url))
        );
    } else {
        assert!(!env_vars.contains_key(&OsString::from(SERVER_ROOT_URL_OVERRIDE_ENV)));
    }

    let ws_server_url = ChannelState::ws_server_url().into_owned();
    if overrides_allowed && !ws_server_url.is_empty() {
        assert_eq!(
            env_vars.get(&OsString::from(WS_SERVER_URL_OVERRIDE_ENV)),
            Some(&OsString::from(ws_server_url))
        );
    } else {
        assert!(!env_vars.contains_key(&OsString::from(WS_SERVER_URL_OVERRIDE_ENV)));
    }

    if overrides_allowed {
        match ChannelState::session_sharing_server_url() {
            Some(url) if !url.is_empty() => assert_eq!(
                env_vars.get(&OsString::from(SESSION_SHARING_SERVER_URL_OVERRIDE_ENV)),
                Some(&OsString::from(url.into_owned()))
            ),
            _ => {
                assert!(
                    !env_vars
                        .contains_key(&OsString::from(SESSION_SHARING_SERVER_URL_OVERRIDE_ENV))
                )
            }
        }
    } else {
        assert!(!env_vars.contains_key(&OsString::from(SESSION_SHARING_SERVER_URL_OVERRIDE_ENV)));
    }
}

#[test]
fn task_env_vars_omit_parent_run_id_when_absent() {
    let task_id: AmbientAgentTaskId = "550e8400-e29b-41d4-a716-446655440001".parse().unwrap();
    let env_vars = task_env_vars(Some(&task_id), None, Harness::Cognix);
    let overrides_allowed = ChannelState::channel().allows_server_url_overrides();

    assert_eq!(
        env_vars.get(&OsString::from(OZ_RUN_ID_ENV)),
        Some(&OsString::from(task_id.to_string()))
    );
    assert!(!env_vars.contains_key(&OsString::from(OZ_PARENT_RUN_ID_ENV)));
    assert_eq!(
        env_vars.get(&OsString::from(OZ_HARNESS_ENV)),
        Some(&OsString::from("oz"))
    );
    assert!(!env_vars.contains_key(&OsString::from(OZ_MESSAGE_LISTENER_MANAGED_EXTERNALLY_ENV)));
    assert!(!env_vars.contains_key(&OsString::from(
        LEGACY_OZ_PARENT_LISTENER_MANAGED_EXTERNALLY_ENV
    )));
    assert_eq!(
        env_vars.contains_key(&OsString::from(SERVER_ROOT_URL_OVERRIDE_ENV)),
        overrides_allowed && !ChannelState::server_root_url().is_empty()
    );
    assert_eq!(
        env_vars.contains_key(&OsString::from(WS_SERVER_URL_OVERRIDE_ENV)),
        overrides_allowed && !ChannelState::ws_server_url().is_empty()
    );
}

#[test]
fn task_env_vars_enable_external_parent_listener_for_claude_runs_without_parent_run_id() {
    let task_id: AmbientAgentTaskId = "550e8400-e29b-41d4-a716-446655440002".parse().unwrap();
    let env_vars = task_env_vars(Some(&task_id), None, Harness::Claude);
    assert_eq!(
        env_vars.get(&OsString::from(OZ_MESSAGE_LISTENER_MANAGED_EXTERNALLY_ENV)),
        Some(&OsString::from("1"))
    );
    assert_eq!(
        env_vars.get(&OsString::from(
            LEGACY_OZ_PARENT_LISTENER_MANAGED_EXTERNALLY_ENV
        )),
        Some(&OsString::from("1"))
    );
}

#[test]
#[serial_test::serial]
fn task_env_vars_propagate_message_listener_state_root_with_legacy_alias() {
    let task_id: AmbientAgentTaskId = "550e8400-e29b-41d4-a716-446655440003".parse().unwrap();
    // SAFETY: This test is `#[serial_test::serial]`, so no other test mutates
    // or reads this variable concurrently.
    unsafe {
        std::env::set_var(
            OZ_MESSAGE_LISTENER_STATE_ROOT_ENV,
            "/tmp/message-listener-root",
        )
    };
    let env_vars = task_env_vars(Some(&task_id), None, Harness::Claude);
    // SAFETY: See above.
    unsafe { std::env::remove_var(OZ_MESSAGE_LISTENER_STATE_ROOT_ENV) };

    assert_eq!(
        env_vars.get(&OsString::from(OZ_MESSAGE_LISTENER_STATE_ROOT_ENV)),
        Some(&OsString::from("/tmp/message-listener-root"))
    );
    assert_eq!(
        env_vars.get(&OsString::from(LEGACY_OZ_PARENT_STATE_ROOT_ENV)),
        Some(&OsString::from("/tmp/message-listener-root"))
    );
}

#[test]
fn task_env_vars_can_use_opencode_harness() {
    let task_id: AmbientAgentTaskId = "550e8400-e29b-41d4-a716-446655440004".parse().unwrap();
    let env_vars = task_env_vars(Some(&task_id), Some("parent-run-456"), Harness::OpenCode);

    assert_eq!(
        env_vars.get(&OsString::from(OZ_HARNESS_ENV)),
        Some(&OsString::from("opencode"))
    );
}

#[test]
fn json_format_output_includes_filename_for_file_artifact_created_event() {
    let output = AIAgentOutput {
        messages: vec![AIAgentOutputMessage::artifact_created(
            MessageId::new("message-1".to_string()),
            ArtifactCreatedData::File {
                artifact_uid: "artifact-uid".to_string(),
                filepath: "outputs/report.txt".to_string(),
                filename: "report.txt".to_string(),
                mime_type: "text/plain".to_string(),
                description: Some("Build output for the latest run".to_string()),
                size_bytes: 42,
            },
        )],
        ..Default::default()
    };

    let mut bytes = Vec::new();
    super::output::json::format_output(&output, &mut bytes).expect("json formatting should work");

    let value: serde_json::Value =
        serde_json::from_slice(&bytes).expect("output should be valid json");

    assert_eq!(value["type"], "artifact_created");
    assert_eq!(value["artifact_type"], "file");
    assert_eq!(value["artifact_uid"], "artifact-uid");
    assert_eq!(value["filepath"], "outputs/report.txt");
    assert_eq!(value["filename"], "report.txt");
    assert_eq!(value["mime_type"], "text/plain");
    assert_eq!(value["description"], "Build output for the latest run");
    assert_eq!(value["size_bytes"], 42);
}

#[test]
fn json_format_input_omits_filepath_and_description_for_proto_upload_result() {
    let input = AIAgentInput::ActionResult {
        result: AIAgentActionResult {
            id: "tool-call-1".to_string().into(),
            task_id: TaskId::new("task-1".to_string()),
            result: AIAgentActionResultType::UploadArtifact(UploadArtifactResult::Success {
                artifact_uid: "artifact-123".to_string(),
                filepath: None,
                mime_type: "text/plain".to_string(),
                description: None,
                size_bytes: 42,
            }),
        },
        context: Arc::from([]),
    };

    let mut bytes = Vec::new();
    super::output::json::format_input(&input, &mut bytes).expect("json formatting should work");

    let value: serde_json::Value =
        serde_json::from_slice(&bytes).expect("output should be valid json");

    assert_eq!(value["type"], "tool_result");
    assert_eq!(value["tool"], "upload_artifact");
    assert_eq!(value["artifact_uid"], "artifact-123");
    assert_eq!(value["mime_type"], "text/plain");
    assert_eq!(value["size_bytes"], 42);
    assert!(value.get("filepath").is_none());
    assert!(value.get("description").is_none());
}

// ── QUALITY-780 waiting watchdog tests ─────────────────────────────────
//
// These exercise the pure helpers introduced for the waiting watchdog (client
// TECH §4). They cover PRODUCT.md (11)–(13) at the unit level: the watchdog
// timeout source (server-supplied vs. default fallback) and the scan that
// finds the unresolved `wait_for_events` tool call on a conversation.
//
// The full subscription-driven scheduling/cancellation paths (entering
// `WaitingForEvents` schedules; returning to `InProgress` cancels) are
// exercised end-to-end via integration tests against a fake server (per
// client TECH §"Testing and validation").

/// Helper: build an `api::Message` whose `message` oneof is a `ToolCall`
/// carrying a `WaitForEvents` payload with the given `idle_timeout_seconds`.
fn wait_for_events_tool_call_message(
    task_id: &str,
    tool_call_id: &str,
    idle_timeout_seconds: i32,
) -> cognix_multi_agent_api::Message {
    use cognix_multi_agent_api::message::tool_call::{Tool, WaitForEvents};
    use cognix_multi_agent_api::message::{Message as MessageOneof, ToolCall};
    cognix_multi_agent_api::Message {
        id: format!("msg-{tool_call_id}"),
        task_id: task_id.to_string(),
        message: Some(MessageOneof::ToolCall(ToolCall {
            tool_call_id: tool_call_id.to_string(),
            tool: Some(Tool::WaitForEvents(WaitForEvents {
                idle_timeout_seconds,
            })),
        })),
        ..Default::default()
    }
}

/// Helper: build an `api::Message` whose `message` oneof is a `ToolCallResult`
/// referencing the given `tool_call_id`. The result variant is intentionally
/// `cancel` (a unit variant) so the test does not depend on any
/// per-result-type fixtures.
fn cancel_tool_call_result_message(
    task_id: &str,
    tool_call_id: &str,
) -> cognix_multi_agent_api::Message {
    use cognix_multi_agent_api::message::tool_call_result::Result as ResultOneof;
    use cognix_multi_agent_api::message::{Message as MessageOneof, ToolCallResult};
    cognix_multi_agent_api::Message {
        id: format!("msg-result-{tool_call_id}"),
        task_id: task_id.to_string(),
        message: Some(MessageOneof::ToolCallResult(ToolCallResult {
            tool_call_id: tool_call_id.to_string(),
            result: Some(ResultOneof::Cancel(())),
            ..Default::default()
        })),
        ..Default::default()
    }
}

/// Helper: build an `AIConversation` from a list of root-task messages.
fn conversation_from_messages(
    messages: Vec<cognix_multi_agent_api::Message>,
) -> crate::ai::agent::conversation::AIConversation {
    use crate::ai::agent::conversation::{AIConversation, AIConversationId};
    let task = cognix_multi_agent_api::Task {
        id: "task-root".to_string(),
        messages,
        ..Default::default()
    };
    AIConversation::new_restored(AIConversationId::new(), vec![task], None)
        .expect("new_restored should succeed with a single root task")
}

#[test]
fn default_orchestrated_idle_timeout_seconds_is_thirty_minutes() {
    // The waiting watchdog falls back to this value when the server does not
    // supply an `idle_timeout_seconds` on the `wait_for_events` tool call.
    // 30 minutes is intentionally chosen to roughly mirror the existing
    // server-side `VMIdleTimeoutMinutes` tenant default; document the
    // expectation so a future change to the constant trips this test.
    assert_eq!(DEFAULT_ORCHESTRATED_IDLE_TIMEOUT_SECONDS, 30 * 60);
}

#[test]
fn watchdog_timeout_uses_server_supplied_value_when_positive() {
    let call = UnresolvedWaitForEventsCall {
        tool_call_id: "tc-1".to_string(),
        task_id: "task-root".to_string(),
        idle_timeout_seconds: 900,
    };
    assert_eq!(watchdog_timeout_for_call(&call), Duration::from_secs(900));
}

#[test]
fn watchdog_timeout_falls_back_to_default_when_unset() {
    // Prost flattens scalars, so the proto's "unset" looks like `0` on the
    // Rust side. Per client TECH §4, treat that as "use the built-in
    // fallback". This covers PRODUCT.md (12)'s "falling back to a built-in
    // client default if the server did not supply one".
    let call = UnresolvedWaitForEventsCall {
        tool_call_id: "tc-1".to_string(),
        task_id: "task-root".to_string(),
        idle_timeout_seconds: 0,
    };
    assert_eq!(
        watchdog_timeout_for_call(&call),
        Duration::from_secs(DEFAULT_ORCHESTRATED_IDLE_TIMEOUT_SECONDS as u64)
    );
}

#[test]
fn watchdog_timeout_clamps_negative_value_to_default() {
    // Defense against a buggy or malicious payload. `Duration::from_secs`
    // takes a `u64`; a negative value would underflow without the clamp.
    let call = UnresolvedWaitForEventsCall {
        tool_call_id: "tc-1".to_string(),
        task_id: "task-root".to_string(),
        idle_timeout_seconds: -42,
    };
    assert_eq!(
        watchdog_timeout_for_call(&call),
        Duration::from_secs(DEFAULT_ORCHESTRATED_IDLE_TIMEOUT_SECONDS as u64)
    );
}

#[test]
fn find_unresolved_returns_none_when_no_wait_for_events_call() {
    // Empty conversation (no root-task messages) — `new_restored` returns
    // `Err(NoRootTask)` if `tasks` is empty, so a non-empty task with
    // unrelated messages must still produce `None`.
    use cognix_multi_agent_api::message::{Message as MessageOneof, UserQuery};
    let unrelated = cognix_multi_agent_api::Message {
        id: "msg-user".to_string(),
        task_id: "task-root".to_string(),
        message: Some(MessageOneof::UserQuery(UserQuery {
            query: "hi".to_string(),
            ..Default::default()
        })),
        ..Default::default()
    };
    let conversation = conversation_from_messages(vec![unrelated]);
    assert!(find_unresolved_wait_for_events_call(&conversation).is_none());
}

#[test]
fn find_unresolved_returns_call_when_present_and_unresolved() {
    let conversation = conversation_from_messages(vec![wait_for_events_tool_call_message(
        "task-root",
        "tc-wait-1",
        900,
    )]);
    let call = find_unresolved_wait_for_events_call(&conversation)
        .expect("unresolved WaitForEvents call should be detected");
    assert_eq!(call.tool_call_id, "tc-wait-1");
    assert_eq!(call.task_id, "task-root");
    assert_eq!(call.idle_timeout_seconds, 900);
}

#[test]
fn find_unresolved_returns_none_when_resolved_by_later_result() {
    // If a `ToolCallResult` (any variant; we use `cancel` for simplicity)
    // appears later in the message log with a matching `tool_call_id`, the
    // call is no longer unresolved — the watchdog should not be scheduled.
    let conversation = conversation_from_messages(vec![
        wait_for_events_tool_call_message("task-root", "tc-wait-1", 900),
        cancel_tool_call_result_message("task-root", "tc-wait-1"),
    ]);
    assert!(find_unresolved_wait_for_events_call(&conversation).is_none());
}

#[test]
fn find_unresolved_returns_most_recent_when_multiple_present() {
    // Multiple yields can occur within one run (e.g. yield, resume, re-yield).
    // Only the most recent unresolved one is the watchdog's target. This
    // also covers the case where an earlier `WaitForEvents` was previously
    // resolved — the function should still return the latest unresolved one.
    let conversation = conversation_from_messages(vec![
        wait_for_events_tool_call_message("task-root", "tc-wait-1", 300),
        cancel_tool_call_result_message("task-root", "tc-wait-1"),
        wait_for_events_tool_call_message("task-root", "tc-wait-2", 600),
    ]);
    let call = find_unresolved_wait_for_events_call(&conversation)
        .expect("unresolved WaitForEvents call should be detected");
    assert_eq!(call.tool_call_id, "tc-wait-2");
    assert_eq!(call.idle_timeout_seconds, 600);
}

#[test]
fn unresolved_wait_for_events_call_roundtrips_idle_timeout_zero_via_helper() {
    // The proto scalar is `0` when unset, and `find_unresolved_wait_for_events_call`
    // forwards it as-is. The default-timeout fallback happens at
    // `watchdog_timeout_for_call`, not at the detection site. Verify the
    // chain: detection preserves the raw value, then the timeout helper
    // applies the fallback.
    let conversation = conversation_from_messages(vec![wait_for_events_tool_call_message(
        "task-root",
        "tc-wait-default",
        0,
    )]);
    let call = find_unresolved_wait_for_events_call(&conversation)
        .expect("unresolved WaitForEvents call should be detected");
    assert_eq!(call.idle_timeout_seconds, 0);
    assert_eq!(
        watchdog_timeout_for_call(&call),
        Duration::from_secs(DEFAULT_ORCHESTRATED_IDLE_TIMEOUT_SECONDS as u64)
    );
}
