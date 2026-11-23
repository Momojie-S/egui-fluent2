//! progress_bar / progress_ring 行为断言 + 快照矩阵（迭代规格
//! .temp/changes/2026-11-17-progress/）。
//!
//! 断言（40-acceptance #1–#4）：条高 3 + 环 rect=size²（含 min 钳制）+
//! role/numeric_value 通道（r1-M4 实锤：kittest `Node::accesskit_node()`
//! 的 `numeric_value()`）+ 只读无焦点（守 Sense 回归——hover-only 点击必不
//! 授焦，断言价值在「误把 Sense 改成 click」时翻红，r1-M5）；快照矩阵
//! 17 张（条 9 + 环 8，40-acceptance #5）。
//!
//! 快照管线（r1-C1 实锤统一口径）：本文件全部 harness **禁 `run()`**——
//! 不确定态 request_repaint 使 settle 循环永不退出（ExceededMaxStepsError）。
//! 统一走钉 time 管线：`input_mut()` 钉 `RawInput.time`（一次设置对后续帧
//! 持续生效）→ `step()` 单帧 → `snapshot()`（只渲染不 settle）；动画位置 =
//! ctx.time 纯函数，indeterminate 钉 t=1.0s（2s 周期相位中段 u=0.5）。
//!
//! 确定性来源与 check_box.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死 pixels_per_point 与主题）。
//!
//! 可访问性名检查保持默认开（区别于 slider/text_edit 的豁免先例）：
//! `Role::ProgressIndicator` 不在 egui is_input 强制名单内（r1-M6），
//! 无名节点不触发生成期 panic。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——快照渲染经此锁全局串行；断言测试不渲染、
/// 不受影响。cargo 对不同 test 二进制本就顺序执行，锁只需管住本文件内并发。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// indeterminate 快照钉定时刻：t=1.0s = 2s 周期相位中段（u=0.5）——
/// 条胶囊 1 在途（50-plan 钉死值）
const SNAP_TIME_SECS: f64 = 1.0;

/// 条 helper（单指示器查询——双 ProgressIndicator 同屏 get_by_role 会撞
/// 「多于一个节点」panic，故条/环分建，50-plan 定稿拆分）
fn build_bar(progress: Option<f32>) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 96.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, _state: &mut ()| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::progress_bar(ui, progress);
                });
            },
            (),
        )
}

/// 环 helper（单指示器查询，同 `build_bar`）
fn build_ring(progress: Option<f32>, size: f32) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(96.0, 96.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, _state: &mut ()| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::progress_ring(ui, progress, size);
                });
            },
            (),
        )
}

// ---------------------------------------------------------------------------
// 行为断言（40-acceptance #1–#4；全走钉 time 管线，禁 run()）
// ---------------------------------------------------------------------------

#[test]
fn bar_height_is_3() {
    let harness = build_bar(Some(0.5));
    let rect = harness.get_by_role(Role::ProgressIndicator).rect();
    assert_eq!(rect.height(), 3.0, "条高 = PROGRESS_BAR_HEIGHT");
}

#[test]
fn ring_is_size_squared() {
    let harness = build_ring(Some(0.25), 32.0);
    let rect = harness.get_by_role(Role::ProgressIndicator).rect();
    assert_eq!(rect.width(), 32.0, "环宽 = size 参数");
    assert_eq!(rect.height(), 32.0, "环高 = size 参数");
}

#[test]
fn ring_min_size_clamps_to_16() {
    // size<16 静默钳制至模板下限（官方 MinWidth/MinHeight=16 口径，r1-M3）
    let harness = build_ring(Some(0.25), 10.0);
    let rect = harness.get_by_role(Role::ProgressIndicator).rect();
    assert_eq!(rect.width(), 16.0, "环宽下限 = PROGRESS_RING_MIN_SIZE");
    assert_eq!(rect.height(), 16.0, "环高下限 = PROGRESS_RING_MIN_SIZE");
}

#[test]
fn role_progress_indicator_present() {
    // AccessKit role 双控件各查一个节点（helper 已拆分，单屏单指示器）
    let bar = build_bar(Some(0.5));
    let ring = build_ring(Some(0.25), 32.0);
    let bar_rect = bar.get_by_role(Role::ProgressIndicator).rect();
    let ring_rect = ring.get_by_role(Role::ProgressIndicator).rect();
    assert!(bar_rect.is_positive(), "条节点存在且有尺寸");
    assert!(ring_rect.is_positive(), "环节点存在且有尺寸");
}

#[test]
fn accesskit_value_determinate_is_floor_f_x_100() {
    // 确定性 value = floor(f×100)（egui 内建 ProgressBar 同口径，r1-M4 实锤
    // 通道：accesskit_consumer::Node::numeric_value）
    let bar = build_bar(Some(0.5));
    let ring = build_ring(Some(0.25), 32.0);
    let bar_value = bar
        .get_by_role(Role::ProgressIndicator)
        .accesskit_node()
        .numeric_value();
    let ring_value = ring
        .get_by_role(Role::ProgressIndicator)
        .accesskit_node()
        .numeric_value();
    assert_eq!(bar_value, Some(50.0), "det-50 条 value = floor(0.5×100)");
    assert_eq!(ring_value, Some(25.0), "det-25 环 value = floor(0.25×100)");
}

#[test]
fn accesskit_value_indeterminate_is_none() {
    // 不确定态无 value（egui 内建同口径）
    let bar = build_bar(None);
    let ring = build_ring(None, 32.0);
    let bar_value = bar
        .get_by_role(Role::ProgressIndicator)
        .accesskit_node()
        .numeric_value();
    let ring_value = ring
        .get_by_role(Role::ProgressIndicator)
        .accesskit_node()
        .numeric_value();
    assert_eq!(bar_value, None, "不确定条无 value");
    assert_eq!(ring_value, None, "不确定环无 value");
}

#[test]
fn readonly_no_focus() {
    // 只读性：点击不授焦（守 Sense 回归——Sense::hover 无 focusable 位，
    // 点击必不授焦；若误改 Sense::click 此处翻红，r1-M5）
    let mut bar = build_bar(Some(0.5));
    bar.get_by_role(Role::ProgressIndicator).click();
    bar.step();
    assert!(
        !bar.get_by_role(Role::ProgressIndicator).is_focused(),
        "点击条不授焦"
    );
    let mut ring = build_ring(Some(0.25), 32.0);
    ring.get_by_role(Role::ProgressIndicator).click();
    ring.step();
    assert!(
        !ring.get_by_role(Role::ProgressIndicator).is_focused(),
        "点击环不授焦"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #5）：条 9（dark×5 + light×4）+ 环 8（dark×5 +
// light×3）= 17 张。
//
// 全部走钉 time 管线（t=1.0s，含确定性快照——统一管线，杜绝 indeterminate
// 帧混进 run()）；disabled 走 `add_enabled_ui(false)` 包裹（框架 alpha 弱化）。
// disabled 行取值：条 det-50、环 det-25（对齐各自 det 快照档展示 disabled
// 形态；设计未钉取值，此为测试自定并注记）。
// ---------------------------------------------------------------------------

fn build_bar_snap(
    theme: egui::Theme,
    progress: Option<f32>,
    disabled: bool,
) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, _state: &mut ()| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::progress_bar(ui, progress);
                    });
                });
            },
            (),
        )
}

fn build_ring_snap(
    theme: egui::Theme,
    progress: Option<f32>,
    size: f32,
    disabled: bool,
) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(96.0, 96.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, _state: &mut ()| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::progress_ring(ui, progress, size);
                    });
                });
            },
            (),
        )
}

/// 钉 time 快照（r1-C1 管线）：钉 `RawInput.time` → `step()` 单帧 →
/// `snapshot()`（只渲染不 settle）；渲染全程持锁串行
fn snap(mut harness: egui_kittest::Harness<'static, ()>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.input_mut().time = Some(SNAP_TIME_SECS);
    harness.step();
    harness.snapshot(name);
}

// ---- 条 dark 5 态 ----

#[test]
fn snapshot_bar_dark_det_0() {
    snap(
        build_bar_snap(egui::Theme::Dark, Some(0.0), false),
        "progress-bar-dark-det-0",
    );
}

#[test]
fn snapshot_bar_dark_det_50() {
    snap(
        build_bar_snap(egui::Theme::Dark, Some(0.5), false),
        "progress-bar-dark-det-50",
    );
}

#[test]
fn snapshot_bar_dark_det_100() {
    snap(
        build_bar_snap(egui::Theme::Dark, Some(1.0), false),
        "progress-bar-dark-det-100",
    );
}

#[test]
fn snapshot_bar_dark_indeterminate() {
    snap(
        build_bar_snap(egui::Theme::Dark, None, false),
        "progress-bar-dark-indeterminate",
    );
}

#[test]
fn snapshot_bar_dark_disabled() {
    snap(
        build_bar_snap(egui::Theme::Dark, Some(0.5), true),
        "progress-bar-dark-disabled",
    );
}

// ---- 条 light 4 态 ----

#[test]
fn snapshot_bar_light_det_0() {
    snap(
        build_bar_snap(egui::Theme::Light, Some(0.0), false),
        "progress-bar-light-det-0",
    );
}

#[test]
fn snapshot_bar_light_det_50() {
    snap(
        build_bar_snap(egui::Theme::Light, Some(0.5), false),
        "progress-bar-light-det-50",
    );
}

#[test]
fn snapshot_bar_light_det_100() {
    snap(
        build_bar_snap(egui::Theme::Light, Some(1.0), false),
        "progress-bar-light-det-100",
    );
}

#[test]
fn snapshot_bar_light_indeterminate() {
    snap(
        build_bar_snap(egui::Theme::Light, None, false),
        "progress-bar-light-indeterminate",
    );
}

// ---- 环 dark 5 态 ----

#[test]
fn snapshot_ring_dark_det_0() {
    snap(
        build_ring_snap(egui::Theme::Dark, Some(0.0), 32.0, false),
        "progress-ring-dark-det-0",
    );
}

#[test]
fn snapshot_ring_dark_det_25() {
    snap(
        build_ring_snap(egui::Theme::Dark, Some(0.25), 32.0, false),
        "progress-ring-dark-det-25",
    );
}

#[test]
fn snapshot_ring_dark_det_100() {
    snap(
        build_ring_snap(egui::Theme::Dark, Some(1.0), 32.0, false),
        "progress-ring-dark-det-100",
    );
}

#[test]
fn snapshot_ring_dark_indeterminate() {
    snap(
        build_ring_snap(egui::Theme::Dark, None, 32.0, false),
        "progress-ring-dark-indeterminate",
    );
}

#[test]
fn snapshot_ring_dark_disabled() {
    snap(
        build_ring_snap(egui::Theme::Dark, Some(0.25), 32.0, true),
        "progress-ring-dark-disabled",
    );
}

// ---- 环 light 3 态 ----

#[test]
fn snapshot_ring_light_det_25() {
    snap(
        build_ring_snap(egui::Theme::Light, Some(0.25), 32.0, false),
        "progress-ring-light-det-25",
    );
}

#[test]
fn snapshot_ring_light_indeterminate() {
    snap(
        build_ring_snap(egui::Theme::Light, None, 32.0, false),
        "progress-ring-light-indeterminate",
    );
}

#[test]
fn snapshot_ring_light_disabled() {
    snap(
        build_ring_snap(egui::Theme::Light, Some(0.25), 32.0, true),
        "progress-ring-light-disabled",
    );
}
