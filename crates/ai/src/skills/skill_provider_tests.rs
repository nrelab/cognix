use super::{
    get_provider_for_path, get_scope_for_path, home_skills_path, SkillProvider, SkillScope,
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

    assert_eq!(get_provider_for_path(&path), Some(SkillProvider::Cognix));
    assert_eq!(get_scope_for_path(&path), SkillScope::Home);
}
