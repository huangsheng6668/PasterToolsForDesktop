//! PasterToolsForDesktop 原生桌面颜色与尺寸。主面板、设置和辅助窗口共用同一会话主题。

use gpui::{point, px, rgb, rgba, BoxShadow, Rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

impl gpui::Global for ThemeMode {}

impl ThemeMode {
    pub fn current(cx: &gpui::App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }

    pub fn apply(self, cx: &mut gpui::App) {
        cx.set_global(self);
        cx.refresh_windows();
    }

    /// Refresh every open window immediately. The serial worker preserves click order
    /// even when the originating popup closes before the write completes.
    pub(crate) fn select(
        self,
        commands: Option<&crate::services::AppCommands>,
        cx: &mut gpui::App,
    ) {
        self.apply(cx);
        if let Some(commands) = commands {
            let write = commands.set_theme_mode(self);
            cx.spawn(async move |_| {
                if write.await.is_err() {
                    eprintln!("PasterToolsForDesktop: failed to save appearance preference");
                }
            })
            .detach();
        }
    }

    pub fn from_pref(raw: Option<&str>) -> Self {
        match raw.map(str::trim) {
            Some("light") => ThemeMode::Light,
            Some("dark") => ThemeMode::Dark,
            _ => ThemeMode::System,
        }
    }

    pub fn resolve(self, system_is_dark: bool) -> ThemeTokens {
        match self {
            ThemeMode::Light => ThemeTokens::light(),
            ThemeMode::Dark => ThemeTokens::dark(),
            ThemeMode::System => {
                if system_is_dark {
                    ThemeTokens::dark()
                } else {
                    ThemeTokens::light()
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemeTokens {
    pub is_dark: bool,
    pub bg_app: Rgba,
    pub surface: Rgba,
    pub surface_inset: Rgba,
    pub surface_hover: Rgba,
    pub surface_code: Rgba,
    pub row_selected: Rgba,
    pub border_hairline: Rgba,
    pub border_soft: Rgba,
    pub border_strong: Rgba,
    pub border_accent: Rgba,
    pub text_1: Rgba,
    pub text_2: Rgba,
    pub text_3: Rgba,
    pub text_faint: Rgba,
    pub accent: Rgba,
    pub accent_strong: Rgba,
    pub accent_fill: Rgba,
    pub on_accent_fill: Rgba,
    pub accent_soft: Rgba,
    pub accent_soft_2: Rgba,
    pub success: Rgba,
    pub success_soft: Rgba,
    pub success_border: Rgba,
    pub warning_text: Rgba,
    pub warning_soft: Rgba,
    pub warning_border: Rgba,
    pub danger: Rgba,
    pub danger_bg: Rgba,
    pub danger_border: Rgba,
    pub on_danger: Rgba,
}

impl ThemeTokens {
    pub fn light() -> Self {
        Self {
            is_dark: false,
            bg_app: rgb(0xf1f5f5),
            surface: rgb(0xffffff),
            surface_inset: rgb(0xedf2f2),
            surface_hover: rgb(0xf2f6f6),
            surface_code: rgb(0xedf3f4),
            row_selected: rgba(0x088d791f),
            border_hairline: rgb(0xdce5e5),
            border_soft: rgb(0xedf2f2),
            border_strong: rgb(0xc5d3d4),
            border_accent: rgba(0x07857263),
            text_1: rgb(0x162d31),
            text_2: rgb(0x455c62),
            text_3: rgb(0x596e74),
            text_faint: rgb(0x899b9e),
            accent: rgb(0x078272),
            accent_strong: rgb(0x086b60),
            accent_fill: rgb(0x086b60),
            on_accent_fill: rgb(0xffffff),
            accent_soft: rgba(0x088d7917),
            accent_soft_2: rgba(0x088d7926),
            success: rgb(0x059669),
            success_soft: rgba(0x10b9811f),
            success_border: rgba(0x10b98166),
            warning_text: rgb(0x8a5a00),
            warning_soft: rgba(0xf59e0b24),
            warning_border: rgba(0xca8a044d),
            danger: rgb(0xdc2626),
            danger_bg: rgba(0xef44441a),
            danger_border: rgba(0xef444452),
            on_danger: rgb(0xffffff),
        }
    }

    pub fn dark() -> Self {
        Self {
            is_dark: true,
            bg_app: rgb(0x10181b),
            surface: rgb(0x172125),
            surface_inset: rgb(0x111b1e),
            surface_hover: rgb(0x213035),
            surface_code: rgb(0x10191d),
            row_selected: rgba(0x4dd8bc25),
            border_hairline: rgb(0x2a3a3f),
            border_soft: rgb(0x202e32),
            border_strong: rgb(0x41545a),
            border_accent: rgba(0x42cfb373),
            text_1: rgb(0xebf4f3),
            text_2: rgb(0xb3c5c7),
            text_3: rgb(0x93a9ad),
            text_faint: rgb(0x61777b),
            accent: rgb(0x42cfb3),
            accent_strong: rgb(0x63e1c9),
            accent_fill: rgb(0x42cfb3),
            on_accent_fill: rgb(0x092221),
            accent_soft: rgba(0x42cfb324),
            accent_soft_2: rgba(0x42cfb338),
            success: rgb(0x34d399),
            success_soft: rgba(0x10b98124),
            success_border: rgba(0x10b9816b),
            warning_text: rgb(0xfbbf24),
            warning_soft: rgba(0xf59e0b26),
            warning_border: rgba(0xfbbf244d),
            danger: rgb(0xf87171),
            danger_bg: rgba(0xef444424),
            danger_border: rgba(0xef44445c),
            on_danger: rgb(0xffffff),
        }
    }

    /// 1px 抬升微阴影（仅用于分段控件选中态等微抬升层）。
    pub fn shadow_xs(self) -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: if self.is_dark {
                rgba(0x00000066).into()
            } else {
                rgba(0x0f172a10).into()
            },
            offset: point(px(0.), px(1.)),
            blur_radius: px(2.),
            spread_radius: px(0.),
        }]
    }
}

/// 平台原生无衬线界面字体。
pub const fn ui_font_family() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        ".AppleSystemUIFont"
    }
    #[cfg(target_os = "windows")]
    {
        "Segoe UI"
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        "sans-serif"
    }
}

/// 平台原生等宽字体（用于代码片段、键帽、色值、数字统计）。
pub const fn mono_font_family() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "SF Mono"
    }
    #[cfg(target_os = "windows")]
    {
        "Consolas"
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        "monospace"
    }
}

/// 几何刻度常量（`MASTER.md` §§ 2.5, 3）。
pub const PANEL_DEFAULT_WIDTH: f32 = 560.0;
pub const PANEL_SIDE_WIDTH: f32 = 720.0;
pub const PANEL_DEFAULT_HEIGHT: f32 = 620.0;
pub const PANEL_MIN_WIDTH: f32 = 420.0;
pub const PANEL_MIN_HEIGHT: f32 = 480.0;
pub const VIEWER_DEFAULT_WIDTH: f32 = 840.0;
pub const VIEWER_DEFAULT_HEIGHT: f32 = 620.0;
pub const SETTINGS_DEFAULT_WIDTH: f32 = 680.0;
pub const SETTINGS_DEFAULT_HEIGHT: f32 = 560.0;
pub const UPDATE_DIALOG_DEFAULT_WIDTH: f32 = 520.0;
pub const UPDATE_DIALOG_DEFAULT_HEIGHT: f32 = 380.0;
pub const TOOL_RAIL_WIDTH: f32 = 52.0;
pub const PANE_HEADER_HEIGHT: f32 = 42.0;

/// Keep space for the history title and paging controls, even in wide mode.
pub fn inspector_width(window_width: f32) -> Option<f32> {
    let available = window_width - TOOL_RAIL_WIDTH;
    (available >= 500.).then(|| (available * 0.45).clamp(232., 400.))
}

pub const ROW_HEIGHT: f32 = 50.0;
pub const SPINE_WIDTH: f32 = 2.0;
pub const CARD_RADIUS: f32 = 8.0;
pub const CONTROL_RADIUS: f32 = 6.0;
