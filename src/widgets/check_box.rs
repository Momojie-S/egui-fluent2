//! Fluent 两态复选框（规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/check-box.md 文档阶段）。
//!
//! WinUI CheckBox：20×20 圆角 box + 2px 矢量对勾，**整行命中**（点文字也切换）。
//! 状态档判定与配色走 [`indicator`] 共享层（radio-button 迭代提炼，单源；
//! 判定顺序 disabled → pressed → hovered）；焦点时对 box（非整行）画 Outside
//! 焦点环（同经共享层）。选中态色阶走官方 opacity 阶梯（迭代㉑换轨：hover
//! = panel_bg→accent 0.9、pressed = 0.8，ACCENT_*_OPACITY 单源）；
//! disabled 弱化两层口径坑（底=框架单重弱化、选中标记=gamma×框架双重）
//! 正文见 [`indicator::DISABLED_ALPHA`] 旁坑注。

use egui::{
    Color32, CornerRadius, Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle,
    TextWrapMode, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use super::indicator::{self, IndicatorColors};
use crate::palette::palette;
use crate::spec::{CORNER_CONTROL, INTERACT_HEIGHT, ITEM_SPACING_X};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// box 20×20（WinUI CheckBox 尺度）
const CHECK_BOX_SIZE: f32 = 20.0;
/// 对勾笔画宽
const CHECK_MARK_STROKE: f32 = 2.0;
/// 对勾端点自 box 内缩（内缩出的正方形内走 ✓ 形两段线）
const CHECK_MARK_INSET: f32 = 4.0;

/// Fluent 两态复选框：整行命中（点文字也切换），20×20 box + 矢量对勾。
/// 状态档与几何规格见 docs/dev/components/check-box.md。
///
/// 与 egui 原生 `CheckBox` 同形签名（迁移成本零心智）；键盘 Space/Enter 切换
/// 由 egui 内建（`clicked()` 同时覆盖鼠标 + 键盘 + 无障碍点击，决策 7）。
pub fn check_box(ui: &mut Ui, checked: &mut bool, text: impl Into<WidgetText>) -> Response {
    let enabled = ui.is_enabled();

    // 整行命中区（box + gap + label 一个 Response，决策 2）；
    // box 垂直居中于 INTERACT_HEIGHT 行（几何表）
    let (row_rect, mut response) = ui.allocate_exact_size(
        vec2(ui.available_width(), INTERACT_HEIGHT),
        Sense::click(), // 自带 FOCUSABLE：Tab 可聚焦
    );
    let box_rect = Rect::from_center_size(
        pos2(row_rect.left() + CHECK_BOX_SIZE * 0.5, row_rect.center().y),
        vec2(CHECK_BOX_SIZE, CHECK_BOX_SIZE),
    );

    let text = text.into();
    let label = text.text().to_string();

    if response.clicked() {
        *checked = !*checked;
        response.mark_changed();
    }
    // AccessKit：role=CheckBox + checked 态（未选中也写 Toggled::False）
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, *checked, label.clone()));

    // ---- 状态档（10-ui 权威表）：判定与配色共享层单源（indicator.rs）----
    let pressed = response.is_pointer_button_down_on();
    let hovered = response.hovered();

    let state = indicator::indicator_state(enabled, pressed, hovered);
    let IndicatorColors {
        fill,
        border,
        mark,
        text: text_color,
    } = indicator::indicator_colors(palette(ui.ctx().theme()), state, *checked);

    if ui.is_rect_visible(row_rect) {
        let painter = ui.painter();
        if let Some(fill) = fill {
            painter.rect_filled(box_rect, CornerRadius::same(CORNER_CONTROL), fill);
        }
        if let Some(border) = border {
            painter.rect_stroke(
                box_rect,
                CornerRadius::same(CORNER_CONTROL),
                Stroke::new(indicator::INDICATOR_BORDER_WIDTH, border),
                StrokeKind::Inside,
            );
        }
        if *checked {
            paint_check_mark(painter, box_rect, mark);
        }

        // 文字：box 右侧 ITEM_SPACING_X 起，行内垂直居中；hover/pressed 不变色。
        // 字号走 Style 的 Body 档（= FONT_SIZE_BODY 14.0，经 install_styles 生效）
        let galley = text.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        );
        painter.galley(
            pos2(
                box_rect.right() + ITEM_SPACING_X,
                row_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            text_color,
        );

        // 焦点：对 box 画 Outside 环（Inside 在 accent 选中底上不可见，决策 5）
        if response.has_focus() {
            indicator::focus_ring(ui, &response, box_rect);
        }
    }

    response
}

/// 对勾：box 内缩 [`CHECK_MARK_INSET`] 的正方形，三点
/// `(left, mid_y) → (center_x, bottom) → (right, top)` 两段线（✓ 形，非三点共线）。
fn paint_check_mark(painter: &egui::Painter, box_rect: Rect, color: Color32) {
    let inner = box_rect.shrink(CHECK_MARK_INSET);
    let stroke = Stroke::new(CHECK_MARK_STROKE, color);
    painter.line_segment(
        [
            pos2(inner.left(), inner.center().y),
            pos2(inner.center().x, inner.bottom()),
        ],
        stroke,
    );
    painter.line_segment(
        [
            pos2(inner.center().x, inner.bottom()),
            pos2(inner.right(), inner.top()),
        ],
        stroke,
    );
}
