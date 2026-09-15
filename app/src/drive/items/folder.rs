use cloud_object_models::CloudFolder;
use cloud_objects::cloud_object::CloudObjectMetadata;
use cloud_objects::drive::CloudObjectTypeAndId;
use cognix_core::ui::appearance::Appearance;
use cognix_core::ui::icons::Icon;
use cognix_core::ui::theme::Fill;
use cognix_features::FeatureFlag;
use cognixui::elements::MouseStateHandle;
use cognixui::{AppContext, Element};

use super::{CognixDriveItem, CognixDriveItemId};
use crate::drive::DriveObjectType;
use crate::drive::cloud_object_styling::cognix_drive_icon_color;
use crate::drive::index::DriveIndexAction;
#[derive(Clone)]
pub struct CognixDriveFolder {
    id: CloudObjectTypeAndId,
    folder: CloudFolder,
}

impl CognixDriveFolder {
    pub fn new(id: CloudObjectTypeAndId, folder: CloudFolder) -> Self {
        Self { id, folder }
    }
}

impl CognixDriveItem for CognixDriveFolder {
    fn display_name(&self) -> Option<String> {
        if self.folder.model().name.is_empty() {
            None
        } else {
            Some(self.folder.model().name.clone())
        }
    }

    fn metadata(&self) -> Option<&CloudObjectMetadata> {
        Some(&self.folder.metadata)
    }

    fn object_type(&self) -> Option<DriveObjectType> {
        Some(DriveObjectType::Folder)
    }

    fn icon(&self, appearance: &Appearance, color: Option<Fill>) -> Option<Box<dyn Element>> {
        let icon_fill =
            color.unwrap_or(cognix_drive_icon_color(appearance, DriveObjectType::Folder).into());
        let icon = if FeatureFlag::CognixPacks.is_enabled() && self.folder.model().is_cognix_pack {
            Icon::PackageCheck
        } else {
            Icon::from(DriveObjectType::Folder)
        };

        Some(icon.to_cognixui_icon(icon_fill).finish())
    }

    fn secondary_icon(&self, _color: Option<Fill>) -> Option<Box<dyn Element>> {
        None
    }

    fn is_folder_open(&self) -> Option<bool> {
        Some(self.folder.model().is_open)
    }

    fn click_action(&self) -> Option<DriveIndexAction> {
        Some(DriveIndexAction::ToggleFolderOpen(self.folder.id))
    }

    fn preview(&self, _: &Appearance) -> Option<Box<dyn Element>> {
        None
    }

    fn cognix_drive_id(&self) -> CognixDriveItemId {
        CognixDriveItemId::Object(self.id)
    }

    fn sync_status_icon(
        &self,
        sync_queue_is_dequeueing: bool,
        hover_state: MouseStateHandle,
        appearance: &Appearance,
    ) -> Option<Box<dyn Element>> {
        self.folder.metadata.pending_changes_statuses.render_icon(
            sync_queue_is_dequeueing,
            hover_state,
            appearance,
        )
    }

    fn action_summary(&self, _app: &AppContext) -> Option<String> {
        None
    }

    fn clone_box(&self) -> Box<dyn CognixDriveItem> {
        Box::new(self.clone())
    }
}
