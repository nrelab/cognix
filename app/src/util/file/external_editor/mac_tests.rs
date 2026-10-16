use super::is_cognix_bundle;

#[test]
fn is_cognix_bundle_recognises_cognix_channels() {
    assert!(is_cognix_bundle("dev.cognix.Cognix"));
    assert!(is_cognix_bundle("dev.cognix.CognixDev"));
    assert!(is_cognix_bundle("dev.cognix.CognixPreview"));
    assert!(is_cognix_bundle("dev.cognix.CognixOss"));
}

#[test]
fn is_cognix_bundle_rejects_other_apps() {
    assert!(!is_cognix_bundle("com.microsoft.VSCode"));
    assert!(!is_cognix_bundle("com.apple.TextEdit"));
    assert!(!is_cognix_bundle("dev.zed.Zed"));
    assert!(!is_cognix_bundle("invalid"));
    assert!(!is_cognix_bundle(""));
}
