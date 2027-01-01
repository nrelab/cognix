use cognix_core::telemetry::{EnablementState, TelemetryEvent, TelemetryEventDesc};
use cognix_features::FeatureFlag;
use serde_json::{Value, json};
use strum_macros::{EnumDiscriminants, EnumIter};

#[derive(Debug, EnumDiscriminants)]
#[strum_discriminants(derive(EnumIter))]
pub(super) enum CliTelemetryEvent {
    /// Executing `cognix agent run`
    AgentRun {
        gui: bool,
        requested_mcp_servers: usize,
        has_environment: bool,
        /// Optional task ID when running against an ambient agent task.
        task_id: Option<String>,
        /// Which execution harness was selected (e.g. "cognix", "claude").
        harness: String,
        /// The `--harness-transport` the run asked for (`"acp"` or `"pty"`), when given. The
        /// transport the run actually got is reported to the server separately.
        requested_transport: Option<&'static str>,
    },
    /// Executing `cognix agent run-ambient`
    AgentRunAmbient,
    /// Executing `cognix agent run-cloud-standby`
    AgentRunCloudStandby,
    /// Executing `cognix agent profile list`
    AgentProfileList,
    /// Executing `cognix agent list`
    AgentList,
    /// Executing `cognix agent get`
    AgentGet,
    /// Executing `cognix agent create`
    AgentCreate,
    /// Executing `cognix agent update`
    AgentUpdate,
    /// Executing `cognix agent delete`
    AgentDelete,
    /// Executing `cognix agent skills`
    AgentSkills,
    /// Executing `cognix environment list`
    EnvironmentList,
    /// Executing `cognix environment create`
    EnvironmentCreate,
    /// Executing `cognix environment delete`
    EnvironmentDelete,
    /// Executing `cognix environment update`
    EnvironmentUpdate,
    /// Executing `cognix environment get`
    EnvironmentGet,
    /// Executing `cognix environment image list`
    EnvironmentImageList,
    EnvironmentCheckout,
    /// Executing `cognix mcp list`
    MCPList,
    /// Executing `cognix model list`
    ModelList,
    /// Executing `cognix memory-store list`
    MemoryStoreList,
    /// Executing `cognix memory list`
    MemoryStoreListMemories,
    /// Executing `cognix memory create`
    MemoryStoreCreateMemory,
    /// Executing `cognix memory update`
    MemoryStoreUpdateMemory,
    /// Executing `cognix memory delete`
    MemoryStoreDeleteMemory,
    /// Executing `cognix memory-store get`
    MemoryStoreGetStore,
    /// Executing `cognix memory-store update`
    MemoryStoreUpdateStore,
    /// Executing `cognix memory-store list-store-agents`
    MemoryStoreListStoreAgents,
    /// Executing `cognix memory versions`
    MemoryStoreListVersions,
    /// Executing `cognix task list`
    TaskList,
    /// Executing `cognix task get`
    TaskGet,
    /// Executing `cognix run conversation get`
    ConversationGet,
    /// Executing `cognix run get <id> --conversation`
    RunConversationGet,
    /// Executing `cognix run message watch`
    RunMessageWatch {
        harness: &'static str,
    },
    /// Executing `cognix run message send`
    RunMessageSend {
        harness: &'static str,
    },
    /// Executing `cognix run message list`
    RunMessageList {
        harness: &'static str,
    },
    /// Executing `cognix run message read`
    RunMessageRead {
        harness: &'static str,
    },
    /// Executing `cognix run message mark-delivered`
    RunMessageMarkDelivered {
        harness: &'static str,
    },
    /// Executing `cognix login`
    Login,
    /// Executing `cognix logout`
    Logout,
    /// Executing `cognix whoami`
    Whoami,
    /// Executing `cognix provider setup`
    ProviderSetup,
    /// Executing `cognix provider list`
    ProviderList,
    /// Executing `cognix integration create`
    IntegrationCreate,
    /// Executing `cognix integration update`
    IntegrationUpdate,
    /// Executing `cognix integration list`
    IntegrationList,
    /// Executing `cognix artifact upload`
    ArtifactUpload,
    /// Executing `cognix artifact get`
    ArtifactGet,
    /// Executing `cognix artifact download`
    ArtifactDownload,
    /// Executing `cognix api-key list`
    ApiKeyList,
    /// Executing `cognix api-key create`
    ApiKeyCreate,
    /// Executing `cognix api-key expire`
    ApiKeyExpire,
    /// Executing `cognix schedule create`
    ScheduleCreate,
    /// Executing `cognix schedule list`
    ScheduleList,
    /// Executing `cognix schedule get`
    ScheduleGet,
    /// Executing `cognix schedule pause`
    SchedulePause,
    /// Executing `cognix schedule unpause`
    ScheduleUnpause,
    /// Executing `cognix schedule update`
    ScheduleUpdate,
    /// Executing `cognix schedule delete`
    ScheduleDelete,
    /// Executing `cognix secret create`
    SecretCreate,
    /// Executing `cognix secret delete`
    SecretDelete,
    /// Executing `cognix secret update`
    SecretUpdate,
    /// Executing `cognix secret list`
    SecretList,
    /// Executing `cognix federate issue-token`
    FederateIssueToken,
    /// Executing `cognix federate issue-gcp-token`
    FederateIssueGcpToken,
    /// Executing `cognix harness-support ping`
    HarnessSupportPing,
    HarnessSupportNarration,
    /// Executing `cognix harness-support report-artifact`
    HarnessSupportReportArtifact {
        artifact_type: &'static str,
    },
    /// Executing `cognix harness-support notify-user`
    HarnessSupportNotifyUser,
    /// Executing `cognix harness-support wait-for-events`
    HarnessSupportWaitForEvents,
    /// Executing `cognix harness-support finish-task`
    HarnessSupportFinishTask {
        success: bool,
    },
    /// Executing `cognix harness-support report-shutdown`
    HarnessSupportReportShutdown,
    /// Executing `cognix harness-support pr-media-markdown`
    HarnessSupportPrMediaMarkdown,
    /// Executing `cognix harness-support media-artifact-links`
    HarnessSupportMediaArtifactLinks,
    /// Executing `cognix runner list`
    RunnerList,
    /// Executing `cognix runner create`
    RunnerCreate,
    /// Executing `cognix runner update`
    RunnerUpdate,
    /// Executing `cognix runner delete`
    RunnerDelete,
}

impl TelemetryEvent for CliTelemetryEvent {
    fn name(&self) -> &'static str {
        CliTelemetryEventDiscriminants::from(self).name()
    }

    fn payload(&self) -> Option<Value> {
        match self {
            CliTelemetryEvent::AgentRun {
                gui,
                requested_mcp_servers,
                has_environment,
                task_id,
                harness,
                requested_transport,
            } => Some(json!({
                "gui": gui,
                "requested_mcp_servers": requested_mcp_servers,
                "has_environment": has_environment,
                "task_id": task_id,
                "harness": harness,
                "requested_transport": requested_transport,
            })),
            CliTelemetryEvent::AgentRunAmbient => None,
            CliTelemetryEvent::AgentRunCloudStandby => None,
            CliTelemetryEvent::AgentProfileList => None,
            CliTelemetryEvent::AgentList => None,
            CliTelemetryEvent::AgentGet => None,
            CliTelemetryEvent::AgentCreate => None,
            CliTelemetryEvent::AgentUpdate => None,
            CliTelemetryEvent::AgentDelete => None,
            CliTelemetryEvent::AgentSkills => None,
            CliTelemetryEvent::EnvironmentList => None,
            CliTelemetryEvent::EnvironmentCreate => None,
            CliTelemetryEvent::EnvironmentDelete => None,
            CliTelemetryEvent::EnvironmentUpdate => None,
            CliTelemetryEvent::EnvironmentGet => None,
            CliTelemetryEvent::EnvironmentImageList => None,
            CliTelemetryEvent::EnvironmentCheckout => None,
            CliTelemetryEvent::MCPList => None,
            CliTelemetryEvent::ModelList => None,
            CliTelemetryEvent::MemoryStoreList => None,
            CliTelemetryEvent::MemoryStoreListMemories => None,
            CliTelemetryEvent::MemoryStoreCreateMemory => None,
            CliTelemetryEvent::MemoryStoreUpdateMemory => None,
            CliTelemetryEvent::MemoryStoreDeleteMemory => None,
            CliTelemetryEvent::MemoryStoreGetStore => None,
            CliTelemetryEvent::MemoryStoreUpdateStore => None,
            CliTelemetryEvent::MemoryStoreListStoreAgents => None,
            CliTelemetryEvent::MemoryStoreListVersions => None,
            CliTelemetryEvent::TaskList => None,
            CliTelemetryEvent::TaskGet => None,
            CliTelemetryEvent::ConversationGet => None,
            CliTelemetryEvent::RunConversationGet => None,
            CliTelemetryEvent::RunMessageWatch { harness } => Some(json!({ "harness": harness })),
            CliTelemetryEvent::RunMessageSend { harness } => Some(json!({ "harness": harness })),
            CliTelemetryEvent::RunMessageList { harness } => Some(json!({ "harness": harness })),
            CliTelemetryEvent::RunMessageRead { harness } => Some(json!({ "harness": harness })),
            CliTelemetryEvent::RunMessageMarkDelivered { harness } => {
                Some(json!({ "harness": harness }))
            }
            CliTelemetryEvent::Login => None,
            CliTelemetryEvent::Logout => None,
            CliTelemetryEvent::Whoami => None,
            CliTelemetryEvent::ProviderSetup => None,
            CliTelemetryEvent::ProviderList => None,
            CliTelemetryEvent::IntegrationCreate => None,
            CliTelemetryEvent::IntegrationUpdate => None,
            CliTelemetryEvent::IntegrationList => None,
            CliTelemetryEvent::ArtifactUpload => None,
            CliTelemetryEvent::ArtifactGet => None,
            CliTelemetryEvent::ArtifactDownload => None,
            CliTelemetryEvent::ApiKeyList => None,
            CliTelemetryEvent::ApiKeyCreate => None,
            CliTelemetryEvent::ApiKeyExpire => None,
            CliTelemetryEvent::ScheduleCreate => None,
            CliTelemetryEvent::ScheduleList => None,
            CliTelemetryEvent::ScheduleGet => None,
            CliTelemetryEvent::SchedulePause => None,
            CliTelemetryEvent::ScheduleUnpause => None,
            CliTelemetryEvent::ScheduleUpdate => None,
            CliTelemetryEvent::ScheduleDelete => None,
            CliTelemetryEvent::SecretCreate => None,
            CliTelemetryEvent::SecretDelete => None,
            CliTelemetryEvent::SecretUpdate => None,
            CliTelemetryEvent::SecretList => None,
            CliTelemetryEvent::FederateIssueToken => None,
            CliTelemetryEvent::FederateIssueGcpToken => None,
            CliTelemetryEvent::HarnessSupportPing | CliTelemetryEvent::HarnessSupportNarration => {
                None
            }
            CliTelemetryEvent::HarnessSupportReportArtifact { artifact_type } => {
                Some(json!({ "artifact_type": artifact_type }))
            }
            CliTelemetryEvent::HarnessSupportNotifyUser => None,
            CliTelemetryEvent::HarnessSupportWaitForEvents => None,
            CliTelemetryEvent::HarnessSupportFinishTask { success } => {
                Some(json!({ "success": success }))
            }
            CliTelemetryEvent::HarnessSupportReportShutdown => None,
            CliTelemetryEvent::HarnessSupportPrMediaMarkdown => None,
            CliTelemetryEvent::HarnessSupportMediaArtifactLinks => None,
            CliTelemetryEvent::RunnerList => None,
            CliTelemetryEvent::RunnerCreate => None,
            CliTelemetryEvent::RunnerUpdate => None,
            CliTelemetryEvent::RunnerDelete => None,
        }
    }

    fn description(&self) -> &'static str {
        CliTelemetryEventDiscriminants::from(self).description()
    }

    fn enablement_state(&self) -> EnablementState {
        CliTelemetryEventDiscriminants::from(self).enablement_state()
    }

    fn contains_ugc(&self) -> bool {
        false
    }

    fn event_descs() -> impl Iterator<Item = Box<dyn TelemetryEventDesc>> {
        cognix_core::telemetry::enum_events::<Self>()
    }
}

impl TelemetryEventDesc for CliTelemetryEventDiscriminants {
    fn name(&self) -> &'static str {
        match self {
            CliTelemetryEventDiscriminants::AgentRun => "CLI.Execute.Agent.Run",
            CliTelemetryEventDiscriminants::AgentRunAmbient => "CLI.Execute.Agent.RunAmbient",
            CliTelemetryEventDiscriminants::AgentRunCloudStandby => {
                "CLI.Execute.Agent.RunCloudStandby"
            }
            CliTelemetryEventDiscriminants::AgentProfileList => "CLI.Execute.Agent.Profile.List",
            CliTelemetryEventDiscriminants::AgentList => "CLI.Execute.Agent.List",
            CliTelemetryEventDiscriminants::AgentGet => "CLI.Execute.Agent.Get",
            CliTelemetryEventDiscriminants::AgentCreate => "CLI.Execute.Agent.Create",
            CliTelemetryEventDiscriminants::AgentUpdate => "CLI.Execute.Agent.Update",
            CliTelemetryEventDiscriminants::AgentDelete => "CLI.Execute.Agent.Delete",
            CliTelemetryEventDiscriminants::AgentSkills => "CLI.Execute.Agent.Skills",
            CliTelemetryEventDiscriminants::EnvironmentList => "CLI.Execute.Environment.List",
            CliTelemetryEventDiscriminants::EnvironmentCreate => "CLI.Execute.Environment.Create",
            CliTelemetryEventDiscriminants::EnvironmentDelete => "CLI.Execute.Environment.Delete",
            CliTelemetryEventDiscriminants::EnvironmentUpdate => "CLI.Execute.Environment.Update",
            CliTelemetryEventDiscriminants::EnvironmentGet => "CLI.Execute.Environment.Get",
            CliTelemetryEventDiscriminants::EnvironmentImageList => {
                "CLI.Execute.Environment.Image.List"
            }
            CliTelemetryEventDiscriminants::EnvironmentCheckout => {
                "CLI.Execute.EnvironmentCheckout"
            }
            CliTelemetryEventDiscriminants::MCPList => "CLI.Execute.MCP.List",
            CliTelemetryEventDiscriminants::ModelList => "CLI.Execute.Model.List",
            CliTelemetryEventDiscriminants::MemoryStoreList => "CLI.Execute.MemoryStore.List",
            CliTelemetryEventDiscriminants::MemoryStoreListMemories => {
                "CLI.Execute.MemoryStore.ListMemories"
            }
            CliTelemetryEventDiscriminants::MemoryStoreCreateMemory => {
                "CLI.Execute.MemoryStore.CreateMemory"
            }
            CliTelemetryEventDiscriminants::MemoryStoreUpdateMemory => {
                "CLI.Execute.MemoryStore.UpdateMemory"
            }
            CliTelemetryEventDiscriminants::MemoryStoreDeleteMemory => {
                "CLI.Execute.MemoryStore.DeleteMemory"
            }
            CliTelemetryEventDiscriminants::MemoryStoreGetStore => {
                "CLI.Execute.MemoryStore.GetStore"
            }
            CliTelemetryEventDiscriminants::MemoryStoreUpdateStore => {
                "CLI.Execute.MemoryStore.UpdateStore"
            }
            CliTelemetryEventDiscriminants::MemoryStoreListStoreAgents => {
                "CLI.Execute.MemoryStore.ListStoreAgents"
            }
            CliTelemetryEventDiscriminants::MemoryStoreListVersions => {
                "CLI.Execute.MemoryStore.ListVersions"
            }
            CliTelemetryEventDiscriminants::TaskList => "CLI.Execute.Task.List",
            CliTelemetryEventDiscriminants::TaskGet => "CLI.Execute.Task.Get",
            CliTelemetryEventDiscriminants::ConversationGet => "CLI.Execute.Conversation.Get",
            CliTelemetryEventDiscriminants::RunConversationGet => {
                "CLI.Execute.Run.Conversation.Get"
            }
            CliTelemetryEventDiscriminants::RunMessageWatch => "CLI.Execute.Run.Message.Watch",
            CliTelemetryEventDiscriminants::RunMessageSend => "CLI.Execute.Run.Message.Send",
            CliTelemetryEventDiscriminants::RunMessageList => "CLI.Execute.Run.Message.List",
            CliTelemetryEventDiscriminants::RunMessageRead => "CLI.Execute.Run.Message.Read",
            CliTelemetryEventDiscriminants::RunMessageMarkDelivered => {
                "CLI.Execute.Run.Message.MarkDelivered"
            }
            CliTelemetryEventDiscriminants::Login => "CLI.Execute.Login",
            CliTelemetryEventDiscriminants::Logout => "CLI.Execute.Logout",
            CliTelemetryEventDiscriminants::Whoami => "CLI.Execute.Whoami",
            CliTelemetryEventDiscriminants::ProviderSetup => "CLI.Execute.Provider.Setup",
            CliTelemetryEventDiscriminants::ProviderList => "CLI.Execute.Provider.List",
            CliTelemetryEventDiscriminants::IntegrationCreate => "CLI.Execute.Integration.Create",
            CliTelemetryEventDiscriminants::IntegrationUpdate => "CLI.Execute.Integration.Update",
            CliTelemetryEventDiscriminants::IntegrationList => "CLI.Execute.Integration.List",
            CliTelemetryEventDiscriminants::ArtifactUpload => "CLI.Execute.Artifact.Upload",
            CliTelemetryEventDiscriminants::ArtifactGet => "CLI.Execute.Artifact.Get",
            CliTelemetryEventDiscriminants::ArtifactDownload => "CLI.Execute.Artifact.Download",
            CliTelemetryEventDiscriminants::ApiKeyList => "CLI.Execute.ApiKey.List",
            CliTelemetryEventDiscriminants::ApiKeyCreate => "CLI.Execute.ApiKey.Create",
            CliTelemetryEventDiscriminants::ApiKeyExpire => "CLI.Execute.ApiKey.Expire",
            CliTelemetryEventDiscriminants::ScheduleCreate => "CLI.Execute.Schedule.Create",
            CliTelemetryEventDiscriminants::ScheduleList => "CLI.Execute.Schedule.List",
            CliTelemetryEventDiscriminants::ScheduleGet => "CLI.Execute.Schedule.Get",
            CliTelemetryEventDiscriminants::SchedulePause => "CLI.Execute.Schedule.Pause",
            CliTelemetryEventDiscriminants::ScheduleUnpause => "CLI.Execute.Schedule.Unpause",
            CliTelemetryEventDiscriminants::ScheduleUpdate => "CLI.Execute.Schedule.Update",
            CliTelemetryEventDiscriminants::ScheduleDelete => "CLI.Execute.Schedule.Delete",
            CliTelemetryEventDiscriminants::SecretCreate => "CLI.Execute.Secret.Create",
            CliTelemetryEventDiscriminants::SecretDelete => "CLI.Execute.Secret.Delete",
            CliTelemetryEventDiscriminants::SecretUpdate => "CLI.Execute.Secret.Update",
            CliTelemetryEventDiscriminants::SecretList => "CLI.Execute.Secret.List",
            CliTelemetryEventDiscriminants::FederateIssueToken => "CLI.Execute.Federate.IssueToken",
            CliTelemetryEventDiscriminants::FederateIssueGcpToken => {
                "CLI.Execute.Federate.IssueGcpToken"
            }
            CliTelemetryEventDiscriminants::HarnessSupportNarration => {
                "CLI.Execute.HarnessSupport.Narration"
            }
            CliTelemetryEventDiscriminants::HarnessSupportPing => "CLI.Execute.HarnessSupport.Ping",
            CliTelemetryEventDiscriminants::HarnessSupportReportArtifact => {
                "CLI.Execute.HarnessSupport.ReportArtifact"
            }
            CliTelemetryEventDiscriminants::HarnessSupportNotifyUser => {
                "CLI.Execute.HarnessSupport.NotifyUser"
            }
            CliTelemetryEventDiscriminants::HarnessSupportWaitForEvents => {
                "CLI.Execute.HarnessSupport.WaitForEvents"
            }
            CliTelemetryEventDiscriminants::HarnessSupportFinishTask => {
                "CLI.Execute.HarnessSupport.FinishTask"
            }
            CliTelemetryEventDiscriminants::HarnessSupportReportShutdown => {
                "CLI.Execute.HarnessSupport.ReportShutdown"
            }
            CliTelemetryEventDiscriminants::HarnessSupportPrMediaMarkdown => {
                "CLI.Execute.HarnessSupport.PrMediaMarkdown"
            }
            CliTelemetryEventDiscriminants::HarnessSupportMediaArtifactLinks => {
                "CLI.Execute.HarnessSupport.MediaArtifactLinks"
            }
            CliTelemetryEventDiscriminants::RunnerList => "CLI.Execute.Runner.List",
            CliTelemetryEventDiscriminants::RunnerCreate => "CLI.Execute.Runner.Create",
            CliTelemetryEventDiscriminants::RunnerUpdate => "CLI.Execute.Runner.Update",
            CliTelemetryEventDiscriminants::RunnerDelete => "CLI.Execute.Runner.Delete",
        }
    }

    fn description(&self) -> &'static str {
        match self {
            CliTelemetryEventDiscriminants::AgentRun => "Ran an agent from the Cognix CLI",
            CliTelemetryEventDiscriminants::AgentRunAmbient => {
                "Ran an ambient agent from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::AgentRunCloudStandby => {
                "Prepared a pre-warmed cloud sandbox from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::AgentProfileList => {
                "Listed agent profiles from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::AgentList => "Listed agents from the Cognix CLI",
            CliTelemetryEventDiscriminants::AgentGet => "Got agent details from the Cognix CLI",
            CliTelemetryEventDiscriminants::AgentCreate => "Created an agent from the Cognix CLI",
            CliTelemetryEventDiscriminants::AgentUpdate => "Updated an agent from the Cognix CLI",
            CliTelemetryEventDiscriminants::AgentDelete => "Deleted an agent from the Cognix CLI",
            CliTelemetryEventDiscriminants::AgentSkills => {
                "Listed agent skills from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::EnvironmentList => {
                "Listed cloud environments from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::EnvironmentCreate => {
                "Created a cloud environment from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::EnvironmentDelete => {
                "Deleted a cloud environment from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::EnvironmentUpdate => {
                "Updated a cloud environment from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::EnvironmentGet => {
                "Got cloud environment details from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::EnvironmentImageList => {
                "Listed available base images from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::EnvironmentCheckout => {
                "Prepared structured environment checkouts"
            }
            CliTelemetryEventDiscriminants::MCPList => "Listed MCP servers from the Cognix CLI",
            CliTelemetryEventDiscriminants::ModelList => "Listed models from the Cognix CLI",
            CliTelemetryEventDiscriminants::MemoryStoreList => {
                "Listed memory stores from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::MemoryStoreListMemories => {
                "Listed memories in a memory store from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::MemoryStoreCreateMemory => {
                "Created a manual memory in a memory store from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::MemoryStoreUpdateMemory => {
                "Updated a memory in a memory store from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::MemoryStoreDeleteMemory => {
                "Deleted a memory from a memory store from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::MemoryStoreGetStore => {
                "Got a memory store from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::MemoryStoreUpdateStore => {
                "Updated a memory store from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::MemoryStoreListStoreAgents => {
                "Listed agents attached to a memory store from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::MemoryStoreListVersions => {
                "Listed version history of a memory from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::TaskList => "Listed tasks from the Cognix CLI",
            CliTelemetryEventDiscriminants::TaskGet => "Got status of task from the Cognix CLI",
            CliTelemetryEventDiscriminants::ConversationGet => {
                "Got conversation by ID from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::RunConversationGet => {
                "Got run conversation from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::RunMessageWatch => {
                "Watched run messages from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::RunMessageSend => {
                "Sent a run message from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::RunMessageList => {
                "Listed run messages from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::RunMessageRead => {
                "Read a run message from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::RunMessageMarkDelivered => {
                "Marked a run message as delivered from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::Login => "Logged in via the Cognix CLI",
            CliTelemetryEventDiscriminants::Logout => "Logged out via the Cognix CLI",
            CliTelemetryEventDiscriminants::Whoami => {
                "Printed current user info from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::ProviderSetup => "Set up a provider via the Cognix CLI",
            CliTelemetryEventDiscriminants::ProviderList => "Listed providers from the Cognix CLI",
            CliTelemetryEventDiscriminants::IntegrationCreate => {
                "Created an integration from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::IntegrationUpdate => {
                "Updated an integration from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::IntegrationList => {
                "Listed integrations from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::ArtifactUpload => {
                "Uploaded an artifact from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::ArtifactGet => {
                "Got artifact metadata from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::ArtifactDownload => {
                "Downloaded an artifact from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::ApiKeyList => "Listed API keys from the Cognix CLI",
            CliTelemetryEventDiscriminants::ApiKeyCreate => {
                "Created an API key from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::ApiKeyExpire => {
                "Expired an API key from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::ScheduleCreate => {
                "Created a scheduled agent from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::ScheduleList => {
                "Listed scheduled agents from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::ScheduleGet => {
                "Got scheduled agent configuration from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::SchedulePause => {
                "Paused a scheduled agent from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::ScheduleUnpause => {
                "Unpaused a scheduled agent from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::ScheduleUpdate => {
                "Updated a scheduled agent from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::ScheduleDelete => {
                "Deleted a scheduled agent from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::SecretCreate => "Created a secret from the Cognix CLI",
            CliTelemetryEventDiscriminants::SecretDelete => "Deleted a secret from the Cognix CLI",
            CliTelemetryEventDiscriminants::SecretUpdate => "Updated a secret from the Cognix CLI",
            CliTelemetryEventDiscriminants::SecretList => "Listed secrets from the Cognix CLI",
            CliTelemetryEventDiscriminants::FederateIssueToken => {
                "Issued a federated identity token from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::FederateIssueGcpToken => {
                "Issued a GCP federated identity token from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::HarnessSupportNarration => {
                "Requested recording narration via harness-support"
            }
            CliTelemetryEventDiscriminants::HarnessSupportPing => {
                "Pinged harness-support from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::HarnessSupportReportArtifact => {
                "Reported an artifact via harness-support from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::HarnessSupportNotifyUser => {
                "Sent a user notification via harness-support from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::HarnessSupportWaitForEvents => {
                "Registered an event wait via harness-support from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::HarnessSupportFinishTask => {
                "Reported task completion via harness-support from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::HarnessSupportReportShutdown => {
                "Reported agent shutdown via harness-support from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::HarnessSupportPrMediaMarkdown => {
                "Rendered pull request media markdown via harness-support from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::HarnessSupportMediaArtifactLinks => {
                "Fetched media artifact links via harness-support from the Cognix CLI"
            }
            CliTelemetryEventDiscriminants::RunnerList => "Listed runners from the Cognix CLI",
            CliTelemetryEventDiscriminants::RunnerCreate => "Created a runner from the Cognix CLI",
            CliTelemetryEventDiscriminants::RunnerUpdate => "Updated a runner from the Cognix CLI",
            CliTelemetryEventDiscriminants::RunnerDelete => "Deleted a runner from the Cognix CLI",
        }
    }

    fn enablement_state(&self) -> EnablementState {
        match self {
            Self::FederateIssueToken | Self::FederateIssueGcpToken => {
                EnablementState::Flag(FeatureFlag::CognixIdentityFederation)
            }
            Self::HarnessSupportPing
            | Self::HarnessSupportNarration
            | Self::HarnessSupportReportArtifact
            | Self::HarnessSupportNotifyUser
            | Self::HarnessSupportWaitForEvents
            | Self::HarnessSupportFinishTask
            | Self::HarnessSupportPrMediaMarkdown
            | Self::HarnessSupportMediaArtifactLinks => {
                EnablementState::Flag(FeatureFlag::AgentHarness)
            }
            Self::ArtifactUpload | Self::ArtifactGet | Self::ArtifactDownload => {
                EnablementState::Flag(FeatureFlag::ArtifactCommand)
            }
            Self::ApiKeyList | Self::ApiKeyCreate | Self::ApiKeyExpire => {
                EnablementState::Flag(FeatureFlag::APIKeyManagement)
            }
            Self::RunnerList | Self::RunnerCreate | Self::RunnerUpdate | Self::RunnerDelete => {
                EnablementState::Flag(FeatureFlag::CloudAgentRunners)
            }
            Self::RunMessageWatch
            | Self::RunMessageSend
            | Self::RunMessageList
            | Self::RunMessageRead
            | Self::RunMessageMarkDelivered => EnablementState::Always,
            _ => EnablementState::Always,
        }
    }
}

cognix_core::register_telemetry_event!(CliTelemetryEvent);
