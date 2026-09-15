use cloud_objects::cloud_object::CloudObjectMetadata;
use cloud_objects::ids::ClientId;
use cognix_core::ui::appearance::Appearance;
use cognix_core::ui::theme::Fill;
use cognixui::elements::MouseStateHandle;
use cognixui::{AppContext, Element};

use super::{CognixDriveItem, CognixDriveItemId};
use crate::drive::DriveObjectType;
use crate::drive::index::DriveIndexAction;

#[derive(Clone)]
pub struct CognixDriveMCPServerCollection {
    id: ClientId,
}

impl CognixDriveMCPServerCollection {
    pub fn new(id: ClientId) -> Self {
        Self { id }
    }

    pub fn id(&self) -> ClientId {
        self.id
    }
}

impl CognixDriveItem for CognixDriveMCPServerCollection {
    fn display_name(&self) -> Option<String> {
        Some("MCP Servers".to_string())
    }

    fn metadata(&self) -> Option<&CloudObjectMetadata> {
        None
    }

    fn object_type(&self) -> Option<DriveObjectType> {
        Some(DriveObjectType::MCPServerCollection)
    }

    fn secondary_icon(&self, _color: Option<Fill>) -> Option<Box<dyn Element>> {
        None
    }

    fn click_action(&self) -> Option<DriveIndexAction> {
        Some(DriveIndexAction::OpenMCPServerCollection)
    }

    fn preview(&self, _appearance: &Appearance) -> Option<Box<dyn Element>> {
        None
    }

    fn cognix_drive_id(&self) -> CognixDriveItemId {
        CognixDriveItemId::MCPServerCollection
    }

    fn sync_status_icon(
        &self,
        _sync_queue_is_dequeueing: bool,
        _hover_state: MouseStateHandle,
        _appearance: &Appearance,
    ) -> Option<Box<dyn Element>> {
        None
    }

    fn action_summary(&self, _app: &AppContext) -> Option<String> {
        None
    }

    fn clone_box(&self) -> Box<dyn CognixDriveItem> {
        Box::new(self.clone())
    }
}
