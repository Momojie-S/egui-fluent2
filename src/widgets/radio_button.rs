//! Fluent 单选钮（规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/radio-button.md 文档阶段）。
//!
//! WinUI RadioButton：20×20 圆 + 选中实心内点（12px，官方
//! `RadioButtonCheckGlyphSize`），**整行命中**（点文字也选中）。状态档判定与
//! 配色走 [`indicator`] 共享层（单源；判定顺序 disabled → pressed → hovered；
//! 选中态边框恒 1px 与填充同色——官方 `RadioButtonOuterEllipseStrokeSelected`
//! 同色画刷口径，描边与未选中档同一内缩半线宽画法）；焦点时对圆外接正方形画
//! Outside 焦点环（同经共享层）。
//!
//! radio 家族语义：**只选不取消**——翻转语义属 toggle 家族（check_box），不
//! 混入，否则 bool 组可被点成全不选。互斥不设组容器（非目标）：`radio_value`
//! 由同一 `&mut T` 天然保证，`radio_selected` 的取消由调用方组逻辑承担。
//! AccessKit 坑注：egui 对 RadioButton 只写 `set_toggled` 从不写 Selected 旗标
//! ——断言选中态用 `toggled() == Some(Toggled::True)`，勿断言 Selected 旗标。

use egui::{
    Rect, Response, Role, Sense, Stroke, TextStyle, TextWrapMode, Ui, WidgetInfo, WidgetText, pos2,
    vec2,
};

use super::indicator::{self, INDICATOR_BORDER_WIDTH, IndicatorColors};
use crate::palette::palette;
use crate::spec::{INTERACT_HEIGHT, ITEM_SPACING_X};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 圆 20×20（WinUI RadioButtonOuterEllipse 同尺度）
const RADIO_SIZE: f32 = 20.0;
/// 选中实心内点直径（官方 `RadioButtonCheckGlyphSize`）
const RADIO_DOT_DIAMETER: f32 = 12.0;

/// Fluent 单选钮（bool 入口）：整行命中，20×20 圆 + 选中实心内点（12px）。
/// 点击置 `*selected = true`（radio 语义：只选不取消；取消由调用方组逻辑承担）。
/// 键盘 Tab 聚焦 + Space/Enter 选中由 egui 内建（`clicked()` 同时覆盖鼠标 +
/// 键盘 + 无障碍点击，迭代决策 7）。
pub fn radio_selected(ui: &mut Ui, selected: &mut bool, text: impl Into<WidgetText>) -> Response {
    radio_value(ui, selected, true, text)
}

/// Fluent 单选钮（枚举入口，对齐 egui 原生 `radio_value` 习惯）：
/// 点击 alternative 时 `*selected = alternative`（同值点击无变化，Response 仍
/// 返回）；互斥由同一 `&mut T` 天然保证。
pub fn radio_value<T: PartialEq>(
    ui: &mut Ui,
    selected_value: &mut T,
    alternative: T,
    text: impl Into<WidgetText>,
) -> Response {
    let enabled = ui.is_enabled();

    // 整行命中区（圆 + gap + label 一个 Response，同 check_box 决策 2）；
    // 圆垂直居中于 INTERACT_HEIGHT 行（几何表）
    let (row_rect, mut response) = ui.allocate_exact_size(
        vec2(ui.available_width(), INTERACT_HEIGHT),
        Sense::click(), // 自带 FOCUSABLE：Tab 可聚焦
    );
    let circle_rect = Rect::from_center_size(
        pos2(row_rect.left() + RADIO_SIZE * 0.5, row_rect.center().y),
        vec2(RADIO_SIZE, RADIO_SIZE),
    );

    let text = text.into();
    let label = text.text().to_string();

    // AccessKit：role=RadioButton + selected 态（alternative 会移进
    // selected_value，选中比较须在赋值前算好）
    let mut selected = *selected_value == alternative;
    if response.clicked() && !selected {
        *selected_value = alternative;
        selected = true;
        response.mark_changed();
    }
    response
        .widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, selected, label.clone()));

    // ---- 状态档（10-ui 权威表）：判定与配色共享层单源（indicator.rs）----
    let pressed = response.is_pointer_button_down_on();
    let hovered = response.hovered();

    let state = indicator::indicator_state(enabled, pressed, hovered);
    let IndicatorColors {
        fill,
        border,
        mark,
        text: text_color,
    } = indicator::indicator_colors(palette(ui.ctx().theme()), state, selected);

    if ui.is_rect_visible(row_rect) {
        let painter = ui.painter();
        let center = circle_rect.center();
        let radius = RADIO_SIZE * 0.5;
        if let Some(fill) = fill {
            painter.circle_filled(center, radius, fill);
        }
        if let Some(border) = border {
            // 边框画在圆内侧（与 check_box rect_stroke Inside 同语义：半径内缩半线宽）
            painter.circle_stroke(
                center,
                radius - INDICATOR_BORDER_WIDTH * 0.5,
                Stroke::new(INDICATOR_BORDER_WIDTH, border),
            );
        }
        if selected {
            // 选中态 1px 与填充同色描边（官方 RadioButtonOuterEllipseStrokeSelected
            // 同色画刷；与未选中档同一内缩半线宽画法）——radio 个性，check_box
            // 选中态无描边（共享层 border 选中档恒 None）
            if let Some(fill) = fill {
                painter.circle_stroke(
                    center,
                    radius - INDICATOR_BORDER_WIDTH * 0.5,
                    Stroke::new(INDICATOR_BORDER_WIDTH, fill),
                );
            }
            painter.circle_filled(center, RADIO_DOT_DIAMETER * 0.5, mark);
        }

        // 文字：圆右侧 ITEM_SPACING_X 起，行内垂直居中；hover/pressed 不变色。
        // 字号走 Style 的 Body 档（= FONT_SIZE_BODY 14.0，经 install_styles 生效）
        let galley = text.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        );
        painter.galley(
            pos2(
                circle_rect.right() + ITEM_SPACING_X,
                row_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            text_color,
        );

        // 焦点：对圆外接正方形画 Outside 环（Inside 在 accent 选中底上不可见，
        // check-box 迭代决策 5）
        if response.has_focus() {
            indicator::focus_ring(ui, &response, circle_rect);
        }
    }

    response
}
