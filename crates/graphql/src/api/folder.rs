use cognix_graphql_schema::schema;

use crate::object::{CloudObject, ObjectMetadata};
use crate::object_permissions::ObjectPermissions;

#[derive(cynic::QueryFragment, Debug, Clone)]
pub struct Folder {
    pub name: String,
    pub metadata: ObjectMetadata,
    pub permissions: ObjectPermissions,
    #[cynic(rename = "isCognixPack")]
    pub is_cognix_pack: bool,
}

#[derive(cynic::QueryFragment, Debug, Clone)]
pub struct FolderWithDescendants {
    pub descendants: Vec<CloudObject>,
    pub folder: Folder,
}
