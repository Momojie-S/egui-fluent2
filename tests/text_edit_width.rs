//! text_edit 宽度通道断言 + 交互档透明度常量公开断言（迭代㉙——消费方
//! 反馈批，规格真源 .temp/changes/2026-11-20-consumer-feedback/10-feedback.md）。
//!
//! 断言通道（r1-I-2 / r4 核实通过项 #2）：函数返回 `Response` 的 rect
//! （调用方视角真框宽——kittest 立即式 UI 闭包内捕获返回值到外部变量）。
//! 数值口径（r3-I-5 钳制分叉 + r4-M-11 单行框外沿）：
//!
//! - 单行族返回 rect = **框外沿**——单行框画在 builder 内（无外挂 Frame），
//!   desired_width 分配即框外沿 == 直传值，无 +2
//! - multiline 返回 rect = Frame 外沿含 stroke 每侧 1px（desired_width 只定
//!   视口宽）→ 变体传 200 返回 202（+2）
//! - multiline 默认撑满：desired(available) 触发 at_most 钳制（emath
//!   at_most=min；builder.rs L578-584），Frame 外沿恰抵 → 返回恰 ==
//!   available（原样、无 +2）——同一函数两分支两值，断言勿统一
//!
//! 确定性来源与 tests/text_edit.rs 相同（内置字体 / allow_missing_glyphs /
//! install_styles / 钉死主题与光标闪烁）；断言测试不渲染、不持 RENDER_LOCK。

use std::cell::Cell;
use std::rc::Rc;

use egui::Ui;
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

// ---------------------------------------------------------------------------
// ④ 交互档透明度常量公开（值前置断言——值源：10-feedback.md 测试面④行逐字）
// ---------------------------------------------------------------------------

/// ④ 值前置断言——公开后 tests 直引 crate 根路径，re-export 可见性同证
/// （CAPTION_PRESSED_MIX pub 双层 re-export 先例同型）。
#[test]
fn accent_opacity_constants_are_public() {
    assert_eq!(egui_fluent2::ACCENT_HOVER_OPACITY, 0.9);
    assert_eq!(egui_fluent2::ACCENT_PRESSED_OPACITY, 0.8);
}

// ---------------------------------------------------------------------------
// ① 宽度通道（值前置断言——值源：10-feedback.md 测试面①行逐字）
// ---------------------------------------------------------------------------

/// 返回 rect 捕获 Cell（闭包 Fn 不可变捕获——Rc<Cell> 家族先例，
/// tests/multiline_text_edit.rs BoxH 同型）。
type RectCell = Rc<Cell<egui::Rect>>;

/// 窗宽 320 档（与 tests/text_edit.rs 同款）：宿主可用宽 288 > 202——
/// 变体传 200 ≤ available − 2（不出滚动条态的内容可用宽）不触发钳制。
const WIN_W: f32 = 320.0;
const WIN_H: f32 = 300.0;

/// 立即式 harness 基座：单件居中渲染、返回 rect 捕获到 Cell（①④ 共用
/// 文件的宽度节载体）。`draw` = 被测函数调用（闭包内捕获返回值）。
fn width_harness(
    draw: impl Fn(&mut Ui, &mut String) -> egui::Response + 'static,
) -> (egui_kittest::Harness<'static, String>, RectCell) {
    let cell: RectCell = Rc::new(Cell::new(egui::Rect::NOTHING));
    let sink = cell.clone();
    let harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        // 空文本无 hint 的 TextInput 无 accessible name——kittest 可访问性
        // 检查会 panic（tests/multiline_text_edit.rs 同款豁免；本文件断言
        // 只量 rect，不走名称通道）
        .with_accessibility_check(false)
        .with_size(egui::vec2(WIN_W, WIN_H))
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, text: &mut String| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = draw(ui, text);
                    sink.set(resp.rect);
                });
            },
            String::new(),
        );
    (harness, cell)
}

/// 撑满读值点基座（multiline 默认态专用）：闭包内先捕获宿主
/// `ui.available_width()`——desired 在 Frame 外读、与返回 rect 同一宿主
/// 口径（r4 核实通过项 #2），再捕获返回 rect。
fn fill_harness(
    draw: impl Fn(&mut Ui, &mut String) -> (f32, egui::Response) + 'static,
) -> (
    egui_kittest::Harness<'static, String>,
    RectCell,
    Rc<Cell<f32>>,
) {
    let cell: RectCell = Rc::new(Cell::new(egui::Rect::NOTHING));
    let avail: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let (sink, avail_sink) = (cell.clone(), avail.clone());
    let harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(WIN_W, WIN_H))
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, text: &mut String| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let (available, resp) = draw(ui, text);
                    avail_sink.set(available);
                    sink.set(resp.rect);
                });
            },
            String::new(),
        );
    (harness, cell, avail)
}

/// ① 单行变体直传值 == 返回 rect 宽（无 +2——单行返回 rect = 框外沿：
/// 单行框画在 builder 内、无外挂 Frame，desired_width 分配即框外沿 ==
/// 直传值；password 同口径——r3-I-6 补条）。
#[test]
fn single_line_variant_width_equals_direct_value() {
    // text_edit_with_width(ui, text, 160.0) → rect 宽 == 160.0
    let (mut harness, cell) =
        width_harness(|ui, text| egui_fluent2::text_edit_with_width(ui, text, 160.0));
    harness.run();
    let rect = cell.get();
    assert_eq!(
        rect.width(),
        160.0,
        "单行变体返回 rect = 框外沿 == 直传值（无 +2）"
    );

    // password_edit_with_width(ui, text, hint, &mut reveal_visible, 150.0)
    // → rect 宽 == 150.0（单行族同口径）
    let reveal: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let cell_pw: RectCell = Rc::new(Cell::new(egui::Rect::NOTHING));
    let sink = cell_pw.clone();
    let reveal_sink = reveal.clone();
    let mut harness_pw = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(WIN_W, WIN_H))
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, text: &mut String| {
                egui::CentralPanel::default().show(ui, |ui| {
                    // 调用方持权威态（PW-1）——本断言只量宽，Cell 借位直传
                    let mut reveal_visible = reveal_sink.get();
                    let resp = egui_fluent2::password_edit_with_width(
                        ui,
                        text,
                        "占位文本",
                        &mut reveal_visible,
                        150.0,
                    );
                    reveal_sink.set(reveal_visible);
                    sink.set(resp.rect);
                });
            },
            String::new(),
        );
    harness_pw.run();
    let _ = reveal; // 持态 Cell 生命周期仅覆盖 harness 构建期
    assert_eq!(
        cell_pw.get().width(),
        150.0,
        "password 变体返回 rect = 框外沿 == 直传值（单行族同口径）"
    );
}

/// ① multiline 变体：返回 rect = Frame 外沿含 stroke 每侧 1px（desired_width
/// 只定视口宽）→ 直传 200 返回 **202**（200 ≤ available − 2 不触发钳制，
/// +2 外沿口径——r2-I-4 / r4 核实通过项 #3）。
#[test]
fn multiline_variant_width_is_frame_outer_edge() {
    let (mut harness, cell) = width_harness(|ui, text| {
        egui_fluent2::multiline_text_edit_with_width(ui, text, "提示", None, 200.0)
    });
    harness.run();
    let rect = cell.get();
    assert_eq!(
        rect.width(),
        202.0,
        "multiline 变体返回 rect = Frame 外沿（200 + stroke 每侧 1px）"
    );
}

/// ① multiline 默认撑满：返回 rect 宽 == 闭包内捕获的宿主
/// `ui.available_width()`（原样、无 +2——钳制分叉：desired(available) 触发
/// at_most 钳制、Frame 外沿恰抵；变体传 200 ≤ available − 2（不出滚动条态
/// 的内容可用宽）不触发钳制故 +2——两分支两值，断言勿统一）。
#[test]
fn multiline_default_fills_available_width() {
    let (mut harness, cell, avail) = fill_harness(|ui, text| {
        let available = ui.available_width();
        let resp = egui_fluent2::multiline_text_edit(ui, text, "提示", None);
        (available, resp)
    });
    harness.run();
    let rect = cell.get();
    let available = avail.get();
    assert!(
        available > 202.0,
        "前提：窗宽 320 档宿主可用宽应 > 202（实测 {available}）"
    );
    assert_eq!(
        rect.width(),
        available,
        "multiline 默认撑满：返回 rect == 宿主可用宽（钳制分叉——无 +2）"
    );
}

/// ① search 变体双钮 zone 断言随宽 160 框重算（同构式——zone 公式全部从
/// 右缘推导、与框宽零耦合）：搜索钮节点 rect 右缘 == 框右缘 − 4（通道照
/// tests/text_edit.rs 既有节点 rect 断言——TextInput a11y 节点 rect = 框外沿）。
#[test]
fn search_variant_zone_scales_with_width_160() {
    let cell: RectCell = Rc::new(Cell::new(egui::Rect::NOTHING));
    let sink = cell.clone();
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(WIN_W, WIN_H))
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, text: &mut String| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let r = egui_fluent2::search_line_edit_with_width(ui, text, "搜索…", 160.0);
                    sink.set(r.response.rect);
                });
            },
            String::new(),
        );
    harness.run();
    let frame = harness.get_by_role(Role::TextInput).rect();
    let search_btn = harness.get_by_label("搜索").rect();
    assert_eq!(
        frame.width(),
        160.0,
        "search 变体框外沿 == 直传值（单行族同口径——返回 rect 同证 {}）",
        cell.get().width()
    );
    assert_eq!(
        search_btn.right(),
        frame.right() - 4.0,
        "搜索钮右缘 = 框右缘 − 4（zone 公式从右缘推导、与框宽零耦合——随 160 框重算）"
    );
    assert_eq!(search_btn.width(), 34.0, "搜索钮宽 34 规格不随框宽变");
}
