//! button 内容对齐显式化防回归断言（迭代㉛ BA-5 双环境差分式——载体手法承
//! text_edit 迭代㉙显式对齐先例；40-acceptance 由 overview.md 测试面表承担
//! ——小批单文档）。
//!
//! 「钉死 = 环境不变性」的语义本体：同一钮两种布局环境同法量测内容墨迹
//! 包围盒几何中心相对钮 rect 中心的逐轴偏移，断言两环境偏移差逐轴
//! |Δ| ≤ 0.5。墨迹相对排版盒有固有 ~1px 不对称（字形侧留/抗锯齿），
//! 绝对式「中心==中心」修好后仍骑线；差分中墨迹偏移相消——红因唯一 =
//! 环境差（贴顶/左贴边存在性），绿稳定（钉死后双环境排版盒逐像素一致）。
//!
//! 量测口径（BA-5 定死）：dark 主题；墨迹判定阈值——浅前景件（filled /
//! icon / drop_down）像素亮度 > 200（luma = 0.2126r + 0.7152g + 0.0722b），
//! hyperlink（accent 前景亮度 ≈101）> 80；扫描域 = 钮 rect 四向外扩 4px。
//! 环境对：filled 主断言 = 缺省 vs `Layout::right_to_left(Align::TOP)`；
//! icon / drop_down 抽验同环境对；hyperlink 抽验 = 缺省 vs
//! `Layout::top_down_justified(Align::LEFT)`（竖排 justified 宽撑满——其患
//! 显形前提是水平富余；RTL TOP 对零富余件两环境无差、断言空转；r2-M7
//! 钉 Align::LEFT 实参）。
//!
//! 红验证档案（现役 egui::Button 载体，2026-11-20，与设计红预期逐字对照）：
//! filled Δdy = -3.0（缺省 -1.0 / RTL TOP -4.0——贴顶）；icon Δdx = +10.0
//! 且 Δdy = -6.0（缺省左贴边 10.5px / RTL TOP 贴顶 6.5px）；drop_down
//! Δdy ≈ -3（同 filled 贴顶）；hyperlink Δdx ≈ -宽富余半（justified 撑满后
//! ink 左贴）。红因唯一 = 环境差。

use std::sync::{Mutex, PoisonError};

use egui::{Align, Layout, Vec2};
use egui_kittest::kittest::Queryable;

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION）
/// ——快照渲染经此锁全局串行（tests/button.rs 家规随迁；本文件只量测不比图，
/// 但 render 同样建设备）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 差分容差 0.5px（BA-5——半像素内的环境差视同一致）
const TOLERANCE: f32 = 0.5;
/// 扫描域外扩 4px（BA-5）
const SCAN_EXPAND: f32 = 4.0;

// ---------------------------------------------------------------------------
// harness
// ---------------------------------------------------------------------------

/// 布局环境（BA-5 环境对的 B 侧 + 缺省对照组）
#[derive(Clone, Copy)]
enum Env {
    /// CentralPanel 缺省（egui Layout::default() = top_down(LEFT)——
    /// align2 (LEFT, CENTER)，缺省对照组）
    Default,
    /// RTL 顶对齐（align2 (CENTER, TOP)——贴顶患显形环境，audit/r1 探针同款）
    RtlTop,
    /// 竖排 justified 宽撑满（align2 (LEFT, CENTER) + 钮宽撑满——hyperlink
    /// 患显形环境，r2-M7 钉 Align::LEFT 实参）
    JustifiedLeft,
}

fn apply_env(ui: &mut egui::Ui, env: Env, add: impl FnOnce(&mut egui::Ui)) {
    match env {
        Env::Default => add(ui),
        Env::RtlTop => {
            // 竖轴顶 = 顶向下 cross 轴的 Min（egui Align 无 Top——emath Align
            // 三档 Min/Center/Max；audit「right_to_left(Align::TOP)」即此档）
            ui.with_layout(Layout::right_to_left(Align::Min), add);
        }
        Env::JustifiedLeft => {
            ui.with_layout(Layout::top_down_justified(Align::LEFT), add);
        }
    }
}

/// 单钮单环境 harness（dark 主题钉死——BA-5 阈值按 dark 前景亮度定；
/// 300×160 画布给 RTL 右贴边与 justified 全宽留位）。
/// `add` 无捕获闭包（Copy）——两环境复用同一构造。
fn button_harness(
    env: Env,
    add: impl Fn(&mut egui::Ui) -> egui::Response + Copy + 'static,
) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_theme(egui::Theme::Dark)
        .with_size(egui::vec2(300.0, 160.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    apply_env(ui, env, |ui| {
                        add(ui);
                    });
                });
            },
            (),
        )
}

/// 量测内容墨迹包围盒几何中心相对钮 rect 中心的逐轴偏移（BA-5 口径：
/// 墨迹 = 亮度超阈值的像素；像素 (x, y) 计作 [x, x+1] 方格，ppi=1）。
/// 像素方格约定对本文件断言不敏感——同一约定两环境同用，差分中系统偏移
/// 相消（墨迹固有不对称不入红因的机制保证）。
fn ink_offset(
    harness: &mut egui_kittest::Harness<'static, ()>,
    label: &str,
    threshold: f32,
) -> Vec2 {
    let rect = harness.get_by_label(label).rect();
    // 渲染全程持锁串行（RENDER_LOCK 家规）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    let img = harness.render().unwrap();
    // 扫描域 = 钮 rect 四向外扩 4px，钳到画布内（BA-5）
    let x0 = ((rect.min.x - SCAN_EXPAND).floor().max(0.0) as u32).min(img.width() - 1);
    let x1 = ((rect.max.x + SCAN_EXPAND).ceil() as u32).min(img.width());
    let y0 = ((rect.min.y - SCAN_EXPAND).floor().max(0.0) as u32).min(img.height() - 1);
    let y1 = ((rect.max.y + SCAN_EXPAND).ceil() as u32).min(img.height());
    let mut min_x = u32::MAX;
    let mut max_x = 0u32;
    let mut min_y = u32::MAX;
    let mut max_y = 0u32;
    for y in y0..y1 {
        for x in x0..x1 {
            let px = img.get_pixel(x, y);
            let luma = 0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32;
            if luma > threshold {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }
    assert!(
        min_x != u32::MAX,
        "扫描域内未找到墨迹像素（阈值 {threshold}）——量测口径失效"
    );
    let ink_cx = (min_x + max_x + 1) as f32 / 2.0;
    let ink_cy = (min_y + max_y + 1) as f32 / 2.0;
    Vec2::new(ink_cx - rect.center().x, ink_cy - rect.center().y)
}

/// 差分断言（BA-5：逐轴 |Δ| ≤ 0.5——红因唯一 = 环境差）
fn assert_env_invariant(diff: Vec2, what: &str) {
    assert!(
        diff.x.abs() <= TOLERANCE && diff.y.abs() <= TOLERANCE,
        "{what}：两环境墨迹偏移差越界（BA-5 差分 |Δ| ≤ {TOLERANCE}）\
         ——Δdx = {}, Δdy = {}；红因 = 内容对齐随宿主布局环境漂移（贴顶/左贴边）",
        diff.x,
        diff.y
    );
}

// ---------------------------------------------------------------------------
// 差分断言（filled 主断言 + icon / drop_down / hyperlink 抽验——BA-5）
// ---------------------------------------------------------------------------

/// filled 主断言：缺省 vs RTL TOP 墨迹偏移差逐轴 |Δ| ≤ 0.5。
/// 红验证档案（现役载体）：Δdy = -3.0（缺省 -1.0 / RTL TOP -4.0——贴顶）。
#[test]
fn align_filled_default_vs_rtl_top() {
    let add = |ui: &mut egui::Ui| {
        let p = egui_fluent2::palette(ui.ctx().theme());
        egui_fluent2::filled_button(ui, "保存", p.accent, true)
    };
    let off_def = ink_offset(&mut button_harness(Env::Default, add), "保存", 200.0);
    let off_rtl = ink_offset(&mut button_harness(Env::RtlTop, add), "保存", 200.0);
    assert_env_invariant(off_rtl - off_def, "filled 缺省 vs RTL TOP");
}

/// icon 抽验（图标墨迹包围盒）：缺省 vs RTL TOP 逐轴 |Δ| ≤ 0.5。
/// 红验证档案（现役载体）：Δdx = +10.0 且 Δdy = -6.0（缺省水平左贴边
/// 10.5px——(LEFT,CENTER) 环境继承；RTL TOP 贴顶 6.5px）。
#[test]
fn align_icon_default_vs_rtl_top() {
    let add =
        |ui: &mut egui::Ui| egui_fluent2::icon_button(ui, egui_fluent2::icon::CLOSE, 13.0, "关闭");
    let off_def = ink_offset(&mut button_harness(Env::Default, add), "关闭", 200.0);
    let off_rtl = ink_offset(&mut button_harness(Env::RtlTop, add), "关闭", 200.0);
    assert_env_invariant(off_rtl - off_def, "icon 缺省 vs RTL TOP");
}

/// drop_down 抽验：缺省 vs RTL TOP 逐轴 |Δ| ≤ 0.5。
/// 红验证档案（现役载体）：Δdy ≈ -3（同 filled 贴顶；chevron text_secondary
/// luma ≈159 在 200 阈值外——量测只吃 text_primary 文字墨迹，两环境同约定
/// 差分不受影响）。
#[test]
fn align_drop_down_default_vs_rtl_top() {
    let add = |ui: &mut egui::Ui| egui_fluent2::drop_down_button(ui, "选项");
    let off_def = ink_offset(&mut button_harness(Env::Default, add), "选项", 200.0);
    let off_rtl = ink_offset(&mut button_harness(Env::RtlTop, add), "选项", 200.0);
    assert_env_invariant(off_rtl - off_def, "drop_down 缺省 vs RTL TOP");
}

/// hyperlink 抽验：缺省 vs `top_down_justified(Align::LEFT)` 逐轴 |Δ| ≤ 0.5。
/// 红验证档案（现役载体）：Δdx ≈ -宽富余半（justified 撑满后 ink 左贴——
/// 宿主宽撑满即显形的患本尊；RTL TOP 对零富余件两环境无差、断言空转）。
#[test]
fn align_hyperlink_default_vs_justified_left() {
    let add = |ui: &mut egui::Ui| egui_fluent2::hyperlink_button(ui, "链接");
    let off_def = ink_offset(&mut button_harness(Env::Default, add), "链接", 80.0);
    let off_just = ink_offset(&mut button_harness(Env::JustifiedLeft, add), "链接", 80.0);
    assert_env_invariant(off_just - off_def, "hyperlink 缺省 vs justified(LEFT)");
}
