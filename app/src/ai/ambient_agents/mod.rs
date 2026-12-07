use crate::ai::agent::conversation::{AIConversation, ConversationStatus};
use crate::ai::agent::{
    AIAgentOutputStatus, CancellationReason, FinishedAIAgentOutput, RenderableAIError,
};

pub mod github_auth_notifier;
pub mod scheduled;
pub mod spawn;
pub mod task;
pub mod telemetry;

pub use task::{
    cancel_task_with_toast, AgentConfigSnapshot, AgentSource, AmbientAgentTask,
    AmbientAgentTaskState, TaskStatusMessage,
};
pub const OUT_OF_CREDITS_TASK_FAILURE_MESSAGE: &str =
    "Out of credits. Upgrade your Cognix plan to continue running cloud agents.";
pub const SERVER_OVERLOADED_TASK_FAILURE_MESSAGE: &str =
    "Cognix is temporarily overloaded. Please try again shortly.";

pub use ai_types::AmbientAgentTaskId;

/// High-level outcome of an ambient agent conversation.
#[derive(Clone, Debug)]
pub enum AmbientConversationStatus {
    Success,
    Error {
        error: RenderableAIError,
    },
    #[allow(dead_code)]
    Cancelled {
        reason: CancellationReason,
    },
    #[allow(dead_code)]
    Blocked {
        blocked_action: String,
    },
}

/// Derive an [`AmbientConversationStatus`] from the given conversation, if it has
/// reached a terminal state that we care about for ambient agents.
pub fn conversation_output_status_from_conversation(
    conversation: &AIConversation,
) -> Option<AmbientConversationStatus> {
    if let ConversationStatus::Blocked { blocked_action } = conversation.status() {
        return Some(AmbientConversationStatus::Blocked {
            blocked_action: blocked_action.clone(),
        });
    }

    let last_exchange = conversation.root_task_exchanges().last()?;
    if let AIAgentOutputStatus::Finished { finished_output } = &last_exchange.output_status {
        let status = match finished_output {
            FinishedAIAgentOutput::Cancelled { output: _, reason } => {
                AmbientConversationStatus::Cancelled { reason: *reason }
            }
            FinishedAIAgentOutput::Error { output: _, error } => AmbientConversationStatus::Error {
                error: error.clone(),
            },
            FinishedAIAgentOutput::Success { output: _ } => AmbientConversationStatus::Success,
        };
        return Some(status);
    }

    None
}
