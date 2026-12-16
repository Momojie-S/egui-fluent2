//! Fluent DropDownButton（下拉按钮；规格：迭代 change 10-dropdown-button.md
//! 权威表，正典回写归 docs/dev/components/drop-down-button.md 文档阶段）。
//!
//! button 家族第四档（DefaultButtonStyle 档——半透明底 + 1px 描边）首个消费
//! 位：官方 = mux 库控件、button 家族最薄件（idl 零新增成员，行为 = Button
//! 平台点击开 flyout，「same behavior as a standard Button with a flyout
//! (only the appearance is different)」）。本库对位 = DefaultButtonStyle 档
//! 加文本右侧 chevron 加 menu_flyout **调用方编排**（DD-3：本体单函数，点击
//! 语义照传，弹层开态归调用方持——combo_box / split_button 家族口径）。
//!
//! 载体（button 家族手法，迭代㉛随家族换载体）：`egui::WidgetAtom` 直构 +
//! 显式 `.align2(CENTER_CENTER)`（内容对齐钉死为组件规格——button.rs
//! 模块载体句同款）+ atoms 富内容（文本 atom + chevron 字形 atom 两段分色
//! 分字号——官方两列网格 = egui 0.38 atom 布局对位，`.gap()` 承载官方
//! Margin 8）+ fill 每帧按状态算好直填自拼 Frame + hover 淡入 0.083s。
//! 键盘 Tab / Space / Enter 激活与焦点由 `.sense(Sense::click())`（含
//! FOCUSABLE）保活 + a11y 纯文本 label 由 widget_info 自设（DD-5：官方无
//! 专有键处理，Space/Enter 走 Button 基类 Click → 开层语义照传——键盘
//! 激活 egui 集中处理，不随载体丢失）。
//!
//! 坑注（与组件页同源）：
//!
//! - **家族首个带描边成员**（Default 档定义特征就是半透明底 + 1px 描边）：
//!   家族 fill-only 件描边天然不产生（自拼帧无 egui 主题 frame——button.rs
//!   「自拼帧描边直填」坑注同源）；本件 stroke 1px `border_default` 直填
//!   （三态一色——官方 rest/hover elevation 渐变收敛 + pressed 单色档收敛，
//!   色档表三态同值 → 三态钉一色；主题现役 active=border_focus 的档差一并
//!   钉平；原 scope 三态钉值手法随载体退役）。disabled 归 Inactive 同值
//!   直填 + 框架 disabled_alpha 弱化（combo 口径——egui 0.38 WidgetState
//!   无 Disabled 档）。内距按描边补偿公式 −1px（[`button_inner_margin`]——
//!   总内距仍 BUTTON_PADDING，内容沿 11px 嵌入零漂移）。「勿改用 builder
//!   `.stroke()`」陷阱句随 egui::Button 载体退役删除（自拼帧无该通道）
//! - **无 flyoutOpen 视觉态**（官方模板 CommonStates 只有四态）：弹层开时
//!   按钮外观不变、chevron 不转——勘误 4 勿误复刻
//! - **elevation 3px 渐变不可表达**（button 家族省略先例）：官方 rest/hover
//!   边框是纵向渐变（ControlElevationBorderBrush），egui 单色 Stroke 收敛
//!   `border_default`（官方实算 #2D2F32 与现役 #2C2F33 差 1——同 SplitButton
//!   口径「实算近现役值即复用不新增」）
//! - **light 档三态差异 ≤2 阶**：官方半透明刷在白底上的固有限度（hover
//!   #FCFCFC / pressed 与 disabled #FDFDFD 同值收敛）——light rest #FFFFFF
//!   形态由 1px 描边承担（官方原样）
//! - **弹层回退与官方的差别**（split_button 同口径）：下方无空间时按
//!   egui 缺省备选链换档；官方 BottomEdgeAlignedLeft（WinUI Gallery
//!   下拉按钮页的显式设置）同样会回退（首选、对侧、剩下两侧），差别
//!   在回退顺序与沿缘滑动——按官方规则落位用
//!   `menu_flyout_with_placement`（间距取官方常量，数值见 popup.rs 的
//!   `FLYOUT_MARGIN`；规则见该文件模块坑注）
//! - **ExpandCollapse a11y 语义无通道**（DD-6 尽力面结论）：官方
//!   IExpandCollapseProvider 直译期望落空——egui/accesskit 通道的 WidgetInfo
//!   字段表无 expand/collapse 状态位（combo_box ComboBox role 同源核销），
//!   开层语义不进读屏，坑注留档

use egui::{CornerRadius, Frame, Response, Role, Stroke, Ui, Vec2, WidgetInfo, WidgetText};

use super::button::{
    BUTTON_HEIGHT, button_atom, button_inner_margin, button_min_size, hover_fade_factor,
    prev_pointer_state,
};
use super::paint_focus_ring;
use crate::icons::{icon, icon_text};
use crate::palette::{mix_colors, palette};
use crate::spec::{BUTTON_PADDING, CORNER_CONTROL};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// chevron 槽边长 12（官方 ChevronIcon 12×12——AnimatedIcon 槽直译；fallback
/// FontSize 8 字体档不取）
const CHEVRON_SIZE: f32 = 12.0;
/// 文本与 chevron 的左隙 8（官方 ChevronIcon Margin 8,0,0,0 直译）
const CHEVRON_GAP: f32 = 8.0;

/// Fluent DropDownButton：文本 + 右侧 chevron 的下拉按钮（DefaultButtonStyle
/// 档）。点击返回 `Response`，**开层编排调用方拼**（菜单内容/开态全调用方
/// 持——[`crate::menu_flyout`] 现役 `open: &mut bool` 契约）：
///
/// ```text
/// let resp = drop_down_button(ui, text);
/// if resp.clicked() { *open = !*open; }   // 或 = true（跟 combo 口径）
/// if *open {
///     menu_flyout(ui, &resp, open, |ui| { … });
/// }
/// ```
///
/// 无 Flyout 时点击 = 调用方侧无事发生（官方静默语义——库不拦截）。
/// 键盘 Space/Enter 走 egui 焦点激活（`.sense(Sense::click())` 保活——
/// 模块载体句）→ clicked() 同路径（调用方分支不区分输入源，天然一致）。
pub fn drop_down_button(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    let p = palette(ui.ctx().theme());
    let enabled = ui.is_enabled();
    let text: WidgetText = text.into();
    let label = text.text().to_string();
    let id = ui.next_auto_id();
    let (hovered, pressed) = prev_pointer_state(ui.ctx(), id);
    // 色档（10-dropdown-button 色档表——DD-1 四槽消费）：底 rest/hover
    // /pressed 走 Palette control_fill 系；前景 rest/hover text_primary、
    // pressed 收敛 text_secondary（官方 TextFillSecondary）、disabled
    // text_muted；chevron rest text_secondary、hover/pressed 收敛
    // text_muted（官方 Tertiary；12px 小字形档差感知弱 + 家族文字三态
    // 收敛先例）
    let (target_bg, fg_color, chevron_color) = if pressed {
        (p.control_fill_pressed, p.text_secondary, p.text_muted)
    } else if hovered {
        (p.control_fill_hover, p.text_primary, p.text_muted)
    } else {
        (p.control_fill_default, p.text_primary, p.text_secondary)
    };
    // rest → 目标档淡入插值 0.083s（filled 手法——disabled 不进插值链）
    let factor = hover_fade_factor(ui.ctx(), id, hovered || pressed);
    let bg = if enabled {
        mix_colors(p.control_fill_default, target_bg, factor)
    } else {
        // disabled 档直落：底 = control_fill_disabled（Palette 字段）直填
        // 不进插值链 + 框架 disabled_alpha 弱化（add_enabled(false) 断交互
        // + 弱化，filled 家族口径）；描边三态一色无 disabled 独立档（egui
        // 无 Disabled 档——同值直填，模块坑注）
        p.control_fill_disabled
    };

    // 内容 = 文本 atom + chevron 字形 atom（官方两列网格 = egui atoms
    // 布局对位；gap 承载官方 Margin 8——两段分色分字号，读屏面由下方
    // widget_info 纯文本 label 覆盖）
    let text_widget = if enabled {
        text.color(fg_color)
    } else {
        text.color(p.text_muted)
    };
    let chevron_widget = icon_text(icon::CHEVRON_DOWN_SMALL, CHEVRON_SIZE).color(if enabled {
        chevron_color
    } else {
        p.text_muted
    });

    // Default 档定义特征：1px border_default 描边直填（DD-7，三态一色——
    // 原 scope 钉值随载体退役）；内距按描边补偿公式 −1px（总内距仍
    // BUTTON_PADDING，内容沿 11px 嵌入零漂移——button.rs 家族坑注同源）
    let stroke = Stroke::new(1.0, p.border_default);
    let frame = Frame {
        fill: bg,
        stroke,
        inner_margin: button_inner_margin(BUTTON_PADDING, stroke),
        corner_radius: CornerRadius::same(CORNER_CONTROL),
        ..Frame::default()
    };
    let atom = button_atom(ui, (text_widget, chevron_widget))
        .gap(CHEVRON_GAP)
        .frame(frame)
        .min_size(button_min_size(Vec2::new(0.0, BUTTON_HEIGHT), ui));
    let resp = if enabled {
        ui.add(atom)
    } else {
        ui.add_enabled(false, atom)
    };
    // a11y：role Button（官方 ControlType 随 Button）+ 纯文本 label 覆盖
    // （DD-6：egui 默认 label 是文本+图标拼串，E96E 码位不进读屏——
    // icon_button tip 兼 label 先例同构；ExpandCollapse 语义 egui 无
    // 通道，坑注）
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label.clone()));
    if resp.has_focus() {
        paint_focus_ring(ui, &resp, resp.rect, CORNER_CONTROL);
    }
    resp
}
