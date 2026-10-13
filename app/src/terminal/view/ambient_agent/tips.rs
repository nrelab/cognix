//! Tips for cloud mode loading screen.

use cognixui::AppContext;
use cognixui::keymap::Keystroke;

use crate::ai::agent_tips::AITip;

/// A cloud mode tip with text and optional link.
#[derive(Clone, Debug)]
pub struct CloudModeTip {
    text: String,
    link: Option<String>,
}

impl CloudModeTip {
    pub fn new(text: impl Into<String>, link: Option<impl Into<String>>) -> Self {
        Self {
            text: text.into(),
            link: link.map(|l| l.into()),
        }
    }
}

impl AITip for CloudModeTip {
    fn keystroke(&self, _app: &AppContext) -> Option<Keystroke> {
        None
    }

    fn link(&self) -> Option<String> {
        self.link.clone()
    }

    fn description(&self) -> &str {
        &self.text
    }

    // Uses the default implementation which adds "Tip: " prefix and parses backticks as inline code
}

/// Returns a collection of tips for the cloud mode loading screen.
pub fn get_cloud_mode_tips() -> Vec<CloudModeTip> {
    vec![
        CloudModeTip::new(
            "Install the Cognix Slack integration to trigger agents from any channel or DM.",
            Some("https://docs.khulnasoft.com/platform/integrations/slack"),
        ),
        CloudModeTip::new(
            "Build programmatic agents using Cognix's TypeScript and Python SDKs.",
            Some("https://docs.khulnasoft.com/reference/api-and-sdk"),
        ),
        CloudModeTip::new(
            "Set team or personal secrets for agents using the `cognix secret` command.",
            Some("https://docs.khulnasoft.com/platform/secrets"),
        ),
        CloudModeTip::new(
            "View all your agent runs and their status in the Cognix web app.",
            Some("https://cognix.khulnasoft.com"),
        ),
        CloudModeTip::new(
            "Join any Cognix cloud agent run in real-time using Agent Session Sharing.",
            Some("https://docs.khulnasoft.com/platform/viewing-cloud-agent-runs"),
        ),
        CloudModeTip::new(
            "Set up recurring agents that run on cron schedules for automated maintenance.",
            Some("https://docs.khulnasoft.com/platform/triggers/scheduled-agents"),
        ),
        CloudModeTip::new(
            "Create agents that automatically fix bugs when issues are filed in Linear.",
            Some("https://docs.khulnasoft.com/platform/integrations/linear"),
        ),
        CloudModeTip::new(
            "Add the `cognix-agent` label to a Jira issue to start an Cognix cloud agent on it.",
            Some("https://docs.khulnasoft.com/platform/integrations/jira"),
        ),
        CloudModeTip::new(
            "Build agents that respond to CI failures and attempt automatic fixes.",
            Some("https://docs.khulnasoft.com/platform/integrations/github-actions"),
        ),
        CloudModeTip::new(
            "Run agents from GitHub Actions using the `cognix-agent-action`.",
            Some("https://github.com/nrelab/cognix-agent-action"),
        ),
        CloudModeTip::new(
            "Call the Cognix REST API to trigger agents from any backend service or internal tool.",
            Some("https://docs.khulnasoft.com/reference/api-and-sdk"),
        ),
        CloudModeTip::new(
            "Create reusable environments with Docker images for consistent agent execution.",
            Some("https://docs.khulnasoft.com/platform/environments/"),
        ),
        CloudModeTip::new(
            "Share agent session links with your team for collaborative debugging.",
            Some("https://docs.khulnasoft.com/platform/viewing-cloud-agent-runs"),
        ),
        CloudModeTip::new(
            "Use the `--share` flag with the Cognix CLI to enable session sharing from anywhere.",
            Some("https://docs.khulnasoft.com/platform/overview/"),
        ),
        CloudModeTip::new(
            "Fork a completed Cognix cloud agent session into Cognix to continue the work locally.",
            Some("https://docs.khulnasoft.com/platform/viewing-cloud-agent-runs"),
        ),
        CloudModeTip::new(
            "Build internal tools that use agents to answer questions from your databases.",
            Some("https://docs.khulnasoft.com/platform/integrations"),
        ),
        CloudModeTip::new(
            "Create a scheduled agent to clean up stale feature flags every week.",
            Some("https://docs.khulnasoft.com/platform/triggers/scheduled-agents"),
        ),
        CloudModeTip::new(
            "Tag @Cognix in Linear issues to automatically investigate and propose fixes.",
            Some("https://docs.khulnasoft.com/platform/integrations/linear"),
        ),
        CloudModeTip::new(
            "Run agents on remote dev boxes or CI runners using the Cognix CLI.",
            Some("https://docs.khulnasoft.com/platform/overview/"),
        ),
        CloudModeTip::new(
            "Configure MCP servers to give Cognix cloud agents access to GitHub, Linear, and Sentry.",
            Some("https://docs.khulnasoft.com/agents/capabilities/mcp"),
        ),
        CloudModeTip::new(
            "Use `cognix agent run` to kick off tasks without opening the Cognix terminal.",
            Some("https://docs.khulnasoft.com/platform/overview/"),
        ),
        CloudModeTip::new(
            "View your teammates' agent runs in the Cognix web app for shared visibility.",
            Some("https://cognix.khulnasoft.com"),
        ),
        CloudModeTip::new(
            "Build agents that automatically triage and label incoming GitHub issues.",
            Some("https://docs.khulnasoft.com/platform/integrations/github-actions"),
        ),
        CloudModeTip::new(
            "Set up an agent to generate daily summaries of newly opened issues.",
            Some("https://docs.khulnasoft.com/platform/integrations/github-actions"),
        ),
        CloudModeTip::new(
            "Create an agent that automatically reviews PRs and suggests improvements.",
            Some("https://docs.khulnasoft.com/platform/integrations/github-actions"),
        ),
        CloudModeTip::new(
            "Use `cognix environment create` to define reproducible execution contexts.",
            Some("https://docs.khulnasoft.com/platform/environments/"),
        ),
        CloudModeTip::new(
            "Trigger agents from webhooks to respond to production incidents.",
            Some("https://docs.khulnasoft.com/reference/api-and-sdk"),
        ),
        CloudModeTip::new(
            "Build an agent that restarts services or scales deployments when alerts fire.",
            Some("https://docs.khulnasoft.com/platform/triggers"),
        ),
        CloudModeTip::new(
            "Use personal secrets for credentials that should only be used by your agents.",
            Some("https://docs.khulnasoft.com/platform/secrets"),
        ),
        CloudModeTip::new(
            "Use team secrets for shared infrastructure credentials across all agents.",
            Some("https://docs.khulnasoft.com/platform/secrets"),
        ),
        CloudModeTip::new(
            "Create an agent that runs nightly to check for dependency updates.",
            Some("https://docs.khulnasoft.com/platform/triggers/scheduled-agents"),
        ),
        CloudModeTip::new(
            "Build an agent that automatically formats and lints code on a schedule.",
            Some("https://docs.khulnasoft.com/platform/triggers/scheduled-agents"),
        ),
        CloudModeTip::new(
            "Use `cognix schedule create` to set up cron-triggered agents.",
            Some("https://docs.khulnasoft.com/platform/triggers/scheduled-agents"),
        ),
        CloudModeTip::new(
            "Pause and resume scheduled agents without deleting them using `cognix schedule pause`.",
            Some("https://docs.khulnasoft.com/platform/triggers/scheduled-agents"),
        ),
        CloudModeTip::new(
            "Use `cognix mcp list` to see which MCP servers are available to your agents.",
            Some("https://docs.khulnasoft.com/agents/capabilities/mcp"),
        ),
        CloudModeTip::new(
            "Build an internal Slack bot that delegates coding tasks to Cognix agents.",
            Some("https://docs.khulnasoft.com/platform/integrations/slack"),
        ),
        CloudModeTip::new(
            "Create an agent that responds to @mentions in Slack threads with full context.",
            Some("https://docs.khulnasoft.com/platform/integrations/slack"),
        ),
        CloudModeTip::new(
            "Use the Cognix TypeScript SDK to build custom automation pipelines.",
            Some("https://docs.khulnasoft.com/reference/api-and-sdk"),
        ),
        CloudModeTip::new(
            "Use the Cognix Python SDK to integrate agents into your data pipelines.",
            Some("https://docs.khulnasoft.com/reference/api-and-sdk"),
        ),
        CloudModeTip::new(
            "Monitor agent success rates and runtimes using the Cognix API.",
            Some("https://docs.khulnasoft.com/reference/api-and-sdk"),
        ),
        CloudModeTip::new(
            "Build a dashboard that tracks all agent activity across your team.",
            Some("https://docs.khulnasoft.com/reference/api-and-sdk"),
        ),
    ]
}
