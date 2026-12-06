use super::{mcp_provider_from_file_path, MCPProvider};

#[test]
fn mcp_provider_from_file_path_recognizes_cognix_home_path() {
    if let Some(cognix_home_mcp_config_file_path) =
        cognix_core::paths::cognix_home_mcp_config_file_path()
    {
        assert_eq!(
            mcp_provider_from_file_path(&cognix_home_mcp_config_file_path),
            Some(MCPProvider::Cognix)
        );
    }
}
