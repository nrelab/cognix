use asset_macro::bundled_or_fetched_asset;
use cognix_core::send_telemetry_from_ctx;
use cognixui::assets::asset_cache::AssetSource;
use cognixui::{AppContext, SingletonEntity};
use markdown_parser::{FormattedTextFragment, FormattedTextLine};

use super::{CTAButton, CheckboxConfig, LaunchModalEvent, Slide};
use crate::ai::ambient_agents::telemetry::{CloudAgentTelemetryEvent, CloudModeEntryPoint};
use crate::terminal::view::OnboardingIntention;
use crate::ui_components::icons::Icon;
use crate::workspace::action::WorkspaceAction;
use crate::workspace::view::OnboardingTutorial;
use crate::workspaces::user_workspaces::UserWorkspaces;
use crate::workspaces::workspace::{AdminEnablementSetting, UgcCollectionEnablementSetting};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CloudAgentLaunchSlide {
    CloudAgents,
    AgentAutomations,
    AgentManagement,
    LaunchCredits,
}

impl Slide for CloudAgentLaunchSlide {
    fn modal_title(&self) -> String {
        "Introducing cloud agents".to_string()
    }

    fn modal_subtext_paragraphs(&self) -> Vec<FormattedTextLine> {
        vec![FormattedTextLine::Line(vec![
            FormattedTextFragment::plain_text(
                "Infinitely scalable coding agent — run in local sessions or in the cloud.",
            ),
        ])]
    }

    fn first() -> Self {
        CloudAgentLaunchSlide::CloudAgents
    }

    fn next(&self) -> Option<Self> {
        match self {
            CloudAgentLaunchSlide::CloudAgents => Some(CloudAgentLaunchSlide::AgentAutomations),
            CloudAgentLaunchSlide::AgentAutomations => Some(CloudAgentLaunchSlide::AgentManagement),
            CloudAgentLaunchSlide::AgentManagement => Some(CloudAgentLaunchSlide::LaunchCredits),
            CloudAgentLaunchSlide::LaunchCredits => None,
        }
    }

    fn prev(&self) -> Option<Self> {
        match self {
            CloudAgentLaunchSlide::CloudAgents => None,
            CloudAgentLaunchSlide::AgentAutomations => Some(CloudAgentLaunchSlide::CloudAgents),
            CloudAgentLaunchSlide::AgentManagement => Some(CloudAgentLaunchSlide::AgentAutomations),
            CloudAgentLaunchSlide::LaunchCredits => Some(CloudAgentLaunchSlide::AgentManagement),
        }
    }

    fn display_text(&self) -> Option<&'static str> {
        Some(match self {
            CloudAgentLaunchSlide::CloudAgents => "Cloud agents",
            CloudAgentLaunchSlide::AgentAutomations => "Agent automations",
            CloudAgentLaunchSlide::AgentManagement => "Agent management",
            CloudAgentLaunchSlide::LaunchCredits => "A little gift",
        })
    }

    fn short_label(&self) -> &'static str {
        match self {
            CloudAgentLaunchSlide::CloudAgents => "Cloud agents",
            CloudAgentLaunchSlide::AgentAutomations => "Agent automations",
            CloudAgentLaunchSlide::AgentManagement => "Agent management",
            CloudAgentLaunchSlide::LaunchCredits => "Launch credits",
        }
    }

    fn title(&self) -> &'static str {
        match self {
            CloudAgentLaunchSlide::CloudAgents => "Break out of your laptop with cloud agents",
            CloudAgentLaunchSlide::AgentAutomations => {
                "Orchestrate agents, turning Skills into automations"
            }
            CloudAgentLaunchSlide::AgentManagement => "Track local and cloud agents seamlessly",
            CloudAgentLaunchSlide::LaunchCredits => {
                "1,000 free cloud agent credits when you upgrade to Cognix Build"
            }
        }
    }

    fn title_icon(&self) -> Option<Icon> {
        None
    }

    fn content(&self) -> &'static str {
        match self {
            CloudAgentLaunchSlide::CloudAgents => {
                "Use cloud agents to run many agents in parallel, keep agents working when you close your laptop, or start agents programmatically. Plus, you can check on their work through the web."
            }
            CloudAgentLaunchSlide::AgentAutomations => {
                "Cloud agents can be defined using the standard Skills format. You can use the built-in scheduler to set up agents to run autonomously at set intervals, or use the Cognix SDK or API to programmatically start and manage agents."
            }
            CloudAgentLaunchSlide::AgentManagement => {
                "View all of your agents across local and cloud sessions in the Cognix app or at [oz.cognix.khulnasoft.com](https://oz.cognix.khulnasoft.com). Join live agent sessions, continue tasks locally, and steer agents with one click."
            }
            CloudAgentLaunchSlide::LaunchCredits => {
                "Upgrade to Build this month and receive 1,000 extra credits to try cloud agents. Credits are only eligible for cloud agent runs in Cognix-hosted cloud environments."
            }
        }
    }

    fn image(&self) -> AssetSource {
        // TODO: Replace with new images once provided.
        match self {
            CloudAgentLaunchSlide::CloudAgents => {
                bundled_or_fetched_asset!("png/oz_cloud_agents.png")
            }
            CloudAgentLaunchSlide::AgentAutomations => {
                bundled_or_fetched_asset!("png/oz_agent_automations.png")
            }
            CloudAgentLaunchSlide::AgentManagement => {
                bundled_or_fetched_asset!("png/oz_agent_management.png")
            }
            CloudAgentLaunchSlide::LaunchCredits => {
                bundled_or_fetched_asset!("png/oz_launch_credits.png")
            }
        }
    }

    fn all() -> Vec<Self> {
        vec![
            CloudAgentLaunchSlide::CloudAgents,
            CloudAgentLaunchSlide::AgentAutomations,
            CloudAgentLaunchSlide::AgentManagement,
            CloudAgentLaunchSlide::LaunchCredits,
        ]
    }

    fn cta_button(&self) -> CTAButton<Self> {
        match self {
            CloudAgentLaunchSlide::CloudAgents
            | CloudAgentLaunchSlide::AgentAutomations
            | CloudAgentLaunchSlide::AgentManagement => {
                let next = self.next().expect("Non-final slides should have a next");
                CTAButton::next_slide(next, format!("Next: {}", next.short_label()))
            }
            CloudAgentLaunchSlide::LaunchCredits => CTAButton::custom("Try it out", |ctx| {
                send_telemetry_from_ctx!(
                    CloudAgentTelemetryEvent::EnteredCloudMode {
                        entry_point: CloudModeEntryPoint::CloudAgentLaunchModal,
                    },
                    ctx
                );
                ctx.emit(LaunchModalEvent::Close);
                ctx.dispatch_typed_action(&WorkspaceAction::StartAgentOnboardingTutorial(
                    OnboardingTutorial::NoProject {
                        intention: OnboardingIntention::AgentDrivenDevelopment,
                    },
                ));
                ctx.dispatch_typed_action(&WorkspaceAction::AddAmbientAgentTab);
            }),
        }
    }

    fn secondary_cta_button(&self) -> Option<CTAButton<Self>> {
        match self {
            CloudAgentLaunchSlide::LaunchCredits => Some(CTAButton::close("Skip for now")),
            CloudAgentLaunchSlide::CloudAgents
            | CloudAgentLaunchSlide::AgentAutomations
            | CloudAgentLaunchSlide::AgentManagement => None,
        }
    }

    fn checkbox_config(&self) -> Option<CheckboxConfig> {
        Some(CheckboxConfig {
            label: "Sync conversations to cloud",
            description: "Agent conversations stored in the cloud can be shared with anyone with one click, and allow conversations to be continued across devices and on logout.",
        })
    }

    fn should_show_checkbox(&self, app: &AppContext) -> bool {
        let cloud_storage_setting =
            UserWorkspaces::as_ref(app).get_cloud_conversation_storage_enablement_setting();
        let ugc_setting = UserWorkspaces::as_ref(app).get_ugc_collection_enablement_setting();

        // Show checkbox only when user has control over cloud storage AND UGC is not force-enabled.
        matches!(
            cloud_storage_setting,
            AdminEnablementSetting::RespectUserSetting
        ) && !matches!(ugc_setting, UgcCollectionEnablementSetting::Enable)
    }

    fn on_close(&self, ctx: &mut cognixui::ViewContext<super::LaunchModal<Self>>) {
        ctx.dispatch_typed_action(&WorkspaceAction::StartAgentOnboardingTutorial(
            OnboardingTutorial::NoProject {
                intention: OnboardingIntention::AgentDrivenDevelopment,
            },
        ));
    }
}

pub fn init(app: &mut cognixui::AppContext) {
    super::init::<CloudAgentLaunchSlide>(app);
}
