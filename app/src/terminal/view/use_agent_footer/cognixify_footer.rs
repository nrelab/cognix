use std::sync::Arc;

use cognix_core::ui::icons::Icon;
use cognixui::elements::{
    ChildView, Container, CrossAxisAlignment, Expanded, Flex, MainAxisSize, ParentElement,
};
use cognixui::prelude::Empty;
use cognixui::{AppContext, Element, Entity, TypedActionView, View, ViewContext, ViewHandle};
use parking_lot::FairMutex;

use super::{AgentFooterButtonTheme, USE_AGENT_KEYSTROKE};
use crate::terminal::view::{PADDING_LEFT, TerminalModel};
use crate::view_components::action_button::{
    ActionButton, ButtonSize, KeystrokeSource, TooltipAlignment,
};

/// Footer view rendered for detected subshell commands, offering both
/// "Cognixify" and "Use agent" buttons in a horizontal row.
pub(super) struct CognixifyFooterView {
    terminal_model: Arc<FairMutex<TerminalModel>>,
    cognixify_button: ViewHandle<ActionButton>,
    use_agent_button: ViewHandle<ActionButton>,
    dismiss_button: ViewHandle<ActionButton>,
    /// Whether the footer is currently offering subshell cognixification.
    is_active: bool,
}

impl CognixifyFooterView {
    pub fn new(terminal_model: Arc<FairMutex<TerminalModel>>, ctx: &mut ViewContext<Self>) -> Self {
        let button_size = ButtonSize::XSmall;

        let cognixify_button = ctx.add_typed_action_view(|_ctx| {
            ActionButton::new("Cognixify subshell", AgentFooterButtonTheme::new(None))
                .with_icon(Icon::Cognix)
                .with_size(button_size)
                .with_tooltip("Enable Cognix shell integration in this session")
                .with_tooltip_alignment(TooltipAlignment::Left)
                .on_click(|ctx| {
                    ctx.dispatch_typed_action(CognixifyFooterViewAction::Cognixify);
                })
        });

        let use_agent_button = ctx.add_typed_action_view(|ctx| {
            ActionButton::new("Use agent", AgentFooterButtonTheme::new(None))
                .with_icon(Icon::Agent)
                .with_keybinding(KeystrokeSource::Fixed(USE_AGENT_KEYSTROKE.clone()), ctx)
                .with_size(button_size)
                .with_tooltip("Ask the Cognix agent to assist")
                .with_tooltip_alignment(TooltipAlignment::Left)
                .on_click(|ctx| {
                    ctx.dispatch_typed_action(CognixifyFooterViewAction::UseAgent);
                })
        });

        let dismiss_button = ctx.add_typed_action_view(|_ctx| {
            ActionButton::new("Dismiss", AgentFooterButtonTheme::new(None))
                .with_size(button_size)
                .on_click(|ctx| {
                    ctx.dispatch_typed_action(CognixifyFooterViewAction::Dismiss);
                })
        });

        Self {
            terminal_model,
            cognixify_button,
            use_agent_button,
            dismiss_button,
            is_active: false,
        }
    }

    /// Activates the footer so it offers subshell cognixification.
    pub fn show(&mut self, ctx: &mut ViewContext<Self>) {
        self.cognixify_button.update(ctx, |button, ctx| {
            button.set_keybinding(
                Some(KeystrokeSource::Binding("terminal:cognixify_subshell")),
                ctx,
            );
        });
        self.is_active = true;
        ctx.notify();
    }

    /// Returns whether the footer is currently offering subshell cognixification.
    pub fn is_active(&self) -> bool {
        self.is_active
    }

    /// Deactivates the footer.
    pub fn clear(&mut self, ctx: &mut ViewContext<Self>) {
        self.is_active = false;
        self.cognixify_button.update(ctx, |button, ctx| {
            button.set_keybinding(None, ctx);
        });
        ctx.notify();
    }
}

#[derive(Debug, Clone)]
pub enum CognixifyFooterViewAction {
    Cognixify,
    UseAgent,
    Dismiss,
}

pub enum CognixifyFooterViewEvent {
    Cognixify,
    UseAgent,
    Dismiss,
}

impl Entity for CognixifyFooterView {
    type Event = CognixifyFooterViewEvent;
}

impl View for CognixifyFooterView {
    fn ui_name() -> &'static str {
        "CognixifyFooterView"
    }

    fn render(&self, _app: &AppContext) -> Box<dyn Element> {
        let terminal_model = self.terminal_model.lock();

        let button_row = Flex::row()
            .with_spacing(4.)
            .with_main_axis_size(MainAxisSize::Max)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(ChildView::new(&self.cognixify_button).finish())
            .with_child(ChildView::new(&self.use_agent_button).finish())
            .with_child(Expanded::new(1., Empty::new().finish()).finish())
            .with_child(ChildView::new(&self.dismiss_button).finish());

        let mut container = Container::new(button_row.finish())
            .with_horizontal_padding(*PADDING_LEFT)
            .with_vertical_padding(4.);

        if terminal_model.is_alt_screen_active()
            && let Some(bg_color) = terminal_model.alt_screen().inferred_bg_color()
        {
            container = container.with_background(bg_color);
        }

        container.finish()
    }
}

impl TypedActionView for CognixifyFooterView {
    type Action = CognixifyFooterViewAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        match action {
            CognixifyFooterViewAction::Cognixify => {
                if self.is_active {
                    self.clear(ctx);
                    ctx.emit(CognixifyFooterViewEvent::Cognixify);
                }
            }
            CognixifyFooterViewAction::UseAgent => {
                self.clear(ctx);
                ctx.emit(CognixifyFooterViewEvent::UseAgent);
            }
            CognixifyFooterViewAction::Dismiss => {
                self.clear(ctx);
                ctx.emit(CognixifyFooterViewEvent::Dismiss);
            }
        }
    }
}
