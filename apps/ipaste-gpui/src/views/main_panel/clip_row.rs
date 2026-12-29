//! 固定行高的剪贴板记录。窄窗口将粘贴操作保留在选中行内。

use gpui::{div, prelude::*, px, App, Div, FontWeight, IntoElement, MouseButton, Window};

use crate::assets::icon;
use crate::format::{clip_metric_text, format_relative_time, is_code_snippet, rgba_from_hex};
use crate::theme::{mono_font_family, ThemeTokens, ROW_HEIGHT, SPINE_WIDTH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TextStats {
    pub chars: usize,
    lines: usize,
    pub code: bool,
}

struct Entry {
    hash: String,
    kind: String,
    bytes: usize,
    stats: TextStats,
}

// Scoped to one window. Cache only numeric facts and bounded identifiers,
// never bodies, preview strings or localized labels.
#[derive(Default)]
pub(crate) struct RowStatsCache(std::collections::VecDeque<Entry>);

impl RowStatsCache {
    const LIMIT: usize = 128;

    pub fn analyze(&mut self, kind: &str, hash: &str, body: &str) -> Option<TextStats> {
        if matches!(kind, "image" | "color" | "link") {
            return None;
        }
        let cacheable = body.len() >= 4096 && (1..=128).contains(&hash.len()) && kind.len() <= 32;
        if cacheable {
            if let Some(hit) = self
                .0
                .iter()
                .find(|entry| entry.bytes == body.len() && entry.kind == kind && entry.hash == hash)
            {
                return Some(hit.stats);
            }
        }
        let stats = TextStats {
            chars: body.chars().count(),
            lines: body.lines().count().max(1),
            code: is_code_snippet(kind, body),
        };
        if cacheable {
            if self.0.len() == Self::LIMIT {
                self.0.pop_front();
            }
            self.0.push_back(Entry {
                hash: hash.to_owned(),
                kind: kind.to_owned(),
                bytes: body.len(),
                stats,
            });
        }
        Some(stats)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipRowModel<'a> {
    pub id: &'a str,
    pub clip_type: &'a str,
    pub display_name: Option<&'a str>,
    pub subtitle: &'a str,
    pub full_text: &'a str,
    pub timestamp: &'a str,
    pub is_pinned: bool,
    pub(crate) stats: Option<TextStats>,
}

impl ClipRowModel<'_> {
    pub(crate) fn icon_name(&self) -> &'static str {
        match self.clip_type {
            "image" => "image",
            "link" => "globe",
            "color" => "palette",
            _ if self.is_code() => "code",
            _ => "type",
        }
    }

    pub(crate) fn is_code(&self) -> bool {
        self.stats.is_some_and(|stats| stats.code)
    }

    pub(crate) fn metric(&self, zh: bool) -> String {
        match self.stats {
            Some(stats) => crate::format::text_metric(stats.chars, stats.lines, zh),
            None => clip_metric_text(self.clip_type, self.full_text, zh),
        }
    }
}

pub fn render_clip_row(
    row: &ClipRowModel<'_>,
    selected: bool,
    show_paste: bool,
    zh: bool,
    theme: ThemeTokens,
    on_paste: impl Fn(&mut Window, &mut App) + 'static,
) -> Div {
    let metric = row.metric(zh);
    let rel_time = format_relative_time(row.timestamp, zh);
    let meta_line = if rel_time.is_empty() {
        metric
    } else {
        format!("{metric} · {rel_time}")
    };

    let swatch = if row.clip_type == "color" {
        rgba_from_hex(row.full_text)
    } else {
        None
    };

    let type_badge = div()
        .size(px(30.))
        .rounded(px(7.))
        .bg(if selected {
            theme.surface
        } else {
            theme.bg_app
        })
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(if let Some(color) = swatch {
            div()
                .size(px(14.))
                .rounded_full()
                .bg(color)
                .border_1()
                .border_color(theme.border_strong)
                .into_any_element()
        } else {
            icon(
                row.icon_name(),
                16.,
                if selected {
                    theme.accent_strong
                } else {
                    theme.text_2
                },
            )
            .into_any_element()
        });

    let base_bg = if selected {
        theme.row_selected
    } else {
        theme.surface
    };
    let hover_bg = if selected {
        theme.row_selected
    } else {
        theme.surface_hover
    };

    div()
        .relative()
        .w_full()
        .h(px(ROW_HEIGHT))
        .flex_shrink_0()
        .cursor_pointer()
        .rounded(px(7.))
        .bg(base_bg)
        .hover(move |s| s.bg(hover_bg))
        // 独立 2px 左侧青绿激活脊线（避免被 border_color 覆写为灰色）
        .when(selected, |el| {
            el.child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(12.))
                    .bottom(px(12.))
                    .rounded_full()
                    .w(px(SPINE_WIDTH))
                    .bg(theme.accent),
            )
        })
        .child(
            div()
                .size_full()
                .pl(px(10.))
                .pr(px(10.))
                .flex()
                .items_center()
                .gap(px(10.))
                .overflow_hidden()
                .child(type_badge)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .justify_center()
                        .gap(px(2.))
                        .overflow_hidden()
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .min_w_0()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .whitespace_nowrap()
                                        .text_size(px(13.5))
                                        .line_height(px(18.))
                                        .font_weight(if selected {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::NORMAL
                                        })
                                        .text_color(theme.text_1)
                                        .child(row.display_name.unwrap_or(row.subtitle).to_owned()),
                                )
                                .when(row.is_pinned, |title_row| {
                                    title_row.child(icon("pin", 11.0, theme.accent))
                                }),
                        )
                        .child(
                            div()
                                .w_full()
                                .truncate()
                                .whitespace_nowrap()
                                .font_family(mono_font_family())
                                .text_size(px(11.))
                                .line_height(px(14.))
                                .text_color(if selected { theme.text_2 } else { theme.text_3 })
                                .child(meta_line),
                        ),
                )
                .when(selected && show_paste, |content| {
                    content.child(
                        div()
                            .debug_selector(|| "row-paste".into())
                            .h(px(28.))
                            .px(px(9.))
                            .rounded(px(4.))
                            .bg(theme.accent_fill)
                            .text_color(theme.on_accent_fill)
                            .flex()
                            .items_center()
                            .gap(px(3.))
                            .flex_shrink_0()
                            .cursor_pointer()
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                cx.stop_propagation();
                                on_paste(window, cx);
                            })
                            .child(icon("corner-down-left", 10.5, theme.on_accent_fill))
                            .child(if zh { "粘贴" } else { "Paste" }),
                    )
                }),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_body_stats_follow_content_type_and_language() {
        let mut cache = RowStatsCache::default();
        let body = "文字🌕\r\n".repeat(512);
        let plain = cache.analyze("text", "before", &body).unwrap();
        assert_eq!((plain.chars, plain.lines, plain.code), (2560, 512, false));
        for zh in [true, false] {
            assert_eq!(
                crate::format::text_metric(plain.chars, plain.lines, zh),
                clip_metric_text("text", &body, zh)
            );
        }
        assert_eq!(cache.analyze("text", "before", &body), Some(plain));
        assert_eq!(cache.0.len(), 1);
        let edited = body.replace("\r\n", "  ");
        assert_eq!(body.len(), edited.len());
        assert_eq!(cache.analyze("text", "after", &edited).unwrap().lines, 1);
        assert!(cache.analyze("html", "after", &edited).unwrap().code);
        assert!(cache.analyze("image", "after", &edited).is_none());
        assert_eq!(cache.0.len(), 3);
    }

    #[test]
    fn stats_cache_bounds_memory_and_skips_missing_or_oversized_keys() {
        let mut cache = RowStatsCache::default();
        let long = "x".repeat(4096);
        cache.analyze("text", "short", "hello");
        cache.analyze("text", "", &long);
        cache.analyze("text", &"h".repeat(129), &long);
        cache.analyze(&"k".repeat(33), "hash", &long);
        assert!(cache.0.is_empty());
        for n in 0..1000 {
            let stats = cache.analyze("text", &format!("{n}"), &long).unwrap();
            assert_eq!(stats.chars, 4096);
            assert!(cache.0.len() <= RowStatsCache::LIMIT);
        }
        assert_eq!(cache.0.len(), RowStatsCache::LIMIT);
        assert_eq!(cache.0.back().unwrap().hash, "999");
        assert!(!cache.0.iter().any(|e| e.hash == "0"));
    }
}
