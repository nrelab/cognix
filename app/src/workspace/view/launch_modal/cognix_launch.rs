use asset_macro::bundled_or_fetched_asset;
use cognix_core::send_telemetry_from_ctx;
use cognix_core::ui::icons::Icon;
use cognixui::assets::asset_cache::AssetSource;
use cognixui::{AppContext, SingletonEntity};
use markdown_parser::{FormattedTextFragment, FormattedTextLine};
use onboarding::OnboardingIntention;

use super::{CTAButton, CheckboxConfig, LaunchModalEvent, Slide};
use crate::ai::ambient_agents::telemetry::{CloudAgentTelemetryEvent, CloudModeEntryPoint};
use crate::workspace::action::WorkspaceAction;
use crate::workspace::view::OnboardingTutorial;
use crate::workspaces::user_workspaces::UserWorkspaces;
use crate::workspaces::workspace::{AdminEnablementSetting, UgcCollectionEnablementSetting};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CognixLaunchSlide {
    CloudAgents,
    AgentAutomations,
    AgentManagement,
    LaunchCredits,
}

impl Slide for CognixLaunchSlide {
    fn modal_title(&self) -> String {
        "Introducing Cognix".to_string()
    }

    fn modal_subtext_paragraphs(&self) -> Vec<FormattedTextLine> {
        vec![FormattedTextLine::Line(vec![
            FormattedTextFragment::plain_text(
                "Infinitely scalable coding agent — run in local sessions or in the cloud.",
            ),
        ])]
    }

    fn first() -> Self {
        CognixLaunchSlide::CloudAgents
    }

    fn next(&self) -> Option<Self> {
        match self {
            CognixLaunchSlide::CloudAgents => Some(CognixLaunchSlide::AgentAutomations),
            CognixLaunchSlide::AgentAutomations => Some(CognixLaunchSlide::AgentManagement),
            CognixLaunchSlide::AgentManagement => Some(CognixLaunchSlide::LaunchCredits),
            CognixLaunchSlide::LaunchCredits => None,
        }
    }

    fn prev(&self) -> Option<Self> {
        match self {
            CognixLaunchSlide::CloudAgents => None,
            CognixLaunchSlide::AgentAutomations => Some(CognixLaunchSlide::CloudAgents),
            CognixLaunchSlide::AgentManagement => Some(CognixLaunchSlide::AgentAutomations),
            CognixLaunchSlide::LaunchCredits => Some(CognixLaunchSlide::AgentManagement),
        }
    }

    fn display_text(&self) -> Option<&'static str> {
        Some(match self {
            CognixLaunchSlide::CloudAgents => "Cloud agents",
            CognixLaunchSlide::AgentAutomations => "Agent automations",
            CognixLaunchSlide::AgentManagement => "Agent management",
            CognixLaunchSlide::LaunchCredits => "A little gift",
        })
    }

    fn short_label(&self) -> &'static str {
        match self {
            CognixLaunchSlide::CloudAgents => "Cloud agents",
            CognixLaunchSlide::AgentAutomations => "Agent automations",
            CognixLaunchSlide::AgentManagement => "Agent management",
            CognixLaunchSlide::LaunchCredits => "Launch credits",
        }
    }

    fn title(&self) -> &'static str {
        match self {
            CognixLaunchSlide::CloudAgents => "Break out of your laptop with cloud agents",
            CognixLaunchSlide::AgentAutomations => {
                "Orchestrate agents, turning Skills into automations"
            }
            CognixLaunchSlide::AgentManagement => "Track local and cloud agents seamlessly",
            CognixLaunchSlide::LaunchCredits => {
                "1,000 free cloud agent credits when you upgrade to Cognix Build"
            }
        }
    }

    fn title_icon(&self) -> Option<Icon> {
        None
    }

    fn content(&self) -> &'static str {
        match self {
            CognixLaunchSlide::CloudAgents => {
                "Use cloud agents to run many agents in parallel, keep agents working when you close your laptop, or start agents programmatically. Plus, you can check on their work through the web."
            }
            CognixLaunchSlide::AgentAutomations => {
                "Cognix agents can be defined using the standard Skills format. You can use the built in scheduler to setup agents to run autonomously at set intervals, or use the Cognix SDK or API to programmatically start and manage Cognix agents."
            }
            CognixLaunchSlide::AgentManagement => {
                "View all of your agents across local and cloud sessions in the Cognix app or at [cognix.khulnasoft.com](https://cognix.khulnasoft.com). Join live agent sessions, continue tasks locally, and steer agents with one click."
            }
            CognixLaunchSlide::LaunchCredits => {
                "Upgrade to Build this month and receive 1,000 extra credits to try using Cognix. Credits are only eligible for Cognix runs in Cognix-hosted cloud environments."
            }
        }
    }

    fn image(&self) -> AssetSource {
        // TODO: Replace with new images once provided.
        match self {
            CognixLaunchSlide::CloudAgents => {
                bundled_or_fetched_asset!("png/cognix_cloud_agents.png")
            }
            CognixLaunchSlide::AgentAutomations => {
                bundled_or_fetched_asset!("png/cognix_agent_automations.png")
            }
            CognixLaunchSlide::AgentManagement => {
                bundled_or_fetched_asset!("png/cognix_agent_management.png")
            }
            CognixLaunchSlide::LaunchCredits => {
                bundled_or_fetched_asset!("png/cognix_launch_credits.png")
            }
        }
    }

    fn all() -> Vec<Self> {
        vec![
            CognixLaunchSlide::CloudAgents,
            CognixLaunchSlide::AgentAutomations,
            CognixLaunchSlide::AgentManagement,
            CognixLaunchSlide::LaunchCredits,
        ]
    }

    fn cta_button(&self) -> CTAButton<Self> {
        match self {
            CognixLaunchSlide::CloudAgents
            | CognixLaunchSlide::AgentAutomations
            | CognixLaunchSlide::AgentManagement => {
                let next = self.next().expect("Non-final slides should have a next");
                CTAButton::next_slide(next, format!("Next: {}", next.short_label()))
            }
            CognixLaunchSlide::LaunchCredits => CTAButton::custom("Try it out", |ctx| {
                send_telemetry_from_ctx!(
                    CloudAgentTelemetryEvent::EnteredCloudMode {
                        entry_point: CloudModeEntryPoint::CognixLaunchModal,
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
            CognixLaunchSlide::LaunchCredits => Some(CTAButton::close("Skip for now")),
            CognixLaunchSlide::CloudAgents
            | CognixLaunchSlide::AgentAutomations
            | CognixLaunchSlide::AgentManagement => None,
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
    super::init::<CognixLaunchSlide>(app);
}
