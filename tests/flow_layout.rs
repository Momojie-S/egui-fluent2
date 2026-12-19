//! flow_layout / adaptive_flow_layout 断言（迭代㊾「FlowLayout / AdaptiveFlowLayout」
//! T1 断言先行——设计定稿 `.temp/changes/2026-12-17-flow-layout/`）。
//!
//! 断言面：40-acceptance.md §一 A1-A4 / B1-B18 / C1-C17 / D1-D4 / E1-E3（共 46 条，
//! 值逐字取自 50-plan.md §3 值前置块；几何/常量规格源 10-ui.md §2/§4）。
//! 快照面（T3 追加）：40-acceptance.md §二 S1-S4 共 4 个快照测试函数
//! （`fl-dark-flow-mixed` / `fl-dark-flow-labels` / `fl-dark-adaptive-cards` /
//! `fl-light-adaptive-clamp`），夹具 `build_snapshot` 与断言夹具同构。
//!
//! 确定性来源：`common::context_setup` 装库样式（Builtin 字体链 = Ubuntu-Light，
//! 由 dev-dependencies 的 eframe `default_fonts` 启用；label/按钮度量以 Builtin
//! Ubuntu-Light 实测值为准——correction-1）、`.allow_missing_glyphs()`、
//! `with_theme(Theme::Dark)`、`with_options(common::snapshot_opts().clone())`；
//! D1 像素采样持 `RENDER_LOCK` 串行（wgpu 头less 并行崩家规）。几何断言全部相对
//! 容器 `response.rect.min`，容差 ±0.5。
//!
//! 夹具：`harness_dark`（336×900 窗 + `CentralPanel` 零内边距 fill frame → avail 320）；
//! `fixed_host(ui, width, add)`（`allocate_ui_with_layout` + `set_min_width`/`set_max_width`
//! 钉死可用宽）；`rel(rect, origin)` 相对矩形。D1 采样点载体：容器只放左侧一个小项，
//! 中心落空白背景（Adaptive 不用 simple_card 满铺）。
mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui::{
    Align, InnerResponse, Layout, Pos2, Rect, Response, Sense, TextWrapMode, Ui, Vec2, vec2,
};
use egui_kittest::kittest::{NodeT, Queryable};

use egui_fluent2::{AdaptiveFlowLayout, FlowLayout};

/// 几何断言容差（40 §0：坐标容差 ±0.5）。
const TOL: f32 = 0.5;

/// C12/C16 卡内长 label 文本（逐字：10-ui §2.3 / 40 §一）。
const LONG_CELL_LABEL: &str = "a very long label that wraps inside the card cell";
/// B17 子 Ui 长 label 文本（逐字：40 §一 B17）。
const LONG_FLOW_LABEL: &str = "a very long label that wraps inside the flow container";

/// B1/B2/B3 混合尺寸 5 项（逐字：40 §一）。
static FLOW_MIXED: [(f32, f32); 5] = [
    (80.0, 20.0),
    (100.0, 40.0),
    (90.0, 30.0),
    (70.0, 50.0),
    (120.0, 20.0),
];
/// B4 严格 `>` 边界 2 项。
static FLOW_BOUNDARY: [(f32, f32); 2] = [(80.0, 20.0), (100.0, 30.0)];
/// B5/B15 首项超宽 2 项。
static FLOW_OVERSIZED: [(f32, f32); 2] = [(120.0, 20.0), (40.0, 20.0)];
/// C1/C2/C6/C12/C14/C15 混合高度 5 项。
static H_MIXED: [f32; 5] = [20.0, 40.0, 30.0, 25.0, 15.0];
/// C3/C4/C5 五个 20 高项。
static H_FIVE_20: [f32; 5] = [20.0, 20.0, 20.0, 20.0, 20.0];
/// C8 两个 20 高项。
static H_TWO_20: [f32; 2] = [20.0, 20.0];
/// C9/C17 三个 20 高项。
static H_THREE_20: [f32; 3] = [20.0, 20.0, 20.0];

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃——D1 像素渲染经此锁全局串行
/// （separator/card 家规）。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

// ---------------------------------------------------------------------------
// 夹具
// ---------------------------------------------------------------------------

/// dark 主题几何断言 harness：336×900 窗 + CentralPanel（avail=320），装库样式、
/// Builtin 字体链、缺字形替换形（CJK 文本不 panic）。
///
/// 面板用零内边距的 frame（保留 panel_bg 填充）：kittest 根 Ui 自带 8px 外边距，
/// 默认 `CentralPanel` 再缩 8px 会得 avail=304；零内边距后 336−16（kittest 外边距）
/// = 320，与 40 §0「336×900 → avail 320」同值。
fn harness_dark(mut add: impl FnMut(&mut Ui) + 'static) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(336.0, 900.0))
        .with_theme(egui::Theme::Dark)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui(move |ui| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(egui_fluent2::palette(egui::Theme::Dark).panel_bg))
                .show(ui, |ui| add(ui));
        })
}

/// 固定宽宿主：可用宽钉死到 `width`（40 §0 夹具）。
fn fixed_host<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> (Rect, R) {
    let r = ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
        ui.set_min_width(width);
        ui.set_max_width(width);
        add(ui)
    });
    (r.response.rect, r.inner)
}

/// 相对矩形：返回相对 `origin` 的 (x, y, w, h)。
fn rel(rect: Rect, origin: Pos2) -> (f32, f32, f32, f32) {
    (
        rect.left() - origin.x,
        rect.top() - origin.y,
        rect.width(),
        rect.height(),
    )
}

/// 四元组 (x, y, w, h) ±0.5 比对（50-plan §3 值前置块逐字谓词）。
#[track_caller]
fn assert_rect(actual: (f32, f32, f32, f32), x: f32, y: f32, w: f32, h: f32) {
    let (ax, ay, aw, ah) = actual;
    assert!(
        (ax - x).abs() <= TOL
            && (ay - y).abs() <= TOL
            && (aw - w).abs() <= TOL
            && (ah - h).abs() <= TOL,
        "rect 不符：实测 x={ax:.1} y={ay:.1} w={aw:.1} h={ah:.1}；\
         预期 x={x:.1} y={y:.1} w={w:.1} h={h:.1}（容差 ±{TOL}）"
    );
}

/// 绝对矩形四边 ±0.5 比对（等价/两载体对照用）。
#[track_caller]
fn assert_rect_close(got: Rect, want: Rect, what: &str) {
    assert!(
        (got.left() - want.left()).abs() <= TOL
            && (got.top() - want.top()).abs() <= TOL
            && (got.right() - want.right()).abs() <= TOL
            && (got.bottom() - want.bottom()).abs() <= TOL,
        "{what}：实测 [{},{}]–[{},{}]，预期 [{},{}]–[{},{}]",
        got.left(),
        got.top(),
        got.right(),
        got.bottom(),
        want.left(),
        want.top(),
        want.right(),
        want.bottom(),
    );
}

/// 父 Ui 风格快照（B12/C14 隔离断言用）。
#[derive(Clone, Copy, Debug, PartialEq)]
struct UiStyleSnapshot {
    item_spacing: Vec2,
    wrap_mode: Option<TextWrapMode>,
}

fn ui_style_snapshot(ui: &Ui) -> UiStyleSnapshot {
    UiStyleSnapshot {
        item_spacing: ui.spacing().item_spacing,
        wrap_mode: ui.style().wrap_mode,
    }
}

/// 面板宽度（320）下运行默认 `flow_layout` 的 exact 项并捕获容器/项 rect。
fn run_flow_exact(sizes: &'static [(f32, f32)]) -> (Rect, Vec<Rect>) {
    let captured: Rc<RefCell<(Rect, Vec<Rect>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new())));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let mut items = Vec::new();
        let outer = egui_fluent2::flow_layout(ui, |ui| {
            for &(w, h) in sizes {
                items.push(ui.allocate_exact_size(vec2(w, h), Sense::hover()).0);
            }
        })
        .response
        .rect;
        *sink.borrow_mut() = (outer, items);
    });
    harness.run();
    let c = captured.borrow();
    (c.0, c.1.clone())
}

/// 固定宽宿主内运行默认 `flow_layout` 的 exact 项。
fn run_flow_in_host(width: f32, sizes: &'static [(f32, f32)]) -> (Rect, Vec<Rect>) {
    let captured: Rc<RefCell<(Rect, Vec<Rect>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new())));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, items)) = fixed_host(ui, width, |ui| {
            let mut items = Vec::new();
            let outer = egui_fluent2::flow_layout(ui, |ui| {
                for &(w, h) in sizes {
                    items.push(ui.allocate_exact_size(vec2(w, h), Sense::hover()).0);
                }
            })
            .response
            .rect;
            (outer, items)
        });
        *sink.borrow_mut() = (outer, items);
    });
    harness.run();
    let c = captured.borrow();
    (c.0, c.1.clone())
}

/// 固定宽宿主内运行默认 `flow_layout` 的 "itemN" text label 项。
fn run_flow_labels_in_host(width: f32, count: usize) -> (Rect, Vec<Rect>) {
    let captured: Rc<RefCell<(Rect, Vec<Rect>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new())));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, items)) = fixed_host(ui, width, |ui| {
            let mut items = Vec::new();
            let outer = egui_fluent2::flow_layout(ui, |ui| {
                for i in 0..count {
                    items.push(ui.label(format!("item{i}")).rect);
                }
            })
            .response
            .rect;
            (outer, items)
        });
        *sink.borrow_mut() = (outer, items);
    });
    harness.run();
    let c = captured.borrow();
    (c.0, c.1.clone())
}

/// 固定宽宿主内运行 `AdaptiveFlowLayout`（cell 内容 = `available_width × h` exact 项），
/// 捕获容器 rect、各 cell rect、以及各 `.item` 闭包内读到的 `available_width`（item_w 通道）。
#[allow(clippy::type_complexity)] // Rc<RefCell<三字段捕获槽>> 豁免（navigation_view 先例）
fn run_adaptive_exact(
    width: f32,
    layout: AdaptiveFlowLayout,
    heights: &'static [f32],
) -> (Rect, Vec<Rect>, Vec<f32>) {
    let captured: Rc<RefCell<(Rect, Vec<Rect>, Vec<f32>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new(), Vec::new())));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let mut cells = Vec::new();
        let mut inside_widths = Vec::new();
        let (_, outer) = fixed_host(ui, width, |ui| {
            layout
                .show(ui, |flow| {
                    for &h in heights {
                        let cell = flow.item(|ui| {
                            let w = ui.available_width();
                            inside_widths.push(w);
                            ui.allocate_exact_size(vec2(w, h), Sense::hover()).0
                        });
                        cells.push(cell.response.rect);
                    }
                })
                .response
                .rect
        });
        *sink.borrow_mut() = (outer, cells, inside_widths);
    });
    harness.run();
    let c = captured.borrow();
    (c.0, c.1.clone(), c.2.clone())
}

/// A2：薄函数 / builder `new().show` 两形态的 flow 几何捕获。
fn run_flow_thin_or_new(use_builder: bool, sizes: &'static [(f32, f32)]) -> (Rect, Vec<Rect>) {
    let captured: Rc<RefCell<(Rect, Vec<Rect>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new())));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let mut items = Vec::new();
        let outer = if use_builder {
            FlowLayout::new()
                .show(ui, |ui| {
                    for &(w, h) in sizes {
                        items.push(ui.allocate_exact_size(vec2(w, h), Sense::hover()).0);
                    }
                })
                .response
                .rect
        } else {
            egui_fluent2::flow_layout(ui, |ui| {
                for &(w, h) in sizes {
                    items.push(ui.allocate_exact_size(vec2(w, h), Sense::hover()).0);
                }
            })
            .response
            .rect
        };
        *sink.borrow_mut() = (outer, items);
    });
    harness.run();
    let c = captured.borrow();
    (c.0, c.1.clone())
}

/// A2：薄函数 / builder `new().show` 两形态的 adaptive 几何捕获。
fn run_adaptive_thin_or_new(use_builder: bool, heights: &'static [f32]) -> (Rect, Vec<Rect>) {
    let captured: Rc<RefCell<(Rect, Vec<Rect>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new())));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let mut cells = Vec::new();
        let outer = if use_builder {
            AdaptiveFlowLayout::new()
                .show(ui, |flow| {
                    for &h in heights {
                        let cell = flow.item(|ui| {
                            let w = ui.available_width();
                            ui.allocate_exact_size(vec2(w, h), Sense::hover()).0
                        });
                        cells.push(cell.response.rect);
                    }
                })
                .response
                .rect
        } else {
            egui_fluent2::adaptive_flow_layout(ui, |flow| {
                for &h in heights {
                    let cell = flow.item(|ui| {
                        let w = ui.available_width();
                        ui.allocate_exact_size(vec2(w, h), Sense::hover()).0
                    });
                    cells.push(cell.response.rect);
                }
            })
            .response
            .rect
        };
        *sink.borrow_mut() = (outer, cells);
    });
    harness.run();
    let c = captured.borrow();
    (c.0, c.1.clone())
}

// ---------------------------------------------------------------------------
// A 组：常量与签名
// ---------------------------------------------------------------------------

/// A1：5 组件常量逐字（50-plan §3 A 组值前置块）。
#[test]
fn a1_component_constants_match_spec() {
    assert_eq!(egui_fluent2::FLOW_LAYOUT_DEFAULT_HORIZONTAL_SPACING, 10.0);
    assert_eq!(egui_fluent2::FLOW_LAYOUT_DEFAULT_VERTICAL_SPACING, 10.0);
    assert_eq!(
        egui_fluent2::ADAPTIVE_FLOW_LAYOUT_DEFAULT_WIDGET_MINIMUM_WIDTH,
        200.0
    );
    assert_eq!(
        egui_fluent2::ADAPTIVE_FLOW_LAYOUT_DEFAULT_HORIZONTAL_SPACING,
        10.0
    );
    assert_eq!(
        egui_fluent2::ADAPTIVE_FLOW_LAYOUT_DEFAULT_VERTICAL_SPACING,
        10.0
    );
    // 无 ADAPTIVE_FLOW_LAYOUT_DEFAULT_WIDGET_MAXIMUM_WIDTH 常量（r1 评审 M-4 删去）
}

/// A2：薄函数与 builder `new().show` 产出的 item rect 集合逐项相等（同 allocate 序列）。
#[test]
fn a2_thin_functions_equal_builders() {
    let (thin_outer, thin_items) = run_flow_thin_or_new(false, &FLOW_MIXED);
    let (new_outer, new_items) = run_flow_thin_or_new(true, &FLOW_MIXED);
    assert_rect_close(thin_outer, new_outer, "A2 Flow 容器 rect 等价");
    assert_eq!(thin_items.len(), new_items.len(), "A2 Flow 项数相等");
    assert_eq!(
        thin_items.len(),
        FLOW_MIXED.len(),
        "A2 Flow 项数 == 5（FLOW_MIXED.len()）"
    );
    for (i, (thin, built)) in thin_items.iter().zip(new_items.iter()).enumerate() {
        assert_rect_close(*thin, *built, &format!("A2 Flow 项 {i} rect 等价"));
    }

    let (thin_outer, thin_cells) = run_adaptive_thin_or_new(false, &H_MIXED);
    let (new_outer, new_cells) = run_adaptive_thin_or_new(true, &H_MIXED);
    assert_rect_close(thin_outer, new_outer, "A2 Adaptive 容器 rect 等价");
    assert_eq!(thin_cells.len(), new_cells.len(), "A2 Adaptive cell 数相等");
    assert_eq!(
        thin_cells.len(),
        H_MIXED.len(),
        "A2 Adaptive cell 数 == 5（H_MIXED.len()）"
    );
    for (i, (thin, built)) in thin_cells.iter().zip(new_cells.iter()).enumerate() {
        assert_rect_close(*thin, *built, &format!("A2 Adaptive cell {i} rect 等价"));
    }
}

/// A3：builder 链生效（字段落槽正确性由 B6 / C2 / C4 / C6 几何钉死；本测锁 builder
/// 链值可与默认值区分，以及 `.widget_maximum_width(None)` 清除封顶的语义）。
#[test]
fn a3_builder_chains_apply() {
    // 与默认值可区分；字段落槽（h_sp=4 / v_sp=6）由 B6 几何（item1 y=26、item2 y=62）钉死
    let flow = FlowLayout::new()
        .horizontal_spacing(4.0)
        .vertical_spacing(6.0);
    assert_ne!(flow, FlowLayout::new(), "FlowLayout 参数生效（非默认值）");
    assert_ne!(
        flow,
        FlowLayout::new().horizontal_spacing(4.0),
        "FlowLayout vertical_spacing(6.0) 生效（与仅设水平间距不同）"
    );

    // 与默认值可区分；字段落槽（min150 / max120）由 C2 / C4 几何钉死
    let adaptive = AdaptiveFlowLayout::new()
        .widget_minimum_width(150.0)
        .widget_maximum_width(Some(120.0))
        .horizontal_spacing(10.0)
        .vertical_spacing(10.0);
    assert_ne!(
        adaptive,
        AdaptiveFlowLayout::new(),
        "AdaptiveFlowLayout 参数生效（非默认值）"
    );
    assert_ne!(
        adaptive,
        AdaptiveFlowLayout::new().widget_minimum_width(150.0),
        "AdaptiveFlowLayout widget_maximum_width(Some(120.0)) 生效（与仅设最小宽不同）"
    );

    // 清除封顶：Some(120.0) 后 .widget_maximum_width(None) 值回默认 None（与 new() 相等）
    let cleared = AdaptiveFlowLayout::new()
        .widget_maximum_width(Some(120.0))
        .widget_maximum_width(None);
    assert_eq!(
        cleared,
        AdaptiveFlowLayout::new(),
        ".widget_maximum_width(None) 清除封顶（值回默认 None）"
    );

    let min150 = AdaptiveFlowLayout::new()
        .widget_minimum_width(150.0)
        .horizontal_spacing(10.0)
        .vertical_spacing(10.0);
    assert_ne!(min150, AdaptiveFlowLayout::new(), "min150 链生效");

    // impl Into<Option<f32>>：f32 直传形态也接受
    let _direct: AdaptiveFlowLayout = AdaptiveFlowLayout::new().widget_maximum_width(120.0);
}

/// A4：`Default` 与 `new()` 等价。
#[test]
fn a4_default_equals_new() {
    assert_eq!(FlowLayout::default(), FlowLayout::new());
    assert_eq!(AdaptiveFlowLayout::default(), AdaptiveFlowLayout::new());
}

// ---------------------------------------------------------------------------
// B 组：FlowLayout 几何
// ---------------------------------------------------------------------------

/// B1：容器撑满可用宽、高 = 内容总高（W=320 混合 5 项 → 320×100）。
#[test]
fn b1_container_fills_available_width_and_content_height() {
    let (outer, items) = run_flow_exact(&FLOW_MIXED);
    assert_eq!(items.len(), 5, "5 个载体项");
    assert_rect(rel(outer, outer.min), 0.0, 0.0, 320.0, 100.0);
}

/// B2：行分配逐项（首行 3 项、第二行 2 项）。
#[test]
fn b2_row_assignment() {
    let (outer, items) = run_flow_exact(&FLOW_MIXED);
    assert_eq!(items.len(), 5, "5 个载体项");
    let origin = outer.min;
    assert_rect(rel(items[0], origin), 0.0, 0.0, 80.0, 20.0);
    assert_rect(rel(items[1], origin), 90.0, 0.0, 100.0, 40.0);
    assert_rect(rel(items[2], origin), 200.0, 0.0, 90.0, 30.0);
    assert_rect(rel(items[3], origin), 0.0, 50.0, 70.0, 50.0);
    assert_rect(rel(items[4], origin), 80.0, 50.0, 120.0, 20.0);
}

/// B3：行高 = 行内最高项、行内左上对齐（不垂直居中）。
#[test]
fn b3_row_height_is_max_and_items_top_aligned() {
    let (outer, items) = run_flow_exact(&FLOW_MIXED);
    assert_eq!(items.len(), 5, "5 个载体项");
    let origin = outer.min;
    assert!(
        (items[1].height() - 40.0).abs() <= TOL,
        "item1 自然高 40（首行最高项；行高 40 由下一行 y=50 / 容器高 100 间接断言）"
    );
    assert!(
        (items[0].top() - origin.y).abs() <= TOL,
        "item0 顶对齐 y=0（行高 40 时不垂直居中）"
    );
    assert!(
        (items[2].top() - origin.y).abs() <= TOL,
        "item2 顶对齐 y=0（行高 40 时不垂直居中）"
    );
    assert!(
        (items[3].top() - origin.y - 50.0).abs() <= TOL,
        "首行高 40 + 行间距 10 → 第 2 行 y=50"
    );
    assert!(
        (outer.height() - 100.0).abs() <= TOL,
        "第 2 行高 50 → 容器高 100（40 + 10 + 50）"
    );
}

/// B4：换行严格 `>`（W=190 恰满不换行；W=189 换行）。
#[test]
fn b4_wrap_strictly_greater_than() {
    let (outer190, items190) = run_flow_in_host(190.0, &FLOW_BOUNDARY);
    assert_eq!(items190.len(), 2, "W=190 载体项数");
    let origin = outer190.min;
    assert_rect(rel(outer190, origin), 0.0, 0.0, 190.0, 30.0);
    assert_rect(rel(items190[0], origin), 0.0, 0.0, 80.0, 20.0);
    assert_rect(rel(items190[1], origin), 90.0, 0.0, 100.0, 30.0);

    let (outer189, items189) = run_flow_in_host(189.0, &FLOW_BOUNDARY);
    assert_eq!(items189.len(), 2, "W=189 载体项数");
    let origin = outer189.min;
    assert_rect(rel(outer189, origin), 0.0, 0.0, 189.0, 60.0);
    assert_rect(rel(items189[0], origin), 0.0, 0.0, 80.0, 20.0);
    assert_rect(rel(items189[1], origin), 0.0, 30.0, 100.0, 30.0);
}

/// B5：首项超宽（宿主 W=50；容器宽被内容撑到 120）。
#[test]
fn b5_oversized_first_item() {
    let (outer, items) = run_flow_in_host(50.0, &FLOW_OVERSIZED);
    assert_eq!(items.len(), 2, "B5 载体项数");
    let origin = outer.min;
    assert_rect(rel(outer, origin), 0.0, 0.0, 120.0, 50.0);
    assert_rect(rel(items[0], origin), 0.0, 0.0, 120.0, 20.0);
    assert_rect(rel(items[1], origin), 0.0, 30.0, 40.0, 20.0);
}

/// B6：自定义间距 4/6（宿主 W=100；三项各一行）。
#[test]
fn b6_custom_spacing() {
    let captured: Rc<RefCell<(Rect, Vec<Rect>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new())));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, items)) = fixed_host(ui, 100.0, |ui| {
            let mut items = Vec::new();
            let outer = FlowLayout::new()
                .horizontal_spacing(4.0)
                .vertical_spacing(6.0)
                .show(ui, |ui| {
                    for (w, h) in [(60.0, 20.0), (60.0, 30.0), (40.0, 15.0)] {
                        items.push(ui.allocate_exact_size(vec2(w, h), Sense::hover()).0);
                    }
                })
                .response
                .rect;
            (outer, items)
        });
        *sink.borrow_mut() = (outer, items);
    });
    harness.run();
    let c = captured.borrow();
    assert_eq!(c.1.len(), 3, "B6 载体项数");
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 100.0, 77.0);
    assert_rect(rel(c.1[0], origin), 0.0, 0.0, 60.0, 20.0);
    assert_rect(rel(c.1[1], origin), 0.0, 26.0, 60.0, 30.0);
    assert_rect(rel(c.1[2], origin), 0.0, 62.0, 40.0, 15.0);
}

/// B7：空闭包 → 容器 320×0，无 panic。
#[test]
fn b7_empty_closure() {
    let (outer, items) = run_flow_exact(&[]);
    assert!(items.is_empty(), "空闭包无项");
    assert_rect(rel(outer, outer.min), 0.0, 0.0, 320.0, 0.0);
}

/// B8：满行贴边（宿主 W=314.625；7 个 Builtin Ubuntu-Light 36.375×16 label 恰满；
/// 第 8 项换行 (0,26)；outer 314.625×42）。
#[test]
fn b8_full_row_exact_fit_and_wrap() {
    const HOST_W: f32 = 314.625;
    let (outer7, labels7) = run_flow_labels_in_host(HOST_W, 7);
    assert_eq!(labels7.len(), 7);
    let origin = outer7.min;
    for (i, &x) in [0.0, 46.375, 92.75, 139.125, 185.5, 231.875, 278.25]
        .iter()
        .enumerate()
    {
        assert_rect(rel(labels7[i], origin), x, 0.0, 36.375, 16.0);
    }
    assert!(
        (labels7[6].right() - origin.x - HOST_W).abs() <= TOL,
        "第 7 项右缘 == 314.625（恰贴边不溢出）"
    );
    assert_rect(rel(outer7, origin), 0.0, 0.0, HOST_W, 16.0);

    let (outer8, labels8) = run_flow_labels_in_host(HOST_W, 8);
    assert_eq!(labels8.len(), 8, "B8 第 8 项载体 label 数");
    let origin8 = outer8.min;
    assert_rect(rel(labels8[7], origin8), 0.0, 26.0, 36.375, 16.0);
    assert_rect(rel(outer8, origin8), 0.0, 0.0, HOST_W, 42.0);
}

/// B9：TextWrapMode::Extend 生效（W=140，8 个 36.375×16 "itemN" label 每行 3 个单行不重叠）。
#[test]
fn b9_extend_single_line_labels_wrap_by_item_width() {
    let (outer, labels) = run_flow_labels_in_host(140.0, 8);
    assert_eq!(labels.len(), 8);
    let origin = outer.min;
    let expected = [
        (0.0, 0.0),
        (46.375, 0.0),
        (92.75, 0.0),
        (0.0, 26.0),
        (46.375, 26.0),
        (92.75, 26.0),
        (0.0, 52.0),
        (46.375, 52.0),
    ];
    for (i, &(x, y)) in expected.iter().enumerate() {
        assert_rect(rel(labels[i], origin), x, y, 36.375, 16.0);
    }
    assert_rect(rel(outer, origin), 0.0, 0.0, 140.0, 68.0);
}

/// B10：固定宽复合项（宿主 W=200；5 个 73×16 子 Ui 每行 2 个）。
#[test]
fn b10_fixed_width_composite_items() {
    let captured: Rc<RefCell<(Rect, Vec<Rect>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new())));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, items)) = fixed_host(ui, 200.0, |ui| {
            let mut items = Vec::new();
            let outer = egui_fluent2::flow_layout(ui, |ui| {
                for _ in 0..5 {
                    let item = ui.allocate_ui_with_layout(
                        vec2(73.0, 0.0),
                        Layout::left_to_right(Align::Min),
                        |ui| {
                            ui.set_min_width(73.0);
                            let a = ui.allocate_exact_size(vec2(40.0, 16.0), Sense::hover()).0;
                            let b = ui.allocate_exact_size(vec2(20.0, 10.0), Sense::hover()).0;
                            a.union(b)
                        },
                    );
                    items.push(item.response.rect);
                }
            })
            .response
            .rect;
            (outer, items)
        });
        *sink.borrow_mut() = (outer, items);
    });
    harness.run();
    let c = captured.borrow();
    assert_eq!(c.1.len(), 5, "B10 载体项数");
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 200.0, 68.0);
    let expected = [
        (0.0, 0.0),
        (83.0, 0.0),
        (0.0, 26.0),
        (83.0, 26.0),
        (0.0, 52.0),
    ];
    for (i, &(x, y)) in expected.iter().enumerate() {
        assert_rect(rel(c.1[i], origin), x, y, 73.0, 16.0);
    }
}

/// B11：本库控件作项（W=320；7 个 standard_button("标准钮") 43×32；按钮宽用 b.width()
/// 对照，不硬编码字体度量）。
#[test]
fn b11_library_control_items() {
    let captured: Rc<RefCell<(Rect, Vec<Rect>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new())));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, buttons)) = fixed_host(ui, 320.0, |ui| {
            let mut buttons = Vec::new();
            let outer = egui_fluent2::flow_layout(ui, |ui| {
                for _ in 0..7 {
                    buttons.push(egui_fluent2::standard_button(ui, "标准钮").rect);
                }
            })
            .response
            .rect;
            (outer, buttons)
        });
        *sink.borrow_mut() = (outer, buttons);
    });
    harness.run();
    let c = captured.borrow();
    assert_eq!(c.1.len(), 7, "B11 载体项数");
    let origin = c.0.min;
    let bw = c.1[0].width();
    assert!(bw > 0.0, "standard_button 实测宽有效");
    for (i, r) in c.1.iter().enumerate() {
        assert!(
            (r.width() - bw).abs() <= TOL,
            "第 {i} 个标准钮宽 == b.width()（{bw}）"
        );
        assert!((r.height() - 32.0).abs() <= TOL, "第 {i} 个标准钮高 32");
    }
    for (i, &x) in [0.0, 53.0, 106.0, 159.0, 212.0, 265.0].iter().enumerate() {
        assert_rect(rel(c.1[i], origin), x, 0.0, bw, 32.0);
    }
    assert_rect(rel(c.1[6], origin), 0.0, 42.0, bw, 32.0);
    assert_rect(rel(c.0, origin), 0.0, 0.0, 320.0, 74.0);
}

/// B12：Flow 容器隔离（内 item_spacing == [h_sp,v_sp]、wrap_mode == Extend；父 Ui 前后不变）。
#[test]
fn b12_container_style_isolation() {
    let mut harness = harness_dark(|ui| {
        let before = ui_style_snapshot(ui);
        let _ = FlowLayout::new()
            .horizontal_spacing(4.0)
            .vertical_spacing(6.0)
            .show(ui, |ui| {
                let inside = ui_style_snapshot(ui);
                assert_eq!(
                    inside.item_spacing,
                    vec2(4.0, 6.0),
                    "Flow 容器内 item_spacing == [h_sp, v_sp]"
                );
                assert_eq!(
                    inside.wrap_mode,
                    Some(TextWrapMode::Extend),
                    "Flow 容器内 wrap_mode == Extend"
                );
                ui.allocate_exact_size(vec2(40.0, 20.0), Sense::hover());
            });
        let after = ui_style_snapshot(ui);
        assert_eq!(after, before, "父 Ui item_spacing / wrap_mode 前后不变");
    });
    harness.run();
}

/// B13：Flow 容器后同父下一项 y = 容器底 + 父 item_spacing.y（20 + 8 = 28）。
#[test]
fn b13_sibling_after_container() {
    let captured: Rc<RefCell<(Rect, Rect)>> = Rc::new(RefCell::new((Rect::NOTHING, Rect::NOTHING)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let outer = egui_fluent2::flow_layout(ui, |ui| {
            ui.allocate_exact_size(vec2(40.0, 20.0), Sense::hover());
        })
        .response
        .rect;
        let sibling = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover()).0;
        *sink.borrow_mut() = (outer, sibling);
    });
    harness.run();
    let c = captured.borrow();
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 320.0, 20.0);
    assert!(
        (c.1.top() - origin.y - 28.0).abs() <= TOL,
        "容器底 20 + 父 item_spacing.y 8 → sibling y=28"
    );
}

/// B14：空容器后同父下一项 y 前进 8.0（父 item_spacing.y）。
#[test]
fn b14_sibling_after_empty_container() {
    let captured: Rc<RefCell<(Rect, Rect)>> = Rc::new(RefCell::new((Rect::NOTHING, Rect::NOTHING)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let outer = egui_fluent2::flow_layout(ui, |_ui| {}).response.rect;
        let sibling = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover()).0;
        *sink.borrow_mut() = (outer, sibling);
    });
    harness.run();
    let c = captured.borrow();
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 320.0, 0.0);
    assert!(
        (c.1.top() - origin.y - 8.0).abs() <= TOL,
        "空容器后 sibling y 前进 8.0（父 item_spacing.y）"
    );
}

/// B15：溢出后父/后续 sibling 实测（宿主 W=50；sibling=(0,58,10×10)；父 avail==120）。
#[test]
fn b15_overflow_sibling_and_parent_available_width() {
    let captured: Rc<RefCell<(Rect, Rect, f32)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Rect::NOTHING, 0.0)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, sibling, avail_after)) = fixed_host(ui, 50.0, |ui| {
            let outer = egui_fluent2::flow_layout(ui, |ui| {
                for &(w, h) in &FLOW_OVERSIZED {
                    ui.allocate_exact_size(vec2(w, h), Sense::hover());
                }
            })
            .response
            .rect;
            let sibling = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover()).0;
            let avail_after = ui.available_width();
            (outer, sibling, avail_after)
        });
        *sink.borrow_mut() = (outer, sibling, avail_after);
    });
    harness.run();
    let c = captured.borrow();
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 120.0, 50.0);
    assert_rect(rel(c.1, origin), 0.0, 58.0, 10.0, 10.0);
    assert!(
        (c.2 - 120.0).abs() <= TOL,
        "溢出后父 ui.available_width() == 120.0（实测 {}）",
        c.2
    );
}

/// B16：Flow 负间距 -5/-5 钳 0。
#[test]
fn b16_negative_spacing_clamps_to_zero() {
    let captured: Rc<RefCell<(Rect, Vec<Rect>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new())));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, items)) = fixed_host(ui, 100.0, |ui| {
            let mut items = Vec::new();
            let outer = FlowLayout::new()
                .horizontal_spacing(-5.0)
                .vertical_spacing(-5.0)
                .show(ui, |ui| {
                    for (w, h) in [(30.0, 20.0), (30.0, 20.0), (60.0, 20.0)] {
                        items.push(ui.allocate_exact_size(vec2(w, h), Sense::hover()).0);
                    }
                })
                .response
                .rect;
            (outer, items)
        });
        *sink.borrow_mut() = (outer, items);
    });
    harness.run();
    let c = captured.borrow();
    assert_eq!(c.1.len(), 3, "B16 载体项数");
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 100.0, 40.0);
    assert_rect(rel(c.1[0], origin), 0.0, 0.0, 30.0, 20.0);
    assert_rect(rel(c.1[1], origin), 30.0, 0.0, 30.0, 20.0);
    assert_rect(rel(c.1[2], origin), 0.0, 20.0, 60.0, 20.0);
}

/// B17：Flow 固定宽子 Ui 内重置 wrap_mode=None 后长文本换行（child 120×48、label 115.25×48、
/// outer 320×48）；不重置对照：继承 Extend 单行 328.125×16 撑破容器。
#[test]
fn b17_fixed_width_child_resets_wrap_mode() {
    // reset=true：子 Ui 内 style_mut().wrap_mode = None
    let captured: Rc<RefCell<(Rect, Rect, Rect)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Rect::NOTHING, Rect::NOTHING)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, child, label)) = fixed_host(ui, 320.0, |ui| {
            let mut child_rect = Rect::NOTHING;
            let mut label_rect = Rect::NOTHING;
            let outer = egui_fluent2::flow_layout(ui, |ui| {
                let child = ui.allocate_ui_with_layout(
                    vec2(120.0, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_min_width(120.0);
                        ui.set_max_width(120.0);
                        ui.style_mut().wrap_mode = None;
                        label_rect = ui.label(LONG_FLOW_LABEL).rect;
                    },
                );
                child_rect = child.response.rect;
            })
            .response
            .rect;
            (outer, child_rect, label_rect)
        });
        *sink.borrow_mut() = (outer, child, label);
    });
    harness.run();
    let c = captured.borrow();
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 320.0, 48.0);
    assert_rect(rel(c.1, origin), 0.0, 0.0, 120.0, 48.0);
    assert_rect(rel(c.2, origin), 0.0, 0.0, 115.25, 48.0);

    // reset=false 对照：不重置 wrap_mode，继承 Extend 单行不换行（撑破 320 容器）
    let captured: Rc<RefCell<(Rect, Rect, Rect)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Rect::NOTHING, Rect::NOTHING)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, child, label)) = fixed_host(ui, 320.0, |ui| {
            let mut child_rect = Rect::NOTHING;
            let mut label_rect = Rect::NOTHING;
            let outer = egui_fluent2::flow_layout(ui, |ui| {
                let child = ui.allocate_ui_with_layout(
                    vec2(120.0, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_min_width(120.0);
                        ui.set_max_width(120.0);
                        label_rect = ui.label(LONG_FLOW_LABEL).rect;
                    },
                );
                child_rect = child.response.rect;
            })
            .response
            .rect;
            (outer, child_rect, label_rect)
        });
        *sink.borrow_mut() = (outer, child, label);
    });
    harness.run();
    let c = captured.borrow();
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 328.125, 16.0);
    assert_rect(rel(c.1, origin), 0.0, 0.0, 328.125, 16.0);
    assert_rect(rel(c.2, origin), 0.0, 0.0, 328.125, 16.0);
}

/// B18：Flow 内直接 ui.label 原子单行（Extend 继承；宿主 W=200 时 label/outer 289.219×16
/// 溢出；宿主 W=320 对照 outer 320×16）。
#[test]
fn b18_direct_label_is_atomic_single_line() {
    // 宿主 W=200：label 289.219×16 单行溢出宿主，outer 289.219×16
    let captured: Rc<RefCell<(Rect, Rect)>> = Rc::new(RefCell::new((Rect::NOTHING, Rect::NOTHING)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, label)) = fixed_host(ui, 200.0, |ui| {
            let mut label_rect = Rect::NOTHING;
            let outer = egui_fluent2::flow_layout(ui, |ui| {
                label_rect = ui.label(LONG_CELL_LABEL).rect;
            })
            .response
            .rect;
            (outer, label_rect)
        });
        *sink.borrow_mut() = (outer, label);
    });
    harness.run();
    let c = captured.borrow();
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 289.219, 16.0);
    assert_rect(rel(c.1, origin), 0.0, 0.0, 289.219, 16.0);

    // 宿主 W=320 对照：label 同宽 289.219×16，outer 320×16（不溢出，仍单行原子）
    let captured: Rc<RefCell<(Rect, Rect)>> = Rc::new(RefCell::new((Rect::NOTHING, Rect::NOTHING)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, label)) = fixed_host(ui, 320.0, |ui| {
            let mut label_rect = Rect::NOTHING;
            let outer = egui_fluent2::flow_layout(ui, |ui| {
                label_rect = ui.label(LONG_CELL_LABEL).rect;
            })
            .response
            .rect;
            (outer, label_rect)
        });
        *sink.borrow_mut() = (outer, label);
    });
    harness.run();
    let c = captured.borrow();
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 320.0, 16.0);
    assert_rect(rel(c.1, origin), 0.0, 0.0, 289.219, 16.0);
}

// ---------------------------------------------------------------------------
// C 组：AdaptiveFlowLayout 几何
// ---------------------------------------------------------------------------

/// C1：默认最小宽 200、W=320 → 1 列 item_w=320；5 项混合高。
#[test]
fn c1_default_min_width_gives_single_column() {
    let (outer, cells, _) = run_adaptive_exact(320.0, AdaptiveFlowLayout::new(), &H_MIXED);
    assert_eq!(cells.len(), 5, "C1 载体 cell 数");
    let origin = outer.min;
    assert_rect(rel(outer, origin), 0.0, 0.0, 320.0, 170.0);
    let expected = [
        (0.0, 0.0, 320.0, 20.0),
        (0.0, 30.0, 320.0, 40.0),
        (0.0, 80.0, 320.0, 30.0),
        (0.0, 120.0, 320.0, 25.0),
        (0.0, 155.0, 320.0, 15.0),
    ];
    for (i, &(x, y, w, h)) in expected.iter().enumerate() {
        assert_rect(rel(cells[i], origin), x, y, w, h);
    }
}

/// C2：最小宽 150、W=320 → 2 列 item_w=155；5 项混合高。
#[test]
fn c2_min150_two_columns_floor_width() {
    let layout = AdaptiveFlowLayout::new()
        .widget_minimum_width(150.0)
        .horizontal_spacing(10.0)
        .vertical_spacing(10.0);
    let (outer, cells, _) = run_adaptive_exact(320.0, layout, &H_MIXED);
    assert_eq!(cells.len(), 5, "C2 载体 cell 数");
    let origin = outer.min;
    assert_rect(rel(outer, origin), 0.0, 0.0, 320.0, 105.0);
    let expected = [
        (0.0, 0.0, 155.0, 20.0),
        (165.0, 0.0, 155.0, 40.0),
        (0.0, 50.0, 155.0, 30.0),
        (165.0, 50.0, 155.0, 25.0),
        (0.0, 90.0, 155.0, 15.0),
    ];
    for (i, &(x, y, w, h)) in expected.iter().enumerate() {
        assert_rect(rel(cells[i], origin), x, y, w, h);
    }
}

/// C3：列数阈值 310/309（min150、间距 10、5 个 20 高项）。
#[test]
fn c3_column_count_threshold_310_vs_309() {
    let layout = AdaptiveFlowLayout::new()
        .widget_minimum_width(150.0)
        .horizontal_spacing(10.0)
        .vertical_spacing(10.0);

    let (outer310, cells310, _) = run_adaptive_exact(310.0, layout, &H_FIVE_20);
    assert_eq!(cells310.len(), 5, "C3 W=310 载体 cell 数");
    let origin = outer310.min;
    assert_rect(rel(outer310, origin), 0.0, 0.0, 310.0, 80.0);
    let expected310 = [
        (0.0, 0.0, 150.0, 20.0),
        (160.0, 0.0, 150.0, 20.0),
        (0.0, 30.0, 150.0, 20.0),
        (160.0, 30.0, 150.0, 20.0),
        (0.0, 60.0, 150.0, 20.0),
    ];
    for (i, &(x, y, w, h)) in expected310.iter().enumerate() {
        assert_rect(rel(cells310[i], origin), x, y, w, h);
    }

    let (outer309, cells309, _) = run_adaptive_exact(309.0, layout, &H_FIVE_20);
    assert_eq!(cells309.len(), 5, "C3 W=309 载体 cell 数");
    let origin = outer309.min;
    assert_rect(rel(outer309, origin), 0.0, 0.0, 309.0, 140.0);
    let expected309 = [
        (0.0, 0.0, 309.0, 20.0),
        (0.0, 30.0, 309.0, 20.0),
        (0.0, 60.0, 309.0, 20.0),
        (0.0, 90.0, 309.0, 20.0),
        (0.0, 120.0, 309.0, 20.0),
    ];
    for (i, &(x, y, w, h)) in expected309.iter().enumerate() {
        assert_rect(rel(cells309[i], origin), x, y, w, h);
    }
}

/// C4：最大宽封顶 120（min150、W=320）→ 列数仍 2、item_w=120。
#[test]
fn c4_max_width_clamp_keeps_two_columns() {
    let layout = AdaptiveFlowLayout::new()
        .widget_minimum_width(150.0)
        .widget_maximum_width(Some(120.0));
    let (outer, cells, _) = run_adaptive_exact(320.0, layout, &H_FIVE_20);
    assert_eq!(cells.len(), 5, "C4 载体 cell 数");
    let origin = outer.min;
    assert_rect(rel(outer, origin), 0.0, 0.0, 320.0, 80.0);
    let expected = [
        (0.0, 0.0, 120.0, 20.0),
        (130.0, 0.0, 120.0, 20.0),
        (0.0, 30.0, 120.0, 20.0),
        (130.0, 30.0, 120.0, 20.0),
        (0.0, 60.0, 120.0, 20.0),
    ];
    for (i, &(x, y, w, h)) in expected.iter().enumerate() {
        assert_rect(rel(cells[i], origin), x, y, w, h);
    }
}

/// C5：最大宽封顶极小 50（min150、W=320）→ 列数仍 2、每行 2 个（end_row 生效）。
#[test]
fn c5_max_width_50_keeps_two_per_row() {
    let layout = AdaptiveFlowLayout::new()
        .widget_minimum_width(150.0)
        .widget_maximum_width(Some(50.0));
    let (outer, cells, _) = run_adaptive_exact(320.0, layout, &H_FIVE_20);
    assert_eq!(cells.len(), 5, "C5 载体 cell 数");
    let origin = outer.min;
    assert_rect(rel(outer, origin), 0.0, 0.0, 320.0, 80.0);
    let expected = [
        (0.0, 0.0, 50.0, 20.0),
        (60.0, 0.0, 50.0, 20.0),
        (0.0, 30.0, 50.0, 20.0),
        (60.0, 30.0, 50.0, 20.0),
        (0.0, 60.0, 50.0, 20.0),
    ];
    for (i, &(x, y, w, h)) in expected.iter().enumerate() {
        assert_rect(rel(cells[i], origin), x, y, w, h);
    }
}

/// C6：最大宽默认 None + `.widget_maximum_width(None)` 清除封顶（三载体）。
#[test]
fn c6_maximum_width_default_none_and_clear() {
    // 40 §一 C6 三载体（同编号 C6）：
    //   ①a 默认 min200：new().widget_maximum_width(None) 与同参数 new() 几何等价（C1 值：1 列 320）
    //   ①b min150 显式基线：widget_minimum_width(150.0)、不设 max → C2 值（2 列 155）
    //   ②  min150 + Some(120.0) 后 .widget_maximum_width(None) 清除封顶 → C2 值（155、2 列，非 120）
    let c2_cells: [(f32, f32, f32, f32); 5] = [
        (0.0, 0.0, 155.0, 20.0),
        (165.0, 0.0, 155.0, 40.0),
        (0.0, 50.0, 155.0, 30.0),
        (165.0, 50.0, 155.0, 25.0),
        (0.0, 90.0, 155.0, 15.0),
    ];

    // ①a 默认 min200：new().widget_maximum_width(None) 与 new() 几何等价（同 C1）
    let (outer_default, cells_default, _) =
        run_adaptive_exact(320.0, AdaptiveFlowLayout::new(), &H_MIXED);
    let (outer_none, cells_none, _) = run_adaptive_exact(
        320.0,
        AdaptiveFlowLayout::new().widget_maximum_width(None),
        &H_MIXED,
    );
    assert_eq!(cells_default.len(), 5, "C6 ①a new() 载体 cell 数");
    assert_eq!(
        cells_none.len(),
        cells_default.len(),
        "C6 ①a new().widget_maximum_width(None) 与 new() cell 数相等"
    );
    assert_rect_close(
        outer_none,
        outer_default,
        "C6 ① new().widget_maximum_width(None) 与 new() 容器 rect",
    );
    for (i, (none, default)) in cells_none.iter().zip(cells_default.iter()).enumerate() {
        assert_rect_close(
            *none,
            *default,
            &format!("C6 ① new().widget_maximum_width(None) 与 new() cell {i}"),
        );
    }

    // ①b 默认 None（min150 基线，同 C2 值：卡宽 155、2 列）
    let min150 = || {
        AdaptiveFlowLayout::new()
            .widget_minimum_width(150.0)
            .horizontal_spacing(10.0)
            .vertical_spacing(10.0)
    };
    let (outer_default_none, cells_default_none, _) = run_adaptive_exact(320.0, min150(), &H_MIXED);
    assert_eq!(cells_default_none.len(), 5, "C6 ①b 载体 cell 数");
    assert_rect(
        rel(outer_default_none, outer_default_none.min),
        0.0,
        0.0,
        320.0,
        105.0,
    );
    for (i, &(x, y, w, h)) in c2_cells.iter().enumerate() {
        assert_rect(
            rel(cells_default_none[i], outer_default_none.min),
            x,
            y,
            w,
            h,
        );
    }

    // ② Some(120.0) 后 .widget_maximum_width(None) 清除封顶（155、2 列，非 120）
    let cleared = AdaptiveFlowLayout::new()
        .widget_minimum_width(150.0)
        .widget_maximum_width(Some(120.0))
        .horizontal_spacing(10.0)
        .vertical_spacing(10.0)
        .widget_maximum_width(None);
    let (outer_cleared, cells_cleared, _) = run_adaptive_exact(320.0, cleared, &H_MIXED);
    assert_eq!(cells_cleared.len(), 5, "C6 ② 载体 cell 数");
    assert_rect(
        rel(outer_cleared, outer_cleared.min),
        0.0,
        0.0,
        320.0,
        105.0,
    );
    for (i, &(x, y, w, h)) in c2_cells.iter().enumerate() {
        assert_rect(rel(cells_cleared[i], outer_cleared.min), x, y, w, h);
    }
}

/// C7：min200、W=500 → 2 列 item_w=245。
#[test]
fn c7_min200_wide_host_500() {
    let layout = AdaptiveFlowLayout::new().widget_minimum_width(200.0);
    let (outer, cells, _) = run_adaptive_exact(500.0, layout, &H_THREE_20);
    assert_eq!(cells.len(), 3, "C7 载体 cell 数");
    let origin = outer.min;
    assert_rect(rel(outer, origin), 0.0, 0.0, 500.0, 50.0);
    assert_rect(rel(cells[0], origin), 0.0, 0.0, 245.0, 20.0);
    assert_rect(rel(cells[1], origin), 255.0, 0.0, 245.0, 20.0);
    assert_rect(rel(cells[2], origin), 0.0, 30.0, 245.0, 20.0);
}

/// C8：min ≤ 0（-5 / -20 / 0 三档）退化 1 列（item_w=320）。
#[test]
fn c8_min_non_positive_degrades_to_single_column() {
    for min_w in [-5.0_f32, -20.0, 0.0] {
        let layout = AdaptiveFlowLayout::new()
            .widget_minimum_width(min_w)
            .horizontal_spacing(10.0)
            .vertical_spacing(10.0);
        let (outer, cells, _) = run_adaptive_exact(320.0, layout, &H_TWO_20);
        assert_eq!(cells.len(), 2, "C8 min={min_w} 载体 cell 数");
        let origin = outer.min;
        assert_rect(rel(outer, origin), 0.0, 0.0, 320.0, 50.0);
        assert_rect(rel(cells[0], origin), 0.0, 0.0, 320.0, 20.0);
        assert_rect(rel(cells[1], origin), 0.0, 30.0, 320.0, 20.0);
    }
}

/// C9：负最大宽 -10 → item_w 钳 0；零尺寸内容零宽 cell；普通 label 按自然宽溢出。
#[test]
fn c9_negative_max_width_clamps_item_to_zero() {
    let layout = AdaptiveFlowLayout::new()
        .widget_minimum_width(150.0)
        .widget_maximum_width(Some(-10.0));
    let (outer, cells, _) = run_adaptive_exact(320.0, layout, &H_THREE_20);
    assert_eq!(cells.len(), 3, "C9 载体 cell 数");
    let origin = outer.min;
    assert_rect(rel(outer, origin), 0.0, 0.0, 320.0, 50.0);
    assert_rect(rel(cells[0], origin), 0.0, 0.0, 0.0, 20.0);
    assert_rect(rel(cells[1], origin), 10.0, 0.0, 0.0, 20.0);
    assert_rect(rel(cells[2], origin), 0.0, 30.0, 0.0, 20.0);

    // 普通内容 ui.label("a") 按自然宽溢出：cell=(0,0,7.125×16)、outer 320×16
    let captured: Rc<RefCell<(Rect, Rect, Rect)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Rect::NOTHING, Rect::NOTHING)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, cell, label)) = fixed_host(ui, 320.0, |ui| {
            let mut cell_rect = Rect::NOTHING;
            let mut label_rect = Rect::NOTHING;
            let outer = AdaptiveFlowLayout::new()
                .widget_minimum_width(150.0)
                .widget_maximum_width(Some(-10.0))
                .show(ui, |flow| {
                    let cell = flow.item(|ui| {
                        label_rect = ui.label("a").rect;
                    });
                    cell_rect = cell.response.rect;
                })
                .response
                .rect;
            (outer, cell_rect, label_rect)
        });
        *sink.borrow_mut() = (outer, cell, label);
    });
    harness.run();
    let c = captured.borrow();
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 320.0, 16.0);
    assert_rect(rel(c.1, origin), 0.0, 0.0, 7.125, 16.0);
    assert_rect(rel(c.2, origin), 0.0, 0.0, 7.125, 16.0);
}

/// C10：Adaptive 空闭包 → 容器 320×0，无 panic。
#[test]
fn c10_empty_closure() {
    let captured: Rc<RefCell<Rect>> = Rc::new(RefCell::new(Rect::NOTHING));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, outer) = fixed_host(ui, 320.0, |ui| {
            AdaptiveFlowLayout::new().show(ui, |_flow| {}).response.rect
        });
        *sink.borrow_mut() = outer;
    });
    harness.run();
    let outer = *captured.borrow();
    assert_rect(rel(outer, outer.min), 0.0, 0.0, 320.0, 0.0);
}

/// C11：卡内控件不强拉（C11a standard_button 43×32；C11b label "short" 32.75×16）。
#[test]
fn c11_cell_children_keep_natural_width() {
    // C11a：cell 155 内 standard_button("标准钮") → cell 155×32、按钮 43×32
    let captured: Rc<RefCell<(Rect, Rect, Rect)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Rect::NOTHING, Rect::NOTHING)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, cell, btn)) = fixed_host(ui, 320.0, |ui| {
            let mut cell_rect = Rect::NOTHING;
            let mut btn_rect = Rect::NOTHING;
            let outer = AdaptiveFlowLayout::new()
                .widget_minimum_width(150.0)
                .show(ui, |flow| {
                    let cell = flow.item(|ui| {
                        btn_rect = egui_fluent2::standard_button(ui, "标准钮").rect;
                    });
                    cell_rect = cell.response.rect;
                })
                .response
                .rect;
            (outer, cell_rect, btn_rect)
        });
        *sink.borrow_mut() = (outer, cell, btn);
    });
    harness.run();
    let c = captured.borrow();
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 320.0, 32.0);
    assert_rect(rel(c.1, origin), 0.0, 0.0, 155.0, 32.0);
    assert_rect(rel(c.2, origin), 0.0, 0.0, 43.0, 32.0);

    // C11b：cell 155 内 ui.label("short") → cell 155×16、label 32.75×16
    let captured: Rc<RefCell<(Rect, Rect, Rect)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Rect::NOTHING, Rect::NOTHING)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let (_, (outer, cell, label)) = fixed_host(ui, 320.0, |ui| {
            let mut cell_rect = Rect::NOTHING;
            let mut label_rect = Rect::NOTHING;
            let outer = AdaptiveFlowLayout::new()
                .widget_minimum_width(150.0)
                .show(ui, |flow| {
                    let cell = flow.item(|ui| {
                        label_rect = ui.label("short").rect;
                    });
                    cell_rect = cell.response.rect;
                })
                .response
                .rect;
            (outer, cell_rect, label_rect)
        });
        *sink.borrow_mut() = (outer, cell, label);
    });
    harness.run();
    let c = captured.borrow();
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 320.0, 16.0);
    assert_rect(rel(c.1, origin), 0.0, 0.0, 155.0, 16.0);
    assert_rect(rel(c.2, origin), 0.0, 0.0, 32.75, 16.0);
}

/// C12：卡内 label 在 cell 宽内换行（长 label 134.188 宽 / cell 高 48；短 label cell 高 16，同行顶对齐）。
#[test]
#[allow(clippy::type_complexity)] // Rc<RefCell<三字段捕获槽>> 豁免（navigation_view 先例）
fn c12_long_label_wraps_within_cell() {
    let captured: Rc<RefCell<(Rect, Vec<Rect>, Vec<Rect>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new(), Vec::new())));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let mut cells = Vec::new();
        let mut labels = Vec::new();
        let (_, outer) = fixed_host(ui, 320.0, |ui| {
            AdaptiveFlowLayout::new()
                .widget_minimum_width(150.0)
                .show(ui, |flow| {
                    let c0 = flow.item(|ui| {
                        labels.push(ui.label(LONG_CELL_LABEL).rect);
                    });
                    cells.push(c0.response.rect);
                    let c1 = flow.item(|ui| {
                        labels.push(ui.label("short").rect);
                    });
                    cells.push(c1.response.rect);
                })
                .response
                .rect
        });
        *sink.borrow_mut() = (outer, cells, labels);
    });
    harness.run();
    let c = captured.borrow();
    assert_eq!(c.1.len(), 2, "C12 载体 cell 数");
    assert_eq!(c.2.len(), 2, "C12 载体 label 数");
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 320.0, 48.0);
    assert_rect(rel(c.1[0], origin), 0.0, 0.0, 155.0, 48.0);
    assert_rect(rel(c.2[0], origin), 0.0, 0.0, 134.188, 48.0);
    assert!(
        (c.1[0].height() - c.1[1].height()).abs() > TOL
            && (c.1[0].height() - 48.0).abs() <= TOL
            && (c.1[1].height() - 16.0).abs() <= TOL,
        "长 label cell 高 48.0 > 短 label cell 高 16.0"
    );
    assert_rect(rel(c.1[1], origin), 165.0, 0.0, 155.0, 16.0);
    assert_rect(rel(c.2[1], origin), 165.0, 0.0, 32.75, 16.0);
    assert!(
        (c.1[1].top() - c.1[0].top()).abs() <= TOL,
        "同行下一 cell 顶对齐（cell1.top == cell0.top）"
    );
}

/// C13：卡内 simple_card 填充（三张卡 2 列；card 宽 155；容器 320×42）。
#[test]
#[allow(clippy::type_complexity)] // Rc<RefCell<三字段捕获槽>> 豁免（navigation_view 先例）
fn c13_simple_card_fills_cell_width() {
    let captured: Rc<RefCell<(Rect, Vec<Rect>, Vec<Rect>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new(), Vec::new())));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let mut cells = Vec::new();
        let mut cards = Vec::new();
        let (_, outer) = fixed_host(ui, 320.0, |ui| {
            AdaptiveFlowLayout::new()
                .widget_minimum_width(150.0)
                .show(ui, |flow| {
                    for i in 0..3 {
                        let cell = flow.item(|ui| {
                            let card = egui_fluent2::simple_card(ui, |ui| {
                                ui.label(format!("卡片 {i}"));
                            });
                            cards.push(card.rect);
                        });
                        cells.push(cell.response.rect);
                    }
                })
                .response
                .rect
        });
        *sink.borrow_mut() = (outer, cells, cards);
    });
    harness.run();
    let c = captured.borrow();
    assert_eq!(c.1.len(), 3, "C13 载体 cell 数");
    assert_eq!(c.2.len(), 3, "C13 载体 card 数");
    let origin = c.0.min;
    assert_rect(rel(c.0, origin), 0.0, 0.0, 320.0, 42.0);
    assert_rect(rel(c.1[0], origin), 0.0, 0.0, 155.0, 16.0);
    assert_rect(rel(c.1[1], origin), 165.0, 0.0, 155.0, 16.0);
    assert_rect(rel(c.1[2], origin), 0.0, 26.0, 155.0, 16.0);
    for (i, card) in c.2.iter().enumerate() {
        assert!(
            (card.width() - 155.0).abs() <= TOL,
            "第 {i} 张 simple_card 宽 == 155.0（自取 available_width）"
        );
    }
}

/// C14：父 Ui item_spacing / wrap_mode 前后不变 + 间距经 cell 位置观察。
#[test]
fn c14_parent_style_unchanged_and_spacing_observed() {
    let captured: Rc<RefCell<Vec<Rect>>> = Rc::new(RefCell::new(Vec::new()));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let before = ui_style_snapshot(ui);
        let mut cells = Vec::new();
        let _ = AdaptiveFlowLayout::new()
            .widget_minimum_width(150.0)
            .horizontal_spacing(10.0)
            .vertical_spacing(10.0)
            .show(ui, |flow| {
                for h in H_MIXED {
                    let cell = flow.item(|ui| {
                        let w = ui.available_width();
                        ui.allocate_exact_size(vec2(w, h), Sense::hover()).0
                    });
                    cells.push(cell.response.rect);
                }
            });
        let after = ui_style_snapshot(ui);
        assert_eq!(
            after, before,
            "Adaptive 前后父 Ui item_spacing / wrap_mode 不变"
        );
        *sink.borrow_mut() = cells;
    });
    harness.run();
    let cells = captured.borrow();
    assert_eq!(cells.len(), 5, "C14 载体 cell 数（H_MIXED 5 项）");
    let item_w = cells[0].width();
    assert!(
        (item_w - 155.0).abs() <= TOL,
        "item_w == 155.0（实测 {item_w}）"
    );
    assert!(
        (cells[1].left() - cells[0].left() - (item_w + 10.0)).abs() <= TOL,
        "同行相邻 cell x 差 == item_w + h_sp（165.0）"
    );
    let row_height = cells[0].height().max(cells[1].height());
    assert!(
        (cells[2].top() - cells[0].top() - (row_height + 10.0)).abs() <= TOL,
        "跨行 y 差 == 行高 + v_sp（50.0）"
    );
}

/// C15：Adaptive cell 宽 = item_w 且 `.item` 闭包内 `available_width() == item_w`。
#[test]
fn c15_cell_inner_available_width_equals_item_w() {
    let layout = AdaptiveFlowLayout::new()
        .widget_minimum_width(150.0)
        .horizontal_spacing(10.0)
        .vertical_spacing(10.0);
    let (_, cells, inside_widths) = run_adaptive_exact(320.0, layout, &H_MIXED);
    assert_eq!(cells.len(), 5);
    assert_eq!(inside_widths.len(), 5);
    for (i, &w) in inside_widths.iter().enumerate() {
        assert!(
            (w - 155.0).abs() <= TOL,
            "第 {i} 个 cell 内 available_width == item_w 155.0（实测 {w}）"
        );
        assert!(
            (cells[i].width() - 155.0).abs() <= TOL,
            "第 {i} 个 cell rect 宽 == 155.0"
        );
    }
}

/// C16：Adaptive 嵌套在 Flow 内仍换行（显式 Wrap 重置；与独立调用同值）。
#[test]
#[allow(clippy::type_complexity)] // Rc<RefCell<四字段捕获槽>> 豁免（navigation_view 先例）
fn c16_adaptive_nested_in_flow_wraps() {
    // 嵌套载体：Flow（10/10，W=320）内包 Adaptive（min150、10/10、1 个长 label cell）
    let nested: Rc<RefCell<(Rect, Rect, Vec<Rect>, Vec<Rect>)>> = Rc::new(RefCell::new((
        Rect::NOTHING,
        Rect::NOTHING,
        Vec::new(),
        Vec::new(),
    )));
    let sink = nested.clone();
    let mut harness = harness_dark(move |ui| {
        let mut cells = Vec::new();
        let mut labels = Vec::new();
        let flow_out = egui_fluent2::flow_layout(ui, |ui| {
            let adaptive_out = AdaptiveFlowLayout::new()
                .widget_minimum_width(150.0)
                .horizontal_spacing(10.0)
                .vertical_spacing(10.0)
                .show(ui, |flow| {
                    let cell = flow.item(|ui| {
                        labels.push(ui.label(LONG_CELL_LABEL).rect);
                    });
                    cells.push(cell.response.rect);
                });
            adaptive_out.response.rect
        });
        *sink.borrow_mut() = (flow_out.response.rect, flow_out.inner, cells, labels);
    });
    harness.run();
    let n = nested.borrow();
    assert_eq!(n.2.len(), 1, "C16 嵌套载体 cell 数");
    assert_eq!(n.3.len(), 1, "C16 嵌套载体 label 数");
    let origin = n.0.min;
    assert_rect(rel(n.0, origin), 0.0, 0.0, 320.0, 48.0);
    assert_rect(rel(n.1, origin), 0.0, 0.0, 320.0, 48.0);
    assert_rect(rel(n.2[0], origin), 0.0, 0.0, 155.0, 48.0);
    assert_rect(rel(n.3[0], origin), 0.0, 0.0, 134.188, 48.0);

    // 独立载体：W=320 直接 Adaptive（同值）
    let standalone: Rc<RefCell<(Rect, Vec<Rect>, Vec<Rect>)>> =
        Rc::new(RefCell::new((Rect::NOTHING, Vec::new(), Vec::new())));
    let sink = standalone.clone();
    let mut harness = harness_dark(move |ui| {
        let mut cells = Vec::new();
        let mut labels = Vec::new();
        let (_, outer) = fixed_host(ui, 320.0, |ui| {
            AdaptiveFlowLayout::new()
                .widget_minimum_width(150.0)
                .horizontal_spacing(10.0)
                .vertical_spacing(10.0)
                .show(ui, |flow| {
                    let cell = flow.item(|ui| {
                        labels.push(ui.label(LONG_CELL_LABEL).rect);
                    });
                    cells.push(cell.response.rect);
                })
                .response
                .rect
        });
        *sink.borrow_mut() = (outer, cells, labels);
    });
    harness.run();
    let s = standalone.borrow();
    assert_eq!(s.1.len(), 1, "C16 独立载体 cell 数");
    assert_eq!(s.2.len(), 1, "C16 独立载体 label 数");
    let origin = s.0.min;
    assert_rect(rel(s.0, origin), 0.0, 0.0, 320.0, 48.0);
    assert_rect(rel(s.1[0], origin), 0.0, 0.0, 155.0, 48.0);
    assert_rect(rel(s.2[0], origin), 0.0, 0.0, 134.188, 48.0);
}

/// C17：Adaptive 负间距 -5/-5 钳 0（cols=2、item_w=160）。
#[test]
fn c17_negative_spacing_clamps_to_zero() {
    let layout = AdaptiveFlowLayout::new()
        .widget_minimum_width(150.0)
        .horizontal_spacing(-5.0)
        .vertical_spacing(-5.0);
    let (outer, cells, _) = run_adaptive_exact(320.0, layout, &H_THREE_20);
    assert_eq!(cells.len(), 3, "C17 载体 cell 数");
    let origin = outer.min;
    assert_rect(rel(outer, origin), 0.0, 0.0, 320.0, 40.0);
    assert_rect(rel(cells[0], origin), 0.0, 0.0, 160.0, 20.0);
    assert_rect(rel(cells[1], origin), 160.0, 0.0, 160.0, 20.0);
    assert_rect(rel(cells[2], origin), 0.0, 20.0, 160.0, 20.0);
}

// ---------------------------------------------------------------------------
// D 组：零绘制 / 零状态 / 零 a11y
// ---------------------------------------------------------------------------

/// D1：容器中心像素 == panel_bg（零额外绘制；采样点落无子项绘制区）。
#[test]
#[allow(clippy::type_complexity)] // Rc<RefCell<五字段捕获槽>> 豁免（navigation_view 先例）
fn d1_container_center_pixel_is_panel_bg() {
    let captured: Rc<RefCell<(Rect, Rect, Rect, Rect, Rect)>> = Rc::new(RefCell::new((
        Rect::NOTHING,
        Rect::NOTHING,
        Rect::NOTHING,
        Rect::NOTHING,
        Rect::NOTHING,
    )));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let mut flow_label = Rect::NOTHING;
        let flow_outer = egui_fluent2::flow_layout(ui, |ui| {
            flow_label = ui.label("x").rect;
        })
        .response
        .rect;
        // Adaptive 用 min150 → 2 列 155 宽 cell，只放左侧 1 个 cell：容器中心（x≈160）
        // 落 cell 右侧空白背景（不用 simple_card 满铺）。
        let mut adaptive_cell = Rect::NOTHING;
        let mut adaptive_label = Rect::NOTHING;
        let adaptive_outer = AdaptiveFlowLayout::new()
            .widget_minimum_width(150.0)
            .horizontal_spacing(10.0)
            .vertical_spacing(10.0)
            .show(ui, |flow| {
                let cell = flow.item(|ui| {
                    adaptive_label = ui.label("x").rect;
                });
                adaptive_cell = cell.response.rect;
            })
            .response
            .rect;
        *sink.borrow_mut() = (
            flow_outer,
            flow_label,
            adaptive_outer,
            adaptive_cell,
            adaptive_label,
        );
    });
    harness.run();
    let c = captured.borrow();
    let flow_center = c.0.center();
    let adaptive_center = c.2.center();
    assert!(
        !c.1.contains(flow_center),
        "D1 载体前提：Flow 采样中心不落左侧小项绘制区"
    );
    assert!(
        !c.3.contains(adaptive_center) && !c.4.contains(adaptive_center),
        "D1 载体前提：Adaptive 采样中心不落左侧 cell / label 绘制区（不用 simple_card 满铺）"
    );
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.set_render_cursor(false);
        harness.render().expect("渲染 D1 零绘制帧")
    };
    let px_at = |p: Pos2| -> [u8; 3] {
        let x = (p.x.round() as u32).min(img.width() - 1);
        let y = (p.y.round() as u32).min(img.height() - 1);
        let px = img.get_pixel(x, y);
        [px[0], px[1], px[2]]
    };
    let panel_bg = egui_fluent2::palette(egui::Theme::Dark).panel_bg;
    let want = [panel_bg.r(), panel_bg.g(), panel_bg.b()];
    assert_eq!(
        px_at(flow_center),
        want,
        "Flow 容器中心像素 == palette(Dark).panel_bg（零额外绘制）"
    );
    assert_eq!(
        px_at(adaptive_center),
        want,
        "Adaptive 容器中心像素 == palette(Dark).panel_bg（零额外绘制）"
    );
}

/// D2：仅 label / allocate_exact_size(Sense::hover) 项 → 无交互 a11y 节点（40 §一 D2：
/// `query_by_role(Role::Button).is_none()`；并补全部 input 角色 `is_input` 检查与
/// `unnamed_widgets()` 检查，覆盖 Slider / CheckBox / TextInput 等其余 input 节点）。
#[test]
fn d2_no_interactive_accessibility_nodes() {
    let mut harness = harness_dark(|ui| {
        let _ = egui_fluent2::flow_layout(ui, |ui| {
            ui.label("flow-d2");
            ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
        });
        let _ = egui_fluent2::adaptive_flow_layout(ui, |flow| {
            flow.item(|ui| {
                ui.label("adaptive-d2");
                ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            });
        });
    });
    harness.run();
    assert!(
        harness.query_by_label("flow-d2").is_some(),
        "载体 label 在树（断言有效性自检）"
    );
    assert!(
        harness.query_by_label("adaptive-d2").is_some(),
        "载体 label 在树（断言有效性自检）"
    );
    assert!(
        harness.query_by_role(Role::Button).is_none(),
        "Flow / Adaptive 容器（仅 label / allocate_exact_size 项）无 Button a11y 节点"
    );
    let input_roles: Vec<Role> = harness
        .query_all_by(|node| egui::accessibility::is_input(node.role()))
        .map(|node| node.accesskit_node().role())
        .collect();
    assert!(
        input_roles.is_empty(),
        "Flow / Adaptive 容器下无任何 input 类 a11y 节点（is_input 全集），实测：{input_roles:?}"
    );
    assert!(
        harness.unnamed_widgets().is_empty(),
        "无未命名 input 节点（unnamed_widgets 为空）"
    );
}

/// D3：容器 sense 不含 click；无输入 clicked()==false；点击容器内标准钮后按钮 clicked()==true。
#[test]
fn d3_container_does_not_steal_clicks() {
    let container_clicked = Rc::new(Cell::new(false));
    let button_clicked = Rc::new(Cell::new(false));
    let c_sink = container_clicked.clone();
    let b_sink = button_clicked.clone();
    let mut harness = harness_dark(move |ui| {
        let out = egui_fluent2::flow_layout(ui, |ui| {
            let resp = egui_fluent2::standard_button(ui, "点击");
            if resp.clicked() {
                b_sink.set(true);
            }
        });
        assert!(
            !out.response.sense.senses_click(),
            "Flow 容器 response sense 不含 click"
        );
        if out.response.clicked() {
            c_sink.set(true);
        }
    });
    harness.run();
    assert!(
        !container_clicked.get(),
        "无输入时容器 response.clicked() == false"
    );
    assert!(!button_clicked.get(), "无输入时容器内按钮未点击");
    harness.get_by_label("点击").click();
    harness.run();
    assert!(
        button_clicked.get(),
        "点击容器内 standard_button 后按钮 clicked() == true"
    );
    assert!(
        !container_clicked.get(),
        "容器不抢子项点击：容器 response.clicked() 恒 false"
    );
}

/// D4：容器响应类型 = Response、rect == 容器 rect；空闭包高 0。
#[test]
#[allow(clippy::type_complexity)] // Rc<RefCell<六字段捕获槽>> 豁免（navigation_view 先例）
fn d4_container_response_type_and_empty_height() {
    let captured: Rc<RefCell<(Rect, Pos2, Rect, Pos2, Rect, Rect)>> = Rc::new(RefCell::new((
        Rect::NOTHING,
        Pos2::new(0.0, 0.0),
        Rect::NOTHING,
        Pos2::new(0.0, 0.0),
        Rect::NOTHING,
        Rect::NOTHING,
    )));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let flow_call = ui.cursor().min;
        let flow_resp: Response = egui_fluent2::flow_layout(ui, |ui| {
            ui.allocate_exact_size(vec2(40.0, 20.0), Sense::hover());
        })
        .response;
        let adaptive_call = ui.cursor().min;
        let adaptive_resp: Response = egui_fluent2::adaptive_flow_layout(ui, |flow| {
            flow.item(|ui| {
                ui.allocate_exact_size(vec2(64.0, 20.0), Sense::hover());
            });
        })
        .response;
        let flow_empty: Response = egui_fluent2::flow_layout(ui, |_ui| {}).response;
        let adaptive_empty: Response = egui_fluent2::adaptive_flow_layout(ui, |_flow| {}).response;
        *sink.borrow_mut() = (
            flow_resp.rect,
            flow_call,
            adaptive_resp.rect,
            adaptive_call,
            flow_empty.rect,
            adaptive_empty.rect,
        );
    });
    harness.run();
    let c = captured.borrow();
    assert_rect(rel(c.0, c.1), 0.0, 0.0, 320.0, 20.0);
    assert_rect(rel(c.2, c.3), 0.0, 0.0, 320.0, 20.0);
    assert!((c.4.height() - 0.0).abs() <= TOL, "空闭包 Flow 容器高 0");
    assert!((c.4.width() - 320.0).abs() <= TOL, "空闭包 Flow 容器宽 320");
    assert!(
        (c.5.height() - 0.0).abs() <= TOL,
        "空闭包 Adaptive 容器高 0"
    );
    assert!(
        (c.5.width() - 320.0).abs() <= TOL,
        "空闭包 Adaptive 容器宽 320"
    );
}

// ---------------------------------------------------------------------------
// E 组：返回值形态与泛型
// ---------------------------------------------------------------------------

/// E1：`flow_layout` 返回 `InnerResponse<i32>`，`inner == 7`，rect 宽 == avail / 高 == 内容高。
#[test]
fn e1_flow_layout_returns_inner_value_and_rect() {
    let captured: Rc<RefCell<(i32, Rect, f32)>> = Rc::new(RefCell::new((0, Rect::NOTHING, 0.0)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let avail = ui.available_width();
        let out: InnerResponse<i32> = egui_fluent2::flow_layout(ui, |ui| {
            ui.allocate_exact_size(vec2(40.0, 20.0), Sense::hover());
            7i32
        });
        *sink.borrow_mut() = (out.inner, out.response.rect, avail);
    });
    harness.run();
    let c = captured.borrow();
    assert_eq!(c.0, 7, "inner == 7i32");
    assert!(
        (c.2 - 320.0).abs() <= TOL,
        "build_ui 夹具 avail == 320.0（实测 {}）",
        c.2
    );
    assert!(
        (c.1.width() - c.2).abs() <= TOL,
        "response.rect 宽 == avail（{}）",
        c.1.width()
    );
    assert!(
        (c.1.height() - 20.0).abs() <= TOL,
        "response.rect 高 == 内容总高 20.0（实测 {}）",
        c.1.height()
    );
}

/// E2：builder `show` 返回 `InnerResponse<Response>`（R 可含 ui 分配结果），`inner.rect` 有效。
#[test]
fn e2_flow_builder_returns_inner_response_with_ui_value() {
    let captured: Rc<RefCell<(Rect, Rect)>> = Rc::new(RefCell::new((Rect::NOTHING, Rect::NOTHING)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let out: InnerResponse<Response> = FlowLayout::new()
            .horizontal_spacing(4.0)
            .vertical_spacing(6.0)
            .show(ui, |ui| ui.label("e2-label"));
        *sink.borrow_mut() = (out.response.rect, out.inner.rect);
    });
    harness.run();
    let c = captured.borrow();
    assert!(
        c.1.width() > 0.0 && c.1.height() > 0.0,
        "inner.rect 有效（非零宽高）"
    );
    let node_rect = harness.get_by_label("e2-label").rect();
    assert_rect_close(c.1, node_rect, "inner.rect 与 label 渲染节点 rect 一致");
    assert!(
        (c.1.height() - c.0.height()).abs() <= TOL,
        "容器高 == label 高（{}）",
        c.0.height()
    );
}

/// E3：`AdaptiveFlowLayoutUi::item` 返回 `InnerResponse<R>`：`inner == 7i32`，`response.rect` == cell rect。
#[test]
fn e3_adaptive_item_returns_inner_value_and_cell_rect() {
    let captured: Rc<RefCell<(i32, Rect, Rect)>> =
        Rc::new(RefCell::new((0, Rect::NOTHING, Rect::NOTHING)));
    let sink = captured.clone();
    let mut harness = harness_dark(move |ui| {
        let out: InnerResponse<InnerResponse<i32>> = AdaptiveFlowLayout::new()
            .widget_minimum_width(150.0)
            .show(ui, |flow| {
                flow.item(|ui| {
                    ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
                    7i32
                })
            });
        *sink.borrow_mut() = (out.inner.inner, out.inner.response.rect, out.response.rect);
    });
    harness.run();
    let c = captured.borrow();
    assert_eq!(c.0, 7, "item.inner == 7i32");
    let origin = c.2.min;
    assert_rect(rel(c.2, origin), 0.0, 0.0, 320.0, 20.0);
    assert_rect(rel(c.1, origin), 0.0, 0.0, 155.0, 20.0);
}

// ---------------------------------------------------------------------------
// §二 快照 S1-S4（第 2 层，T3）：dark 3 + light 1
// ---------------------------------------------------------------------------

/// 快照夹具（40 §二 / §0）：与断言夹具 `harness_dark` 同构——336×900 窗 +
/// 零内边距 `CentralPanel` frame（avail 320）、装库样式、Builtin 字体链、
/// 缺字形替换形、`common::snapshot_opts`（基线路由）；差异 =
/// `with_accessibility_check(false)`（静态纯布局无 input 节点）+
/// `theme` 参数化（`.with_theme(theme)` 钉死 S3 dark / S4 light 的底色，
/// panel_bg 填充）。
fn build_snapshot(
    theme: egui::Theme,
    mut add: impl FnMut(&mut Ui) + 'static,
) -> egui_kittest::Harness<'static, ()> {
    let fill = egui_fluent2::palette(theme).panel_bg;
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(336.0, 900.0))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_accessibility_check(false)
        .with_context_setup(common::context_setup)
        .build_ui(move |ui| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(fill))
                .show(ui, |ui| add(ui));
        })
}

/// S1 `fl-dark-flow-mixed`（40 §二表逐字）：dark；Flow 默认（10/10）；宿主
/// W=320；7 项混合（Save 50.75×32 / item0 / item1 / 固定宽子 Ui 80×42 内含
/// box+sub / Open 56.625×32 / item2 / item3）。预期 outer 320×68；行1 y=0
/// 五顶（末项右缘 300.125≤320），行2 y=52 两项（correction1.log S1）。
/// 覆盖面：换行 + 行高差（42/32/16）+ 行内顶对齐 + 行列距 10 + 可绘制混合项。
#[test]
fn snapshot_fl_dark_flow_mixed() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(egui::Theme::Dark, |ui| {
        let _ = fixed_host(ui, 320.0, |ui| {
            FlowLayout::new().show(ui, |ui| {
                egui_fluent2::standard_button(ui, "Save");
                ui.label("item0");
                ui.label("item1");
                ui.allocate_ui_with_layout(vec2(80.0, 44.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_min_width(80.0);
                    ui.set_max_width(80.0);
                    ui.label("box");
                    ui.label("sub");
                });
                egui_fluent2::standard_button(ui, "Open");
                ui.label("item2");
                ui.label("item3");
            });
        });
    });
    harness.run();
    harness.snapshot("fl-dark-flow-mixed");
}

/// S2 `fl-dark-flow-labels`（40 §二表逐字）：dark；Flow 默认；宿主 W=320；
/// 8 个 `ui.label("itemN")`（Extend 单行原子项 36.375×16）→ 首行 7 个 +
/// 第 2 行 1 个，outer 320×42（correction1.log S2）。覆盖面：label 两行排布
/// 不重叠 + 等距 + 换行。
#[test]
fn snapshot_fl_dark_flow_labels() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(egui::Theme::Dark, |ui| {
        let _ = fixed_host(ui, 320.0, |ui| {
            FlowLayout::new().show(ui, |ui| {
                for i in 0..8 {
                    ui.label(format!("item{i}"));
                }
            });
        });
    });
    harness.run();
    harness.snapshot("fl-dark-flow-labels");
}

/// S3 `fl-dark-adaptive-cards`（40 §二表逐字）：dark；Adaptive min150（默认
/// 10/10）；宿主 W=320；5 个 `simple_card(ui, |ui| ui.label("卡片 N"))` →
/// 2 列 155×16 卡墙（cell y=0/26/52），outer 320×68（correction1.log S3）。
/// 覆盖面：等宽卡列 + 卡内文字左对齐 + 2 列 3 行。
#[test]
fn snapshot_fl_dark_adaptive_cards() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(egui::Theme::Dark, |ui| {
        let _ = fixed_host(ui, 320.0, |ui| {
            AdaptiveFlowLayout::new()
                .widget_minimum_width(150.0)
                .show(ui, |flow| {
                    for i in 0..5 {
                        flow.item(|ui| {
                            egui_fluent2::simple_card(ui, |ui| {
                                ui.label(format!("卡片 {i}"));
                            });
                        });
                    }
                });
        });
    });
    harness.run();
    harness.snapshot("fl-dark-adaptive-cards");
}

/// S4 `fl-light-adaptive-clamp`（40 §二表逐字）：light；Adaptive min150 +
/// max120（默认 10/10）；宿主 W=320；5 个 `simple_card` → 2 列 120×16、
/// outer 320×68、行尾留白 70（320−(2×120+10)）（correction1.log S4）。
/// 覆盖面：封顶后列数不变 + 行尾留白 + light 底。
#[test]
fn snapshot_fl_light_adaptive_clamp() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(egui::Theme::Light, |ui| {
        let _ = fixed_host(ui, 320.0, |ui| {
            AdaptiveFlowLayout::new()
                .widget_minimum_width(150.0)
                .widget_maximum_width(120.0)
                .show(ui, |flow| {
                    for i in 0..5 {
                        flow.item(|ui| {
                            egui_fluent2::simple_card(ui, |ui| {
                                ui.label(format!("卡片 {i}"));
                            });
                        });
                    }
                });
        });
    });
    harness.run();
    harness.snapshot("fl-light-adaptive-clamp");
}
