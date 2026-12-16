//! Fluent 超链接钮 [`hyperlink_button`]（规格真源：badge-hyperlink-password
//! change 20-hyperlink-password.md，正典回写归
//! docs/dev/components/hyperlink-button.md）。
//!
//! 官方对应面：WinUI 3 平台控件 `HyperlinkButton`（SDK generic.xaml
//! Default style 直译）——裸 ContentPresenter、Background/BorderThickness 0
//! （四态底/描边全透明，换档空操作）、四态只换前景；rest =
//! SystemControlHyperlinkTextBrush = accent。**hover 语义是两级灰化去强调**
//! （accent → BaseMedium → BaseMediumLow，勘误注 3——非「下划线 hover」、
//! 非加深 accent）：本库落 `hyperlink_hover` / `hyperlink_pressed` 两槽
//! （HL-3）。
//!
//! 载体：button.rs `flat_text_button` 变体手法（透明底自拼 Frame、色档
//! 文字、focus ring——HL-4；迭代㉛随家族换 `WidgetAtom` 直构 + 显式
//! align2(CENTER_CENTER)，内容对齐组件规格——button.rs 模块载体句同款）；
//! 下划线**恒显**（官方 HyperlinkUnderlineVisible 默认 True 直译，hover
//! 不动下划线）。
//!
//! 坑注（与组件页同源）：
//!
//! - **光标手型无通道**：egui 无 per-widget cursor API——官方构造期
//!   SetCursor(MouseCursorHand) 无法对位，hover 无手型是与官方的可见差异项
//!   （HL-2）
//! - **url 不进 API**：本库无 URI 宿主语义，`NavigateUri` → Launcher 打开
//!   归调用方消费 `clicked()`（HL-2）
//! - **下划线载体 = epaint 文本布局位**（HL-1 实测定案，2026-11-20）：
//!   `WidgetText::underline()` 走 LayoutJob 的 underline stroke（epaint
//!   text_layout_types.rs TextFormat::underline），由文本布局器绘制、非
//!   字体位——内置字体链渲染实测在档（kittest 断言
//!   underline_renders_built_in_fonts 守回归：行内最大连续 accent 像素
//!   run ≥15 判别——下划线行实测 28 连续，替换字形描边行总像素恰 20 但
//!   逐字断续、最大连续 ~5，总像素阈值不可判别 r1-I1；删线即红已自证），
//!   **无需**手绘 1px 底线兜底；线色随文字色同源（官方 HyperlinkForeground
//!   同色系一致）
//! - **disabled 弱化是 painter 级整体 0.5×**：add_enabled(false) →
//!   Ui::disable() → painter.multiply_opacity(0.5)（egui ui.rs）作用于
//!   painter 整体——显式着色文本（text_muted 段色）**同样吃** 0.5 弱化
//!   （disabled 合成实测 ≈0.5×text_muted 叠底，dark ≈#3E4145 系），与
//!   设计色档表「text_muted + 框架弱化」一致（r2-N2 机制表述更正——原
//!   「段色烘焙不吃 alpha」与 egui 0.38 实况相反；flat_text_button 家族
//!   同况）

use egui::{
    Color32, CornerRadius, Frame, Response, Role, Stroke, Ui, Vec2, WidgetInfo, WidgetText,
};

use super::button::{button_atom, button_inner_margin, button_min_size, prev_pointer_state};
use super::paint_focus_ring;
use crate::palette::palette;
use crate::spec::CORNER_CONTROL;

/// 内距 (0,6)（官方 `HyperlinkButtonPadding` 0,6,0,7 上下差取小收敛——
/// BUTTON_PADDING 先例同型；值断言 tests/hyperlink_button.rs）
pub const HYPERLINK_PADDING: Vec2 = Vec2::new(0.0, 6.0);

/// 超链接钮：accent 文字恒下划线，hover/pressed 两级灰化。点击信号经
/// `clicked()` 归调用方（url 打开语义不进库——HL-2）。
///
/// a11y：`Role::Link` + label=文本（官方 AutomationControlType_Hyperlink
/// 直译）；键盘 Tab 聚焦 + Enter 激活（`.sense(Sense::click())` 保活——
/// 键盘激活 egui 集中处理，不随载体丢失）；聚焦画家族 focus ring（官方
/// 系统焦点矩形对位）。
pub fn hyperlink_button(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    let p = palette(ui.ctx().theme());
    let enabled = ui.is_enabled();
    let mut text = text.into();
    // a11y label 取原始文本（着色前的纯文本面）
    let label = text.text().to_owned();
    let id = ui.next_auto_id();
    // hover/pressed 取上一帧 response（真实 id 预读——家族 1 帧延迟，
    // 前景切换无淡入动画、1 帧后到位）
    let (hovered, pressed) = prev_pointer_state(ui.ctx(), id);
    // 四态只换前景（官方模板直译；判定序 disabled → pressed → hover → rest）
    let fg = if !enabled {
        p.text_muted
    } else if pressed {
        p.hyperlink_pressed
    } else if hovered {
        p.hyperlink_hover
    } else {
        p.accent
    };
    // 下划线恒显（HyperlinkUnderlineVisible 默认 True 直译——hover 不动；
    // 载体是 WidgetText::underline() 即 epaint 文本布局位，不随载体更换
    // 影响——HL-1）
    text = text.color(fg).underline();
    // 底全透明（官方 Background = 透明刷直译）；描边天然不产生（自拼帧无
    // 主题 frame——button.rs「自拼帧描边直填」坑注同源；原 suppress 通道
    // 随载体退役）；内距直填 HYPERLINK_PADDING（min_size 下限 = 主题
    // interact_size.y 28，与家族同法）
    let frame = Frame {
        fill: Color32::TRANSPARENT,
        inner_margin: button_inner_margin(HYPERLINK_PADDING, Stroke::NONE),
        corner_radius: CornerRadius::same(CORNER_CONTROL),
        ..Frame::default()
    };
    let resp = ui.add_enabled(
        enabled,
        button_atom(ui, text)
            .frame(frame)
            .min_size(button_min_size(Vec2::ZERO, ui)),
    );
    // a11y：Role::Link + label=文本（widget_info 自设——egui::Button 时代
    // 先白得 Role::Button 再覆盖，现直接单次自设，终态一致）
    resp.widget_info(|| WidgetInfo::labeled(Role::Link, enabled, &label));
    if resp.has_focus() {
        paint_focus_ring(ui, &resp, resp.rect, CORNER_CONTROL);
    }
    resp
}
