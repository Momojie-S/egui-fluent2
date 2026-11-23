//! radio_button 行为断言 + 状态快照矩阵（迭代规格 .temp/changes/2026-11-17-radio-button/）。
//!
//! 断言四条（40-acceptance #1–#4）：radio_value 互斥 + AccessKit toggled 同步
//! 翻转 + radio_selected 只选不取消 + 键盘 Space 选中 + 行高 INTERACT_HEIGHT；
//! 快照矩阵 14 张（dark×10 + light×4，40-acceptance #5）。
//!
//! 确定性来源与 check_box.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死 pixels_per_point 与主题）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——快照渲染经此锁全局串行；断言测试不渲染、
/// 不受影响。cargo 对不同 test 二进制本就顺序执行，锁只需管住本文件内并发。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 钉死 helper：builder 链与 check_box 迭代同构（allow_missing_glyphs →
/// with_size → with_context_setup(install_styles) → build_ui_state(闭包, state)）
fn build_with_state(state: i32) -> egui_kittest::Harness<'static, i32> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 160.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, selected: &mut i32| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::radio_value(ui, selected, 0, "选项 A");
                    egui_fluent2::radio_value(ui, selected, 1, "选项 B");
                    egui_fluent2::radio_value(ui, selected, 2, "选项 C");
                });
            },
            state,
        )
}

/// bool 态同构 helper（与 build_with_state 逐行对应：单行 radio_selected）
fn build_single(selected: bool) -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 160.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, selected: &mut bool| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::radio_selected(ui, selected, "独立项");
                });
            },
            selected,
        )
}

#[test]
fn radio_value_switches_and_is_mutually_exclusive() {
    let mut harness = build_with_state(0);
    harness.get_by_label("选项 B").click();
    harness.run();
    assert_eq!(*harness.state(), 1, "点击 B 后 selected == 1");
    harness.get_by_label("选项 A").click();
    harness.run();
    assert_eq!(*harness.state(), 0, "互斥：选 A 后 B 自动让位");
    // AccessKit 同步（egui 对 radio 只写 set_toggled——断言 Toggled 非 Selected）：
    let toggled = harness.get_by_label("选项 A").accesskit_node().toggled();
    assert_eq!(
        toggled,
        Some(Toggled::True),
        "选中项 AccessKit toggled == True"
    );
}

#[test]
fn radio_selected_only_selects_never_unselects() {
    let mut harness = build_single(false);
    harness.get_by_label("独立项").click();
    harness.run();
    assert!(*harness.state(), "radio 语义：点击只选");
    harness.get_by_label("独立项").click();
    harness.run();
    assert!(*harness.state(), "已选再点仍选（不取消）");
}

#[test]
fn keyboard_space_selects() {
    let mut harness = build_single(false);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness.key_press(egui::Key::Space);
    harness.run();
    assert!(*harness.state(), "键盘 Space 后应为选中");
}

#[test]
fn row_height_is_interact_height() {
    let harness = build_with_state(0);
    let rect = harness.get_by_label("选项 A").rect();
    assert_eq!(rect.height(), 28.0, "行高 = INTERACT_HEIGHT");
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #5）：dark × 10 态 + light × 4 态，共 14 张
// （状态集同 check_box 矩阵，selected 对位 checked）。
//
// - pressed：raw 事件注入指针按下不释放（hover_at + drag_at，不补 drop_at）
// - focus：Tab 聚焦唯一交互控件（指针不入场，避免叠 hover）
// - disabled：`add_enabled_ui(false)` 包裹渲染
// ---------------------------------------------------------------------------

fn build_snap(
    theme: egui::Theme,
    selected: bool,
    disabled: bool,
) -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, selected| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::radio_selected(ui, selected, "单选");
                    });
                });
            },
            selected,
        )
}

fn snap(mut harness: egui_kittest::Harness<'static, bool>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

fn hovered(theme: egui::Theme, selected: bool) -> egui_kittest::Harness<'static, bool> {
    let harness = build_snap(theme, selected, false);
    harness.get_by_label("单选").hover();
    harness
}

fn focused(theme: egui::Theme, selected: bool) -> egui_kittest::Harness<'static, bool> {
    let harness = build_snap(theme, selected, false);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness
}

fn pressed(theme: egui::Theme, selected: bool) -> egui_kittest::Harness<'static, bool> {
    let harness = build_snap(theme, selected, false);
    let center = harness.get_by_label("单选").rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    harness
}

// ---- dark 全 10 态 ----

#[test]
fn snapshot_dark_rest() {
    snap(
        build_snap(egui::Theme::Dark, false, false),
        "radio-dark-rest",
    );
}

#[test]
fn snapshot_dark_selected() {
    snap(
        build_snap(egui::Theme::Dark, true, false),
        "radio-dark-selected",
    );
}

#[test]
fn snapshot_dark_hover() {
    snap(hovered(egui::Theme::Dark, false), "radio-dark-hover");
}

#[test]
fn snapshot_dark_selected_hover() {
    snap(
        hovered(egui::Theme::Dark, true),
        "radio-dark-selected-hover",
    );
}

#[test]
fn snapshot_dark_focus() {
    snap(focused(egui::Theme::Dark, false), "radio-dark-focus");
}

#[test]
fn snapshot_dark_selected_focus() {
    snap(
        focused(egui::Theme::Dark, true),
        "radio-dark-selected-focus",
    );
}

#[test]
fn snapshot_dark_pressed() {
    snap(pressed(egui::Theme::Dark, false), "radio-dark-pressed");
}

#[test]
fn snapshot_dark_selected_pressed() {
    snap(
        pressed(egui::Theme::Dark, true),
        "radio-dark-selected-pressed",
    );
}

#[test]
fn snapshot_dark_disabled_selected() {
    snap(
        build_snap(egui::Theme::Dark, true, true),
        "radio-dark-disabled-selected",
    );
}

#[test]
fn snapshot_dark_disabled_unselected() {
    snap(
        build_snap(egui::Theme::Dark, false, true),
        "radio-dark-disabled-unselected",
    );
}

// ---- light 4 态 ----

#[test]
fn snapshot_light_rest() {
    snap(
        build_snap(egui::Theme::Light, false, false),
        "radio-light-rest",
    );
}

#[test]
fn snapshot_light_selected() {
    snap(
        build_snap(egui::Theme::Light, true, false),
        "radio-light-selected",
    );
}

#[test]
fn snapshot_light_hover() {
    snap(hovered(egui::Theme::Light, false), "radio-light-hover");
}

#[test]
fn snapshot_light_focus() {
    snap(focused(egui::Theme::Light, false), "radio-light-focus");
}
