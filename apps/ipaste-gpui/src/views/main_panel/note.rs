//! 历史条目和分类副本共用的单行备注编辑器。
use gpui::{div, prelude::*, px, rgba, App, Entity, FontWeight, Window};

use super::categories::button;
use crate::assets::icon;
use crate::text_input::TextInputWindow;
use crate::theme::ThemeTokens;

#[derive(Clone, Copy)]
pub(crate) enum NoteAction {
    Save,
    Cancel,
}

pub(crate) fn render_note_editor(
    input: Entity<TextInputWindow>,
    saved_copy: bool,
    busy: bool,
    error: Option<&str>,
    zh: bool,
    theme: ThemeTokens,
    on_action: impl Fn(NoteAction, &mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    let tr = |cn: &'static str, en: &'static str| if zh { cn } else { en };
    let title = if saved_copy {
        tr("分类条目备注", "Note for saved copy")
    } else {
        tr("历史记录备注", "Note for history item")
    };
    let form = div()
        .w_full()
        .max_w(px(418.))
        .p(px(18.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .rounded(px(12.))
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border_hairline)
        .text_color(theme.text_1)
        .text_size(px(13.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(icon("pencil", 16., theme.accent_strong))
                .child(title),
        )
        .child(
            div()
                .debug_selector(|| "note-input".into())
                .w_full()
                .h(px(38.))
                .rounded(px(7.))
                .border_1()
                .border_color(theme.border_accent)
                .bg(theme.surface_inset)
                .px(px(10.))
                .flex()
                .items_center()
                .overflow_hidden()
                .child(input),
        )
        .child(div().text_size(px(12.)).text_color(theme.text_2).child(tr(
            "最多 80 个字符，留空保存可清除备注。",
            "Up to 80 characters. Save a blank note to remove it.",
        )))
        .when_some(error, |form, message| {
            form.child(
                div()
                    .debug_selector(|| "note-error".into())
                    .text_color(theme.danger)
                    .child(message.to_owned()),
            )
        })
        .child(
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(8.))
                .when(!busy, |row| {
                    row.child(button(
                        "note-cancel",
                        tr("取消", "Cancel"),
                        false,
                        theme,
                        NoteAction::Cancel,
                        on_action.clone(),
                    ))
                })
                .child(button(
                    "note-save",
                    if busy {
                        tr("保存中…", "Saving…")
                    } else {
                        tr("保存", "Save")
                    },
                    true,
                    theme,
                    NoteAction::Save,
                    on_action,
                )),
        );
    div()
        .absolute()
        .inset_0()
        .occlude()
        .bg(rgba(0x0a1d2466))
        .px(px(18.))
        .flex()
        .items_center()
        .justify_center()
        .child(form)
}
