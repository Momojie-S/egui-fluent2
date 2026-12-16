//! palette 色值断言：tokens.md 深浅两表的逐值钉定 + `palette()` 派发 +
//! `mix_colors` 插值数学。
//!
//! 值从 docs/dev/foundations/tokens.md 逐字复制（AGENTS.md §5.2：真源在
//! tokens.md，测试只许逐字复制、不许转抄）；任一 token 漂移立即见红。

use egui::{Color32, Theme};
use egui_fluent2::{DARK, LIGHT, mix_colors, palette};

/// 深浅两表 57 token 逐值钉定（字段名，DARK 值，LIGHT 值，期望深，期望浅）。
#[test]
fn token_tables_match_foundations() {
    type Row = (&'static str, Color32, Color32, [u8; 3], [u8; 3]);
    let rows: [Row; 57] = [
        (
            "window_bg",
            DARK.window_bg,
            LIGHT.window_bg,
            [0x17, 0x18, 0x1A],
            [0xF6, 0xF7, 0xF8],
        ),
        (
            "panel_bg",
            DARK.panel_bg,
            LIGHT.panel_bg,
            [0x1D, 0x1F, 0x22],
            [0xFF, 0xFF, 0xFF],
        ),
        (
            "input_bg",
            DARK.input_bg,
            LIGHT.input_bg,
            [0x13, 0x14, 0x16],
            [0xFF, 0xFF, 0xFF],
        ),
        (
            "layer_bg",
            DARK.layer_bg,
            LIGHT.layer_bg,
            [0x21, 0x22, 0x23],
            [0xFA, 0xFB, 0xFC],
        ),
        (
            "hover_bg",
            DARK.hover_bg,
            LIGHT.hover_bg,
            [0x26, 0x28, 0x2C],
            [0xEC, 0xEE, 0xF0],
        ),
        (
            "pressed_bg",
            DARK.pressed_bg,
            LIGHT.pressed_bg,
            [0x2C, 0x2F, 0x33],
            [0xE2, 0xE4, 0xE8],
        ),
        (
            "selected_bg",
            DARK.selected_bg,
            LIGHT.selected_bg,
            [0x1B, 0x33, 0x45],
            [0xDD, 0xEB, 0xF8],
        ),
        (
            "border_default",
            DARK.border_default,
            LIGHT.border_default,
            [0x2C, 0x2F, 0x33],
            [0xE1, 0xE3, 0xE6],
        ),
        (
            "border_focus",
            DARK.border_focus,
            LIGHT.border_focus,
            [0x3A, 0x3D, 0x42],
            [0xC9, 0xCD, 0xD3],
        ),
        (
            "border_strong",
            DARK.border_strong,
            LIGHT.border_strong,
            [0x3A, 0x3D, 0x42],
            [0xD0, 0xD3, 0xD8],
        ),
        (
            "text_primary",
            DARK.text_primary,
            LIGHT.text_primary,
            [0xE8, 0xEA, 0xED],
            [0x24, 0x29, 0x2F],
        ),
        (
            "text_secondary",
            DARK.text_secondary,
            LIGHT.text_secondary,
            [0x9A, 0xA0, 0xA6],
            [0x57, 0x60, 0x6A],
        ),
        (
            "text_muted",
            DARK.text_muted,
            LIGHT.text_muted,
            [0x5F, 0x63, 0x68],
            [0x6E, 0x77, 0x81],
        ),
        (
            "accent",
            DARK.accent,
            LIGHT.accent,
            [0x00, 0x78, 0xD4],
            [0x00, 0x5F, 0xB8],
        ),
        (
            "accent_fg",
            DARK.accent_fg,
            LIGHT.accent_fg,
            [0xFF, 0xFF, 0xFF],
            [0xFF, 0xFF, 0xFF],
        ),
        (
            "on_accent_fg",
            DARK.on_accent_fg,
            LIGHT.on_accent_fg,
            [0x00, 0x00, 0x00],
            [0xFF, 0xFF, 0xFF],
        ),
        (
            "accent_disabled_bg",
            DARK.accent_disabled_bg,
            LIGHT.accent_disabled_bg,
            [0x40, 0x42, 0x44],
            [0xC8, 0xC8, 0xC8],
        ),
        (
            "control_fill_default",
            DARK.control_fill_default,
            LIGHT.control_fill_default,
            [0x2A, 0x2C, 0x2F],
            [0xFF, 0xFF, 0xFF],
        ),
        (
            "control_fill_hover",
            DARK.control_fill_hover,
            LIGHT.control_fill_hover,
            [0x30, 0x31, 0x34],
            [0xFC, 0xFC, 0xFC],
        ),
        (
            "control_fill_pressed",
            DARK.control_fill_pressed,
            LIGHT.control_fill_pressed,
            [0x24, 0x26, 0x29],
            [0xFD, 0xFD, 0xFD],
        ),
        (
            "control_fill_disabled",
            DARK.control_fill_disabled,
            LIGHT.control_fill_disabled,
            [0x27, 0x29, 0x2C],
            [0xFD, 0xFD, 0xFD],
        ),
        (
            "toggle_off_bg",
            DARK.toggle_off_bg,
            LIGHT.toggle_off_bg,
            [0x1A, 0x1C, 0x1F],
            [0xF9, 0xF9, 0xF9],
        ),
        (
            "toggle_off_hover_bg",
            DARK.toggle_off_hover_bg,
            LIGHT.toggle_off_hover_bg,
            [0x27, 0x29, 0x2C],
            [0xF0, 0xF0, 0xF0],
        ),
        (
            "toggle_off_pressed_bg",
            DARK.toggle_off_pressed_bg,
            LIGHT.toggle_off_pressed_bg,
            [0x2D, 0x2F, 0x32],
            [0xE7, 0xE7, 0xE7],
        ),
        (
            "success",
            DARK.success,
            LIGHT.success,
            [0x6C, 0xCB, 0x5F],
            [0x0F, 0x7B, 0x0F],
        ),
        (
            "warning",
            DARK.warning,
            LIGHT.warning,
            [0xFC, 0xE1, 0x00],
            [0x9D, 0x5D, 0x00],
        ),
        (
            "danger",
            DARK.danger,
            LIGHT.danger,
            [0xFF, 0x99, 0xA4],
            [0xC4, 0x2B, 0x1C],
        ),
        (
            "danger_press",
            DARK.danger_press,
            LIGHT.danger_press,
            [0xC4, 0x2B, 0x1C],
            [0xC4, 0x2B, 0x1C],
        ),
        (
            "info_bg",
            DARK.info_bg,
            LIGHT.info_bg,
            [0x24, 0x26, 0x29],
            [0xFA, 0xFA, 0xFA],
        ),
        (
            "success_bg",
            DARK.success_bg,
            LIGHT.success_bg,
            [0x39, 0x3D, 0x1B],
            [0xDF, 0xF6, 0xDD],
        ),
        (
            "warning_bg",
            DARK.warning_bg,
            LIGHT.warning_bg,
            [0x43, 0x35, 0x19],
            [0xFF, 0xF4, 0xCE],
        ),
        (
            "error_bg",
            DARK.error_bg,
            LIGHT.error_bg,
            [0x44, 0x27, 0x26],
            [0xFD, 0xE7, 0xE9],
        ),
        (
            "text_inverse",
            DARK.text_inverse,
            LIGHT.text_inverse,
            [0x00, 0x00, 0x00],
            [0xFF, 0xFF, 0xFF],
        ),
        (
            "faint_bg",
            DARK.faint_bg,
            LIGHT.faint_bg,
            [0x1A, 0x1C, 0x1F],
            [0xF0, 0xF1, 0xF3],
        ),
        (
            "code_bg",
            DARK.code_bg,
            LIGHT.code_bg,
            [0x1A, 0x1C, 0x1F],
            [0xF0, 0xF1, 0xF3],
        ),
        (
            "expander_content_bg",
            DARK.expander_content_bg,
            LIGHT.expander_content_bg,
            [0x24, 0x26, 0x29],
            [0xFA, 0xFA, 0xFA],
        ),
        (
            "tab_selected_bg",
            DARK.tab_selected_bg,
            LIGHT.tab_selected_bg,
            [0x28, 0x28, 0x28],
            [0xF9, 0xF9, 0xF9],
        ),
        // ---- 迭代㉜ TeachingTip 底色槽（值逐字 tokens.md——官方
        // SolidBackgroundFillColorTertiary 实色直译；与 tab_selected_bg
        // 同值异源、语义位独立保留互不引用——TT-8）----
        (
            "teaching_tip_bg",
            DARK.teaching_tip_bg,
            LIGHT.teaching_tip_bg,
            [0x28, 0x28, 0x28], // 官方 SolidBackgroundFillColorTertiary dark
            [0xF9, 0xF9, 0xF9], // light（与 tab_selected_bg 同值异源——TT-8）
        ),
        (
            "dialog_bg",
            DARK.dialog_bg,
            LIGHT.dialog_bg,
            [0x20, 0x20, 0x20],
            [0xF3, 0xF3, 0xF3],
        ),
        (
            "dialog_content_bg",
            DARK.dialog_content_bg,
            LIGHT.dialog_content_bg,
            [0x2B, 0x2B, 0x2B],
            [0xFF, 0xFF, 0xFF],
        ),
        (
            "dialog_border",
            DARK.dialog_border,
            LIGHT.dialog_border,
            [0x42, 0x42, 0x42],
            [0xC1, 0xC1, 0xC1],
        ),
        // ---- 迭代㉔ 卡片地基 + Separator 五槽（值逐字 10-cards-separator.md
        // 色档表——CS-1/CS-5/SE-1；card_hover dark 与 divider dark 同值异源
        // 坑注⑤：语义槽独立保留，不得互用）----
        (
            "card_bg",
            DARK.card_bg,
            LIGHT.card_bg,
            [0x28, 0x2A, 0x2D],
            [0xFF, 0xFF, 0xFF],
        ),
        (
            "card_hover",
            DARK.card_hover,
            LIGHT.card_hover,
            [0x2F, 0x31, 0x34],
            [0xEC, 0xEE, 0xF0],
        ),
        (
            "card_pressed",
            DARK.card_pressed,
            LIGHT.card_pressed,
            [0x24, 0x26, 0x29],
            [0xE2, 0xE4, 0xE8],
        ),
        (
            "card_border",
            DARK.card_border,
            LIGHT.card_border,
            [0x1A, 0x1B, 0x1E],
            [0xF0, 0xF0, 0xF0],
        ),
        (
            "divider",
            DARK.divider,
            LIGHT.divider,
            [0x2F, 0x31, 0x34],
            [0xF0, 0xF0, 0xF0],
        ),
        // ---- 迭代㉕ 反馈与输入补形态三槽（值逐字 10-info-badge.md 色档表
        // IB-3 / 20-hyperlink-password.md 色档表 HL-3）----
        (
            "informational",
            DARK.informational,
            LIGHT.informational,
            [0x9D, 0x9D, 0x9D],
            [0x8A, 0x8A, 0x8A],
        ),
        (
            "hyperlink_hover",
            DARK.hyperlink_hover,
            LIGHT.hyperlink_hover,
            [0xA4, 0xA5, 0xA6],
            [0x66, 0x66, 0x66],
        ),
        (
            "hyperlink_pressed",
            DARK.hyperlink_pressed,
            LIGHT.hyperlink_pressed,
            [0x77, 0x78, 0x7A],
            [0x99, 0x99, 0x99],
        ),
        // ---- 迭代㉝ Segmented 分段四槽（值逐字 50-plan 值前置块——槽位
        // 落位随 toggle_off_pressed_bg 语义组之后，M3 以 20-api 为权威；
        // segmented_bg 与 toggle_off_bg 同源同值、语义位独立保留互不引用
        // ——SG-5）----
        (
            "segmented_bg",
            DARK.segmented_bg,
            LIGHT.segmented_bg,
            [0x1A, 0x1C, 0x1F], // 官方 ControlAltFillColorSecondary dark——基值沿 toggle_off_bg 历史 round 口径对齐同源槽（I2；与 toggle_off_bg 同源同值独立槽）
            [0xF9, 0xF9, 0xF9], // light
        ),
        (
            "segmented_item_hover_bg",
            DARK.segmented_item_hover_bg,
            LIGHT.segmented_item_hover_bg,
            [0x27, 0x29, 0x2C], // SubtleFillColorSecondary 白 α15 over segmented_bg，overlay 步截断（dark 与 selected 同值恰合——勘误 4）
            [0xF0, 0xF0, 0xF0], // 黑 α9 同法
        ),
        (
            "segmented_item_pressed_bg",
            DARK.segmented_item_pressed_bg,
            LIGHT.segmented_item_pressed_bg,
            [0x22, 0x24, 0x27], // SubtleFillColorTertiary 白 α10 同法（round 参考 #232528 不取）
            [0xF3, 0xF3, 0xF3], // 黑 α6 同法（比 hover 浅为官方 α 阶梯方向）
        ),
        (
            "segmented_item_selected_bg",
            DARK.segmented_item_selected_bg,
            LIGHT.segmented_item_selected_bg,
            [0x27, 0x29, 0x2C], // ControlFillColorDefault 白 α15 同法
            [0xFD, 0xFD, 0xFD], // 白 α179 同法
        ),
        // ---- 迭代㉞ Pivot 标题前景两槽（值逐字 50-plan 值前置块——槽位
        // 落位随 hyperlink_pressed 语义组之后，M3 以 20-api 为权威；
        // pivot_header_fg 与 hyperlink_hover 同源同值、语义位独立保留
        // 互不引用——PV-7）----
        (
            "pivot_header_fg",
            DARK.pivot_header_fg,
            LIGHT.pivot_header_fg,
            [0xA4, 0xA5, 0xA6], // 官方 SystemControlForegroundBaseMedium dark（60% 白 over panel_bg 截断）——与 hyperlink_hover 同源同值独立槽
            [0x66, 0x66, 0x66], // light（60% 黑同法——恰 102）
        ),
        (
            "pivot_header_fg_hover",
            DARK.pivot_header_fg_hover,
            LIGHT.pivot_header_fg_hover,
            [0xD1, 0xD2, 0xD2], // AltBaseMediumHigh dark（80% 白同法截断；round 参考 #D2D2D3 不取）
            [0x33, 0x33, 0x33], // light（80% 黑同法）
        ),
        // ---- 迭代㊱ BreadcrumbBar 前景两槽（值逐字 50-plan 值前置块 /
        // 20-api 常量节——槽位落位随 pivot_header_fg_hover 前景专槽组
        // 之后；官方 TextFill 系 α 阶 over panel_bg 截断收敛实色，
        // hyperlink/pivot 先例同法，BB-2）----
        (
            "breadcrumb_fg_hover",
            DARK.breadcrumb_fg_hover,
            LIGHT.breadcrumb_fg_hover,
            [0xCB, 0xCC, 0xCC], // TextFillColorSecondary dark（α 197/255 白 over panel_bg 截断——实算随 palette.rs 字段 doc）
            [0x61, 0x61, 0x61], // light（α 158/255 黑同法——255×(97/255)=97.0 恰整）
        ),
        (
            "breadcrumb_fg_pressed",
            DARK.breadcrumb_fg_pressed,
            LIGHT.breadcrumb_fg_pressed,
            [0x94, 0x95, 0x97], // TextFillColorTertiary dark（α 135/255 白同法截断；B 恰整数 151）
            [0x8D, 0x8D, 0x8D], // light（α 114/255 黑同法——255×(141/255)=141.0 恰整）
        ),
    ];
    for (name, dark, light, want_dark, want_light) in rows {
        assert_eq!(
            [dark.r(), dark.g(), dark.b()],
            want_dark,
            "DARK.{name} 与 tokens.md 深色列不符"
        );
        assert_eq!(
            [light.r(), light.g(), light.b()],
            want_light,
            "LIGHT.{name} 与 tokens.md 浅色列不符"
        );
        assert_eq!(dark.a(), 255, "DARK.{name} 应为不透明");
        assert_eq!(light.a(), 255, "LIGHT.{name} 应为不透明");
    }
}

/// `palette()` 按主题派发到对应 const。DARK/LIGHT 是 const（每次引用各自
/// 内联副本），指针不可比——按代表性字段值核对。
#[test]
fn palette_dispatches_by_theme() {
    let dark = palette(Theme::Dark);
    assert_eq!(dark.window_bg, DARK.window_bg, "Dark → 深色板");
    assert_eq!(dark.accent, DARK.accent, "Dark → 深色板");
    assert_eq!(dark.text_primary, DARK.text_primary, "Dark → 深色板");
    let light = palette(Theme::Light);
    assert_eq!(light.window_bg, LIGHT.window_bg, "Light → 浅色板");
    assert_eq!(light.accent, LIGHT.accent, "Light → 浅色板");
    assert_eq!(light.text_primary, LIGHT.text_primary, "Light → 浅色板");
}

/// 两色线性插值：端点恒等 + 整除中点精确（u8 截断口径钉死）。
#[test]
fn mix_colors_interpolates_linearly() {
    let a = Color32::from_rgb(0, 0, 0);
    let b = Color32::from_rgb(100, 200, 255);
    assert_eq!(mix_colors(a, b, 0.0), a, "t=0 恒等 a");
    assert_eq!(mix_colors(a, b, 1.0), b, "t=1 恒等 b");
    assert_eq!(
        mix_colors(a, b, 0.5),
        Color32::from_rgb(50, 100, 127),
        "t=0.5 中点（127.5 截断为 127）"
    );
    assert_eq!(
        mix_colors(a, b, 0.25),
        Color32::from_rgb(25, 50, 63),
        "t=0.25（63.75 截断为 63）"
    );
}

/// B1 install_styles 把 code_bg 映射到 0.38 的 Visuals::code.bg_color
/// （code 槽位为 CodeVisuals 结构体，底色在 bg_color）。
#[test]
fn install_styles_maps_code_bg_to_code_visuals() {
    let ctx = egui::Context::default();
    egui_fluent2::install_styles(&ctx);
    assert_eq!(
        ctx.style_of(Theme::Dark).visuals.code.bg_color,
        DARK.code_bg,
        "Dark: visuals.code.bg_color == DARK.code_bg"
    );
    assert_eq!(
        ctx.style_of(Theme::Light).visuals.code.bg_color,
        LIGHT.code_bg,
        "Light: visuals.code.bg_color == LIGHT.code_bg"
    );
    assert_eq!(
        ctx.style_of(Theme::Dark).visuals.code.bg_color,
        Color32::from_rgb(0x1A, 0x1C, 0x1F),
        "Dark: code_bg token 值 #1A1C1F"
    );
    assert_eq!(
        ctx.style_of(Theme::Light).visuals.code.bg_color,
        Color32::from_rgb(0xF0, 0xF1, 0xF3),
        "Light: code_bg token 值 #F0F1F3"
    );
}
