//! Cards share ordering, filtering and selection IDs with the compact list.
use super::clip_row::ClipRowModel;
use crate::assets::icon;
use crate::format::{format_relative_time, rgba_from_hex, truncate_preview_body};
use crate::image_util::resolve_image_file_path;
use crate::theme::{mono_font_family, ThemeTokens, CARD_RADIUS, ROW_HEIGHT, TOOL_RAIL_WIDTH};
use gpui::{div, prelude::*, px, App, Div, FontWeight, MouseButton, Window};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Presentation {
    #[default]
    Cards,
    List,
}

impl gpui::Global for Presentation {}

impl Presentation {
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }

    pub fn toggle(self, cx: &mut App) {
        cx.set_global(match self {
            Self::Cards => Self::List,
            Self::List => Self::Cards,
        });
        cx.refresh_windows();
    }
}

/// The card preview can be hidden for the session without changing list mode.
pub(crate) struct CardPreview(bool);

impl gpui::Global for CardPreview {}

impl CardPreview {
    pub fn enabled(cx: &App) -> bool {
        cx.try_global::<Self>().is_none_or(|state| state.0)
    }

    pub fn set(enabled: bool, cx: &mut App) {
        cx.set_global(Self(enabled));
        cx.refresh_windows();
    }
}

/// The scroll anchor and page step always count records, not pixels or grid lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    pub mode: Presentation,
    pub columns: usize,
    pub rail_width: f32,
    pub inspector_width: Option<f32>,
}

impl Geometry {
    pub fn new(mode: Presentation, window_width: f32, card_preview: bool) -> Self {
        let expanded = mode == Presentation::Cards && window_width >= 548.;
        let rail_width = if expanded { 132. } else { TOOL_RAIL_WIDTH };
        let available = window_width - rail_width;
        let inspector_width = match mode {
            Presentation::List => crate::theme::inspector_width(window_width),
            Presentation::Cards if expanded && card_preview => {
                Some((available * 0.36).clamp(224., 360.))
            }
            Presentation::Cards => None,
        };
        let width = available - inspector_width.unwrap_or_default();
        let columns = if mode == Presentation::List {
            1
        } else if inspector_width.is_some() {
            // Leave room for the outer padding, scrollbar and gaps in split mode.
            (((width - 19.) / 164.).floor() as usize).clamp(1, 4)
        } else if width >= 780. {
            4
        } else if width >= 574. {
            3
        } else if width >= 396. {
            2
        } else {
            1
        };
        Self {
            mode,
            columns,
            rail_width,
            inspector_width,
        }
    }

    pub fn capacity(self, height: f32) -> usize {
        let step = if self.mode == Presentation::Cards {
            120.
        } else {
            ROW_HEIGHT
        };
        ((height / step).floor() as usize).max(1) * self.columns
    }

    pub fn max_anchor(self, total: usize, capacity: usize) -> usize {
        total.saturating_sub(capacity).div_ceil(self.columns) * self.columns
    }

    /// Vertical navigation keeps the column, including when the final row is short.
    pub fn vertical_delta(self, index: usize, len: usize, delta: i32, has_more: bool) -> i32 {
        if len <= self.columns {
            return delta;
        }
        let column = index % self.columns;
        let last = self.line_start(len - 1);
        let target = if delta > 0 {
            if index >= last && !has_more {
                column
            } else if has_more {
                index + self.columns
            } else {
                (index + self.columns).min(len - 1)
            }
        } else if index < self.columns {
            (last + column).min(len - 1)
        } else {
            index - self.columns
        };
        target as i32 - index as i32
    }

    pub fn line_start(self, index: usize) -> usize {
        index - index % self.columns
    }
}

pub fn render_card(
    row: &ClipRowModel<'_>,
    index: usize,
    height: f32,
    selected: bool,
    zh: bool,
    theme: ThemeTokens,
) -> Div {
    let is_code = row.is_code();
    let name = match (row.clip_type, zh) {
        ("link", true) => "链接",
        ("link", false) => "Link",
        ("image", true) => "图片",
        ("image", false) => "Image",
        ("color", true) => "颜色",
        ("color", false) => "Color",
        (_, true) if is_code => "代码",
        (_, false) if is_code => "Code",
        (_, true) => "文本",
        (_, false) => "Text",
    };
    let fg = if selected {
        theme.accent_strong
    } else {
        theme.text_3
    };
    let header = div()
        .w_full()
        .h(px(16.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(11.))
        .text_color(fg)
        .child(icon(row.icon_name(), 13., fg))
        .child(name)
        .child(div().flex_1())
        .when(row.is_pinned, |el| {
            el.child(icon("pin", 12., theme.accent_strong))
        })
        .child(
            div()
                .min_w_0()
                .truncate()
                .child(format_relative_time(row.timestamp, zh)),
        );
    let body = div()
        .w_full()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden();
    let content = if row.clip_type == "image" {
        let fallback = if zh {
            "图片不可用"
        } else {
            "Image unavailable"
        };
        if let Some(path) = resolve_image_file_path(row.full_text) {
            body.bg(theme.surface_inset)
                .rounded(px(5.))
                .child(super::thumbnail::Thumbnail {
                    id: row.id.to_owned().into(),
                    path,
                    theme,
                    fallback,
                })
        } else {
            body.text_size(px(12.))
                .text_color(theme.text_3)
                .child(fallback)
        }
    } else if let Some(color) = (row.clip_type == "color")
        .then(|| rgba_from_hex(row.full_text))
        .flatten()
    {
        body.bg(color)
            .rounded(px(5.))
            .border_1()
            .border_color(theme.border_hairline)
    } else {
        let sample = truncate_preview_body(row.full_text, 240);
        let link = row.clip_type == "link";
        let show_title =
            !row.title.is_empty() && row.title != row.subtitle && !sample.starts_with(row.title);
        // Two 16px metadata rows, two 7px gaps and 20px padding/border.
        let lines = ((height - 66. - if show_title { 22. } else { 0. }) / 18.)
            .floor()
            .max(1.);
        body.gap(px(2.))
            .when(show_title, |el| {
                el.child(
                    div()
                        .w_full()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .flex_shrink_0()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_1)
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .child(truncate_preview_body(row.title, 85)),
                )
            })
            .child(
                div()
                    .w_full()
                    .h(px(lines * 18.))
                    .overflow_hidden()
                    .text_size(px(if is_code || link { 12. } else { 13. }))
                    .line_height(px(18.))
                    .text_color(if link {
                        theme.accent_strong
                    } else if show_title {
                        theme.text_2
                    } else {
                        theme.text_1
                    })
                    .when(is_code, |el| el.font_family(mono_font_family()))
                    .child(if is_code {
                        sample
                    } else {
                        sample
                            .lines()
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .take(6)
                            .collect::<Vec<_>>()
                            .join("\n")
                    }),
            )
    };
    let metric = if row.clip_type == "image" {
        truncate_preview_body(row.subtitle, 60)
    } else if row.clip_type == "color" && !row.title.is_empty() && row.title != row.full_text {
        format!(
            "{}  ·  {}",
            truncate_preview_body(row.title, 30),
            row.metric(zh)
        )
    } else {
        row.metric(zh)
    };
    div()
        .debug_selector(move || format!("clip-card-{index}"))
        .cursor_pointer()
        .w_full()
        .min_w_0()
        .h_full()
        .overflow_hidden()
        .rounded(px(CARD_RADIUS))
        .border_1()
        .border_color(if selected {
            theme.accent
        } else {
            theme.border_hairline
        })
        .bg(theme.surface)
        .hover(move |s| {
            s.border_color(if selected {
                theme.accent
            } else {
                theme.border_accent
            })
        })
        .flex()
        .flex_col()
        .gap(px(7.))
        .px(px(11.))
        .py(px(9.))
        .when(selected, |el| {
            el.relative().child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(CARD_RADIUS))
                    .bg(theme.accent_soft),
            )
        })
        .child(header)
        .child(content)
        .child(
            div()
                .w_full()
                .h(px(16.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_family(mono_font_family())
                        .text_size(px(11.))
                        .text_color(theme.text_3)
                        .child(metric),
                )
                .when(selected, |el| {
                    el.child(icon("check", 14., theme.accent_strong))
                }),
        )
}

/// A selected card has one stable action strip regardless of its position.
pub fn card_actions(
    width: f32,
    zh: bool,
    pinned: bool,
    offscreen_above: Option<bool>,
    theme: ThemeTokens,
    on_click: impl Fn(CardAction, &mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    use CardAction::*;
    let button = |id: &'static str, glyph, label: &'static str, action, show_label: bool| {
        let run = on_click.clone();
        let primary = action == Paste;
        let active = action == Pin && pinned;
        let fg = if primary {
            theme.on_accent_fill
        } else if active {
            theme.accent_strong
        } else {
            theme.text_2
        };
        div()
            .id(id)
            .debug_selector(move || id.into())
            .cursor_pointer()
            .flex_shrink_0()
            .h(px(31.))
            .px(px(if primary { 14. } else { 8. }))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .when(primary, |b| b.bg(theme.accent_fill))
            .when(active, |b| b.bg(theme.accent_soft_2))
            .hover(move |s| {
                s.bg(if primary {
                    theme.accent
                } else if action == Delete {
                    theme.danger_bg
                } else {
                    theme.surface_inset
                })
            })
            .tooltip(move |_, cx| cx.new(|_| crate::views::ToolTip(label, theme)).into())
            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                cx.stop_propagation();
                run(action, w, cx);
            })
            .child(icon(glyph, 15., fg))
            .when(show_label, |b| {
                b.child(div().text_size(px(12.5)).text_color(fg).child(label))
            })
    };
    let tr = |cn: &'static str, en: &'static str| if zh { cn } else { en };
    let bar = div()
        .w_full()
        .h(px(50.))
        .flex_shrink_0()
        .px(px(10.))
        .flex()
        .items_center()
        .gap(px(4.))
        .bg(theme.surface)
        .border_t_1()
        .border_color(theme.border_hairline);
    if let Some(above) = offscreen_above {
        return bar.justify_center().child(button(
            "card-reveal",
            if above { "chevron-up" } else { "chevron-down" },
            tr("返回选中的卡片", "Show selected card"),
            Reveal,
            true,
        ));
    }
    bar.child(button(
        "panel-send",
        "wifi",
        tr("发送", "Send"),
        Send,
        width >= 540.,
    ))
    .child(button(
        "panel-pin",
        "pin",
        if pinned {
            tr("取消置顶", "Unpin")
        } else {
            tr("置顶", "Pin")
        },
        Pin,
        width >= 540.,
    ))
    .child(button(
        "card-delete",
        "trash",
        tr("删除", "Delete"),
        Delete,
        false,
    ))
    .child(div().flex_1())
    .child(button(
        "card-view",
        "maximize",
        tr("预览", "Preview"),
        View,
        width >= 450.,
    ))
    .child(button("card-copy", "copy", tr("复制", "Copy"), Copy, true))
    .child(button(
        "card-paste",
        "corner-down-left",
        tr("粘贴", "Paste"),
        Paste,
        true,
    ))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CardAction {
    Reveal,
    Send,
    Pin,
    Delete,
    View,
    Copy,
    Paste,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_moves_wrap_by_column_and_reach_a_short_last_line() {
        let grid = Geometry::new(Presentation::Cards, 720., false);
        assert_eq!(grid.columns, 3);
        let at = |index, dir| index as i32 + grid.vertical_delta(index, 8, dir, false);
        assert_eq!(at(2, 1), 5);
        assert_eq!(at(5, 1), 7);
        assert_eq!(at(7, 1), 1);
        assert_eq!(at(2, -1), 7);
        assert_eq!(at(7, -1), 4);
        assert_eq!(grid.vertical_delta(7, 8, 1, true), 3);
        assert_eq!(grid.vertical_delta(1, 3, 1, false), 1);
    }

    #[test]
    fn final_page_reaches_last_item_without_losing_a_column() {
        for width in [420., 560., 720., 960.] {
            let grid = Geometry::new(Presentation::Cards, width, true);
            let capacity = grid.capacity(248.);
            assert_eq!(capacity, 2 * grid.columns);
            for len in 1..50 {
                let first = grid.max_anchor(len, capacity);
                assert_eq!(first, grid.line_start(first));
                assert!(first < len && first + capacity >= len);
                assert!(first == 0 || first + capacity - len < grid.columns);
            }
        }
    }
}
