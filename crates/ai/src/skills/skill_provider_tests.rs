use cognix_util::host_id::HostId;
use cognix_util::local_or_remote_path::LocalOrRemotePath;
use cognix_util::remote_path::RemotePath;
use cognix_util::standardized_path::StandardizedPath;

use super::{
    SkillProvider, SkillScope, get_provider_for_path, get_scope_for_path, home_skills_path,
    provider_parent_directory_for_skills_root,
};

#[test]
fn cognix_home_skills_path_uses_cognix_home_path() {
    assert_eq!(
        home_skills_path(SkillProvider::Cognix),
        cognix_core::paths::cognix_home_skills_dir()
    );
}

#[test]
fn cognix_home_skill_path_is_home_cognix_skill() {
    let Some(cognix_home_skills_dir) = cognix_core::paths::cognix_home_skills_dir() else {
        eprintln!("Skipping test: home directory not available");
        return;
    };
    let path = cognix_home_skills_dir.join("my-skill").join("SKILL.md");

    assert_eq!(
        get_provider_for_path(&LocalOrRemotePath::Local(path.clone())),
        Some(SkillProvider::Cognix)
    );
    assert_eq!(get_scope_for_path(&path), SkillScope::Home);
}

#[test]
fn remote_provider_path_is_classified_by_structure() {
    let path = LocalOrRemotePath::Remote(RemotePath::new(
        HostId::new("remote-host".to_string()),
        StandardizedPath::try_new("/repo/.claude/skills/my-skill/SKILL.md").unwrap(),
    ));

    assert_eq!(get_provider_for_path(&path), Some(SkillProvider::Claude));
}

#[test]
fn local_project_provider_path_is_classified_by_structure() {
    let path = LocalOrRemotePath::Local(
        std::env::temp_dir()
            .join("repo")
            .join(".claude")
            .join("skills")
            .join("my-skill")
            .join("SKILL.md"),
    );

    assert_eq!(get_provider_for_path(&path), Some(SkillProvider::Claude));
}

#[test]
fn foreign_encoded_remote_provider_path_is_classified_by_structure() {
    let path = LocalOrRemotePath::Remote(RemotePath::new(
        HostId::new("remote-host".to_string()),
        StandardizedPath::try_new(r"C:\repo\.codex\skills\my-skill\SKILL.md").unwrap(),
    ));

    assert_eq!(get_provider_for_path(&path), Some(SkillProvider::Codex));
}

#[test]
fn foreign_encoded_remote_skills_root_resolves_provider_parent_directory() {
    let host_id = HostId::new("remote-host".to_string());
    let skills_root = LocalOrRemotePath::Remote(RemotePath::new(
        host_id.clone(),
        StandardizedPath::try_new(r"C:\repo\.agents\skills").unwrap(),
    ));

    assert_eq!(
        provider_parent_directory_for_skills_root(&skills_root),
        Some(LocalOrRemotePath::Remote(RemotePath::new(
            host_id,
            StandardizedPath::try_new(r"C:\repo").unwrap(),
        )))
    );
}
