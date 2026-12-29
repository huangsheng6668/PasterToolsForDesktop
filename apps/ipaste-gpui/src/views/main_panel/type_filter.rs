//! 列表内的类型筛选。窄列优先保留标签，不压缩点击区域。

use crate::format::{format_count_badge, primary_mod_label};
use crate::i18n::PrimaryUiStrings;
use crate::search::TypeFilter;
use crate::theme::{mono_font_family, ThemeTokens, PANE_HEADER_HEIGHT};
use gpui::{div, prelude::*, px, App, FontWeight, IntoElement, MouseButton, Window};

pub struct TypeFilterCounts {
    pub all: usize,
    pub text: usize,
    pub image: usize,
}

pub fn render_type_filter(
    active: TypeFilter,
    width: f32,
    counts: TypeFilterCounts,
    strings: PrimaryUiStrings,
    theme: ThemeTokens,
    vertical: bool,
    on_select_filter: impl Fn(TypeFilter, &mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    let filters = [
        (TypeFilter::All, strings.filter_all, counts.all),
        (TypeFilter::Text, strings.filter_text, counts.text),
        (TypeFilter::Image, strings.filter_image, counts.image),
    ];
    if vertical {
        return div()
            .debug_selector(|| "panel-filters".into())
            .w_full()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(4.))
            .children(
                filters
                    .into_iter()
                    .enumerate()
                    .map(|(i, (kind, label, count))| {
                        let click = on_select_filter.clone();
                        let selected = active == kind;
                        let color = if selected {
                            theme.accent_strong
                        } else {
                            theme.text_2
                        };
                        div()
                            .debug_selector(move || format!("filter-{i}"))
                            .h(px(34.))
                            .w_full()
                            .px(px(8.))
                            .rounded(px(6.))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .when(selected, |s| s.bg(theme.accent_soft_2))
                            .when(!selected, |s| s.hover(|s| s.bg(theme.surface_hover)))
                            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                                cx.stop_propagation();
                                click(kind, w, cx);
                            })
                            .child(crate::assets::icon(
                                ["layers", "type", "image"][i],
                                15.,
                                color,
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(color)
                                    .text_size(px(12.5))
                                    .child(label),
                            )
                            .child(
                                div()
                                    .font_family(mono_font_family())
                                    .text_size(px(11.))
                                    .text_color(color)
                                    .child(format_count_badge(count)),
                            )
                    }),
            );
    }
    div()
        .debug_selector(|| "panel-filters".into())
        .w_full()
        .h(px(PANE_HEADER_HEIGHT))
        .flex_shrink_0()
        .px(px(12.))
        .flex()
        .items_center()
        .gap(px(12.))
        .border_b_1()
        .border_color(theme.border_hairline)
        .children(
            filters
                .into_iter()
                .enumerate()
                .map(|(i, (kind, label, count))| {
                    let on_click = on_select_filter.clone();
                    let selected = active == kind;
                    div()
                        .debug_selector(move || format!("filter-{i}"))
                        .h_full()
                        .min_w_0()
                        .px(px(3.))
                        .cursor_pointer()
                        .border_b_2()
                        .border_color(if selected {
                            theme.accent
                        } else {
                            gpui::rgba(0x00000000)
                        })
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .text_color(if selected {
                            theme.accent_strong
                        } else {
                            theme.text_2
                        })
                        .text_size(px(12.5))
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .hover(|s| s.bg(theme.surface_hover))
                        .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                            cx.stop_propagation();
                            on_click(kind, w, cx);
                        })
                        .child(div().min_w_0().truncate().child(label))
                        .when(width >= 296. || selected, |el| {
                            el.child(
                                div()
                                    .flex_shrink_0()
                                    .font_family(mono_font_family())
                                    .text_size(px(11.))
                                    .text_color(if selected {
                                        theme.accent_strong
                                    } else {
                                        theme.text_3
                                    })
                                    .child(format_count_badge(count)),
                            )
                        })
                }),
        )
        .when(width >= 352., |el| {
            el.child(div().flex_1()).child(
                div()
                    .flex_shrink_0()
                    .font_family(mono_font_family())
                    .text_size(px(11.))
                    .text_color(theme.text_3)
                    .child(format!("{}+G", primary_mod_label())),
            )
        })
}
