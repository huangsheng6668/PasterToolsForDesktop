//! 历史与分类导航。固定历史与管理入口，中间分类可独立滚动。

use gpui::{
    div, prelude::*, px, transparent_black, App, FontWeight, IntoElement, MouseButton, Rgba, Window,
};
use ipaste_core::model::Category;

use super::categories::{button, CategoryAction};
use crate::assets::icon;
use crate::format::{format_count_badge, rgba_from_hex};
use crate::i18n::PrimaryUiStrings;
use crate::main_panel_state::PanelCollection;
use crate::theme::{mono_font_family, ThemeTokens};

pub(crate) struct CategoryRail<'a> {
    pub categories: &'a [Category],
    pub active: &'a PanelCollection,
    pub source: Option<PanelCollection>,
    pub history_count: usize,
    pub category_totals: &'a std::collections::HashMap<String, usize>,
    pub scroll: &'a gpui::ScrollHandle,
    pub zh: bool,
    pub compact: bool,
}

pub(crate) fn render_category_rail(
    rail: CategoryRail<'_>,
    strings: PrimaryUiStrings,
    theme: ThemeTokens,
    on_action: impl Fn(CategoryAction, &mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    let history_active = matches!(rail.active, PanelCollection::History);
    let on_history = on_action.clone();
    let zh = rail.zh;
    let remove = matches!(rail.source, Some(PanelCollection::Category { .. }));
    let action_button =
        |selector: &'static str, label: &'static str, glyph, primary, action: CategoryAction| {
            let click = on_action.clone();
            if !rail.compact {
                return button(selector, label, primary, theme, action, click).into_any_element();
            }
            div()
                .id(selector)
                .debug_selector(move || selector.into())
                .size(px(26.))
                .flex_shrink_0()
                .rounded(px(6.))
                .cursor_pointer()
                .bg(if primary {
                    theme.accent_soft
                } else {
                    theme.surface_inset
                })
                .hover(|s| s.bg(theme.surface_hover))
                .flex()
                .items_center()
                .justify_center()
                .tooltip(move |_, cx| cx.new(|_| crate::views::ToolTip(label, theme)).into())
                .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                    cx.stop_propagation();
                    click(action.clone(), w, cx);
                })
                .child(icon(
                    glyph,
                    14.,
                    if primary {
                        theme.accent_strong
                    } else {
                        theme.text_2
                    },
                ))
                .into_any_element()
        };
    let selected = rail
        .categories
        .iter()
        .position(|cat| matches!(rail.active, PanelCollection::Category { id } if id == &cat.id));
    div()
        .w_full()
        .px(px(14.))
        .pb(px(10.))
        .flex()
        .items_center()
        .gap(px(5.))
        .overflow_hidden()
        .when_some(selected, |el, index| {
            // GPUI 在更新滚动区边界前处理 scroll_to_item。缩放或操作按钮出现时，
            // 用新边界再定位一次，避免选中分类的数字被右侧按钮裁掉。
            let scroll = rail.scroll.clone();
            let previous_bounds = scroll.bounds();
            el.on_children_prepainted(move |_, window, _| {
                if scroll.bounds() != previous_bounds {
                    scroll.scroll_to_item(index);
                    window.request_animation_frame();
                }
            })
        })
        .child(collection_pill(
            strings.tab_history,
            None,
            rail.history_count,
            history_active,
            theme,
            move |window, cx| on_history(CategoryAction::Select(None), window, cx),
        ))
        .child(
            div()
                .id("category-tabs")
                .flex_1()
                .min_w_0()
                .flex()
                .gap(px(5.))
                .overflow_x_scroll()
                .track_scroll(rail.scroll)
                .children(rail.categories.iter().enumerate().map(|(idx, cat)| {
                    let on_tab = on_action.clone();
                    let id = cat.id.clone();
                    collection_pill(
                        cat.name.clone(),
                        Some(rgba_from_hex(&cat.color).unwrap_or(theme.accent)),
                        rail.category_totals
                            .get(&cat.id)
                            .copied()
                            .unwrap_or_default(),
                        selected == Some(idx),
                        theme,
                        move |window, cx| {
                            on_tab(CategoryAction::Select(Some(id.clone())), window, cx)
                        },
                    )
                })),
        )
        .when(rail.source.is_some(), |el| {
            let el = el.child(button(
                "clip-note",
                if zh { "备注" } else { "Note" },
                false,
                theme,
                CategoryAction::EditNote,
                on_action.clone(),
            ));
            if remove {
                el.child(action_button(
                    "category-remove",
                    if zh { "移出分类" } else { "Remove" },
                    "x",
                    false,
                    CategoryAction::Remove,
                ))
            } else {
                el.child(action_button(
                    "category-save",
                    if zh { "存入分类" } else { "Save to…" },
                    "save",
                    true,
                    CategoryAction::Save,
                ))
            }
        })
        .child(action_button(
            "category-manage",
            if zh { "管理分类" } else { "Categories" },
            "sliders",
            false,
            CategoryAction::Manage,
        ))
}

fn collection_pill(
    label: impl IntoElement,
    dot_color: Option<Rgba>,
    count: usize,
    active: bool,
    theme: ThemeTokens,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let fg = if active {
        theme.accent_strong
    } else {
        theme.text_2
    };
    let mut el = div()
        .when(dot_color.is_some(), |el| {
            el.min_w_0()
                .max_w_full()
                .when(active, |el| el.debug_selector(|| "category-active".into()))
        })
        .h(px(26.))
        .px(px(9.))
        .rounded(px(6.))
        .cursor_pointer()
        .border_1()
        .flex()
        .items_center()
        .gap(px(5.))
        .flex_shrink_0()
        .text_size(px(12.))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(fg);

    if active {
        el = el.bg(theme.accent_soft_2).border_color(transparent_black());
    } else {
        el = el
            .border_color(transparent_black())
            .hover(|s| s.bg(theme.surface_hover).text_color(theme.text_1));
    }

    el = match dot_color {
        Some(color) => el.child(div().size(px(7.)).rounded_full().bg(color).flex_shrink_0()),
        None => el.child(icon("clock", 12.0, fg)),
    };
    el.on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
        cx.stop_propagation();
        on_click(window, cx);
    })
    .child(div().min_w_0().max_w(px(110.)).truncate().child(label))
    .when(count > 0, |pill| {
        pill.child(
            div()
                .flex_shrink_0()
                .when(active && dot_color.is_some(), |el| {
                    el.debug_selector(|| "category-active-count".into())
                })
                .px(px(4.))
                .py(px(1.))
                .rounded(px(4.))
                .bg(if active {
                    theme.surface
                } else {
                    theme.surface_inset
                })
                .font_family(mono_font_family())
                .text_size(px(10.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if active {
                    theme.accent_strong
                } else {
                    theme.text_3
                })
                .child(format_count_badge(count)),
        )
    })
}
