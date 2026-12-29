pub mod lan_sync;
pub mod main_panel;
pub mod ocr;
pub mod release_notes;
pub mod settings;
pub mod update_dialog;
pub mod viewer;

use crate::{
    assets::BRAND_MARK,
    theme::{ThemeTokens, CONTROL_RADIUS},
};
use gpui::{div, prelude::*, px, Window};

pub(crate) fn brand_mark(size: f32) -> impl IntoElement {
    gpui::img(BRAND_MARK).size(px(size)).flex_shrink_0()
}

/// Narrow rails show just the symbol. Wider rails wrap the name at the word boundary.
pub(crate) fn brand_wordmark(theme: ThemeTokens) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_size(px(11.))
        .line_height(px(14.))
        .text_color(theme.text_1)
        .child("PasterTools")
        .child("ForDesktop")
}

pub(crate) struct ToolTip(pub &'static str, pub ThemeTokens);

impl Render for ToolTip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(9.))
            .py(px(5.))
            .rounded(px(CONTROL_RADIUS))
            .bg(self.1.text_1)
            .text_color(self.1.surface)
            .text_size(px(12.))
            .child(self.0)
    }
}
