//! 深浅双 Style 构造（docs/dev/README.md、foundations/style.md）：token → egui Style 槽位的唯一映射点。

use crate::fonts::BOLD_FAMILY;
use crate::palette::palette;
use egui::{
    Context, CornerRadius, FontFamily, FontId, Shadow, Style, TextStyle, Theme, Vec2, Visuals,
    style::Selection,
};

/// 深浅各一份完整 Style（增量构造：基于 `Style::default()` + 对应基线 `Visuals`，
/// **禁止白手 new**——保住 egui 0.38 的内建槽位 `ImeComposition`（中文输入组合串
/// 下划线配色，中文场景核心）/ `text_edit_bg_color` / `disabled_alpha` /
/// `weak_text_alpha` / `code: CodeVisuals` 等）
fn build_style(theme: Theme) -> Style {
    let p = palette(theme);
    // 增量构造：visuals 显式给出，其余槽位取 Style::default() 再逐段覆盖（见下方）
    let mut style = Style {
        visuals: match theme {
            Theme::Dark => Visuals::dark(),
            Theme::Light => Visuals::light(),
        },
        ..Style::default()
    };

    let v = &mut style.visuals;
    v.window_fill = p.window_bg;
    v.panel_fill = p.panel_bg;
    v.extreme_bg_color = p.input_bg;
    v.text_edit_bg_color = Some(p.input_bg);
    v.faint_bg_color = p.faint_bg;
    v.code.bg_color = p.code_bg;
    v.window_stroke = egui::Stroke::new(1.0, p.border_default);
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(8);
    // 选区/光标全局槽位（text-box 迭代决策 7）：选区底 = accent（官方
    // SystemAccentColor）、选中文本色 = accent_fg；光标 1px accent（WinUI 无
    // caret 级资源，取 accent 为 Win11 惯例）。装配在此，后续多行/密码免费继承
    v.selection = Selection {
        bg_fill: p.accent,
        stroke: egui::Stroke::new(1.0, p.accent_fg),
    };
    v.text_cursor.stroke = egui::Stroke::new(1.0, p.accent);
    v.hyperlink_color = p.accent;
    v.warn_fg_color = p.warning;
    v.error_fg_color = p.danger;
    v.weak_text_color = Some(p.text_secondary);
    // disabled_alpha 保持 0.5 默认；window 阴影保持默认（深色下阴影几乎不可见）；
    // popup 阴影清零——弹层层级 = 色块差（layer_bg）+ 1px 描边，阴影不是设计手段
    v.popup_shadow = Shadow::NONE;

    let w = &mut v.widgets;
    // 非交互区：正文文字 + 分隔线/缩进线（bg_stroke）
    w.noninteractive.fg_stroke = egui::Stroke::new(1.0, p.text_primary);
    w.noninteractive.bg_stroke = egui::Stroke::new(1.0, p.border_strong);
    // inactive：按钮/列表行静置态
    w.inactive.weak_bg_fill = p.panel_bg;
    w.inactive.bg_fill = p.panel_bg;
    w.inactive.bg_stroke = egui::Stroke::new(1.0, p.border_default);
    w.inactive.fg_stroke = egui::Stroke::new(1.0, p.text_primary);
    w.inactive.corner_radius = CornerRadius::same(4);
    // hovered：悬停上浮
    w.hovered.weak_bg_fill = p.hover_bg;
    w.hovered.bg_fill = p.hover_bg;
    w.hovered.bg_stroke = egui::Stroke::new(1.0, p.border_default);
    w.hovered.fg_stroke = egui::Stroke::new(1.0, p.text_primary);
    w.hovered.corner_radius = CornerRadius::same(4);
    // active：按下态（pressed_bg=hover 再进一档（Subtle 递进型），Fluent Subtle Tertiary；选中/聚焦
    // 淡底走 selected_bg/selection.stroke，不混用同一档）
    w.active.weak_bg_fill = p.pressed_bg;
    w.active.bg_fill = p.pressed_bg;
    w.active.bg_stroke = egui::Stroke::new(1.0, p.border_focus);
    w.active.fg_stroke = egui::Stroke::new(1.0, p.text_primary);
    w.active.corner_radius = CornerRadius::same(4);
    // open：ComboBox 等展开态（未设置会回退 egui 默认灰，脱离 palette）；
    // disabled 无独立档（0.38 走 Visuals::disable() 自动灰化）
    w.open = w.hovered;

    // 间距节奏（4px 网格）
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.interact_size.y = 28.0;
    // 滚动样式基建（迭代㊵ scroll_viewer）：官方滚动容器无边缘渐晕面（内容
    // 延伸由滚动条本身指示）——egui 内建 fade 清零（全局通道唯一，fade 无
    // per-area 开关；scroll_viewer 基建接管该值。连带申报：未迁移 6 使用点
    // 过渡态失去渐晕，迁移批收口）
    style.spacing.scroll.fade.strength = 0.0;
    // 界面文字不可选中（egui 默认 true 使所有 Label 悬浮显示 I-beam 编辑光标，
    // chrome 文字像编辑态）；内容区按需显式 `Label::selectable(true)`
    style.interaction.selectable_labels = false;
    // 首显延迟 0.8s（官方默认系统档直译：SPI_GETMOUSEHOVERTIME 默认 400ms ×2
    // ——用户系统可变但系统参数不可读，钉直译值；egui 内建默认 0.5s；
    // 波及全部 tooltip 链——含调用方残余的 on_hover_text）
    style.interaction.tooltip_delay = 0.8;

    // 字阶（FontId.size = 逻辑像素，无 CSS pt 换算）
    // Heading 用 ui-bold 命名族（Segoe Bold → 兜底字重，族名不变）
    style.text_styles = [
        (
            TextStyle::Heading,
            FontId::new(16.0, FontFamily::Name(BOLD_FAMILY.into())),
        ),
        (TextStyle::Body, FontId::proportional(14.0)),
        (TextStyle::Button, FontId::proportional(14.0)),
        (TextStyle::Small, FontId::proportional(12.0)),
        (TextStyle::Monospace, FontId::monospace(13.0)),
    ]
    .into();

    style
}

/// 深浅各装一份 Style（`set_style_of` 已含 visuals/spacing/text_styles，不做
/// 两次赋值），随后按偏好 [`apply_preference`] 生效；setup 阶段调用避免首帧闪烁
pub fn install_styles(ctx: &Context) {
    ctx.set_style_of(Theme::Dark, build_style(Theme::Dark));
    ctx.set_style_of(Theme::Light, build_style(Theme::Light));
}

/// 主题偏好生效（`System` 偏好下 egui 自动跟随 OS 深浅）；每次偏好变更时调用
pub fn apply_preference(ctx: &Context, pref: egui::ThemePreference) {
    ctx.set_theme(pref);
}
