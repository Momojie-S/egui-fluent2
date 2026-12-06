//! Fluent 复选框（两态 / 三态）（规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/check-box.md 文档阶段）。
//!
//! WinUI CheckBox：20×20 圆角 box + 2px 矢量对勾，**整行命中**（点文字也切换）。
//! 状态档判定与配色走 [`indicator`] 共享层（radio-button 迭代提炼，单源；
//! 判定顺序 disabled → pressed → hovered）；焦点时对 box（非整行）画 Outside
//! 焦点环（同经共享层）。选中态色阶走官方 opacity 阶梯（迭代㉑换轨：hover
//! = panel_bg→accent 0.9、pressed = 0.8，ACCENT_*_OPACITY 单源）；
//! disabled 弱化两层口径坑（底=框架单重弱化、选中标记=gamma×框架双重）
//! 正文见 [`indicator::DISABLED_ALPHA`] 旁坑注。
//!
//! # 三态（可空布尔入口）
//!
//! 三个入口是「数据形态 × 点击循环」的 2×2：[`check_box`]（`&mut bool`，只有
//! 两态循环一种）、[`check_box_two_state`] 与 [`check_box_three_state`]
//! （`&mut Option<bool>`，两态 / 三态循环各一）。后两个共一个私有内核
//! [`check_box_nullable`]，显示完全共用；值 `Some(true)` 选中 / `Some(false)`
//! 未选 / `None` 不确定态（官方 IsChecked = null，显示与点击循环互相独立）。
//!
//! - 点击循环 = 官方 `ToggleButton::OnToggleImpl` 转移表直译
//!   （[`next_checked`]）：`None → Some(false)` 不看开关，`Some(true)` 才按
//!   开关分叉（两态循环回 `Some(false)`、三态循环进 `None`）。
//! - 不确定域配色复用选中域：配色选择位 = 「值不是 `Some(false)`」——方框底、
//!   描边、标记色四个交互档逐格同值，零新色槽。
//! - 横线走线段通道（[`paint_indeterminate_dash`]）：epaint 对轴对齐线段默认
//!   对齐像素网格——100% 缩放、方框落整数坐标时占 1 个像素行、上下各一行约
//!   11% 羽化，中线落在方框中心下方 0.5 像素。这是栅格化层的预期落点：勿改
//!   `Painter::line` 绕开取整，勿手调 y。
//! - 无障碍三值直通：`Some` 走 `WidgetInfo::selected`（Toggled True / False），
//!   `None` 走 `WidgetInfo::labeled`（selected 留空）——egui 对 CheckBox 角色
//!   写 `Toggled::Mixed`。这条规则不是文档化契约，「None → Mixed」的验收断言
//!   是升级哨兵。
//! - Microsoft Learn 文档与官方源码两处出入，按源码做：不确定态的显示与无障碍
//!   状态不读三态开关（文档写「必须设 IsThreeState」）；循环序是
//!   未选 → 选中 → 不确定态 → 未选（UI 自动化规范页写 On → Off →
//!   Indeterminate）。两处都未在 WinUI 实机验证。
//! - 父子联动不是库 API：「全选」父框用 [`check_box_two_state`]，父框值由
//!   调用方每帧按子项回算（不确定态 → 未选一步清空）。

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
/// 不确定态横线的中线长（官方动效视觉里的矢量线：合成空间中线长 17.3644
/// × 20/48 = 7.2352，取两位小数）
const INDETERMINATE_DASH_LENGTH: f32 = 7.24;
/// 不确定态横线的粗细（合成空间描边 2.94 × 20/48）
const INDETERMINATE_DASH_STROKE: f32 = 1.225;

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

/// Fluent 两态循环复选框（可空布尔入口）：整行命中（点文字也切换），20×20 box +
/// 矢量标记。值为 `None` 时显示不确定态——accent 实底 + 一条短横线（官方
/// IsChecked = null）；不确定态应由程序设置。点击循环：未选 ↔ 选中；从不确定态
/// 点击回到未选（官方 IsThreeState = false 的默认循环）。
/// 规格见 docs/dev/components/check-box.md。
pub fn check_box_two_state(
    ui: &mut Ui,
    checked: &mut Option<bool>,
    text: impl Into<WidgetText>,
) -> Response {
    check_box_nullable(ui, checked, false, text)
}

/// Fluent 三态复选框（可空布尔入口 + 三态循环）：显示与
/// [`check_box_two_state`] 相同；点击按 未选 → 选中 → 不确定态 → 未选 循环
/// （官方 IsThreeState = true）。
///
/// 官方设计指导：不确定态只应由程序设置，不建议让用户直接点出——「全选」
/// 父框用 [`check_box_two_state`]、由子项回算；本入口提供的是控件能力。
pub fn check_box_three_state(
    ui: &mut Ui,
    checked: &mut Option<bool>,
    text: impl Into<WidgetText>,
) -> Response {
    check_box_nullable(ui, checked, true, text)
}

/// 点击循环推进（官方 ToggleButton::OnToggleImpl 转移表直译）：
/// `None → Some(false)` 不看开关；`Some(true)` 才按开关分叉。
fn next_checked(checked: Option<bool>, three_state: bool) -> Option<bool> {
    match checked {
        None => Some(false),
        Some(true) if three_state => None,
        Some(true) => Some(false),
        Some(false) => Some(true),
    }
}

/// 可空布尔复选框内核：两薄入口共用。行脚手架与 [`check_box`] 同构（纯接线、
/// 零数值——几何与颜色全经具名常量与 indicator_colors）；改布局行为须两处同改。
///
/// 机械把关：新旧入口在 `Some` 两值、dark 五档 + light 两档下整图逐像素相等
/// 的对照断言常驻（tests/check_box.rs 的 E1-E8）——两份脚手架一旦漂移即红，
/// 不只靠读图。
fn check_box_nullable(
    ui: &mut Ui,
    checked: &mut Option<bool>,
    three_state: bool,
    text: impl Into<WidgetText>,
) -> Response {
    let enabled = ui.is_enabled();

    // 整行命中区（box + gap + label 一个 Response）；
    // box 垂直居中于 INTERACT_HEIGHT 行——同 check_box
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

    // 点击循环（官方 OnToggleImpl 转移表）
    if response.clicked() {
        *checked = next_checked(*checked, three_state);
        response.mark_changed();
    }
    let value = *checked;
    // AccessKit 三值：role=CheckBox；Some → selected（True / False，未选中也写
    // Toggled::False）；None → labeled（selected 留空，egui 对 CheckBox 角色写
    // Toggled::Mixed）
    response.widget_info(|| match value {
        Some(b) => WidgetInfo::selected(Role::CheckBox, enabled, b, label.clone()),
        None => WidgetInfo::labeled(Role::CheckBox, enabled, label.clone()),
    });

    // ---- 状态档：判定与配色共享层单源（indicator.rs）----
    let pressed = response.is_pointer_button_down_on();
    let hovered = response.hovered();

    let state = indicator::indicator_state(enabled, pressed, hovered);
    // 配色选择位：不确定域复用选中域（只看值是否为 Some(false)）
    let IndicatorColors {
        fill,
        border,
        mark,
        text: text_color,
    } = indicator::indicator_colors(palette(ui.ctx().theme()), state, value != Some(false));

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
        // 标记三叉：Some(true) 对勾 / None 横线 / Some(false) 无
        match value {
            Some(true) => paint_check_mark(painter, box_rect, mark),
            None => paint_indeterminate_dash(painter, box_rect, mark),
            Some(false) => {}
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

        // 焦点：对 box 画 Outside 环（同 check_box）
        if response.has_focus() {
            indicator::focus_ring(ui, &response, box_rect);
        }
    }

    response
}

/// 不确定态横线：方框内居中的一条水平线段（色同对勾）。线段通道——epaint 对
/// 轴对齐线段默认对齐像素网格，勿改 `Painter::line` 绕开取整、勿手调 y。
fn paint_indeterminate_dash(painter: &egui::Painter, box_rect: Rect, color: Color32) {
    let center = box_rect.center();
    let half = INDETERMINATE_DASH_LENGTH * 0.5;
    painter.line_segment(
        [
            pos2(center.x - half, center.y),
            pos2(center.x + half, center.y),
        ],
        Stroke::new(INDETERMINATE_DASH_STROKE, color),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 点击循环转移表六锚（官方 OnToggleImpl 转移表直译）+ 不确定态横线常量两值
    #[test]
    fn next_checked_transition_table_and_dash_constants() {
        assert_eq!(next_checked(Some(false), false), Some(true));
        assert_eq!(next_checked(Some(false), true), Some(true));
        assert_eq!(next_checked(Some(true), false), Some(false));
        assert_eq!(next_checked(Some(true), true), None);
        assert_eq!(next_checked(None, false), Some(false));
        assert_eq!(next_checked(None, true), Some(false));
        assert_eq!(INDETERMINATE_DASH_LENGTH, 7.24);
        assert_eq!(INDETERMINATE_DASH_STROKE, 1.225);
    }
}
