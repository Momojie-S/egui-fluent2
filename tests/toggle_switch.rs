//! toggle_switch 行为断言 + 规格值断言 + 快照矩阵（迭代规格
//! .temp/changes/2026-11-18-toggle-switch/）。
//!
//! 断言六条（40-acceptance #3/#4/#5/#6 + #1 命中高载体）+ 规格值断言
//! （#1，十一常量值前置块照 40 逐字）+ 快照矩阵 13 张（dark×10 + light×3，
//! #7；名一律带 theme 段——快照目录扁平按名唯一，r1-I1）。
//!
//! 确定性来源与 check_box.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死主题）；动画收敛：knob 位移是边沿触发动画，
//! run() 跑到收敛（combo pill 同型）；初始态直拍张无动画锚照常。

use std::sync::{Mutex, PoisonError};

use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——快照渲染经此锁全局串行；断言测试不渲染、
/// 不受影响。cargo 对不同 test 二进制本就顺序执行，锁只需管住本文件内并发。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 钉死 helper 状态袋（checked 持久态，初始值由构造 helper 给）
#[derive(Default)]
struct ToggleState {
    checked: bool,
}

fn build() -> egui_kittest::Harness<'static, ToggleState> {
    build_with_theme(egui::Theme::Dark)
}

/// 钉死 helper 主体（50-plan 值前置代码块逐字；主题参数化——快照 light 三张
/// 载体；300×120 窗，单开关）
fn build_with_theme(theme: egui::Theme) -> egui_kittest::Harness<'static, ToggleState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(300.0, 120.0))
        .with_theme(theme)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state: &mut ToggleState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::toggle_switch(ui, &mut state.checked, "示例开关");
                });
            },
            ToggleState::default(),
        )
}

/// 快照构造 helper（初始态参数化：checked 直落 on/off 档；disabled 经
/// `add_enabled_ui(false)` 包裹——radio 家族口径）
fn build_snap(
    theme: egui::Theme,
    checked: bool,
    disabled: bool,
) -> egui_kittest::Harness<'static, ToggleState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(300.0, 120.0))
        .with_theme(theme)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut ToggleState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::toggle_switch(ui, &mut state.checked, "示例开关");
                    });
                });
            },
            ToggleState { checked },
        )
}

// ---------------------------------------------------------------------------
// 规格值断言（40-acceptance #1：十一常量值前置块逐字——值从 20-api 复制）
// ---------------------------------------------------------------------------

#[test]
fn toggle_switch_constants_match_spec() {
    assert_eq!(egui_fluent2::TOGGLE_SWITCH_WIDTH, 40.0);
    assert_eq!(egui_fluent2::TOGGLE_SWITCH_HEIGHT, 20.0);
    assert_eq!(egui_fluent2::TOGGLE_SWITCH_CORNER_RADIUS, 10.0);
    assert_eq!(egui_fluent2::TOGGLE_SWITCH_KNOB_SIZE, 12.0);
    assert_eq!(egui_fluent2::TOGGLE_SWITCH_KNOB_SIZE_HOVER, 14.0);
    assert_eq!(egui_fluent2::TOGGLE_SWITCH_KNOB_PRESSED_WIDTH, 17.0);
    assert_eq!(egui_fluent2::TOGGLE_SWITCH_TRAVEL, 20.0);
    assert_eq!(egui_fluent2::TOGGLE_SWITCH_HIT_HEIGHT, 30.0);
    assert_eq!(egui_fluent2::TOGGLE_SWITCH_TEXT_GAP, 12.0);
    assert_eq!(egui_fluent2::TOGGLE_SWITCH_ANIM_SECS, 0.083);
    assert_eq!(egui_fluent2::TOGGLE_SWITCH_KEY_SPLINE, (0.0, 0.0, 0.0, 1.0));
}

/// #1 命中行高 30（载体 = a11y 节点 rect 高——整行命中下节点 rect 即整行；
/// 轨道绘制区 40×20 经上面 WIDTH/HEIGHT 具名常量断言兜底，40-acceptance #1
/// 归属拆写口径）
#[test]
fn hit_height_30() {
    let harness = build();
    let rect = harness.get_by_label("示例开关").rect();
    assert_eq!(rect.height(), 30.0, "命中行高 = TOGGLE_SWITCH_HIT_HEIGHT");
}

// ---------------------------------------------------------------------------
// 行为断言（40-acceptance #3/#4/#5/#6；无弹层——click() 只入队，run 后
// 状态才翻，click → run → 断言序）
// ---------------------------------------------------------------------------

/// #3 点击切换（双态往返）：click → run → checked 翻 → 再 click → run → 翻回
#[test]
fn click_toggles() {
    let mut harness = build();
    harness.get_by_label("示例开关").click();
    harness.run();
    assert!(harness.state().checked, "点击后 checked 应翻转 true");
    harness.get_by_label("示例开关").click();
    harness.run();
    assert!(!harness.state().checked, "再点击应翻回 false（双态往返）");
}

/// #4 键盘 Space：`get_by_role(Role::Switch).focus()` 直连 → key Space → 翻
#[test]
fn keyboard_space_toggles() {
    let mut harness = build();
    harness.get_by_role(Role::Switch).focus();
    harness.key_press(egui::Key::Space);
    harness.run();
    assert!(harness.state().checked, "键盘 Space 后应为开");
}

/// #4 键盘 Enter：白得现状断言——官方仅 Space 触发、Enter 不切换，egui
/// clicked() 白得含 Enter，偏离已接受（断言文档化现状）
#[test]
fn keyboard_enter_toggles() {
    let mut harness = build();
    harness.get_by_role(Role::Switch).focus();
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(
        harness.state().checked,
        "Enter 白得合成点击（家族口径，官方偏离已接受）"
    );
}

/// #5 a11y：本体 Role=Switch 唯一命中 + `accesskit_node().toggled()` 随
/// checked 翻转（False↔True——radio toggled() 先例通道：egui 对 toggle 类
/// 只写 set_toggled 不写 Selected 旗标）
#[test]
fn a11y_switch_toggled() {
    let mut harness = build();
    harness.run();
    let node = harness.get_by_role(Role::Switch);
    assert_eq!(
        node.accesskit_node().toggled(),
        Some(Toggled::False),
        "初始 off：toggled == False"
    );
    harness.get_by_label("示例开关").click();
    harness.run();
    let node = harness.get_by_role(Role::Switch);
    assert_eq!(
        node.accesskit_node().toggled(),
        Some(Toggled::True),
        "点击后 toggled == True"
    );
}

/// #6 disabled：`ui.disable()` 包裹下点击不翻转（disabled 双态形态快照兜底
/// 归矩阵 disabled-on/disabled-off 两张）
#[test]
fn disabled_no_toggle() {
    let mut harness = build_snap(egui::Theme::Dark, false, true);
    harness.get_by_role(Role::Switch).click();
    harness.run();
    assert!(!harness.state().checked, "disabled 下点击不翻转");
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #7）：13 张 = dark×10（off-rest / off-hover /
// off-pressed / on-rest / on-hover / on-pressed / off-focused / on-focused /
// disabled-on / disabled-off）+ light×3（off-rest / off-hover / on-rest），
// 名一律带 theme 段 `toggle-dark-*` / `toggle-light-*`。
//
// 逐态规程（50-plan 快照清单）：rest = 初始态直拍（无动画锚照常）；hover =
// hover_at 轨道中心 → run → set_render_cursor(false)（指针 hover 必须在，
// 合成光标不入图家规）；pressed = hover_at → drag_at 按下不释放 → run
//（pressed 尺寸档静态直切，按下不释放帧静态确定）；focused = focus() 直连
// → run（指针不入场，焦点环独占图）；disabled = ui.disable() 包裹构造直拍；
// 动画收敛——位移边沿触发动画 run() 跑到收敛（combo pill 同型）。多快照
// RENDER_LOCK 串行家规照抄。
// ---------------------------------------------------------------------------

fn snap(mut harness: egui_kittest::Harness<'static, ToggleState>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

/// 轨道中心（hover/pressed 规程用——轨道贴命中行左缘，中心 x = 行 left+20）
fn track_center(harness: &egui_kittest::Harness<'static, ToggleState>) -> egui::Pos2 {
    let rect = harness.get_by_label("示例开关").rect();
    egui::pos2(
        rect.left() + egui_fluent2::TOGGLE_SWITCH_WIDTH * 0.5,
        rect.center().y,
    )
}

/// hover 态规程：hover_at 轨道中心 → run → set_render_cursor(false)
///（指针 hover 必须在——拍 hover 底色档本身；合成光标不入图）
fn hovered(theme: egui::Theme, checked: bool) -> egui_kittest::Harness<'static, ToggleState> {
    let mut harness = build_snap(theme, checked, false);
    let center = track_center(&harness);
    harness.hover_at(center);
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// pressed 态规程（menu_item_pressed 家规）：hover_at → drag_at 同点按下
/// 不释放（无对应 drop_at）——pressed 静态换色档 + knob 17×14 拉伸档直切
fn pressed(theme: egui::Theme, checked: bool) -> egui_kittest::Harness<'static, ToggleState> {
    let harness = build_snap(theme, checked, false);
    let center = track_center(&harness);
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    harness
}

/// focused 态规程（40-acceptance：focus() 直连——指针不入场，焦点环独占图）
fn focused(theme: egui::Theme, checked: bool) -> egui_kittest::Harness<'static, ToggleState> {
    let harness = build_snap(theme, checked, false);
    harness.get_by_role(Role::Switch).focus();
    harness
}

// ---- dark 10 张 ----

#[test]
fn snapshot_dark_off_rest() {
    snap(
        build_snap(egui::Theme::Dark, false, false),
        "toggle-dark-off-rest",
    );
}

#[test]
fn snapshot_dark_off_hover() {
    snap(hovered(egui::Theme::Dark, false), "toggle-dark-off-hover");
}

#[test]
fn snapshot_dark_off_pressed() {
    snap(pressed(egui::Theme::Dark, false), "toggle-dark-off-pressed");
}

#[test]
fn snapshot_dark_on_rest() {
    snap(
        build_snap(egui::Theme::Dark, true, false),
        "toggle-dark-on-rest",
    );
}

#[test]
fn snapshot_dark_on_hover() {
    snap(hovered(egui::Theme::Dark, true), "toggle-dark-on-hover");
}

#[test]
fn snapshot_dark_on_pressed() {
    snap(pressed(egui::Theme::Dark, true), "toggle-dark-on-pressed");
}

#[test]
fn snapshot_dark_off_focused() {
    snap(focused(egui::Theme::Dark, false), "toggle-dark-off-focused");
}

#[test]
fn snapshot_dark_on_focused() {
    snap(focused(egui::Theme::Dark, true), "toggle-dark-on-focused");
}

#[test]
fn snapshot_dark_disabled_on() {
    snap(
        build_snap(egui::Theme::Dark, true, true),
        "toggle-dark-disabled-on",
    );
}

#[test]
fn snapshot_dark_disabled_off() {
    snap(
        build_snap(egui::Theme::Dark, false, true),
        "toggle-dark-disabled-off",
    );
}

// ---- light 3 张 ----

#[test]
fn snapshot_light_off_rest() {
    snap(
        build_snap(egui::Theme::Light, false, false),
        "toggle-light-off-rest",
    );
}

#[test]
fn snapshot_light_off_hover() {
    snap(hovered(egui::Theme::Light, false), "toggle-light-off-hover");
}

#[test]
fn snapshot_light_on_rest() {
    snap(
        build_snap(egui::Theme::Light, true, false),
        "toggle-light-on-rest",
    );
}
