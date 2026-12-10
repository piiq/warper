//! Keyboard handling for native completion questions and column navigation.

use pathfinder_geometry::vector::Vector2F;
use warpui::{
    elements::{Element, Point},
    event::DispatchedEvent,
    AfterLayoutContext, AppContext, Event, EventContext, LayoutContext, PaintContext,
    SizeConstraint, ViewContext, ViewHandle,
};

use super::{
    EditorView, Input, InputAction, InputSuggestions, InputSuggestionsMode, MatchStrategy,
};

impl Input {
    pub(super) fn answer_native_completion_confirmation(
        &mut self,
        yes: bool,
        ctx: &mut ViewContext<Self>,
    ) {
        if self
            .input_suggestions
            .as_ref(ctx)
            .native_confirmation()
            .is_none()
        {
            return;
        }
        if yes {
            self.input_suggestions.update(ctx, |suggestions, ctx| {
                suggestions.dismiss_native_confirmation(ctx);
            });
        } else {
            self.close_input_suggestions(true, ctx);
        }
        ctx.notify();
    }

    pub(super) fn native_completion_grid_is_active(&self, ctx: &AppContext) -> bool {
        matches!(self.suggestions_mode_model.as_ref(ctx).mode(),
            InputSuggestionsMode::CompletionSuggestions { completion_results, .. }
                if completion_results.match_strategy == MatchStrategy::Shell)
            && self
                .input_suggestions
                .as_ref(ctx)
                .native_confirmation()
                .is_none()
            && self
                .input_suggestions
                .as_ref(ctx)
                .get_selected_item()
                .is_some()
    }

    pub(super) fn native_completion_horizontal(&mut self, dx: isize, ctx: &mut ViewContext<Self>) {
        if self
            .input_suggestions
            .as_ref(ctx)
            .native_confirmation()
            .is_some()
        {
            self.answer_native_completion_confirmation(false, ctx);
        } else if self.native_completion_grid_is_active(ctx) {
            self.navigate_native_completion(dx, 0, ctx);
        } else if dx < 0 {
            self.editor
                .update(ctx, |editor, ctx| editor.move_left(false, ctx));
        } else {
            // Right already moves at the editor boundary outside native completion mode.
            if self.input_suggestions.as_ref(ctx).native_width().is_some()
                && self
                    .suggestions_mode_model
                    .as_ref(ctx)
                    .is_completion_suggestions()
            {
                self.editor
                    .update(ctx, |editor, ctx| editor.move_right(false, ctx));
            }
        }
    }

    pub(super) fn navigate_native_completion(
        &mut self,
        dx: isize,
        dy: isize,
        ctx: &mut ViewContext<Self>,
    ) {
        self.input_suggestions.update(ctx, |suggestions, ctx| {
            suggestions.navigate_native_grid(dx, dy, ctx);
        });
    }
}

/// Consume the response before the editor can insert it into the command.
/// The question is checked at dispatch time so a repaint cannot leave a stale interceptor.
pub(super) struct NativeCompletionInput {
    child: Box<dyn Element>,
    editor: ViewHandle<EditorView>,
    suggestions: ViewHandle<InputSuggestions>,
}

impl NativeCompletionInput {
    pub fn new(
        child: Box<dyn Element>,
        editor: ViewHandle<EditorView>,
        suggestions: ViewHandle<InputSuggestions>,
    ) -> Self {
        Self {
            child,
            editor,
            suggestions,
        }
    }
}

impl Element for NativeCompletionInput {
    fn layout(
        &mut self,
        constraint: SizeConstraint,
        ctx: &mut LayoutContext,
        app: &AppContext,
    ) -> Vector2F {
        self.child.layout(constraint, ctx, app)
    }

    fn after_layout(&mut self, ctx: &mut AfterLayoutContext, app: &AppContext) {
        self.child.after_layout(ctx, app);
    }

    fn paint(&mut self, origin: Vector2F, ctx: &mut PaintContext, app: &AppContext) {
        self.child.paint(origin, ctx, app);
    }

    fn size(&self) -> Option<Vector2F> {
        self.child.size()
    }
    fn origin(&self) -> Option<Point> {
        self.child.origin()
    }

    fn dispatch_event(
        &mut self,
        event: &DispatchedEvent,
        ctx: &mut EventContext,
        app: &AppContext,
    ) -> bool {
        if self.editor.as_ref(app).is_focused()
            && self.suggestions.as_ref(app).native_confirmation().is_some()
        {
            let response = match event.raw_event() {
                Event::TypedCharacters { chars } => {
                    Some(matches!(chars.as_str(), "y" | "Y" | " " | "\t"))
                }
                Event::KeyDown { keystroke, .. } => Some(
                    matches!(keystroke.key.as_str(), "y" | "Y" | "space" | "tab")
                        && !keystroke.ctrl
                        && !keystroke.cmd
                        && !keystroke.alt,
                ),
                _ => None,
            };
            if let Some(yes) = response {
                ctx.dispatch_typed_action(InputAction::AnswerNativeCompletionConfirmation(yes));
                return true;
            }
        }
        self.child.dispatch_event(event, ctx, app)
    }
}
