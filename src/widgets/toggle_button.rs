//! Fluent 双态开关钮家族：[`toggle_button`]（官方 ToggleButton 直译）/
//! [`pill_button`](胶囊变体——qfw 自有形态，官方无对位控件)（正典组件
//! 页：docs/dev/components/toggle-button.md）。
//!
//! 本质 =「能切换状态的按钮」（官方判据：想立即在两个互斥状态间切换、
//! 而钮是最佳 UI 形态时用 ToggleButton）：形态是钮、语义是双态开关。
//! **状态机并联实现**——未选中域与 [`standard_button`](super::button::
//! standard_button) 色面逐键同表（官方 ToggleButton 未选中域资源与普通
//! Button 逐键同值）、选中域与 [`filled_button`](super::button::
//! filled_button) 色面同构（官方 checked 域是 accent 实底色语言）：
//! 两域色档按 `*checked` 分域、域内走 disabled → pressed → hovered → rest
//! 判定序（[`indicator_state`] 共享层单源——判定复用、配色本组件自持，
//! toggle_switch 同法）。`checked` 调用方持 `&mut bool`（家族统一口径），
//! 点击翻转 + `mark_changed()`（消费方以 `changed()` 感知翻转帧）。
//! 两入口逐参同构、单实现内核（[`pill_button`] 是纯视觉变体——唯圆角与
//! 焦点环角随形，色面/键盘/a11y/动效全表共享）。
//!
//! 键盘重合申报（官方正源直证的白得）：Tab 聚焦 + **Space/Enter 皆切换**
//! ——egui `clicked()` 白得双键与官方 ToggleButton 语义恰好重合（官方
//! 构造器 SetAcceptsReturn(true)、OnClick = 翻转 + Click 事件），**零
//! 偏离**；toggle_switch 的「官方仅 Space、Enter 白得是偏离」坑注**不
//! 适用本件**。
//!
//! 坑注组（官方偏离与省略申报，随实现留档——与组件页同源）：
//!
//! 省略组（10-ui §4）：
//!
//! - **BackgroundSizing 不复刻**：官方 checked 三态底画切 OuterBorderEdge
//!   （底块外扩 1px；CheckedDisabled 无此帧保持内缘）——egui Frame 无该
//!   通道，1px 级内外缘差不复刻；本库选中全档与未选中同内缘（disabled
//!   档与官方一致，其余三档 1px 级几何差申报）
//! - **checked 全域无描边**：官方 checked rest/hover 描边 =
//!   AccentControlElevationBorderBrush 纵向渐变（egui 单色 stroke 不可
//!   表达），pressed/disabled 官方本就全透明——四档 Stroke::NONE
//!   （filled_button fill-only + toggle knob On 描边省略双先例）；未选中
//!   1px 描边 → 选中无描边的形态落差归读图判「不突兀」
//! - **rest/hover 渐变描边单色收敛**：未选中域官方 ControlElevationBorderBrush
//!   纵向渐变 → `border_default` 1px 三态一色（button 家族既有收敛先例
//!   ——standard_button 同款）
//! - **checked↔unchecked 底色直切**：官方 BrushTransition 83ms 全档生效
//!   不复刻（check_box/radio/toggle_switch 家族「颜色档直切」口径）；
//!   hover/pressed 淡入 0.083s 照常（[`hover_fade_factor`] 单源——淡入
//!   因子只作用于 rest → hover/pressed 目标档插值，checked 切换面不经
//!   动画链）
//! - **light 未选中域三态差异 ≤2 阶**：半透明刷白底固有限度（hover
//!   `#FCFCFC` / pressed 与 disabled `#FDFDFD` 同值收敛，rest `#FFFFFF`
//!   形态由 1px 描边承担）——勿按 bug 修
//! - **dark 未选中域各档 = ControlFill 系半透明刷实算收敛**（语义列与
//!   segmented 四槽同值恰合面——不得互引改写）
//! - **三态不做**（非目标）：两态 `&mut bool`；官方 Indeterminate 域
//!   资源与未选中域逐键同值 + "same visual state" Remarks——两态版天然
//!   覆盖其视觉面（回补口 = `&mut Option<bool>` 变体，非死档）
//!
//! 官方偏离组（10-ui §1.4——随 filled_button 坑注家族口径引用，不新增
//! 申报面）：
//!
//! - **前景槽 accent_fg 恒白**：官方 accent 底取 SystemAccentColorLight2
//!   （更浅）故文字用黑；本库 accent 钉 `#0078D4` 较深、白字对比度优
//!   （钮文字家族口径；家族分裂现状留档：toggle knob 用 on_accent_fg、
//!   按钮文字用 accent_fg——本件归钮侧）
//! - **checked pressed 前景不变**：官方 = TextOnAccentFillColorSecondary
//!   半透明档（dark 黑 a50% / light 白 a70%）不复刻——前景恒 `accent_fg`
//!   （filled_button pressed 前景不变 + segmented Button 档 selected+pressed
//!   现役家族口径；palette 零新槽）
//! - **checked disabled 前景 text_muted**：官方 TextOnAccentFillColorDisabled
//!   白系不复刻（filled_button disabled 现役口径）
//! - **opacity 基色单式**：官方 dark 基 SystemAccentColorLight2 / light 基
//!   SystemAccentColorDark1 双基——本库单式 `mix_colors(panel_bg, accent, t)`
//!   以本库 accent 为基（家族既有等效式；pressed 两型方向判读自足：dark
//!   pressed 比 hover 深、light 反向，勿按单读法互改）
//!
//! pill 非官方形态申报组（10-ui §3.3——qfw 自有形态件）：
//!
//! - **非官方身份申报（首条）**：qfw PillButtonBase 对位——官方无对位
//!   控件（learn / mux / 两 Community Toolkit 仓 / WinUI Gallery /
//!   Fluent 2 官网六面检索零命中）；库级收录（独立控件、零默认路径
//!   侵入——palette 零新槽 / icons 零新增 / style 零触碰的结构性保证）
//! - **读图判据基准**：qfw paintEvent 逻辑文字转述 + 官方色语言
//!   （10-ui §1.3/§1.4 表）——非官方形态件不存在「官方直译快照」对照，
//!   读图判形（胶囊圆端/结构）判官方色，不判 qfw 色还原
//! - **qfw 色值全部不取**（β 弃案连带）：unchecked 白 α15/21/11 系、
//!   checked ThemeColor DARK_1/DARK_2/LIGHT_1/LIGHT_3 变体系、disabled
//!   白 a40/黑 a55、qss radius 5 / padding 5,12,6,12——两件色面/几何
//!   一律走 10-ui §1.3/§1.4 家族表
//! - **qfw unchecked 底块内缩 1px 不取**（adjusted(1,1,-1,-1) 双手法）：
//!   描边画内沿即视觉内缩，家族描边直填口径

use egui::{CornerRadius, Frame, Response, Role, Stroke, Ui, Vec2, WidgetInfo, WidgetText};

use super::button::{
    BUTTON_HEIGHT, button_atom, button_inner_margin, button_min_size, hover_fade_factor,
    prev_pointer_state,
};
use super::indicator::{
    ACCENT_HOVER_OPACITY, ACCENT_PRESSED_OPACITY, IndicatorState, indicator_state,
};
use super::paint_focus_ring;
use crate::palette::{mix_colors, palette};
use crate::spec::{BUTTON_PADDING, CORNER_CONTROL};

/// 双态开关钮（官方 ToggleButton 直译）：未选中域 = standard_button 色面、
/// 选中域 = filled_button 色面（权威表 10-ui §1.3/§1.4）。`checked` 调用方
/// 持（家族统一口径）；Space/Enter 切换（官方语义重合零偏离）；返回
/// Response（changed() 标记翻转帧）。
///
/// 用途判据（官方 learn buttons 页）：想立即在两个互斥状态间切换、钮是
/// 最佳形态时用本件；一次性动作用 filled_button、多选开关用 check_box /
/// toggle_switch。
pub fn toggle_button(ui: &mut Ui, checked: &mut bool, text: impl Into<WidgetText>) -> Response {
    toggle_button_impl(ui, checked, text.into(), false)
}

/// 双态开关钮胶囊变体（qfw PillButtonBase 对位——非官方形态件，官方无
/// 对位控件）：色面/键盘/a11y 与 [`toggle_button`] 完全同表（10-ui §2），
/// 唯圆角与焦点环角随形（半高满圆）。`checked` 语义同 [`toggle_button`]
/// （qfw Pill 全数 checkable 直译——无 push-only pill）。
pub fn pill_button(ui: &mut Ui, checked: &mut bool, text: impl Into<WidgetText>) -> Response {
    toggle_button_impl(ui, checked, text.into(), true)
}

/// 胶囊圆角 = 高/2（u8 地板收敛——info_badge 同式先例；函数语义非常量：
/// 「半高满圆」随高度变，常量化反而错。单消费者住本模块不进 spec.rs——
/// 第二消费者出现时再提共享）。
fn corner_half(height: f32) -> CornerRadius {
    CornerRadius::same((height * 0.5) as u8)
}

/// 交互内核（两入口共用全量）：色档两域并联 / 判定序 / hover 淡入 /
/// 翻转与 changed / a11y / 焦点环。`pill` = 形差异唯一开关（帧圆角 +
/// 焦点环角随形，其余全同）。
fn toggle_button_impl(ui: &mut Ui, checked: &mut bool, text: WidgetText, pill: bool) -> Response {
    let p = palette(ui.ctx().theme());
    let enabled = ui.is_enabled();
    // a11y label 取原始文本（着色前的纯文本面——filled/drop_down 先例）
    let label = text.text().to_owned();
    // hover/pressed 取上一帧 response（真实 id 预读——fill 须在 add 前算好；
    // 1 帧延迟由淡入过渡抹平，filled_button 同款）
    let id = ui.next_auto_id();
    let (hovered, pressed) = prev_pointer_state(ui.ctx(), id);
    // 判定序共享层单源（disabled → pressed → hovered → rest——官方
    // CommonStates 判定序直译；checked 与否不进判定，配色阶段才分域）
    let state = indicator_state(enabled, pressed, hovered);

    // 色档三因子（底 / 前景 / 描边）按 (state, *checked) 两域并联：
    // 未选中域 = standard_button 表逐键复用；选中域 = filled_button 表
    // 同构（checked 全域无描边——模块坑注「checked 全域无描边」）
    let (target_bg, fg_color, stroke) = match (state, *checked) {
        (IndicatorState::Disabled, false) => (
            // disabled 档直填不进插值链（drop_down_button 同款）；描边
            // 三态一色（官方 Disabled 键与 pressed 同源——egui 无 Disabled
            // 档同值直填）
            p.control_fill_disabled,
            p.text_muted,
            Stroke::new(1.0, p.border_default),
        ),
        (IndicatorState::Disabled, true) => (
            // 官方 AccentFillColorDisabled 静态灰直填（filled_button 同款）
            p.accent_disabled_bg,
            p.text_muted,
            Stroke::NONE,
        ),
        (IndicatorState::Pressed, false) => (
            p.control_fill_pressed,
            // pressed 前景收敛 text_secondary（官方 TextFillColorSecondary
            // 同键——standard_button 家族文字三态收敛先例）
            p.text_secondary,
            Stroke::new(1.0, p.border_default),
        ),
        (IndicatorState::Pressed, true) => (
            // 官方 AccentFillColorTertiary @0.8 over panel_bg（opacity 阶梯
            // mix 等价式——t 是 accent 权重）；前景不变 accent_fg（官方
            // 半透明档不复刻——模块坑注）
            mix_colors(p.panel_bg, p.accent, ACCENT_PRESSED_OPACITY),
            p.accent_fg,
            Stroke::NONE,
        ),
        (IndicatorState::Hovered, false) => (
            p.control_fill_hover,
            p.text_primary,
            Stroke::new(1.0, p.border_default),
        ),
        (IndicatorState::Hovered, true) => (
            // 官方 AccentFillColorSecondary @0.9 over panel_bg（同上式）
            mix_colors(p.panel_bg, p.accent, ACCENT_HOVER_OPACITY),
            p.accent_fg,
            Stroke::NONE,
        ),
        (IndicatorState::Rest, false) => (
            p.control_fill_default,
            p.text_primary,
            Stroke::new(1.0, p.border_default),
        ),
        (IndicatorState::Rest, true) => (p.accent, p.accent_fg, Stroke::NONE),
    };
    // rest → 目标档淡入插值 0.083s（disabled 不进插值链直落；checked 切换
    // 面不经动画链——插值两端同域取自当前 *checked，checked 翻转直接换底）
    let bg = if enabled {
        let rest_bg = if *checked {
            p.accent
        } else {
            p.control_fill_default
        };
        let factor = hover_fade_factor(ui.ctx(), id, hovered || pressed);
        mix_colors(rest_bg, target_bg, factor)
    } else {
        target_bg
    };
    // 自拼帧（standard/filled 同款直填）：内距按描边补偿公式 −1px（总内距
    // 恒 BUTTON_PADDING，内容沿 11px 嵌入零漂移）；圆角两件唯形差异——
    // pill 半高满圆 / 方角 CORNER_CONTROL。帧圆角时点口径申报：帧须
    // add 前构造、rect 未定（家族六钮同序）——pill 帧
    // 圆角取 BUTTON_HEIGHT 钉值；实际高 = max(内容高+内距, 32)（egui
    // container_atom outer_size 的 at_least 合成——下限是 max 的下项、
    // 非恒等保证），大字文本 / interact_size.y scope 覆盖 >32 的域外
    // 场景帧圆角不随形（实得 16 ≠ 高/2，非现役语境申报——与 10-ui
    // §3.1 corner_half(rect 高) 文面的口径差随此成文）；焦点环角不受
    // 此限（rect 已定，真高随形——见收尾处）
    let corner_radius = if pill {
        corner_half(BUTTON_HEIGHT)
    } else {
        CornerRadius::same(CORNER_CONTROL)
    };
    let frame = Frame {
        fill: bg,
        stroke,
        inner_margin: button_inner_margin(BUTTON_PADDING, stroke),
        corner_radius,
        ..Frame::default()
    };
    let atom = button_atom(ui, text.color(fg_color))
        .frame(frame)
        .min_size(button_min_size(Vec2::new(0.0, BUTTON_HEIGHT), ui));
    let mut resp = if enabled {
        ui.add(atom)
    } else {
        ui.add_enabled(false, atom)
    };
    // 翻转 + changed 标记（官方 OnClick = 翻转 + Click 事件直译；disabled
    // 档 sense 断交互——clicked() 恒 false，B3 断言锚）
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    // a11y：Role::Button + Toggled 通道随态（官方 AutomationControlType=
    // Button + Toggle pattern 双面直译——Button+Toggled 组合现役首例，
    // egui-0.37.0 response.rs:1034-1042 `info.selected` → set_toggled
    // 无条件写入透传成立；未选中也写 False，check_box 家族口径）+
    // label = 原始文本
    resp.widget_info(|| WidgetInfo::selected(Role::Button, enabled, *checked, label.clone()));
    // 焦点环 Outside（家族口径——Inside 在 accent 选中底上不可见）；环角
    // 随形：pill 半高取实装 rect 真高（此处 rect 已定，
    // 「随形」语义恢复，域外大高场景环角随实高）/ 方角 CORNER_CONTROL
    // （toggle_switch 环角随形先例）
    if resp.has_focus() {
        let ring_corner = if pill {
            corner_half(resp.rect.height())
        } else {
            CornerRadius::same(CORNER_CONTROL)
        };
        paint_focus_ring(ui, &resp, resp.rect, ring_corner);
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A3：胶囊圆角 = 高/2 u8 地板语义（三行权威值 + 边界值两组）。
    /// 判别力锚 = 奇数高 31.0（15.5 地板截断 15——改 ceil 即失配）与
    /// 600.0（u8 饱和上限）。
    #[test]
    fn a3_corner_half_floor_semantics() {
        // 值前置块三行逐字（权威值）
        assert_eq!(corner_half(32.0), CornerRadius::same(16)); // 家族钮高——半高满圆
        assert_eq!(corner_half(31.0), CornerRadius::same(15)); // 奇数高——地板截断非四舍五入
        assert_eq!(corner_half(2.0), CornerRadius::same(1)); // 退化小高无害
        // 边界值
        assert_eq!(corner_half(0.0), CornerRadius::same(0)); // 零高退化
        assert_eq!(corner_half(600.0), CornerRadius::same(255)); // u8 饱和上限（>510px 非现实面钉定——float→int as 饱和语义）
    }
}
