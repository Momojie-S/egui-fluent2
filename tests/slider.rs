//! slider 行为断言 + 状态快照矩阵（迭代规格 .temp/changes/2026-11-17-slider/）。
//!
//! 断言七条（40-acceptance #1–#5）：行高 32 + 点轨跳转（含 stepped 吸附）+
//! 拖动 scrub + 键盘（←→/Home/End，连续与 stepped）+ disabled 不改值；
//! 快照矩阵 12 张（dark×8 + light×4，40-acceptance #6）。
//!
//! 确定性来源与 check_box.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死 pixels_per_point 与主题）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——快照渲染经此锁全局串行；断言测试不渲染、
/// 不受影响。cargo 对不同 test 二进制本就顺序执行，锁只需管住本文件内并发。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 钉死 helper：单滑块 0.0..=100.0，state 即值。
/// 查询通道一律 role/value；kittest 可访问性名检查关闭——slider 无文本参数
/// （20-api 定稿，name 由调用方外部标注），`WidgetInfo::slider(.., "")` 的
/// label 为空，input 类角色检查必触发生成期 panic，非本迭代验收面。
fn build(state: f32) -> egui_kittest::Harness<'static, f32> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(320.0, 96.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, value: &mut f32| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::slider(ui, value, 0.0..=100.0);
                });
            },
            state,
        )
}

/// 同构 helper：slider_stepped，step 由参数钉死（可访问性检查关闭同 `build`）。
fn build_slider_stepped(state: f32, step: f32) -> egui_kittest::Harness<'static, f32> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(320.0, 96.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, value: &mut f32| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::slider_stepped(ui, value, 0.0..=100.0, step);
                });
            },
            state,
        )
}

/// disabled 同构 helper：add_enabled_ui(false) 包裹渲染（可访问性检查关闭同 `build`）。
fn build_disabled(state: f32) -> egui_kittest::Harness<'static, f32> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(320.0, 96.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, value: &mut f32| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        egui_fluent2::slider(ui, value, 0.0..=100.0);
                    });
                });
            },
            state,
        )
}

/// 行程 x 坐标：行程 = 行宽 − 22（两端内缩 11），pct ∈ [0,1]
fn travel_x(rect: egui::Rect, pct: f32) -> egui::Pos2 {
    let left = rect.left() + 11.0 + (rect.width() - 22.0) * pct;
    egui::pos2(left, rect.center().y)
}

#[test]
fn row_height_is_32() {
    let harness = build(50.0);
    let rect = harness.get_by_role(Role::Slider).rect();
    assert_eq!(rect.height(), 32.0, "行高 = SLIDER_ROW_HEIGHT");
}

#[test]
fn track_click_jumps_to_value() {
    let mut harness = build(50.0);
    let rect = harness.get_by_role(Role::Slider).rect();
    let pos = travel_x(rect, 0.25);
    harness.hover_at(pos);
    harness.drag_at(pos); // press
    harness.drop_at(pos); // release → 点击跳转
    harness.run();
    let v = *harness.state();
    assert!((v - 25.0).abs() < 2.0, "点击行程 25% 应 ≈25，实际 {v}");
}

#[test]
fn drag_scrubs_value() {
    let mut harness = build(50.0);
    let rect = harness.get_by_role(Role::Slider).rect();
    let p25 = travel_x(rect, 0.25);
    let p75 = travel_x(rect, 0.75);
    harness.hover_at(p25);
    harness.drag_at(p25); // press
    harness.run();
    harness.hover_at(p75); // 拖动（press 状态中移指针）
    harness.run();
    harness.drop_at(p75); // release
    harness.run();
    let v = *harness.state();
    assert!((v - 75.0).abs() < 2.0, "拖至 75% 应 ≈75，实际 {v}");
}

#[test]
fn keyboard_steps_home_end() {
    let mut harness = build(50.0);
    harness.get_by_role(Role::Slider).click(); // 点行中心=行程 50%，值不变且聚焦（request_focus 惯例）
    harness.run();
    harness.key_press(egui::Key::ArrowRight);
    harness.run();
    let v = *harness.state();
    assert!(
        (v - 52.0).abs() < 0.01,
        "连续键盘步进 = 范围/50 = 2.0，实际 {v}"
    );
    harness.key_press(egui::Key::ArrowLeft);
    harness.run();
    let v = *harness.state();
    assert!((v - 50.0).abs() < 0.01, "← 步进回退对称，实际 {v}");
    harness.key_press(egui::Key::Home);
    harness.run();
    assert_eq!(*harness.state(), 0.0, "Home = min");
    harness.key_press(egui::Key::End);
    harness.run();
    assert_eq!(*harness.state(), 100.0, "End = max");
}

#[test]
fn stepped_keyboard_steps() {
    let mut harness = build_slider_stepped(50.0, 10.0);
    harness.get_by_role(Role::Slider).click();
    harness.run();
    harness.key_press(egui::Key::ArrowLeft);
    harness.run();
    let v = *harness.state();
    assert!(
        (v - 40.0).abs() < 1e-4,
        "stepped 键盘步进 = 一个 step，实际 {v}"
    );
}

#[test]
fn stepped_snaps_to_grid() {
    let mut harness = build_slider_stepped(50.0, 10.0); // 同构 helper：slider_stepped step=10
    let rect = harness.get_by_role(Role::Slider).rect();
    let pos = travel_x(rect, 0.23);
    harness.hover_at(pos);
    harness.drag_at(pos);
    harness.drop_at(pos);
    harness.run();
    let v = *harness.state();
    assert!(
        (v - 20.0).abs() < 1e-4,
        "step=10 时 23% 应吸附 20，实际 {v}"
    );
}

#[test]
fn disabled_rejects_input() {
    let mut harness = build_disabled(50.0); // 同构 helper：add_enabled_ui(false)
    let rect = harness.get_by_role(Role::Slider).rect();
    let pos = travel_x(rect, 0.25);
    harness.hover_at(pos);
    harness.drag_at(pos);
    harness.drop_at(pos);
    harness.run();
    assert_eq!(*harness.state(), 50.0, "disabled 下点击不改值");
}

#[test]
fn space_enter_do_not_write_value() {
    // egui 对聚焦可点击控件合成 Space/Enter「主键点击」（FAKE_PRIMARY_CLICKED）
    // ——合成点击无位置语义，不得把指针悬停位写进值（收口 review I1）
    let mut harness = build(50.0);
    harness.get_by_role(Role::Slider).click(); // 点行中心=值 50 不变且聚焦
    harness.run();
    let rect = harness.get_by_role(Role::Slider).rect();
    harness.hover_at(travel_x(rect, 0.25)); // 指针悬行内 25% 处（不在 thumb 上）
    harness.run();
    harness.key_press(egui::Key::Space); // 合成点击路径
    harness.run();
    harness.run();
    assert_eq!(
        *harness.state(),
        50.0,
        "Space 合成点击不写值，实际 {}",
        harness.state()
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #6）：dark × 8 态 + light × 4 态，共 12 张。
//
// - row-hover：hover_at 行程 25%（指针在行上、不在 thumb 上——色档 hover 生效
//   而内点保持 12px，尺寸档 thumb 域的验证载体，r3-I2）
// - thumb-hover：hover_at 行程 50%=thumb 中心（色 hover + 内点 14px）
// - pressed：hover_at + drag_at 行程 75% 不释放（press 帧即跳值 75——thumb 移至
//   指针下，尺寸 9 + 色 pressed）
// - focus：Tab 聚焦唯一交互控件（指针不入场，避免叠 hover）
// - min / max：端点值构建（thumb 不出界）
// - disabled：`add_enabled_ui(false)` 包裹渲染
// ---------------------------------------------------------------------------

fn build_snap(
    theme: egui::Theme,
    value: f32,
    disabled: bool,
) -> egui_kittest::Harness<'static, f32> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_accessibility_check(false) // 可访问性检查关闭同 `build` 注
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, value: &mut f32| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::slider(ui, value, 0.0..=100.0);
                    });
                });
            },
            value,
        )
}

fn snap(mut harness: egui_kittest::Harness<'static, f32>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

fn row_hovered(theme: egui::Theme, value: f32) -> egui_kittest::Harness<'static, f32> {
    let harness = build_snap(theme, value, false);
    let rect = harness.get_by_role(Role::Slider).rect();
    harness.hover_at(travel_x(rect, 0.25)); // 行上、thumb 外（值 50 → thumb 在 50%）
    harness
}

fn thumb_hovered(theme: egui::Theme, value: f32) -> egui_kittest::Harness<'static, f32> {
    let harness = build_snap(theme, value, false);
    let rect = harness.get_by_role(Role::Slider).rect();
    harness.hover_at(travel_x(rect, value / 100.0)); // thumb 中心（值即 thumb 位）
    harness
}

fn pressed(theme: egui::Theme, value: f32) -> egui_kittest::Harness<'static, f32> {
    let harness = build_snap(theme, value, false);
    let rect = harness.get_by_role(Role::Slider).rect();
    let pos = travel_x(rect, 0.75);
    harness.hover_at(pos);
    harness.drag_at(pos); // 按下不释放：无对应 drop_at（press 帧即跳值 75）
    harness
}

fn focused(theme: egui::Theme, value: f32) -> egui_kittest::Harness<'static, f32> {
    let harness = build_snap(theme, value, false);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness
}

// ---- dark 全 8 态 ----

#[test]
fn snapshot_dark_rest() {
    snap(
        build_snap(egui::Theme::Dark, 50.0, false),
        "slider-dark-rest",
    );
}

#[test]
fn snapshot_dark_row_hover() {
    snap(
        row_hovered(egui::Theme::Dark, 50.0),
        "slider-dark-row-hover",
    );
}

#[test]
fn snapshot_dark_thumb_hover() {
    snap(
        thumb_hovered(egui::Theme::Dark, 50.0),
        "slider-dark-thumb-hover",
    );
}

#[test]
fn snapshot_dark_pressed() {
    snap(pressed(egui::Theme::Dark, 50.0), "slider-dark-pressed");
}

#[test]
fn snapshot_dark_focus() {
    snap(focused(egui::Theme::Dark, 50.0), "slider-dark-focus");
}

#[test]
fn snapshot_dark_min() {
    snap(build_snap(egui::Theme::Dark, 0.0, false), "slider-dark-min");
}

#[test]
fn snapshot_dark_max() {
    snap(
        build_snap(egui::Theme::Dark, 100.0, false),
        "slider-dark-max",
    );
}

#[test]
fn snapshot_dark_disabled() {
    snap(
        build_snap(egui::Theme::Dark, 50.0, true),
        "slider-dark-disabled",
    );
}

// ---- light 4 态 ----

#[test]
fn snapshot_light_rest() {
    snap(
        build_snap(egui::Theme::Light, 50.0, false),
        "slider-light-rest",
    );
}

#[test]
fn snapshot_light_pressed() {
    snap(pressed(egui::Theme::Light, 50.0), "slider-light-pressed");
}

#[test]
fn snapshot_light_focus() {
    snap(focused(egui::Theme::Light, 50.0), "slider-light-focus");
}

#[test]
fn snapshot_light_disabled() {
    snap(
        build_snap(egui::Theme::Light, 50.0, true),
        "slider-light-disabled",
    );
}
