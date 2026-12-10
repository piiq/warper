//! Zsh-style completion columns and the large-list confirmation question.

use unicode_width::UnicodeWidthStr;

use super::*;
use crate::terminal::model::completions::NativeCompletionListInfo;

const CONFIRMATION_PADDING: f32 = 8.;

pub(super) struct NativeCompletionPresentation {
    width: f32,
    cell_width: f32,
    rows_first: bool,
    single_column: bool,
    confirmation: Option<NativeCompletionListInfo>,
}

#[derive(Clone, Copy, Debug)]
pub struct NativeCompletionGridLayout {
    pub columns: usize,
    pub rows: usize,
    pub cell_width: f32,
    rows_first: bool,
}

impl NativeCompletionGridLayout {
    fn new(count: usize, width: f32, cell_width: f32, rows_first: bool) -> Self {
        const SINGLE_COLUMN_LIMIT: usize = 8;
        let columns = ((width / cell_width).floor() as usize)
            .max(1)
            .min(count.div_ceil(SINGLE_COLUMN_LIMIT).max(1));
        Self {
            columns,
            rows: count.div_ceil(columns).max(1),
            cell_width: cell_width.min(width),
            rows_first,
        }
    }

    fn index(self, row: usize, column: usize) -> usize {
        if self.rows_first {
            row * self.columns + column
        } else {
            column * self.rows + row
        }
    }

    pub(super) fn position(self, index: usize) -> (usize, usize) {
        if self.rows_first {
            (index / self.columns, index % self.columns)
        } else {
            (index % self.rows, index / self.rows)
        }
    }

    fn neighbor(self, index: usize, dx: isize, dy: isize, count: usize) -> usize {
        let (mut row, mut column) = self.position(index);
        for _ in 0..self.rows.max(self.columns) {
            row = (row as isize + dy).rem_euclid(self.rows as isize) as usize;
            column = (column as isize + dx).rem_euclid(self.columns as isize) as usize;
            let next = self.index(row, column);
            if next < count {
                return next;
            }
        }
        index
    }
}

impl InputSuggestions {
    pub fn set_native_completion_presentation(
        &mut self,
        width: f32,
        info: NativeCompletionListInfo,
        ctx: &AppContext,
    ) {
        self.native = Some(NativeCompletionPresentation {
            width: width.max(1.),
            cell_width: Self::native_character_width(ctx),
            rows_first: info.rows_first,
            single_column: info.single_column,
            confirmation: info.requires_confirmation.then_some(info),
        });
    }

    fn native_character_width(ctx: &AppContext) -> f32 {
        let appearance = Appearance::as_ref(ctx);
        let cache = ctx.font_cache();
        let font = cache.select_font(
            appearance.monospace_font_family(),
            Properties::default().weight(appearance.monospace_font_weight()),
        );
        let (glyph, _) = cache
            .glyph_for_char(font, 'm', false)
            .expect("monospace font must contain m");
        // Text uses fractional glyph advances. The terminal's rounded cell size
        // accumulates enough error to clip the ends of long descriptions.
        cache
            .glyph_advance(font, appearance.monospace_font_size(), glyph)
            .expect("monospace font must have a horizontal advance")
            .x()
            .max(1.)
    }

    pub fn set_native_width(&mut self, width: f32, ctx: &mut ViewContext<Self>) {
        if let Some(native) = &mut self.native {
            let cell_width = Self::native_character_width(ctx);
            let width = width.max(1.);
            if native.width != width || native.cell_width != cell_width {
                native.width = width;
                native.cell_width = cell_width.max(1.);
                if let Some(selected) = self.selected_index {
                    self.list_state
                        .scroll_to(self.native_grid_layout().unwrap().position(selected).0);
                }
                ctx.notify();
            }
        }
    }

    pub fn native_grid_position_id(&self) -> String {
        format!("native_completion_grid_{}", self.handle.id())
    }

    pub fn native_text_position_id(&self, index: usize) -> String {
        format!("native_completion_text_{}_{index}", self.handle.id())
    }

    pub(crate) fn native_text_inset(&self) -> f32 {
        NATIVE_COMPLETION_BORDER_WIDTH
            + if self.native_confirmation().is_some() {
                CONFIRMATION_PADDING
            } else {
                NATIVE_COMPLETION_ROW_PADDING
            }
    }

    pub fn native_width(&self) -> Option<f32> {
        let native = self.native.as_ref()?;
        if let Some(info) = native.confirmation {
            return Some(
                (Self::native_confirmation_text(info).width() as f32 * native.cell_width
                    + 2. * (NATIVE_COMPLETION_BORDER_WIDTH + CONFIRMATION_PADDING))
                    .min(native.width),
            );
        }
        let layout = self.native_grid_layout()?;
        Some(layout.cell_width * layout.columns as f32 + 2. * NATIVE_COMPLETION_BORDER_WIDTH)
    }

    fn native_confirmation_text(info: NativeCompletionListInfo) -> String {
        format!(
            "zsh: do you wish to see all {} possibilities ({} lines)? [y/n]",
            info.matches, info.lines
        )
    }

    pub fn native_confirmation(&self) -> Option<NativeCompletionListInfo> {
        self.native.as_ref().and_then(|native| native.confirmation)
    }

    pub fn dismiss_native_confirmation(&mut self, ctx: &mut ViewContext<Self>) {
        if let Some(native) = &mut self.native {
            if native.confirmation.take().is_some() {
                ctx.notify();
            }
        }
    }

    pub fn native_grid_layout(&self) -> Option<NativeCompletionGridLayout> {
        let native = self.native.as_ref()?;
        let longest = self
            .items
            .iter()
            .map(|item| item.display.as_deref().unwrap_or(&item.text).width())
            .max()
            .unwrap_or(1);
        let available_width = (native.width - 2. * NATIVE_COMPLETION_BORDER_WIDTH).max(1.);
        let cell_width =
            (longest + 1) as f32 * native.cell_width + 2. * NATIVE_COMPLETION_ROW_PADDING;
        let mut layout = NativeCompletionGridLayout::new(
            self.items.len(),
            available_width,
            cell_width,
            native.rows_first,
        );
        if native.single_column {
            layout.columns = 1;
            layout.rows = self.items.len().max(1);
        }
        Some(layout)
    }

    pub fn navigate_native_grid(&mut self, dx: isize, dy: isize, ctx: &mut ViewContext<Self>) {
        if self.native_confirmation().is_some() {
            return;
        }
        if let Some(layout) = self.native_grid_layout() {
            let next = self.selected_index.map_or(0, |selected| {
                layout.neighbor(selected, dx, dy, self.items.len())
            });
            self.select(&SelectAction::Index(next), ctx);
        }
    }

    pub(super) fn render_native_completions(&self, ctx: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(ctx);
        let theme = appearance.theme();
        if let Some(info) = self.native_confirmation() {
            return Container::new(
                Text::new(
                    Self::native_confirmation_text(info),
                    appearance.monospace_font_family(),
                    appearance.monospace_font_size(),
                )
                .with_color(theme.main_text_color(theme.surface_2()).into())
                .finish(),
            )
            .with_uniform_padding(CONFIRMATION_PADDING)
            .finish();
        }
        let layout = self.native_grid_layout().unwrap();
        let handle = self.handle.clone();
        let list = UniformList::new(self.list_state.clone(), layout.rows, move |range, app| {
            let suggestions = handle.upgrade(app).unwrap();
            let suggestions = suggestions.as_ref(app);
            let appearance = Appearance::as_ref(app);
            let theme = appearance.theme();
            range
                .map(|row| {
                    let mut cells = Flex::row();
                    for column in 0..layout.columns {
                        let index = layout.index(row, column);
                        let Some(item) = suggestions.items.get(index) else {
                            cells.add_child(
                                ConstrainedBox::new(Empty::new().finish())
                                    .with_width(layout.cell_width)
                                    .finish(),
                            );
                            continue;
                        };
                        let selected = suggestions.selected_index == Some(index);
                        let background = if selected {
                            theme.accent()
                        } else {
                            theme.surface_2()
                        };
                        let cell = Hoverable::new(
                            suggestions.row_mouse_state_handles[index].clone(),
                            |_| {
                                Container::new(
                                    SavePosition::new(
                                        Text::new_inline(
                                            item.display.as_ref().unwrap_or(&item.text).clone(),
                                            appearance.monospace_font_family(),
                                            appearance.monospace_font_size(),
                                        )
                                        .with_style(
                                            Properties::default()
                                                .weight(appearance.monospace_font_weight()),
                                        )
                                        .with_color(theme.main_text_color(background).into())
                                        .finish(),
                                        &suggestions.native_text_position_id(index),
                                    )
                                    .finish(),
                                )
                                .with_padding_left(NATIVE_COMPLETION_ROW_PADDING)
                                .with_padding_right(NATIVE_COMPLETION_ROW_PADDING)
                                .with_padding_top(2.)
                                .with_padding_bottom(2.)
                                .with_background(background)
                                .finish()
                            },
                        )
                        .finish();
                        cells.add_child(
                            ConstrainedBox::new(
                                SavePosition::new(
                                    EventHandler::new(cell)
                                        .on_left_mouse_down(move |ctx, _, _| {
                                            ctx.dispatch_typed_action(
                                                InputSuggestionsAction::SelectAndConfirm(index),
                                            );
                                            DispatchEventResult::StopPropagation
                                        })
                                        .finish(),
                                    &Self::position_id_at_index(index),
                                )
                                .finish(),
                            )
                            .with_width(layout.cell_width)
                            .finish(),
                        );
                    }
                    cells.finish()
                })
                .collect::<Vec<_>>()
                .into_iter()
        })
        .notify_visible_items(self.visible_items_tx.clone());
        SavePosition::new(
            Scrollable::vertical(
                self.scroll_state.clone(),
                list.finish_scrollable(),
                SCROLLBAR_WIDTH,
                theme.nonactive_ui_detail().into(),
                theme.active_ui_detail().into(),
                theme.surface_2().into(),
            )
            .with_overlayed_scrollbar()
            .finish(),
            &self.native_grid_position_id(),
        )
        .finish()
    }
}

#[cfg(test)]
#[path = "native_tests.rs"]
mod tests;
