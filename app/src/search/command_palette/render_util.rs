use cognix_core::ui::appearance::Appearance;
use cognix_core::ui::color::ContrastingColor;
use cognix_core::ui::color::blend::Blend;
use cognix_core::ui::color::contrast::MinimumAllowedContrast;
use cognix_core::ui::icons::Icon;
use cognix_core::ui::theme::Fill;
use cognix_search_core::result_renderer::ItemHighlightState;
use cognixui::Element;
use cognixui::elements::{Align, ConstrainedBox, Container, Empty};
use pathfinder_color::ColorU;

/// Helper function to render an icon for any search item within the command palette with consistent
/// styling.
pub fn render_search_item_icon(
    appearance: &Appearance,
    icon: Icon,
    icon_color: ColorU,
    highlight_state: ItemHighlightState,
) -> Box<dyn Element> {
    let base_background = appearance.theme().surface_2();
    let background_color = match highlight_state.container_background_fill(appearance) {
        None => base_background,
        Some(highlight) => base_background.blend(&highlight),
    };
    let icon_color = icon_color.on_background(
        background_color.into_solid(),
        MinimumAllowedContrast::NonText,
    );
    let icon_element = icon.to_cognixui_icon(Fill::Solid(icon_color)).finish();
    render_search_item_icon_inner(appearance, icon_element)
}

/// Helper function to render a placeholder element when a search item does not have an icon.
pub fn render_search_item_icon_placeholder(appearance: &Appearance) -> Box<dyn Element> {
    render_search_item_icon_inner(appearance, Empty::new().finish())
}

fn render_search_item_icon_inner(
    appearance: &Appearance,
    inner_element: Box<dyn Element>,
) -> Box<dyn Element> {
    Container::new(
        ConstrainedBox::new(Align::new(inner_element).finish())
            .with_width(appearance.monospace_font_size())
            .with_height(appearance.monospace_font_size())
            .finish(),
    )
    .with_margin_right(12.)
    .finish()
}

pub mod colors {
    pub const COGNIX_AI: u32 = 0xF3B911FF;
}
