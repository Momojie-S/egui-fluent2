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
//! 载体（button 家族手法）：`egui::Button` + atoms 富内容（文本 atom +
//! chevron 字形 atom 两段分色分字号——官方两列网格 = egui 0.37 atom 布局
//! 对位，`.gap()` 承载官方 Margin 8）+ fill 每帧按状态算好再传 + hover 淡入
//! 0.083s。键盘 Tab / Space / Enter 激活与焦点由 egui 白得（DD-5：官方无
//! 专有键处理，Space/Enter 走 Button 基类 Click → 开层语义照传）。
//!
//! 坑注（与组件页同源）：
//!
//! - **本件是家族首个带描边成员**：家族 fill-only 坑注的
//!   `suppress_carrier_stroke` 全员压制手法在本件**不适用**——Default 档
//!   定义特征就是半透明底 + 1px 描边。走显式钉值通道：scope 内把主题三态
//!   `bg_stroke` 钉 `Stroke::new(1.0, border_default)`（inactive/hovered/
//!   active 统一——官方 rest/hover elevation 渐变收敛 + pressed 单色档收敛，
//!   色档表三态同值 → 三态钉一色；主题现役 active=border_focus 的档差一并
//!   钉平）。disabled 归 Inactive + 框架 disabled_alpha 弱化（combo 口径）
//!   ——egui 0.37 WidgetState 无 Disabled 档，disabled 落 Inactive 即被
//!   三态钉值覆盖。**勿改用 builder `.stroke()`**（家族陷阱坑注照旧：
//!   builder 后换值补偿不回退、响应矩形缩 2px）
//! - **无 flyoutOpen 视觉态**（官方模板 CommonStates 只有四态）：弹层开时
//!   按钮外观不变、chevron 不转——勘误 4 勿误复刻
//! - **elevation 3px 渐变不可表达**（button 家族省略先例）：官方 rest/hover
//!   边框是纵向渐变（ControlElevationBorderBrush），egui 单色 Stroke 收敛
//!   `border_default`（官方实算 #2D2F32 与现役 #2C2F33 差 1——同 SplitButton
//!   口径「实算近现役值即复用不新增」）
//! - **light 档三态差异 ≤2 阶**：官方半透明刷在白底上的固有限度（hover
//!   #FCFCFC / pressed 与 disabled #FDFDFD 同值收敛）——light rest #FFFFFF
//!   形态由 1px 描边承担（官方原样）
//! - **弹层位置坑注**（split_button / ASB 同文）：egui align_alternatives
//!   在下方无空间时翻屏向上——官方 Placement 语义无此翻转，偏差留档
//! - **ExpandCollapse a11y 语义无通道**（DD-6 尽力面结论）：官方
//!   IExpandCollapseProvider 直译期望落空——egui/accesskit 通道的 WidgetInfo
//!   字段表无 expand/collapse 状态位（combo_box ComboBox role 同源核销），
//!   开层语义不进读屏，坑注留档

use egui::{Response, Role, Stroke, Ui, Vec2, WidgetInfo, WidgetText};

use super::button::{BUTTON_HEIGHT, hover_fade_factor, prev_pointer_state};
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

/// 载体描边钉值（DD-7 家族首个带描边成员）：scope 内把主题三态
/// `bg_stroke` 显式钉 1px `border_default`——inactive/hovered/active 统一，
/// 框架补偿式按此宽预扣内距（布局不受扰）；disabled 落 Inactive 同被覆盖。
/// suppress 全员压制手法（filled/icon/flat）在本件不适用——见模块坑注
fn pin_carrier_stroke(ui: &mut Ui, p: &crate::palette::Palette) {
    let stroke = Stroke::new(1.0, p.border_default);
    let v = &mut ui.style_mut().visuals.widgets;
    v.inactive.bg_stroke = stroke;
    v.hovered.bg_stroke = stroke;
    v.active.bg_stroke = stroke;
}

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
/// 键盘 Space/Enter 走 egui Button 焦点激活 → clicked() 同路径（调用方
/// 分支不区分输入源，天然一致）。
pub fn drop_down_button(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    let p = palette(ui.ctx().theme());
    let enabled = ui.is_enabled();
    let text: WidgetText = text.into();
    let label = text.text().to_string();
    ui.scope(|ui| {
        // 内距 per-widget 生效：子 Ui 作用域覆盖主题 button_padding（egui
        // Button 无 padding API——button.rs 家族坑注同法）
        ui.style_mut().spacing.button_padding = BUTTON_PADDING;
        // 描边钉值（DD-7——scope 层钉值与 suppress 同构：补偿式读到一致
        // 宽度、几何不受扰；min_size 主导外沿、钉高 32 不撑破）
        pin_carrier_stroke(ui, p);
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
        let bg = mix_colors(p.control_fill_default, target_bg, factor);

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

        let frame = egui::Button::new((text_widget, chevron_widget))
            .gap(CHEVRON_GAP)
            .min_size(Vec2::new(0.0, BUTTON_HEIGHT))
            .corner_radius(CORNER_CONTROL);
        let resp = if enabled {
            ui.add(frame.fill(bg))
        } else {
            // disabled 档直落：底 = control_fill_disabled（Palette 字段）+
            // 框架 disabled_alpha 弱化（add_enabled(false) 断交互 + 弱化，
            // filled 家族口径）；描边走 Inactive 态钉值（egui 无 Disabled
            // 档——模块坑注）
            ui.add_enabled(false, frame.fill(p.control_fill_disabled))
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
    })
    .inner
}
