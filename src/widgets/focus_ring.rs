//! 键盘焦点环原语：`FOCUS_RING_WIDTH` px accent 描边，**Outside** 语义。
//!
//! 与 v0.1.0 旧实现的差异：旧版描边画在 rect **内侧**（Inside 语义），环与控件
//! 边框重叠——accent 选中底上 Inside accent 环完全不可见（r1 实证，见
//! check-box 迭代 overview 决策 5）。本实现改为 **Outside**：rect 外扩
//! [`FOCUS_RING_WIDTH`] 后描边、描边再朝外走（`StrokeKind::Outside`），环整体
//! 落在控件外侧、任何填充色上均可见。正典修订归 docs/dev/components/focus-ring.md
//! （文档回写随 3.5 文档阶段，本模块注释为当前唯一事实）。

use egui::{CornerRadius, Rect, Response, Stroke, StrokeKind, Ui};

use crate::palette::palette;
use crate::spec::FOCUS_RING_WIDTH;

/// 键盘焦点环：对 `rect` 外扩 [`FOCUS_RING_WIDTH`] 画 accent 描边（Outside，
/// 环不与控件内容重叠）。所有自绘控件收尾必调；`resp` 仅用于读主题。
/// `corner` 收 `u8`（四向同值）或 `CornerRadius`（分向——combo_box 本体
/// open 态连体直角联动用，底部两向随本体置 0）。
pub fn paint_focus_ring(ui: &Ui, resp: &Response, rect: Rect, corner: impl Into<CornerRadius>) {
    let p = palette(resp.ctx.theme());
    let w = FOCUS_RING_WIDTH;
    // 外角随外扩同步放大，保持与控件圆角同心
    let outer_corner = corner.into() + w as u8;
    ui.painter().rect_stroke(
        rect.expand(w),
        outer_corner,
        Stroke::new(w, p.accent),
        StrokeKind::Outside,
    );
}
