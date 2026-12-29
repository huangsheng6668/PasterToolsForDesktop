//! 左侧工具栏与独占一行的搜索框共享同一组面板操作。

use gpui::{div, prelude::*, px, App, Entity, FontWeight, IntoElement, MouseButton, Window};
use ipaste_core::model::PanelLayout;

use crate::assets::icon;
use crate::format::primary_mod_label;
use crate::text_input::TextInputWindow;
use crate::theme::{mono_font_family, ThemeTokens, CONTROL_RADIUS, TOOL_RAIL_WIDTH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchBarAction {
    ClearSearch,
    ToggleCapture,
    ToggleAppendCopy,
    ToggleTheme,
    ToggleLayout,
    TogglePresentation,
    TogglePreview,
    OpenLanSync,
    OpenUpdates,
    OpenSettings,
}

pub struct SearchBarState {
    pub input: Entity<TextInputWindow>,
    pub has_query: bool,
    pub is_focused: bool,
    pub is_append_copy: bool,
    pub is_listening: bool,
    pub loading: bool,
    pub layout: PanelLayout,
    pub cards: bool,
    pub preview_enabled: bool,
    pub rail_width: f32,
    pub zh: bool,
}

use crate::views::{brand_mark, ToolTip};

pub fn render_search_bar(
    state: SearchBarState,
    filters: Option<gpui::AnyElement>,
    theme: ThemeTokens,
    on_action: impl Fn(SearchBarAction, &mut Window, &mut App) + Clone + 'static,
) -> (impl IntoElement, impl IntoElement) {
    use SearchBarAction::*;
    let tr = |cn: &'static str, en: &'static str| if state.zh { cn } else { en };
    let expanded = state.rail_width > TOOL_RAIL_WIDTH;
    let nav = ThemeTokens::dark();
    let tool = |name: &'static str, tip, label: &'static str, active: bool, action| {
        let click = on_action.clone();
        let labeled = expanded && !label.is_empty();
        let fg = if active {
            nav.accent_strong
        } else {
            nav.text_2
        };
        div()
            .id(name)
            .debug_selector(move || format!("panel-tool-{name}"))
            .size(px(34.))
            .rounded(px(6.))
            .cursor_pointer()
            .flex()
            .flex_shrink_0()
            .items_center()
            .when(labeled, |el| el.w_full().px(px(8.)).gap(px(7.)))
            .when(!labeled, |el| el.justify_center())
            .when(active, |el| el.bg(nav.accent_soft_2))
            .hover(move |s| {
                s.bg(if active {
                    nav.accent_soft_2
                } else {
                    nav.surface_hover
                })
            })
            .tooltip(move |_, cx| cx.new(|_| ToolTip(tip, theme)).into())
            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                cx.stop_propagation();
                click(action, w, cx);
            })
            .child(icon(name, if labeled { 15. } else { 17. }, fg))
            .when(labeled, |el| {
                el.child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(fg)
                        .text_size(px(12.))
                        .child(label),
                )
            })
    };
    let wide = state.layout == PanelLayout::Side;
    let divider = || {
        div()
            .my(px(6.))
            .h(px(1.))
            .flex_shrink_0()
            .w_full()
            .bg(nav.border_strong)
    };
    let rail = div()
        .debug_selector(|| "panel-tools".into())
        .w(px(state.rail_width))
        .h_full()
        .flex_shrink_0()
        .py(px(12.))
        .px(px(8.))
        .border_r_1()
        .border_color(nav.border_hairline)
        .bg(if theme.is_dark {
            nav.surface_inset
        } else {
            theme.text_1
        })
        .flex()
        .flex_col()
        .items_center()
        .gap(px(if expanded { 4. } else { 6. }))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(px(7.))
                .h(px(40.))
                .when(expanded, |b| b.pl(px(4.)))
                .when(!expanded, |b| b.justify_center())
                .child(brand_mark(32.))
                .when(expanded, |b| b.child(crate::views::brand_wordmark(nav))),
        )
        .child(divider())
        .when_some(filters, |rail, filters| {
            rail.child(filters).child(divider())
        })
        .child(tool(
            if state.cards { "list" } else { "grid" },
            match (state.cards, cfg!(target_os = "macos")) {
                (true, true) => tr("切换到列表  ⌘B", "Show list  ⌘B"),
                (false, true) => tr("切换到卡片  ⌘B", "Show cards  ⌘B"),
                (true, false) => tr("切换到列表  Ctrl+B", "Show list  Ctrl+B"),
                (false, false) => tr("切换到卡片  Ctrl+B", "Show cards  Ctrl+B"),
            },
            tr("列表视图", "List view"),
            false,
            TogglePresentation,
        ))
        .when(expanded, |rail| {
            rail.child(tool(
                "panel-right",
                if cfg!(target_os = "macos") {
                    tr("切换预览窗格  ⌘I", "Toggle preview  ⌘I")
                } else {
                    tr("切换预览窗格  Ctrl+I", "Toggle preview  Ctrl+I")
                },
                tr("预览窗格", "Preview"),
                state.preview_enabled,
                TogglePreview,
            ))
        })
        .child(tool(
            "columns",
            if wide {
                tr("切换到紧凑布局", "Use compact layout")
            } else {
                tr("切换到宽屏布局", "Use wide layout")
            },
            if wide {
                tr("紧凑窗口", "Compact")
            } else {
                tr("宽屏窗口", "Expand")
            },
            false,
            ToggleLayout,
        ))
        .when(state.is_listening, |rail| {
            rail.child(tool(
                "clipboard-plus",
                if state.is_append_copy {
                    tr("停止追加复制", "Stop appending")
                } else {
                    tr("追加复制", "Append copies")
                },
                tr("追加复制", "Append"),
                state.is_append_copy,
                ToggleAppendCopy,
            ))
        })
        .child(tool(
            "wifi",
            tr("设备同步", "Device sync"),
            tr("设备同步", "Devices"),
            false,
            OpenLanSync,
        ))
        .child(div().flex_1())
        .child(divider())
        .child(
            div()
                .flex()
                .gap(px(4.))
                .when(!expanded, |el| el.flex_col())
                .child(tool(
                    if theme.is_dark { "sun" } else { "moon" },
                    if theme.is_dark {
                        tr("切换到浅色", "Switch to light")
                    } else {
                        tr("切换到深色", "Switch to dark")
                    },
                    "",
                    false,
                    ToggleTheme,
                ))
                .child(tool(
                    "download",
                    tr("检查更新", "Check for updates"),
                    "",
                    false,
                    OpenUpdates,
                ))
                .child(tool(
                    "settings",
                    tr("设置", "Settings"),
                    "",
                    false,
                    OpenSettings,
                )),
        );

    let on_clear = on_action.clone();
    let search = div()
        .w_full()
        .px(px(14.))
        .pt(px(12.))
        .pb(px(10.))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .debug_selector(|| "panel-search".into())
                .flex_1()
                .min_w_0()
                .h(px(36.))
                .px(px(10.))
                .rounded(px(8.))
                .border_1()
                .border_color(if state.is_focused {
                    theme.accent
                } else {
                    theme.border_hairline
                })
                .bg(if state.is_focused {
                    theme.surface
                } else {
                    theme.bg_app
                })
                .flex()
                .items_center()
                .gap(px(8.))
                .child(icon(
                    if state.loading {
                        "refresh-cw"
                    } else {
                        "search"
                    },
                    16.,
                    if state.is_focused {
                        theme.accent
                    } else {
                        theme.text_3
                    },
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .child(state.input),
                )
                .when(state.has_query, |el| {
                    el.child(
                        div()
                            .size(px(20.))
                            .rounded_full()
                            .cursor_pointer()
                            .bg(theme.surface_hover)
                            .hover(|s| s.bg(theme.border_hairline))
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                on_clear(ClearSearch, window, cx);
                            })
                            .child(icon("x", 12., theme.text_2)),
                    )
                })
                .when(!state.has_query && !state.is_focused, |el| {
                    el.child(
                        div()
                            .font_family(mono_font_family())
                            .text_size(px(11.))
                            .text_color(theme.text_3)
                            .flex_shrink_0()
                            .child(format!("{}+F", primary_mod_label())),
                    )
                }),
        )
        .child(
            div()
                .debug_selector(|| "panel-capture".into())
                .h(px(30.))
                .px(px(8.))
                .rounded(px(CONTROL_RADIUS))
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if state.is_listening {
                    theme.text_2
                } else {
                    theme.danger
                })
                .when(!state.is_listening, |el| el.bg(theme.danger_bg))
                .hover(|s| s.bg(theme.surface_hover))
                .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                    cx.stop_propagation();
                    on_action(ToggleCapture, w, cx);
                })
                .child(div().size(px(7.)).rounded_full().bg(if state.is_listening {
                    theme.accent
                } else {
                    theme.danger
                }))
                .child(if state.is_listening {
                    tr("暂停捕获", "Pause")
                } else {
                    tr("恢复捕获", "Resume")
                }),
        );
    (rail, search)
}
