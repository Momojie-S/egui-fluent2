//! text_edit 行为断言 + 状态快照矩阵（迭代规格 .temp/changes/2026-11-17-text-box/）。
//!
//! 断言四条（40-acceptance #1–#4）：框高 32 + 键入改状态 + 清除按钮生命周期
//! （案 B 点击分流，焦点恒留框内）+ disabled 不可编辑；快照矩阵 12 张
//! （dark×8 + light×4，40-acceptance #5）。
//!
//! 确定性来源与 check_box.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死 pixels_per_point 与主题），另加
//! `text_cursor.blink = false`：光标闪烁相位不进快照。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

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
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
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

// ===========================================================================
// PasswordLineEdit（迭代㉕——text_edit 家族成员，测试落点同家族文件）
//
// 规格真源：.temp/changes/2026-11-19-badge-hyperlink-password/
// 20-hyperlink-password.md。断言面：REVEAL E052、显隐钮 34 宽几何（右
// inset 0 / 上下 4）、label「显示密码」、可见性谓词 PW-6（enabled 且聚焦
// ——空文本聚焦也有钮）、按住显/释放隐 + 释放写回契约（PW-1：预置 true
// 释放后 == false）、gate 未聚焦首点不误触。
// ===========================================================================

/// password 持态：文本 + 显隐钮持久档（调用方持权威态——PW-1）。
#[derive(Clone)]
struct PwState {
    text: String,
    reveal_visible: bool,
}

fn pw_harness(state: PwState) -> egui_kittest::Harness<'static, PwState> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .allow_missing_glyphs()
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            |ui, st: &mut PwState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::password_edit(
                        ui,
                        &mut st.text,
                        "占位文本",
                        &mut st.reveal_visible,
                    );
                });
            },
            state,
        )
}

fn pw_state(text: &str, reveal_visible: bool) -> PwState {
    PwState {
        text: String::from(text),
        reveal_visible,
    }
}

/// 显隐钮区中心（框右缘内缩 0 + 宽 34 的中点——官方 MinWidth 34 / 右 inset 0）
fn reveal_zone_center(rect: egui::Rect) -> egui::Pos2 {
    egui::pos2(rect.right() - 17.0, rect.center().y)
}

#[test]
fn reveal_icon_code_matches_official() {
    assert_eq!(
        egui_fluent2::icon::REVEAL,
        '\u{E052}',
        "官方 RevealButton Text=&#xE052;（RedEye）直译"
    );
}

#[test]
fn reveal_button_geometry_34_wide_at_right_edge() {
    let mut harness = pw_harness(pw_state("密码123", false));
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦（PW-6：有钮）
    harness.run();
    harness.run(); // 收敛可见性
    let node = harness.get_by_label("显示密码");
    let frame = harness.get_by_role(Role::PasswordInput).rect();
    let zone = node.rect();
    assert_eq!(
        zone.width(),
        34.0,
        "按钮区 34 宽（官方 MinWidth，≠clear 的 30）"
    );
    assert_eq!(zone.height(), 24.0, "上下 inset 4（框高 32 − 4×2）");
    assert_eq!(
        zone.right(),
        frame.right(),
        "右 inset 0（官方负 margin 无载体收敛）"
    );
    assert_eq!(zone.top(), frame.top() + 4.0, "上 inset 4");
}

/// a11y 角色随掩码态翻转（egui `password()` 旗标直译——掩码档 PasswordInput、
/// 明文档 TextInput；官方 peer 恒 Edit+IsPassword，本库偏离随组件页坑注）。
fn pw_role(reveal_visible: bool) -> Role {
    if reveal_visible {
        Role::TextInput
    } else {
        Role::PasswordInput
    }
}

#[test]
fn reveal_button_visibility_predicate() {
    // PW-6：enabled 且聚焦，与文本内容无关
    let mut harness = pw_harness(pw_state("", false));
    harness.run();
    assert!(
        harness.query_by_label("显示密码").is_none(),
        "未聚焦无钮（空文本同样无）"
    );
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦空文本框
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("显示密码").is_some(),
        "空文本聚焦仍有钮（PW-6 与内容无关——清除钮谓词不套用）"
    );
    // 失焦 → 钮消失
    harness.hover_at(egui::pos2(160.0, 88.0));
    harness.drag_at(egui::pos2(160.0, 88.0));
    harness.drop_at(egui::pos2(160.0, 88.0));
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("显示密码").is_none(),
        "失焦后钮消失（谓词=聚焦）"
    );
}

#[test]
fn hold_reveals_release_rewrites_false() {
    // PW-1 释放写回契约（🔁 定稿）：预置 true 持久档，按住释放后 == false
    let mut harness = pw_harness(pw_state("密码123", true));
    harness.get_by_role(pw_role(true)).click(); // 聚焦（明文档 → TextInput）
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("显示密码").is_some(),
        "聚焦后钮应可见（防空转假绿）"
    );
    let zone = reveal_zone_center(harness.get_by_role(pw_role(true)).rect());
    harness.hover_at(zone);
    harness.drag_at(zone); // 按住（明文——临时档）
    harness.run();
    harness.run(); // 按住帧：掩码解除（1 帧预读收敛）
    assert!(
        harness.state().reveal_visible,
        "按住期间不写回（临时覆盖——PW-1 状态矩阵）"
    );
    harness.drop_at(zone); // 释放
    harness.run();
    harness.run();
    assert!(
        !harness.state().reveal_visible,
        "释放强制写回 false（官方释放复位 unchecked 直译——契约级）"
    );
}

#[test]
fn plain_text_and_masked_frames_differ() {
    // 按住显明文的层1锚：同文本掩码帧 vs 按住帧像素差分（掩码=圆点、
    // 明文=字形——文本区像素必有差异）
    let masked = {
        let mut h = pw_harness(pw_state("密码123", false));
        h.get_by_role(Role::PasswordInput).click();
        h.run();
        h.run();
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        h.render().unwrap()
    };
    let mut held = pw_harness(pw_state("密码123", false));
    held.get_by_role(Role::PasswordInput).click();
    held.run();
    held.run();
    let zone = reveal_zone_center(held.get_by_role(Role::PasswordInput).rect());
    held.hover_at(zone);
    held.drag_at(zone);
    held.run();
    held.run();
    let img_held = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        held.render().unwrap()
    };
    // 文本区（按钮区左侧）逐像素比对：应存在差异（掩码圆点 ≠ 明文字形）
    let frame = held.get_by_role(Role::TextInput).rect();
    let mut diff = 0;
    for y in frame.top() as u32..frame.bottom() as u32 {
        for x in frame.left() as u32..(frame.right() - 34.0) as u32 {
            let a = masked.get_pixel(x, y);
            let b = img_held.get_pixel(x, y);
            if a.0 != b.0 {
                diff += 1;
            }
        }
    }
    assert!(
        diff > 0,
        "按住帧与掩码帧在文本区应有像素差异（明文 vs 圆点）"
    );
}

#[test]
fn unfocused_first_click_in_zone_keeps_state() {
    // gate 锁存：未聚焦首点按钮区不误触发写回（持久档 true 不被复位）
    let mut harness = pw_harness(pw_state("密码123", true));
    harness.run(); // settle：未聚焦
    assert!(
        harness.query_by_label("显示密码").is_none(),
        "未聚焦无钮（前提确认）"
    );
    let zone = reveal_zone_center(harness.get_by_role(pw_role(true)).rect());
    harness.hover_at(zone);
    harness.drag_at(zone); // press（授焦帧）
    harness.run();
    harness.drop_at(zone); // release（点击帧）
    harness.run();
    harness.run();
    assert!(
        harness.state().reveal_visible,
        "未聚焦首点不写回（手势开始时钮不存在——gate）"
    );
    assert_eq!(harness.state().text, "密码123", "文本不被修改");
}

#[test]
fn caret_click_outside_zone_keeps_persistent_state() {
    // 持久档只受按钮区释放写回影响：框中心点击（落光标）不复位
    let mut harness = pw_harness(pw_state("密码123", true));
    harness.get_by_role(pw_role(true)).click(); // 框中心
    harness.run();
    harness.run();
    assert!(
        harness.state().reveal_visible,
        "非按钮区点击不写回（仅按钮区释放复位——PW-1）"
    );
}

#[test]
fn slide_out_mid_hold_re_masks_persistent_false() {
    // 滑出分支·场景 A（persistent=false，r1 申报 7 联动建议）：按住期间
    // 指针移出钮区 → 次帧按住临档失效复掩码（role 翻回掩码档）。本场景
    // 专属可观察面 = 复掩码（persistent=false 下写回 false 是恒等操作，
    // 「不被 clobber」守护归场景 B——r2-N1 两场景口径）
    let mut harness = pw_harness(pw_state("密码123", false));
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦（掩码档）
    harness.run();
    harness.run();
    let zone = reveal_zone_center(harness.get_by_role(Role::PasswordInput).rect());
    harness.hover_at(zone);
    harness.drag_at(zone); // 按住（次帧起显明文 → role 翻 TextInput）
    harness.run();
    harness.run();
    assert!(
        harness.query_by_role(Role::TextInput).is_some(),
        "按住帧显明文（防空转假绿——role 翻转可观察）"
    );
    harness.hover_at(egui::pos2(80.0, 32.0)); // 按住期间滑出钮区
    harness.run();
    harness.run();
    harness.drop_at(egui::pos2(80.0, 32.0)); // 钮区外释放
    harness.run();
    harness.run();
    assert!(
        !harness.state().reveal_visible,
        "释放后旗标仍 false（本场景写回为恒等操作——「不被 clobber」\
         守护归 slide_out_mid_hold_persistent_true_not_clobbered）"
    );
    assert!(
        harness.query_by_role(Role::PasswordInput).is_some(),
        "滑出次帧复掩码（临档失效——role 翻回掩码档）"
    );
}

#[test]
fn slide_out_mid_hold_persistent_true_not_clobbered() {
    // 滑出分支·场景 B（persistent=true，r2-N1）：初值 true 的持久明文档
    // 按住中滑出 + 钮区外释放 → reveal_visible 仍为 true 不被 clobber
    // ——这才是「持久档不动」的真验证（官方 capture-to-release 会在滑出
    // 松手时写 false；本场景 A 的恒等写不可判别）。persistent=true 时
    // 显隐恒明文、无复掩码可言（两可观察面互斥于同一初值——r2-N1）
    let mut harness = pw_harness(pw_state("密码123", true));
    harness.get_by_role(pw_role(true)).click(); // 聚焦（明文档 → TextInput）
    harness.run();
    harness.run();
    let zone = reveal_zone_center(harness.get_by_role(pw_role(true)).rect());
    harness.hover_at(zone);
    harness.drag_at(zone); // 按住（明文——persistent 档与临档同为明文）
    harness.run();
    harness.run();
    harness.hover_at(egui::pos2(80.0, 32.0)); // 按住期间滑出钮区
    harness.run();
    harness.run();
    harness.drop_at(egui::pos2(80.0, 32.0)); // 钮区外释放
    harness.run();
    harness.run();
    assert!(
        harness.state().reveal_visible,
        "滑出松手持久档不被复位（官方 capture-to-release 会写 false\
         ——从严偏离的守护断言）"
    );
}

// ---- password 快照（dark 三档：掩码/明文/按住——聚焦态摆拍 PW-6；
// E052 内置字体链外字形恒替换形，判位置/命中区不判字形）----

fn pw_snap_harness(state: PwState) -> egui_kittest::Harness<'static, PwState> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .with_theme(egui::Theme::Dark)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            |ui, st: &mut PwState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::password_edit(
                        ui,
                        &mut st.text,
                        "占位文本",
                        &mut st.reveal_visible,
                    );
                });
            },
            state,
        )
}

fn pw_snap(mut harness: egui_kittest::Harness<'static, PwState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

/// 聚焦态摆拍基座：点击聚焦后指针移出框（不叠 hover）。
fn pw_focused(state: PwState) -> egui_kittest::Harness<'static, PwState> {
    let role = pw_role(state.reveal_visible);
    let mut harness = pw_snap_harness(state);
    harness.get_by_role(role).click();
    harness.hover_at(egui::pos2(160.0, 88.0)); // 指针移出（框外底部空白）
    harness.run();
    harness.run();
    harness
}

#[test]
fn snapshot_password_dark_masked_focus() {
    pw_snap(
        pw_focused(pw_state("密码123", false)),
        "password-dark-masked-focus",
    );
}

#[test]
fn snapshot_password_dark_plain_focus() {
    pw_snap(
        pw_focused(pw_state("密码123", true)),
        "password-dark-plain-focus",
    );
}

#[test]
fn snapshot_password_dark_pressed_hold() {
    let mut harness = pw_focused(pw_state("密码123", false));
    let zone = reveal_zone_center(harness.get_by_role(Role::PasswordInput).rect());
    harness.hover_at(zone);
    harness.drag_at(zone); // 按住不释放
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.set_render_cursor(false);
        harness.run();
        harness.snapshot("password-dark-pressed-hold");
    }
}

// ===========================================================================
// SearchLineEdit（迭代㉗——text_edit 家族成员，测试落点同家族文件）
//
// 规格真源：.temp/changes/2026-11-20-search-line-edit/10-search-line-edit.md。
// 断言面（测试面「断言」组）：SEARCH E721、搜索钮 34 宽右 inset 4 几何、
// label「搜索」+ 恒显、清除钮新锚点（右缘=搜索视觉左缘 right−38）、双 zone
// 半开区间分流（搜索 [right−38, right] / 清除 [right−72, right−38)——x 判定
// 全高、边界归搜索）、信号面互斥（strip 空判定、空文本搜索不清文本）、清除
// 钮现役 gate 锁存不动、非聚焦首点提交且照常授焦（v3 翻案）、disabled 不发、
// hint placeholder 通道。让位直断（search_inner_margin right==44/74）归
// text_edit.rs 内部 #[cfg(test)] 单元测试（helper 外部不可见——设计通道）。
//
// 瞬态信号帧序纪律（kittest step 实证：事件队列**逐事件一帧**）——
// `.click()` 排入 hover+press+release 三事件，`step()` 跑三帧、收尾帧恰为
// release 点击帧（信号断言读它正合适）；`run()` 跑到收敛会多跑帧把瞬态
// 覆写回 false，信号断言禁 run()。注意 `drop_at` 会额外入队 PointerGone
// （step 收尾帧落在无点击帧）——任意坐标的瞬态点击一律走 click_at。
// ===========================================================================

/// search 持态：文本 + 瞬态信号面（每帧覆写——断言只读点击帧的值）
#[derive(Clone, Default)]
struct SearchState {
    text: String,
    last_search: bool,
    last_cleared: bool,
    /// `SearchLineEditResponse::response.changed()` 透传面（清除分流
    /// mark_changed 通道——response 字段是本体 TextEdit Response 逐字）
    last_changed: bool,
}

fn search_harness(state: SearchState) -> egui_kittest::Harness<'static, SearchState> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .allow_missing_glyphs()
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            |ui, st: &mut SearchState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let r = egui_fluent2::search_line_edit(ui, &mut st.text, "搜索…");
                    st.last_search = r.search;
                    st.last_cleared = r.cleared;
                    st.last_changed = r.response.changed();
                });
            },
            state,
        )
}

/// disabled 同构 helper：add_enabled_ui(false) 包裹渲染（disabled 态搜索钮
/// 恒显不吃 enabled——信号不发断言载体）
fn search_harness_disabled(state: SearchState) -> egui_kittest::Harness<'static, SearchState> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .allow_missing_glyphs()
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            |ui, st: &mut SearchState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        let r = egui_fluent2::search_line_edit(ui, &mut st.text, "搜索…");
                        st.last_search = r.search;
                        st.last_cleared = r.cleared;
                        st.last_changed = r.response.changed();
                    });
                });
            },
            state,
        )
}

fn search_state(text: &str) -> SearchState {
    SearchState {
        text: String::from(text),
        ..SearchState::default()
    }
}

/// 搜索钮区中心（框右缘内缩 4 + 宽 34 的中点——官方 QueryButton MinWidth 34）
fn search_zone_center(rect: egui::Rect) -> egui::Pos2 {
    egui::pos2(rect.right() - 4.0 - 17.0, rect.center().y)
}

/// 清除钮区中心（搜索变体锚：右缘 = 搜索视觉左缘、宽 30 → 中点 = right−4−34−15）
fn search_clear_zone_center(rect: egui::Rect) -> egui::Pos2 {
    egui::pos2(rect.right() - 4.0 - 34.0 - 15.0, rect.center().y)
}

/// 任意坐标裸点击（hover+press+release 三事件逐帧入队，`step()` 三帧收尾
/// 恰为 release 点击帧——瞬态信号读取帧；`Node::click()` 同构成分但只打
/// 节点中心，zone 边界/条带点击需要本 helper）
fn click_at(harness: &mut egui_kittest::Harness<'static, SearchState>, pos: egui::Pos2) {
    harness.event(egui::Event::PointerMoved(pos));
    harness.event(egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    harness.event(egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    harness.step();
}

#[test]
fn search_icon_code_matches_official() {
    assert_eq!(
        egui_fluent2::icon::SEARCH,
        '\u{E721}',
        "官方 QueryButton Search 字形 U+E721（Segoe Fluent Icons 码位，在役核实）"
    );
}

#[test]
fn search_button_geometry_34_wide_right_inset_4() {
    let mut harness = search_harness(search_state(""));
    harness.run();
    let frame = harness.get_by_role(Role::TextInput).rect();
    let zone = harness.get_by_label("搜索").rect();
    assert_eq!(
        zone.width(),
        34.0,
        "视觉宽 34（SEARCH_BUTTON_WIDTH = 官方 QueryButton MinWidth）"
    );
    assert_eq!(
        zone.height(),
        24.0,
        "上下 inset 4（CLEAR_BUTTON_INSET_Y 隐含——框高 32 − 4×2）"
    );
    assert_eq!(
        zone.right(),
        frame.right() - 4.0,
        "右缘缩 4（清除钮 inset 同构）"
    );
    assert_eq!(zone.top(), frame.top() + 4.0, "上 inset 4");
}

#[test]
fn search_button_always_present_labeled() {
    // 恒显（qfw 直译——官方 QueryIcon 默认 null 不显示的偏离申报）：
    // 空+未聚焦 / 非空+未聚焦 / 聚焦 三态全在档；label 通道「搜索」
    let mut harness = search_harness(search_state(""));
    harness.run();
    assert!(
        harness.query_by_label("搜索").is_some(),
        "空+未聚焦也在档（恒显）"
    );
    harness.get_by_role(Role::TextInput).click();
    harness.run();
    assert!(harness.query_by_label("搜索").is_some(), "聚焦在档");
    harness.get_by_role(Role::TextInput).type_text("草稿");
    harness.run();
    harness.hover_at(egui::pos2(160.0, 88.0)); // 失焦（框外点击语义）
    harness.drag_at(egui::pos2(160.0, 88.0));
    harness.drop_at(egui::pos2(160.0, 88.0));
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("搜索").is_some(),
        "非空+未聚焦仍在档（恒显）"
    );
    assert!(
        harness.query_by_label("清除").is_none(),
        "清除钮谓词现役不动（非空+聚焦才在）——与恒显搜索钮对照"
    );
}

#[test]
fn clear_button_anchor_at_search_left_edge_when_both_visible() {
    // 双钮并列几何（按钮节点 rect 通道——TextInput a11y 节点 rect=框外沿
    // 不可用于让位断言，坑注）：清除钮右缘 == 搜索钮视觉左缘（right−38）
    let mut harness = search_harness(search_state("草稿"));
    harness.get_by_role(Role::TextInput).click(); // 聚焦（非空→清除钮随后可见）
    harness.run();
    harness.run(); // 收敛可见性
    assert!(
        harness.query_by_label("清除").is_some(),
        "聚焦+非空清除钮在档（防空转假绿）"
    );
    let frame = harness.get_by_role(Role::TextInput).rect();
    let clear = harness.get_by_label("清除").rect();
    let search = harness.get_by_label("搜索").rect();
    assert_eq!(
        clear.width(),
        30.0,
        "清除钮宽现役不变（CLEAR_BUTTON_WIDTH）"
    );
    assert_eq!(
        clear.right(),
        search.left(),
        "清除钮右缘 == 搜索钮视觉左缘（零中缝并列锚）"
    );
    assert_eq!(
        clear.right(),
        frame.right() - 38.0,
        "锚点 = right−4−34（right−38，SL-4 视觉 rect 公式）"
    );
}

#[test]
fn search_click_with_text_emits_search_and_keeps_text() {
    // 非空点击 → search=true、cleared=false（同帧互斥正面）、文本不动
    let mut harness = search_harness(search_state(""));
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run();
    harness.get_by_role(Role::TextInput).type_text("关键词");
    harness.run();
    assert_eq!(harness.state().text, "关键词", "前提：文本在档");
    harness.get_by_label("搜索").click();
    harness.step(); // 恰一帧消费点击（瞬态信号只在点击帧为 true）
    assert!(harness.state().last_search, "search 置位（搜索钮点击通道）");
    assert!(
        !harness.state().last_cleared,
        "同帧互斥——非空点击不发 cleared"
    );
    assert_eq!(
        harness.state().text,
        "关键词",
        "文本不动（信号无载荷、清空仅清除钮通道）"
    );
}

#[test]
fn search_click_with_empty_or_blank_text_emits_cleared_and_keeps_text() {
    // 空文本（含纯空白 strip 判定）→ cleared=true、search=false、文本不清
    let mut harness = search_harness(search_state(""));
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run();
    harness.get_by_label("搜索").click();
    harness.step();
    assert!(
        harness.state().last_cleared,
        "空文本点击发 cleared（qfw clearSignal 通道）"
    );
    assert!(!harness.state().last_search, "同帧互斥——空点击不发 search");
    assert_eq!(
        harness.state().text,
        "",
        "空文本搜索不清文本（qfw search() 只发信号）"
    );
    // 纯空白：strip 后空 → 同 cleared 通道
    harness.get_by_role(Role::TextInput).type_text("   ");
    harness.run();
    harness.run();
    assert_eq!(harness.state().text, "   ", "前提：空白文本在档");
    harness.get_by_label("搜索").click();
    harness.step();
    assert!(
        harness.state().last_cleared,
        "纯空白经 strip 判定空 → cleared"
    );
    assert!(!harness.state().last_search);
    assert_eq!(harness.state().text, "   ", "空白文本同样不清");
}

#[test]
fn clear_click_emits_cleared_and_clears_text_with_changed_signal() {
    // 清除钮点击 → 文本清空 + cleared=true + response.changed() 透传
    // （现役 mark_changed 通道不动，cleared 是叠加的独立请求面）
    let mut harness = search_harness(search_state("草稿"));
    harness.get_by_role(Role::TextInput).click(); // 聚焦（非空→清除钮随后可见）
    harness.run();
    harness.run(); // 收敛可见性
    assert!(
        harness.query_by_label("清除").is_some(),
        "前提：清除钮在档（防空转假绿）"
    );
    harness.get_by_label("清除").click();
    harness.step();
    assert!(harness.state().last_cleared, "cleared 置位（清除钮通道）");
    assert!(!harness.state().last_search, "同帧互斥——清除不发 search");
    assert_eq!(harness.state().text, "", "文本清空（现役分流通道）");
    assert!(
        harness.state().last_changed,
        "response.changed() 透传（mark_changed 兑现——信号面独立性对照）"
    );
}

#[test]
fn zone_boundary_routes_to_search() {
    // 半开区间边界：x == right−38 归搜索带（清除带右端开——零重叠互斥）
    let mut harness = search_harness(search_state("草稿"));
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run();
    harness.run();
    let frame = harness.get_by_role(Role::TextInput).rect();
    let boundary = egui::pos2(frame.right() - 38.0, frame.center().y);
    click_at(&mut harness, boundary); // hover/press/release 三帧，收尾=点击帧
    assert!(harness.state().last_search, "边界 x=right−38 归搜索带");
    assert!(!harness.state().last_cleared, "清除带右端开——边界不漏清除");
    assert_eq!(harness.state().text, "草稿", "搜索不清文本");
}

#[test]
fn zone_routing_is_full_height() {
    // x 判定全高生效：搜索带内框顶 4px 条带（视觉 rect 外）点击仍归搜索
    //（口径变更申报：现役清除钮判定 y 有界 inset 4，本件扩为全高）
    let mut harness = search_harness(search_state("草稿"));
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run();
    harness.run();
    let frame = harness.get_by_role(Role::TextInput).rect();
    let top_strip = egui::pos2(frame.right() - 4.0 - 17.0, frame.top() + 2.0);
    click_at(&mut harness, top_strip);
    assert!(
        harness.state().last_search,
        "框顶条带按 x 归搜索带（y 全高判定）"
    );
    assert!(!harness.state().last_cleared);
    assert_eq!(harness.state().text, "草稿");
}

#[test]
fn first_click_on_search_zone_of_unfocused_box_submits_and_focuses() {
    // 非聚焦首点（v3 翻案）：搜索钮恒显无锁存——提交且照常授焦
    //（egui builder press 帧必然授焦是机制实况；载体偏差坑注：qfw 独立
    // 控件点击不夺焦 vs 本库案 B 同一 TextEdit 载体照常授焦）
    let mut harness = search_harness(search_state("草稿"));
    harness.run(); // settle：未聚焦、非空
    assert!(
        harness.query_by_label("清除").is_none(),
        "前提：未聚焦无清除钮"
    );
    // 节点中心点击（.click()+step 收尾=release 点击帧）
    harness.get_by_label("搜索").click();
    harness.step();
    assert!(harness.state().last_search, "首点提交（恒显无 gate）");
    assert!(!harness.state().last_cleared);
    assert_eq!(harness.state().text, "草稿", "文本不动");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "照常授焦（案 B 载体实况——press 帧授焦不显式夺焦）"
    );
}

#[test]
fn first_click_on_clear_zone_of_unfocused_box_does_not_clear() {
    // 清除钮 gate 锁存现役不动（SL-8 红线）：未聚焦首点清除带点击只落光标
    //（不 clear、不发 cleared、不误触 search）
    let mut harness = search_harness(search_state("草稿"));
    harness.run(); // settle：未聚焦
    let zone = search_clear_zone_center(harness.get_by_role(Role::TextInput).rect());
    click_at(&mut harness, zone); // hover/press（授焦帧）/release（点击帧）
    assert!(
        !harness.state().last_cleared,
        "gate 挡下——手势开始时清除钮不存在（锁存语义）"
    );
    assert!(!harness.state().last_search);
    assert_eq!(harness.state().text, "草稿", "未聚焦首点不清文本");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "首点授焦照常"
    );
}

#[test]
fn disabled_search_click_emits_nothing() {
    // disabled 态：搜索钮恒显、不响应点击（search/cleared 均不发）
    let mut harness = search_harness_disabled(search_state("旧值"));
    harness.run();
    assert!(
        harness.query_by_label("搜索").is_some(),
        "disabled 下搜索钮节点仍在（恒显——字形 text_muted 换色）"
    );
    harness.get_by_label("搜索").click();
    harness.step();
    assert!(!harness.state().last_search, "disabled 不发 search");
    assert!(!harness.state().last_cleared, "disabled 不发 cleared");
    assert_eq!(harness.state().text, "旧值", "文本不动");
    // 清除带同验（disabled 下清除钮不可见，zone 点击也不得漏信号）
    let zone = search_clear_zone_center(harness.get_by_role(Role::TextInput).rect());
    click_at(&mut harness, zone);
    assert!(
        !harness.state().last_cleared,
        "disabled 清除带点击不漏 cleared"
    );
    assert_eq!(harness.state().text, "旧值");
}

#[test]
fn search_hint_via_placeholder_channel() {
    // hint 占位渲染（placeholder 通道——TextEdit a11y 节点无 label，
    // 迭代⑨ r1-C1 口径同源）
    let mut harness = search_harness(search_state(""));
    harness.run();
    let node = harness.get_by_role(Role::TextInput);
    assert_eq!(
        node.accesskit_node().placeholder().map(|p| p.to_string()),
        Some("搜索…".to_string()),
        "空框 hint 经 placeholder 通道在档"
    );
    harness.get_by_role(Role::TextInput).click();
    harness.run();
    harness.get_by_role(Role::TextInput).type_text("x");
    harness.run();
    let node = harness.get_by_role(Role::TextInput);
    assert!(
        node.accesskit_node().placeholder().is_none(),
        "键入后 hint 消失（placeholder 通道清空）"
    );
}

// ---- search 快照（dark 三档：rest-空 hint / 聚焦+文本双钮并列 / 搜索钮
// hover——E721 内置字体链外字形恒替换形，判位置/命中区不判字形）----

fn search_snap_harness(state: SearchState) -> egui_kittest::Harness<'static, SearchState> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .with_theme(egui::Theme::Dark)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            |ui, st: &mut SearchState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::search_line_edit(ui, &mut st.text, "搜索…");
                });
            },
            state,
        )
}

fn search_snap(mut harness: egui_kittest::Harness<'static, SearchState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

#[test]
fn snapshot_search_dark_rest_empty() {
    search_snap(
        search_snap_harness(search_state("")),
        "search-dark-rest-empty",
    );
}

#[test]
fn snapshot_search_dark_focus_typed() {
    // 聚焦+非空：清除+搜索双钮并列摆拍（聚焦点击后指针移出框不叠 hover）
    let mut harness = search_snap_harness(search_state("关键词"));
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.hover_at(egui::pos2(160.0, 88.0)); // 指针移出（框外底部空白）
    harness.run();
    harness.run();
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.set_render_cursor(false);
        harness.run();
        harness.snapshot("search-dark-focus-typed");
    }
}

#[test]
fn snapshot_search_dark_search_hover() {
    // 搜索钮 hover 档：hover_bg 底可辨（SL-6 镜像清除钮档）
    let mut harness = search_snap_harness(search_state("关键词"));
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run();
    harness.run();
    let zone = search_zone_center(harness.get_by_role(Role::TextInput).rect());
    harness.hover_at(zone);
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.set_render_cursor(false);
        harness.run();
        harness.snapshot("search-dark-search-hover");
    }
}
