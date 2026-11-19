//! Fluent Separator 分隔线（横 / 竖；规格：docs/dev/components/separator.md）。
//!
//! 官方无 Separator 控件——锚 DividerStrokeColorDefault 刷（palette
//! `divider` 槽，迭代㉔ SE-1）与 menu_separator 现役手法
//! （allocate_exact_size 加 rect_filled）。纯装饰线：`Sense::hover`
//! 感知、挂 `Role::Splitter` 零成本节点（accesskit 0.25.2 无 Separator
//! 变体——Splitter 是实名，r1-I4 勘正；无名形态——分隔线无名语义）。
//!
//! 几何：线高/线宽 1px，间隙在**交叉方向**固定前后各 1px——横线总占高 3、
//! 竖线总占宽恒 3 与 `height` 无关（r2-N2 勘误钉死：height 语义 = 线高
//! 不含间隙，不得按参数生长占宽）。无圆角（hairline 装饰线非 bar）。

use egui::{Response, Role, Sense, Ui, WidgetInfo, vec2};

use crate::palette::palette;

/// 线高 / 线宽 1px（hairline；与交叉方向前后间隙同值但概念独立——
/// menu_separator 口径注记，不作两个常量）
const SEPARATOR_LINE: f32 = 1.0;

/// 横向分隔线：1px 全宽通边、纵向前后各 1px 间隙（总占高 3——menu_separator
/// 口径同型，add_space 承担）。色 `divider` 槽。
pub fn separator(ui: &mut Ui) -> Response {
    let p = palette(ui.ctx().theme());
    ui.add_space(SEPARATOR_LINE); // 纵向前间隙
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), SEPARATOR_LINE), Sense::hover());
    response.widget_info(|| WidgetInfo::new(Role::Splitter));
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, 0, p.divider);
    }
    ui.add_space(SEPARATOR_LINE); // 纵向后间隙
    response
}

/// 竖向分隔线：宽 1px 全高（`height` = 线高**不含间隙**）、横向前后各 1px
/// 间隙——**总占宽恒 3、与 height 无关**（线宽 1 + 间隙在交叉方向固定各 1，
/// r2-N2 勘误钉死；用于 horizontal 行内分隔两列）。色 `divider` 槽。
pub fn separator_vertical(ui: &mut Ui, height: f32) -> Response {
    let p = palette(ui.ctx().theme());
    ui.add_space(SEPARATOR_LINE); // 横向前间隙
    let (rect, response) = ui.allocate_exact_size(vec2(SEPARATOR_LINE, height), Sense::hover());
    response.widget_info(|| WidgetInfo::new(Role::Splitter));
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, 0, p.divider);
    }
    ui.add_space(SEPARATOR_LINE); // 横向后间隙
    response
}
