//! 选中指示器共享层：状态档判定 + 配色推导 + 焦点环调用（check_box 与
//! radio_button 单源共用，radio-button 迭代提炼）。
//!
//! 边界（迭代 overview 决策 1）：**判定与配色是共性**——漂移源，必须单源
//! （改状态阶梯两组件同步生效，禁止在组件旁另写推导）；**形状与选中标记是
//! 组件个性**——方/圆、对勾/圆点由组件自绘，本层不画形状。状态档表与判定
//! 顺序见迭代 10-ui 权威表（正典回写归 docs/dev/components/ 各组件页）。

use egui::{Color32, Rect, Response, Ui};

use super::paint_focus_ring;
use crate::palette::{Palette, mix_colors};
use crate::spec::CORNER_CONTROL;

/// disabled 元素半透明弱化系数（tokens：50% alpha）
///
/// 坑注（disabled 双重弱化，自 check_box 迭代随常量迁入）：egui 框架对
/// disabled `Ui` 会再乘 `visuals.disabled_alpha()`（默认 0.5，style.rs 保持
/// 默认）——本系数 0.5 叠加框架层后，实测有效 alpha ≈ 25% 而非纸面 50%；且
/// `gamma_multiply` 连 RGB 一起压暗。视觉方向无害，但按状态表推色对不上
/// 快照时先查这里（2026-11-17 实测记录）。
pub(crate) const DISABLED_ALPHA: f32 = 0.5;

/// 指示器边框宽（官方 Outer ellipse stroke 1px 口径；方 box / 圆同参，
/// 描边一律画在形状内侧——半径/半宽内缩半线宽）
pub(crate) const INDICATOR_BORDER_WIDTH: f32 = 1.0;

/// 选中 hover 提亮比率：accent 向 accent_fg 走 10%（与 WinUI 官方 token 系
/// AccentFillColorSecondary 画刷同效不同源的推导，官方变体画刷引入 palette
/// 前以此为准，2026-11-17 记录）
pub(crate) const SELECTED_HOVER_MIX: f32 = 0.10;

/// 选中 pressed 压暗比率：accent 向黑走 12%（同效对齐 WinUI
/// AccentFillColorTertiary 画刷派生口径，同上记录）
pub(crate) const SELECTED_PRESSED_MIX: f32 = 0.12;

/// disabled 选中弱化比率：accent 向 window_bg 走 45%（自定推导，官方用
/// Disabled 系主题画刷——同效不同源，随上两条一并重审）
pub(crate) const DISABLED_SELECTED_MIX: f32 = 0.45;

/// 指示器交互状态档。选中与否不影响档位（判定阶段），配色阶段才按选中分叉。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum IndicatorState {
    Rest,
    Hovered,
    Pressed,
    Disabled,
}

/// 状态档判定（foundations 状态档总则：disabled → pressed → hovered），
/// 两组件共用此顺序。
pub(crate) fn indicator_state(enabled: bool, pressed: bool, hovered: bool) -> IndicatorState {
    if !enabled {
        IndicatorState::Disabled
    } else if pressed {
        IndicatorState::Pressed
    } else if hovered {
        IndicatorState::Hovered
    } else {
        IndicatorState::Rest
    }
}

/// 状态档配色（check_box / radio_button 同表）。
///
/// - 边框 1px（[`INDICATOR_BORDER_WIDTH`]）：未选中 rest=`border_strong`、
///   hover/pressed=`accent`；选中档无独立描边色（border=None）——radio 选中
///   态的 1px 同色描边（官方 `RadioButtonOuterEllipseStrokeSelected` 同色画刷
///   口径）属组件个性，由 radio_button 自绘取填充色；check_box 选中态官方
///   无描边（同色描边在圆角方上实测有 AA 合成漂移，共享层不承载）
/// - 标记：accent_fg；disabled 选中态半透明（未选中不画标记，色值无消费）
/// - 文字：不随 hover/pressed 变色，仅 disabled → text_muted
pub(crate) struct IndicatorColors {
    pub fill: Option<Color32>,
    pub border: Option<Color32>,
    /// 选中标记色（对勾/圆点形状由组件自绘）
    pub mark: Color32,
    pub text: Color32,
}

/// 状态档配色推导。`p` 经 [`crate::palette`] 每帧取（crate 级铁律 1）。
pub(crate) fn indicator_colors(
    p: &Palette,
    state: IndicatorState,
    selected: bool,
) -> IndicatorColors {
    match (state, selected) {
        (IndicatorState::Disabled, true) => IndicatorColors {
            fill: Some(mix_colors(p.accent, p.window_bg, DISABLED_SELECTED_MIX)),
            border: None,
            mark: p.accent_fg.gamma_multiply(DISABLED_ALPHA),
            text: p.text_muted,
        },
        (IndicatorState::Disabled, false) => IndicatorColors {
            fill: None,
            border: Some(with_alpha(p.border_strong, DISABLED_ALPHA)),
            mark: p.accent_fg,
            text: p.text_muted,
        },
        (IndicatorState::Pressed, true) => IndicatorColors {
            fill: Some(mix_colors(p.accent, Color32::BLACK, SELECTED_PRESSED_MIX)),
            border: None,
            mark: p.accent_fg,
            text: p.text_primary,
        },
        (IndicatorState::Pressed, false) => IndicatorColors {
            fill: Some(p.pressed_bg),
            border: Some(p.accent),
            mark: p.accent_fg,
            text: p.text_primary,
        },
        (IndicatorState::Hovered, true) => IndicatorColors {
            fill: Some(mix_colors(p.accent, p.accent_fg, SELECTED_HOVER_MIX)),
            border: None,
            mark: p.accent_fg,
            text: p.text_primary,
        },
        (IndicatorState::Hovered, false) => IndicatorColors {
            fill: Some(p.hover_bg),
            border: Some(p.accent),
            mark: p.accent_fg,
            text: p.text_primary,
        },
        (IndicatorState::Rest, true) => IndicatorColors {
            fill: Some(p.accent),
            border: None,
            mark: p.accent_fg,
            text: p.text_primary,
        },
        (IndicatorState::Rest, false) => IndicatorColors {
            fill: None,
            border: Some(p.border_strong),
            mark: p.accent_fg,
            text: p.text_primary,
        },
    }
}

/// 焦点环统一调用：Outside + [`CORNER_CONTROL`]，对形状外接正方形画（方 box
/// 与圆外接正方形同参；Inside 在 accent 选中底上不可见，check-box 迭代决策 5）。
pub(crate) fn focus_ring(ui: &Ui, resp: &Response, shape: Rect) {
    paint_focus_ring(ui, resp, shape, CORNER_CONTROL);
}

/// 不透明色按 alpha 弱化（disabled 半透明）；入参只允许实底色（palette 纪律）。
/// `pub(crate)`：toggle_switch disabled·Off 描边消费（progress::key_spline
/// 提权先例同型——家族单源，r1-M3）
pub(crate) fn with_alpha(color: Color32, alpha: f32) -> Color32 {
    let a = (alpha * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}
