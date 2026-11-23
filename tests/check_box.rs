//! check_box 行为断言 + 状态快照矩阵（迭代规格 .temp/changes/2026-11-16-check-box/）。
//!
//! 断言三载体（40-acceptance #1/#2）：点击切换 + AccessKit checked 同步翻转 +
//! 键盘 Space 切换 + 行高 INTERACT_HEIGHT；快照矩阵 14 张
//! （dark×10 + light×4，40-acceptance #3/#4）。
//!
//! 确定性来源与 snapshot.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死 pixels_per_point 与主题）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——快照渲染经此锁全局串行；断言测试不渲染、
/// 不受影响。cargo 对不同 test 二进制本就顺序执行，锁只需管住本文件内并发。
/// 家规升级（impl-r1 F3）：harness 构建时的设备创建锁不到——进程级串行由
/// `.cargo/config.toml` `RUST_TEST_THREADS=1` 全局强制，默认 `cargo test` 即串行
static RENDER_LOCK: Mutex<()> = Mutex::new(());

fn build(checked: bool) -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, checked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::check_box(ui, checked, "同步");
                });
            },
            checked,
        )
}

#[test]
fn toggles_on_click_and_reports_accesskit() {
    let mut harness = build(false);
    harness.get_by_label("同步").click();
    harness.run();
    assert!(*harness.state(), "点击后 state 应为选中");
    // 未选中也写 Toggled::False，必须 eq True 锁死「翻转」（r3 纠错）：
    let toggled = harness.get_by_label("同步").accesskit_node().toggled();
    assert_eq!(toggled, Some(Toggled::True), "AccessKit checked 须同步翻转");
}

#[test]
fn keyboard_space_toggles() {
    let mut harness = build(false);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness.key_press(egui::Key::Space);
    harness.run();
    assert!(*harness.state(), "键盘 Space 后应为选中");
}

#[test]
fn row_height_is_interact_height() {
    let harness = build(false);
    let rect = harness.get_by_label("同步").rect();
    assert_eq!(rect.height(), 28.0, "行高 = INTERACT_HEIGHT");
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #3/#4）：dark × 10 态 + light × 4 态，共 14 张。
//
// - pressed：raw 事件注入指针按下不释放（hover_at + drag_at，不补 drop_at）
// - focus：Tab 聚焦唯一交互控件（指针不入场，避免叠 hover）
// - disabled：`add_enabled_ui(false)` 包裹渲染
// ---------------------------------------------------------------------------

fn build_snap(
    theme: egui::Theme,
    checked: bool,
    disabled: bool,
) -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, checked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::check_box(ui, checked, "同步");
                    });
                });
            },
            checked,
        )
}

fn snap(mut harness: egui_kittest::Harness<'static, bool>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

fn hovered(theme: egui::Theme, checked: bool) -> egui_kittest::Harness<'static, bool> {
    let harness = build_snap(theme, checked, false);
    harness.get_by_label("同步").hover();
    harness
}

fn focused(theme: egui::Theme, checked: bool) -> egui_kittest::Harness<'static, bool> {
    let harness = build_snap(theme, checked, false);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness
}

fn pressed(theme: egui::Theme, checked: bool) -> egui_kittest::Harness<'static, bool> {
    let harness = build_snap(theme, checked, false);
    let center = harness.get_by_label("同步").rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    harness
}

// ---- dark 全 10 态 ----

#[test]
fn snapshot_dark_rest() {
    snap(
        build_snap(egui::Theme::Dark, false, false),
        "check-box-dark-rest",
    );
}

#[test]
fn snapshot_dark_checked() {
    snap(
        build_snap(egui::Theme::Dark, true, false),
        "check-box-dark-checked",
    );
}

#[test]
fn snapshot_dark_hover() {
    snap(hovered(egui::Theme::Dark, false), "check-box-dark-hover");
}

#[test]
fn snapshot_dark_checked_hover() {
    snap(
        hovered(egui::Theme::Dark, true),
        "check-box-dark-checked-hover",
    );
}

#[test]
fn snapshot_dark_focus() {
    snap(focused(egui::Theme::Dark, false), "check-box-dark-focus");
}

#[test]
fn snapshot_dark_checked_focus() {
    snap(
        focused(egui::Theme::Dark, true),
        "check-box-dark-checked-focus",
    );
}

#[test]
fn snapshot_dark_pressed() {
    snap(pressed(egui::Theme::Dark, false), "check-box-dark-pressed");
}

#[test]
fn snapshot_dark_checked_pressed() {
    snap(
        pressed(egui::Theme::Dark, true),
        "check-box-dark-checked-pressed",
    );
}

#[test]
fn snapshot_dark_disabled_checked() {
    snap(
        build_snap(egui::Theme::Dark, true, true),
        "check-box-dark-disabled-checked",
    );
}

#[test]
fn snapshot_dark_disabled_unchecked() {
    snap(
        build_snap(egui::Theme::Dark, false, true),
        "check-box-dark-disabled-unchecked",
    );
}

// ---- light 4 态 ----

#[test]
fn snapshot_light_rest() {
    snap(
        build_snap(egui::Theme::Light, false, false),
        "check-box-light-rest",
    );
}

#[test]
fn snapshot_light_checked() {
    snap(
        build_snap(egui::Theme::Light, true, false),
        "check-box-light-checked",
    );
}

#[test]
fn snapshot_light_hover() {
    snap(hovered(egui::Theme::Light, false), "check-box-light-hover");
}

#[test]
fn snapshot_light_focus() {
    snap(focused(egui::Theme::Light, false), "check-box-light-focus");
}
