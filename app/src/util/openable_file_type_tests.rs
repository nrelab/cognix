use std::path::Path;

#[cfg(feature = "local_fs")]
use settings::Setting as _;

use super::*;

#[test]
fn test_binary_files_not_openable() {
    assert!(is_file_openable_in_cognix(Path::new("image.png")).is_none());
    assert!(is_file_openable_in_cognix(Path::new("video.mp4")).is_none());
    assert!(is_file_openable_in_cognix(Path::new("binary.exe")).is_none());
    assert!(is_file_openable_in_cognix(Path::new("archive.zip")).is_none());
}

#[test]
#[cfg(feature = "local_fs")]
fn test_open_code_panels_file_editor_default_is_cognix() {
    use crate::util::file::external_editor::settings::OpenCodePanelsFileEditor;

    assert_eq!(
        OpenCodePanelsFileEditor::default_value(),
        EditorChoice::Cognix
    );
}

#[test]
#[cfg(feature = "local_fs")]
fn test_resolve_file_target_markdown_viewer_precedence() {
    let target = resolve_file_target_with_editor_choice(
        Path::new("README.md"),
        EditorChoice::ExternalEditor(Editor::VSCode),
        true, /* prefer_markdown_viewer */
        EditorLayout::SplitPane,
        None,
    );

    assert_eq!(target, FileTarget::MarkdownViewer(EditorLayout::SplitPane));
}

#[test]
#[cfg(feature = "local_fs")]
fn test_resolve_file_target_cognix_uses_default_layout() {
    let target = resolve_file_target_with_editor_choice(
        Path::new("data.txt"),
        EditorChoice::Cognix,
        true, /* prefer_markdown_viewer */
        EditorLayout::NewTab,
        None,
    );

    assert_eq!(target, FileTarget::CodeEditor(EditorLayout::NewTab));
}

#[test]
#[cfg(feature = "local_fs")]
fn test_resolve_file_target_binary_is_system_generic() {
    let target = resolve_file_target_with_editor_choice(
        Path::new("image.png"),
        EditorChoice::Cognix,
        true, /* prefer_markdown_viewer */
        EditorLayout::SplitPane,
        None,
    );

    assert_eq!(target, FileTarget::SystemGeneric);
}

#[test]
#[cfg(feature = "local_fs")]
fn test_resolve_file_target_binary_uses_env_editor() {
    let target = resolve_file_target_with_editor_choice(
        Path::new("image.png"),
        EditorChoice::EnvEditor,
        true, /* prefer_markdown_viewer */
        EditorLayout::SplitPane,
        None,
    );
    assert_eq!(target, FileTarget::EnvEditor);
}

#[test]
fn test_markdown_files() {
    assert_eq!(
        is_file_openable_in_cognix(Path::new("README.md")),
        Some(OpenableFileType::Markdown)
    );
    assert_eq!(
        is_file_openable_in_cognix(Path::new("doc.markdown")),
        Some(OpenableFileType::Markdown)
    );
    assert_eq!(
        is_file_openable_in_cognix(Path::new("README")),
        Some(OpenableFileType::Markdown)
    );
    assert_eq!(
        is_file_openable_in_cognix(Path::new("CHANGELOG")),
        Some(OpenableFileType::Markdown)
    );
}

#[test]
#[cfg(feature = "local_fs")]
fn test_code_files() {
    assert_eq!(
        is_file_openable_in_cognix(Path::new("main.rs")),
        Some(OpenableFileType::Code)
    );
    assert_eq!(
        is_file_openable_in_cognix(Path::new("app.js")),
        Some(OpenableFileType::Code)
    );
    assert_eq!(
        is_file_openable_in_cognix(Path::new("script.py")),
        Some(OpenableFileType::Code)
    );
    assert_eq!(
        is_file_openable_in_cognix(Path::new("config.json")),
        Some(OpenableFileType::Code)
    );
}

#[test]
#[cfg(not(feature = "local_fs"))]
fn test_code_files() {
    assert_eq!(
        is_file_openable_in_cognix(Path::new("main.rs")),
        Some(OpenableFileType::Text)
    );
    assert_eq!(
        is_file_openable_in_cognix(Path::new("app.js")),
        Some(OpenableFileType::Text)
    );
    assert_eq!(
        is_file_openable_in_cognix(Path::new("script.py")),
        Some(OpenableFileType::Text)
    );
    assert_eq!(
        is_file_openable_in_cognix(Path::new("config.json")),
        Some(OpenableFileType::Text)
    );
}

#[test]
fn test_text_files() {
    // Files that are text but don't have language support
    assert_eq!(
        is_file_openable_in_cognix(Path::new("data.txt")),
        Some(OpenableFileType::Text)
    );
    assert_eq!(
        is_file_openable_in_cognix(Path::new("data.csv")),
        Some(OpenableFileType::Text)
    );
    assert_eq!(
        is_file_openable_in_cognix(Path::new("file.svg")),
        Some(OpenableFileType::Text)
    );
}

#[test]
fn test_is_supported_code_file() {
    assert!(is_supported_code_file(Path::new("main.rs")));
    assert!(is_supported_code_file(Path::new("app.js")));
    assert!(is_supported_code_file(Path::new("script.py")));
    assert!(!is_supported_code_file(Path::new("data.txt")));
    assert!(!is_supported_code_file(Path::new("image.png")));
}
