//! text_edit 行为断言 + 状态快照矩阵（迭代规格 .temp/changes/2026-11-17-text-box/）。
//!
//! 断言四条（40-acceptance #1–#4）：框高 32 + 键入改状态 + 清除按钮生命周期
//! （案 B 点击分流，焦点恒留框内）+ disabled 不可编辑；快照矩阵 12 张
//! （dark×8 + light×4，40-acceptance #5）。
//!
//! 确定性来源与 check_box.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死 pixels_per_point 与主题），另加
//! `text_cursor.blink = false`：光标闪烁相位不进快照。

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——快照渲染经此锁全局串行；断言测试不渲染、
/// 不受影响。cargo 对不同 test 二进制本就顺序执行，锁只需管住本文件内并发。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 钉死 helper：单框带 hint，state 即文本内容。
/// 查询通道（r1-C1 实锤）：TextEdit 的 AccessKit 节点无 label（egui 只写
/// value 与 placeholder）——一律 role/value 通道；「清除」是自设 labeled
/// 节点，label 通道可用。
fn build(state: String) -> egui_kittest::Harness<'static, String> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 96.0))
        // blink=false：显式钉死光标相位，快照确定性不依赖 kittest 默认行为
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            // egui 0.37 无 Context::style_mut，双主题同改走 all_styles_mut
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            |ui, text: &mut String| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::text_edit_with_hint(ui, text, "占位文本");
                });
            },
            state,
        )
}

/// disabled 同构 helper：add_enabled_ui(false) 包裹渲染。
fn build_disabled(state: String) -> egui_kittest::Harness<'static, String> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 96.0))
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            // egui 0.37 无 Context::style_mut，双主题同改走 all_styles_mut
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            |ui, text: &mut String| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        egui_fluent2::text_edit_with_hint(ui, text, "占位文本");
                    });
                });
            },
            state,
        )
}

#[test]
fn box_height_is_32() {
    let harness = build(String::new());
    let rect = harness.get_by_role(Role::TextInput).rect();
    assert_eq!(rect.height(), 32.0, "框高 = TEXT_BOX_HEIGHT");
}

#[test]
fn typing_edits_state() {
    let mut harness = build(String::new());
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run();
    harness.get_by_role(Role::TextInput).type_text("ab");
    harness.run();
    assert_eq!(*harness.state(), "ab", "键入透传 egui 输入管线");
}

#[test]
fn clear_button_lifecycle() {
    let mut harness = build(String::from("草稿"));
    harness.get_by_role(Role::TextInput).click(); // 聚焦（非空）
    harness.run();
    harness.run(); // 补一帧显式收敛可见性（settle 通常自会越过滞后帧，兜底）
    assert!(
        harness.query_by_label("清除").is_some(),
        "聚焦+非空时按钮节点可见"
    );
    // 案 B：按钮区点击命中 TextEdit 自身（hover 子节点只报位），分流清空
    harness.get_by_label("清除").click();
    harness.run();
    harness.run(); // 清空后的状态帧（r2-N1：清空后补一帧）
    assert_eq!(*harness.state(), "", "点击按钮区经分流清空文本");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "焦点留在框内（案 B：无 surrender；is_focused 实锤 node.rs:199）"
    );
    assert!(
        harness.query_by_label("清除").is_none(),
        "清空后按钮节点消失（条件=非空）"
    );
    // 失焦分支（40-acceptance #3）：框外点击 → SurrenderFocusOn::Clicks → 按钮消失。
    // Harness 无 click_at（实锤）——框外点击 = hover_at + drag_at + drop_at 组合
    harness.get_by_role(Role::TextInput).type_text("再填");
    harness.run();
    harness.run(); // 补一帧显式收敛可见性（兜底）
    assert!(
        harness.query_by_label("清除").is_some(),
        "失焦前按钮应随非空+聚焦再现（防空转假绿，r3-N8）"
    );
    harness.hover_at(egui::pos2(160.0, 88.0)); // 320×96 窗口底部空白（框外）
    harness.drag_at(egui::pos2(160.0, 88.0)); // press
    harness.drop_at(egui::pos2(160.0, 88.0)); // release → 点击语义 → 失焦
    harness.run();
    harness.run(); // 补一帧显式收敛失焦态（兜底）
    assert!(
        harness.query_by_label("清除").is_none(),
        "失焦后按钮节点消失（条件=聚焦）"
    );
}

#[test]
fn disabled_rejects_input() {
    let mut harness = build_disabled(String::from("旧值"));
    harness.get_by_role(Role::TextInput).click();
    harness.get_by_role(Role::TextInput).type_text("ab");
    harness.run();
    assert_eq!(*harness.state(), "旧值", "disabled 下输入不生效");
}

// ---------------------------------------------------------------------------
// 分流 gate 守卫（10-ui 清除按钮表：未聚焦框的按钮区点击只落光标）与正向对照。
//
// kittest `Node::click()` 是 hover+press+release 三事件逐帧处理，press 与
// release 隔帧——恰是真实点击的帧形态，也是旧 gate（帧首聚焦预查）挡不住的
// 注入路径：授焦发生在按下帧，释放帧帧首预查已见聚焦。
// ---------------------------------------------------------------------------

/// 按钮区中心（框右缘内缩 4 + 宽 30 的中点；规格值与实现常量同源）
fn button_zone_center(rect: egui::Rect) -> egui::Pos2 {
    egui::pos2(rect.right() - 4.0 - 15.0, rect.center().y)
}

#[test]
fn first_click_on_button_zone_of_unfocused_box_only_places_caret() {
    let mut harness = build(String::from("草稿"));
    harness.run(); // settle：未聚焦、非空
    let zone = button_zone_center(harness.get_by_role(Role::TextInput).rect());
    harness.hover_at(zone);
    harness.drag_at(zone); // press
    harness.run(); // 授焦帧（focus 在按下帧内落定；settle 期间按钮会先出现）
    harness.drop_at(zone); // release（点击帧）
    harness.run();
    harness.run();
    assert_eq!(
        *harness.state(),
        "草稿",
        "未聚焦首点按钮区只落光标，不清文本"
    );
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "首点仍应授焦"
    );
}

#[test]
fn focused_box_button_zone_click_clears() {
    let mut harness = build(String::from("草稿"));
    harness.get_by_role(Role::TextInput).click(); // 框中心聚焦（按钮随后可见）
    harness.run();
    harness.run(); // 收敛可见性
    assert!(
        harness.query_by_label("清除").is_some(),
        "聚焦后按钮应可见（防空转假绿）"
    );
    let zone = button_zone_center(harness.get_by_role(Role::TextInput).rect());
    harness.hover_at(zone);
    harness.drag_at(zone); // press（手势开始时按钮已在）
    harness.run();
    harness.drop_at(zone); // release（点击帧）
    harness.run();
    harness.run();
    assert_eq!(*harness.state(), "", "聚焦后按钮区隔帧点击清空（防修过头）");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "焦点恒留框内（案 B）"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #5）：dark × 8 态 + light × 4 态，共 12 张。
//
// - hover：指针入场（框中心——不在清除按钮 30px 区内，不叠按钮 hover 底）
// - focus：Tab 聚焦唯一交互控件（指针不入场，避免叠 hover）
// - focus-选中：键入 "ab" 后 press→移动→release 拖选全文本（r3-N3 帧序：
//   press 与 release 之间必须有移动帧，缺则选区停在起点）
// - disabled：`add_enabled_ui(false)` 包裹渲染
// ---------------------------------------------------------------------------

fn build_snap(
    theme: egui::Theme,
    state: String,
    disabled: bool,
) -> egui_kittest::Harness<'static, String> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            // egui 0.37 无 Context::style_mut，双主题同改走 all_styles_mut
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, text: &mut String| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::text_edit_with_hint(ui, text, "占位文本");
                    });
                });
            },
            state,
        )
}

fn snap(mut harness: egui_kittest::Harness<'static, String>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

fn hovered(text: &str) -> egui_kittest::Harness<'static, String> {
    let harness = build_snap(egui::Theme::Dark, String::from(text), false);
    harness.get_by_role(Role::TextInput).hover();
    harness
}

fn focused(theme: egui::Theme, text: &str) -> egui_kittest::Harness<'static, String> {
    let harness = build_snap(theme, String::from(text), false);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness
}

fn focused_selected() -> egui_kittest::Harness<'static, String> {
    let mut harness = build_snap(egui::Theme::Dark, String::new(), false);
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run();
    harness.get_by_role(Role::TextInput).type_text("ab");
    harness.run();
    // 拖选全文本：press → 移动帧 → release（每事件一帧，帧序见上注）
    let rect = harness.get_by_role(Role::TextInput).rect();
    let start = egui::pos2(rect.left() + 12.0, rect.center().y);
    let end = egui::pos2(rect.left() + 26.0, rect.center().y);
    harness.hover_at(start);
    harness.drag_at(start); // press
    harness.hover_at(end); // 移动帧：拖选扩展只在此类帧发生
    harness.drop_at(end); // release
    harness
}

// ---- dark 全 8 态 ----

#[test]
fn snapshot_dark_rest_empty() {
    snap(
        build_snap(egui::Theme::Dark, String::new(), false),
        "text-edit-dark-rest-empty",
    );
}

#[test]
fn snapshot_dark_rest_typed() {
    snap(
        build_snap(egui::Theme::Dark, String::from("草稿"), false),
        "text-edit-dark-rest-typed",
    );
}

#[test]
fn snapshot_dark_hover() {
    snap(hovered("草稿"), "text-edit-dark-hover");
}

#[test]
fn snapshot_dark_focus_empty() {
    snap(focused(egui::Theme::Dark, ""), "text-edit-dark-focus-empty");
}

#[test]
fn snapshot_dark_focus_typed() {
    snap(
        focused(egui::Theme::Dark, "草稿"),
        "text-edit-dark-focus-typed",
    );
}

#[test]
fn snapshot_dark_focus_selected() {
    snap(focused_selected(), "text-edit-dark-focus-selected");
}

#[test]
fn snapshot_dark_disabled_empty() {
    snap(
        build_snap(egui::Theme::Dark, String::new(), true),
        "text-edit-dark-disabled-empty",
    );
}

#[test]
fn snapshot_dark_disabled_typed() {
    snap(
        build_snap(egui::Theme::Dark, String::from("草稿"), true),
        "text-edit-dark-disabled-typed",
    );
}

// ---- light 4 态 ----

#[test]
fn snapshot_light_rest_empty() {
    snap(
        build_snap(egui::Theme::Light, String::new(), false),
        "text-edit-light-rest-empty",
    );
}

#[test]
fn snapshot_light_rest_typed() {
    snap(
        build_snap(egui::Theme::Light, String::from("草稿"), false),
        "text-edit-light-rest-typed",
    );
}

#[test]
fn snapshot_light_focus_typed() {
    snap(
        focused(egui::Theme::Light, "草稿"),
        "text-edit-light-focus-typed",
    );
}

#[test]
fn snapshot_light_disabled_typed() {
    snap(
        build_snap(egui::Theme::Light, String::from("草稿"), true),
        "text-edit-light-disabled-typed",
    );
}
