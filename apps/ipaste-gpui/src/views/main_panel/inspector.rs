//! 卡片视图复用底部操作条，列表视图在预览窗格内提供独立操作。

use gpui::{
    div, img, prelude::*, px, App, FontWeight, IntoElement, MouseButton, ObjectFit, Window,
};

use crate::assets::icon;
use crate::format::{
    color_hex_string, color_hsl_string, color_rgb_string, extract_hostname, format_relative_time,
    parse_hex_color, rgba_from_hex, truncate_preview_body,
};
use crate::image_util::resolve_image_file_path;
use crate::theme::{mono_font_family, ThemeTokens, CARD_RADIUS, CONTROL_RADIUS};
use crate::views::main_panel::clip_row::ClipRowModel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorAction {
    Copy,
    OpenViewer,
    Collapse,
    Delete,
    Paste,
}

pub fn render_inspector(
    selected: Option<&ClipRowModel<'_>>,
    width_px: f32,
    cards: bool,
    zh: bool,
    theme: ThemeTokens,
    on_action: impl Fn(InspectorAction, &mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    let Some(item) = selected else {
        return div()
            .w(px(width_px))
            .h_full()
            .flex_shrink_0()
            .border_l_1()
            .border_color(theme.border_hairline)
            .bg(theme.surface)
            .px(px(16.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .child(
                div()
                    .size(px(40.))
                    .rounded(px(CARD_RADIUS))
                    .bg(theme.surface_inset)
                    .border_1()
                    .border_color(theme.border_hairline)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon("clipboard", 18.0, theme.text_3)),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_3)
                    .child(if zh {
                        "选中条目以预览详情"
                    } else {
                        "Select an item to inspect"
                    }),
            );
    };

    let on_copy = on_action.clone();
    let on_viewer = on_action.clone();
    let on_viewer_body = on_action.clone();
    let on_trailing = on_action.clone();
    let on_paste = on_action;

    let type_label = match (item.clip_type, zh) {
        ("image", true) => "图片",
        ("image", false) => "Image",
        ("link", true) => "链接",
        ("link", false) => "Link",
        ("color", true) => "颜色",
        ("color", false) => "Color",
        (_, true) if item.is_code() => "代码片段",
        (_, false) if item.is_code() => "Code",
        (_, true) => "纯文本",
        (_, false) => "Plain text",
    };
    let header = div()
        .w_full()
        .h(px(crate::theme::PANE_HEADER_HEIGHT))
        .flex_shrink_0()
        .px(px(12.))
        .border_b_1()
        .border_color(theme.border_hairline)
        .flex()
        .items_center()
        .gap(px(6.))
        .child(icon(item.icon_name(), 15., theme.accent_strong))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_1)
                .child(if cards {
                    if zh {
                        format!("预览 · {type_label}")
                    } else {
                        format!("Preview · {type_label}")
                    }
                } else {
                    type_label.to_owned()
                }),
        )
        .when(!cards, |el| {
            el.child(inspector_icon_btn(
                "maximize",
                if zh { "展开预览" } else { "Open viewer" },
                theme,
                move |w, cx| {
                    on_viewer(InspectorAction::OpenViewer, w, cx);
                },
            ))
        })
        .child(inspector_icon_btn(
            if cards { "x" } else { "trash" },
            match (cards, zh) {
                (true, true) => "收起预览窗格",
                (true, false) => "Hide preview",
                (false, true) => "删除",
                (false, false) => "Delete",
            },
            theme,
            move |w, cx| {
                on_trailing(
                    if cards {
                        InspectorAction::Collapse
                    } else {
                        InspectorAction::Delete
                    },
                    w,
                    cx,
                );
            },
        ));

    let body = render_inspector_body(item, zh, theme, move |w, cx| {
        on_viewer_body(InspectorAction::OpenViewer, w, cx);
    });

    let stats_val = if item.clip_type == "color" {
        String::new()
    } else if item.clip_type == "image" && !item.subtitle.trim().is_empty() {
        item.subtitle.to_owned()
    } else {
        item.metric(zh)
    };
    let time_val = format_relative_time(item.timestamp, zh);

    let footer = div()
        .w_full()
        .flex_shrink_0()
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .text_size(px(11.))
                .text_color(theme.text_3)
                .child(div().flex_1().min_w_0().truncate().child(stats_val))
                .child(div().flex_shrink_0().child(time_val)),
        )
        .when(!cards, |el| {
            el.child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .debug_selector(|| "inspector-copy".into())
                            .flex_1()
                            .h(px(33.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(6.))
                            .rounded(px(CONTROL_RADIUS))
                            .border_1()
                            .border_color(theme.border_strong)
                            .bg(theme.surface)
                            .hover(|s| s.bg(theme.surface_hover))
                            .cursor_pointer()
                            .text_size(px(12.5))
                            .text_color(theme.text_1)
                            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                                cx.stop_propagation();
                                on_copy(InspectorAction::Copy, w, cx);
                            })
                            .child(icon("copy", 14., theme.text_2))
                            .child(if zh { "复制" } else { "Copy" }),
                    )
                    .child(
                        div()
                            .debug_selector(|| "inspector-paste".into())
                            .flex_1()
                            .h(px(33.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(6.))
                            .rounded(px(CONTROL_RADIUS))
                            .bg(theme.accent_fill)
                            .hover(|s| s.bg(theme.accent))
                            .cursor_pointer()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.on_accent_fill)
                            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                                cx.stop_propagation();
                                on_paste(InspectorAction::Paste, w, cx);
                            })
                            .child(icon("corner-down-left", 14., theme.on_accent_fill))
                            .child(if zh { "粘贴" } else { "Paste" }),
                    ),
            )
        });

    div()
        .debug_selector(|| "panel-inspector".into())
        .w(px(width_px))
        .h_full()
        .flex_shrink_0()
        .border_l_1()
        .border_color(theme.border_hairline)
        .bg(if cards { theme.surface } else { theme.bg_app })
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(header)
        .child(body)
        .child(footer)
}

fn render_inspector_body(
    item: &ClipRowModel<'_>,
    zh: bool,
    theme: ThemeTokens,
    on_open_viewer: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let mut wrap = div()
        .flex_1()
        .w_full()
        .min_h(px(0.))
        .px(px(14.))
        .pt(px(14.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .overflow_hidden()
        .when(
            !item.title.is_empty()
                && !item.full_text.starts_with(item.title)
                && item.clip_type != "image",
            |body| {
                body.child(
                    div()
                        .w_full()
                        .truncate()
                        .flex_shrink_0()
                        .text_size(px(15.))
                        .line_height(px(21.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_1)
                        .child(item.title.to_owned()),
                )
            },
        );

    if item.clip_type == "color" {
        if let Some((r, g, b)) = parse_hex_color(item.full_text) {
            let swatch_color = rgba_from_hex(item.full_text).unwrap_or(theme.accent);
            let hex_str = color_hex_string(r, g, b);
            let rgb_str = color_rgb_string(r, g, b);
            let hsl_str = color_hsl_string(r, g, b);
            wrap = wrap
                .child(
                    div()
                        .w_full()
                        .flex_1()
                        .min_h(px(24.))
                        .max_h(px(148.))
                        .rounded(px(CARD_RADIUS))
                        .bg(swatch_color)
                        .border_1()
                        .border_color(theme.border_hairline),
                )
                .child(
                    div()
                        .w_full()
                        .rounded(px(CONTROL_RADIUS))
                        .border_1()
                        .border_color(theme.border_hairline)
                        .bg(theme.surface)
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(color_matrix_row("HEX", &hex_str, true, theme))
                        .child(color_matrix_row("RGB", &rgb_str, true, theme))
                        .child(color_matrix_row("HSL", &hsl_str, false, theme)),
                );
            return wrap;
        }
    }

    if item.clip_type == "link" {
        let host = extract_hostname(item.full_text);
        wrap = wrap.child(
            div()
                .w_full()
                .rounded(px(CONTROL_RADIUS))
                .border_1()
                .border_color(theme.border_hairline)
                .bg(theme.surface_code)
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(
                    div()
                        .w_full()
                        .px(px(10.))
                        .py(px(8.))
                        .border_b_1()
                        .border_color(theme.border_hairline)
                        .bg(theme.surface_inset)
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(icon("globe", 13.0, theme.accent_strong))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text_1)
                                .child(host),
                        ),
                )
                .child(
                    div()
                        .p(px(10.))
                        .font_family(mono_font_family())
                        .text_size(px(11.5))
                        .line_height(px(17.))
                        .text_color(theme.accent_strong)
                        .child(truncate_preview_body(item.full_text, 400)),
                ),
        );
        return wrap;
    }

    if item.clip_type == "image" {
        let image_path = resolve_image_file_path(item.full_text);
        let fallback_path_text = item.full_text.to_owned();
        let stage_bg = theme.surface_code;
        let preview_stage = if let Some(path) = image_path {
            let fallback_text_color = theme.text_3;
            let fallback_icon_color = theme.text_3;
            let fallback_msg = if zh {
                "图片文件不存在或无法解码"
            } else {
                "Image file missing or unreadable"
            };
            // 缓存只跟随当前图片，切换选中项或隐藏预览时由 GPUI 回收旧纹理。
            div()
                .image_cache(gpui::retain_all(std::sync::Arc::<std::path::Path>::from(
                    path.as_path(),
                )))
                .relative()
                .flex_1()
                .w_full()
                .min_h(px(0.))
                .overflow_hidden()
                .bg(stage_bg)
                .p(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    img(path)
                        .size_full()
                        .object_fit(ObjectFit::Contain)
                        .with_fallback(move || {
                            div()
                                .size_full()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(6.))
                                .p(px(12.))
                                .child(icon("image", 24.0, fallback_icon_color))
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(fallback_text_color)
                                        .child(fallback_msg),
                                )
                                .child(
                                    div()
                                        .max_w_full()
                                        .truncate()
                                        .font_family(mono_font_family())
                                        .text_size(px(10.5))
                                        .text_color(fallback_text_color)
                                        .child(fallback_path_text.clone()),
                                )
                                .into_any_element()
                        }),
                )
                .into_any_element()
        } else {
            div()
                .flex_1()
                .w_full()
                .min_h(px(0.))
                .p(px(16.))
                .bg(stage_bg)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .child(icon("image", 24.0, theme.text_3))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_2)
                        .child(if zh {
                            "缺少图片文件路径"
                        } else {
                            "Missing image file path"
                        }),
                )
                .into_any_element()
        };

        let dim_label = if !item.subtitle.trim().is_empty() {
            item.subtitle.to_owned()
        } else if zh {
            "图片".to_string()
        } else {
            "Image".to_string()
        };

        wrap = wrap.child(
            div()
                .flex_1()
                .w_full()
                .min_h(px(0.))
                .rounded(px(CONTROL_RADIUS))
                .border_1()
                .border_color(theme.border_hairline)
                .bg(theme.surface_code)
                .overflow_hidden()
                .cursor_pointer()
                .hover(|s| s.border_color(theme.border_accent))
                .flex()
                .flex_col()
                .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                    cx.stop_propagation();
                    on_open_viewer(window, cx);
                })
                .child(preview_stage)
                .child(
                    div()
                        .w_full()
                        .h(px(28.))
                        .flex_shrink_0()
                        .px(px(10.))
                        .border_t_1()
                        .border_color(theme.border_hairline)
                        .bg(theme.surface_inset)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(6.))
                        .child(
                            div()
                                .truncate()
                                .font_family(mono_font_family())
                                .text_size(px(10.5))
                                .text_color(theme.text_2)
                                .child(dim_label),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(10.5))
                                .text_color(theme.accent_strong)
                                .child(if zh {
                                    "点击或 Space 放大"
                                } else {
                                    "Click or Space"
                                }),
                        ),
                ),
        );
        return wrap;
    }

    let code = item.is_code();
    wrap.child(
        div()
            .id(gpui::SharedString::from(format!(
                "preview-text-{}",
                item.id
            )))
            .flex_1()
            .w_full()
            .min_h_0()
            .text_size(px(if code { 12. } else { 13.5 }))
            .line_height(px(21.))
            .text_color(theme.text_1)
            .when(code, |el| {
                el.font_family(mono_font_family())
                    .bg(theme.surface_code)
                    .rounded(px(CONTROL_RADIUS))
                    .p(px(10.))
            })
            .overflow_y_scroll()
            .overflow_x_hidden()
            .child(truncate_preview_body(item.full_text, 640)),
    )
}

fn inspector_icon_btn(
    icon_name: &'static str,
    label: &'static str,
    theme: ThemeTokens,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(icon_name)
        .debug_selector(move || format!("inspector-{icon_name}"))
        .size(px(26.))
        .rounded(px(CONTROL_RADIUS))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .hover(move |s| {
            s.bg(if icon_name == "trash" {
                theme.danger_bg
            } else {
                theme.surface
            })
        })
        .tooltip(move |_, cx| cx.new(|_| crate::views::ToolTip(label, theme)).into())
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        })
        .child(icon(icon_name, 14., theme.text_2))
}

fn color_matrix_row(
    label: &'static str,
    value: &str,
    with_border: bool,
    theme: ThemeTokens,
) -> impl IntoElement {
    div()
        .w_full()
        .px(px(10.))
        .py(px(7.))
        .when(with_border, |el| {
            el.border_b_1().border_color(theme.border_hairline)
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .font_family(mono_font_family())
                .text_size(px(10.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_3)
                .child(label),
        )
        .child(
            div()
                .font_family(mono_font_family())
                .text_size(px(11.5))
                .text_color(theme.text_1)
                .child(value.to_string()),
        )
}
