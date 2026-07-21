use url::Url;

use crate::cloud_object::extract_server_id_and_object_type_from_cognix_drive_link;
use crate::drive::OpenCognixDriveObjectArgs;
use crate::ChannelState;

#[derive(PartialEq, Debug)]
pub enum CognixWebLink {
    Session,
    DriveObject(Box<OpenCognixDriveObjectArgs>),
}

pub fn get_item_data_from_cognix_link(url: &Url) -> Option<CognixWebLink> {
    if url.origin() == ChannelState::server_root_domain() {
        url.path_segments().and_then(|mut path_segments| {
            path_segments.next().and_then(|segment| match segment {
                "drive" => extract_server_id_and_object_type_from_cognix_drive_link(url)
                    .map(|args| CognixWebLink::DriveObject(Box::new(args))),
                "session" => Some(CognixWebLink::Session),
                _ => None,
            })
        })
    } else {
        None
    }
}
