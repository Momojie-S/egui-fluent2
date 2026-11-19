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
/// 坑注（disabled 弱化两层口径，迭代㉑按 I4 结论落地改写）：disabled 底
/// 直填 `accent_disabled_bg` 常量后，底色 = egui 框架
/// `visuals.disabled_alpha()`（默认 0.5，style.rs 保持默认）对 disabled
/// `Ui` 的**单重**弱化（非无弱化）；选中标记另叠本系数
/// `gamma_multiply(0.5)` = gamma 压暗 × 框架淡化**双重**弱化
/// （gamma_multiply 连 RGB 一起压暗）。按状态表推色对不上快照时先查这里
/// （2026-11-17 实测记录，2026-11-19 两层口径收口）。
pub(crate) const DISABLED_ALPHA: f32 = 0.5;

/// 指示器边框宽（官方 Outer ellipse stroke 1px 口径；方 box / 圆同参，
/// 描边一律画在形状内侧——半径/半宽内缩半线宽）
pub(crate) const INDICATOR_BORDER_WIDTH: f32 = 1.0;

/// accent hover 档透明度（官方 AccentFillColorSecondary 画刷 Opacity 0.9
/// 直译，迭代㉑换轨）：hover 底 = panel_bg 向 accent 插值
/// `mix_colors(p.panel_bg, p.accent, 0.9)`，t 是 accent 权重、panel_bg
/// 权重为余量 0.1（官方半透明画刷叠所在底的 mix 等价式）。截断口径收敛值
/// dark #026FC2 / light #196FBF（tokens.md「accent 交互档」节）——
/// toggle/slider/button 五家同式消费，本常量单源
pub(crate) const ACCENT_HOVER_OPACITY: f32 = 0.9;

/// accent pressed 档透明度（官方 AccentFillColorTertiary 画刷 Opacity 0.8
/// 直译，迭代㉑换轨）：`mix_colors(p.panel_bg, p.accent, 0.8)`（截断口径
/// dark #0566B0 / light #337FC6，口径同上）
pub(crate) const ACCENT_PRESSED_OPACITY: f32 = 0.8;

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
            // 官方 AccentFillColorDisabled 静态灰直填（迭代㉑换轨——换系
            // 申报：官方灰丢 accent 色相，现役褪色蓝观感身份变化）
            fill: Some(p.accent_disabled_bg),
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
            // 官方 AccentFillColorTertiary @0.8 over panel_bg（opacity 阶梯
            // mix 等价式——t 是 accent 权重）
            fill: Some(mix_colors(p.panel_bg, p.accent, ACCENT_PRESSED_OPACITY)),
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
            // 官方 AccentFillColorSecondary @0.9 over panel_bg（同上式）
            fill: Some(mix_colors(p.panel_bg, p.accent, ACCENT_HOVER_OPACITY)),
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
