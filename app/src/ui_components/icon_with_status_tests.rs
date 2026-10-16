use cognix_core::ui::theme::Fill;

use super::{COGNIX_AMBIENT_BACKGROUND_COLOR, cognix_agent_circle_colors};
use crate::themes::default_themes::{dark_theme, light_theme};

#[test]
fn local_cognix_agent_circle_uses_white_glyph_on_black_for_dark_themes() {
    assert_eq!(
        cognix_agent_circle_colors(&dark_theme(), false),
        (Fill::black(), Fill::white())
    );
}

#[test]
fn local_cognix_agent_circle_uses_black_glyph_on_white_for_light_themes() {
    assert_eq!(
        cognix_agent_circle_colors(&light_theme(), false),
        (Fill::white(), Fill::black())
    );
}

#[test]
fn ambient_cognix_agent_circle_keeps_purple_background_in_all_themes() {
    let expected = (Fill::Solid(COGNIX_AMBIENT_BACKGROUND_COLOR), Fill::black());

    assert_eq!(cognix_agent_circle_colors(&dark_theme(), true), expected);
    assert_eq!(cognix_agent_circle_colors(&light_theme(), true), expected);
}
