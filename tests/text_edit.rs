//! text_edit 行为断言 + 状态快照矩阵（迭代规格 .temp/changes/2026-11-17-text-box/）。
//!
//! 断言四条（40-acceptance #1–#4）：框高 32 + 键入改状态 + 清除按钮生命周期
//! （案 B 点击分流，焦点恒留框内）+ disabled 不可编辑；快照矩阵 12 张
//! （dark×8 + light×4，40-acceptance #5）。
//!
//! 迭代㊼ 按钮显示门槛（.temp/changes/2026-12-13-text-edit-affix/，断言在
//! 文末「按钮显示门槛」一节）：清除钮 / 密码显隐钮 / 搜索清除钮的宽度门槛
//! （框宽严格大于 5 倍字号才显示）+ 密码显隐钮的内容条件（本次聚焦期间由
//! 输入造成的从空变非空才出钮）。密码段依赖钮在档的摆拍改走键入路径。
//!
//! 确定性来源与 check_box.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死 pixels_per_point 与主题），另加
//! `text_cursor.blink = false`：光标闪烁相位不进快照。
mod common;

use std::cell::Cell;
use std::rc::Rc;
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
// 20-hyperlink-password.md；显隐钮可见性自迭代㊼ 起收口官方（规格
// .temp/changes/2026-12-13-text-edit-affix/10-ui.md §3.4–§3.5）。断言面：
// REVEAL E052、显隐钮 34 宽几何（右 inset 0 / 上下 4）、label「显示密码」、
// 可见性谓词（可编辑 + 本次聚焦期间由输入造成的从空变非空 + 聚焦 + 框宽
// 大于 5 倍字号——空文本聚焦无钮，预填后聚焦也无钮）、按住显/释放隐 +
// 释放写回契约（PW-1：预置 true 释放后 == false）、gate 未聚焦首点不误触。
// 依赖钮在档的摆拍一律从空框起步、键入内容后再操作（预填后聚焦拍不到钮）。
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
    // 摆拍走键入路径（内容条件收口后预填聚焦不出钮）；几何断言的值不动
    let mut harness = pw_harness(pw_state("", false));
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦
    harness.run();
    harness.run(); // 收敛可见性
    harness
        .get_by_role(Role::PasswordInput)
        .type_text("密码123");
    harness.run();
    harness.run(); // 键入帧的下一帧起钮在档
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
    // 显隐钮可见性（迭代㊼ 收口官方）：未聚焦无钮 / 空框聚焦无钮 / 键入后
    // 有钮 / 失焦消失——本次聚焦期间由输入造成的从空变非空才出钮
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
        harness.query_by_label("显示密码").is_none(),
        "空文本聚焦无钮（内容条件——键入才出钮）"
    );
    harness.get_by_role(Role::PasswordInput).type_text("a");
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("显示密码").is_some(),
        "键入后有钮（从空变非空由输入造成）"
    );
    // 失焦 → 钮消失
    harness.hover_at(egui::pos2(160.0, 88.0));
    harness.drag_at(egui::pos2(160.0, 88.0));
    harness.drop_at(egui::pos2(160.0, 88.0));
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("显示密码").is_none(),
        "失焦后钮消失（谓词含聚焦）"
    );
}

#[test]
fn hold_reveals_release_rewrites_false() {
    // PW-1 释放写回契约（🔁 定稿）：预置 true 持久档，按住释放后 == false
    // （摆拍走键入路径：空框聚焦 → 键入「密码123」，显隐钮才在档）
    let mut harness = pw_harness(pw_state("", true));
    harness.get_by_role(pw_role(true)).click(); // 聚焦（明文档 → TextInput）
    harness.run();
    harness.run();
    harness.get_by_role(pw_role(true)).type_text("密码123");
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("显示密码").is_some(),
        "键入后钮应可见（防空转假绿）"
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
    // 明文=字形——文本区像素必有差异）。摆拍走键入路径（内容条件收口后
    // 预填聚焦不出钮，按住无从谈起）
    let masked = {
        let mut h = pw_harness(pw_state("", false));
        h.get_by_role(Role::PasswordInput).click();
        h.run();
        h.run();
        h.get_by_role(Role::PasswordInput).type_text("密码123");
        h.run();
        h.run();
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        h.render().unwrap()
    };
    let mut held = pw_harness(pw_state("", false));
    held.get_by_role(Role::PasswordInput).click();
    held.run();
    held.run();
    held.get_by_role(Role::PasswordInput).type_text("密码123");
    held.run();
    held.run();
    let zone = reveal_zone_center(held.get_by_role(Role::PasswordInput).rect());
    held.hover_at(zone);
    held.drag_at(zone);
    held.run();
    held.run();
    assert!(
        held.query_by_role(Role::TextInput).is_some(),
        "按住帧显明文（防空转前提——钮不在则按住无效，角色不翻）"
    );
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
    // 摆拍走键入路径：持久明文档（初值取 true 保判别力——false 的话「不写回」
    // 成了恒等操作）+ 空框聚焦 + 键入「密码123」→ Enter 失焦 → 钮区首点
    let mut harness = pw_harness(pw_state("", true));
    harness.get_by_role(pw_role(true)).click(); // 聚焦（明文档 → TextInput）
    harness.run();
    harness.run();
    harness.get_by_role(pw_role(true)).type_text("密码123");
    harness.run();
    harness.run();
    harness.key_press(egui::Key::Enter); // 单行框回车失焦
    harness.run();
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
    // 「不被 clobber」守护归场景 B——r2-N1 两场景口径）。摆拍走键入路径
    let mut harness = pw_harness(pw_state("", false));
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦（掩码档）
    harness.run();
    harness.run();
    harness
        .get_by_role(Role::PasswordInput)
        .type_text("密码123");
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
    // 显隐恒明文、无复掩码可言（两可观察面互斥于同一初值——r2-N1）。
    // 摆拍走键入路径
    let mut harness = pw_harness(pw_state("", true));
    harness.get_by_role(pw_role(true)).click(); // 聚焦（明文档 → TextInput）
    harness.run();
    harness.run();
    harness.get_by_role(pw_role(true)).type_text("密码123");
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

// ---- password 快照（dark 五档：掩码 / 明文 / 按住（空框聚焦后键入「密码123」
// 摆拍，pw_focused）/ 预填后聚焦（无钮）/ 窄框 64 键入后（无钮）；E052 内置
// 字体链外字形恒替换形，判位置/命中区不判字形）----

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

/// 聚焦态摆拍基座：空框点击聚焦、键入 `state.text` 给的内容，再指针移出框
/// （不叠 hover）。显隐钮只在「聚焦后键入」才出现——预填后聚焦拍不到钮，
/// 所以传入的文本靠键入进框。
fn pw_focused(state: PwState) -> egui_kittest::Harness<'static, PwState> {
    let role = pw_role(state.reveal_visible);
    let typed = state.text.clone();
    let mut harness = pw_snap_harness(pw_state("", state.reveal_visible));
    harness.get_by_role(role).click();
    harness.run();
    harness.run();
    harness.get_by_role(role).type_text(&typed);
    harness.run();
    harness.run();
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

// ===========================================================================
// 按钮显示门槛（迭代㊼——text_edit 官方差距收口，测试落点同家族文件）
//
// 规格真源：.temp/changes/2026-12-13-text-edit-affix/10-ui.md §3.3–§3.5、§1.4。
// 断言的值与关键断言行逐字取自 50-plan §3 值前置块（AGENTS §4.4「值前置，
// 写法后置」——夹具函数体与驱动序列是实现期现写的）。阈值 64 / 70 / 71 写
// 字面，不引用实现常量：否则系数或比较的变异会被断言带着跑而逃逸。
//
// 两条门槛：
// - 宽度位：框宽严格大于 5 倍字号才显示按钮（默认字号 14 → 阈值 70；恰等
//   阈值判为没有空间）。单行清除钮 / 密码显隐钮 / 搜索清除钮三件共用；
//   搜索钮恒显不受影响
// - 内容位（仅密码显隐钮）：本次聚焦期间发生过**由输入造成的**「从空变为
//   非空」且现在非空。空框聚焦无钮、预填后聚焦无钮、聚焦后在非空内容上
//   续键无钮、失焦后重新聚焦无钮；聚焦期间调用方在两帧之间改写文本不算
//   输入——含改写与键入同帧，空判读的是调用开始时的文本
//
// 条目分组（40-acceptance §一；每组抓什么）：
// - W1 / W3 / W5 + C1–C4 + 上文 reveal_button_visibility_predicate：门槛没做
//   时红——宽度位没接进三个谓词、内容位没做
// - W2 / W4 / W6：防修过头锚——框宽 71 时钮在档；比较写成大于等于、系数
//   抄错、宽度位恒假都会让它们红
// - W7（t-all-r1-M2 回修补张）：字号基准锚——正文档字号改成 20 时阈值跟着
//   变成 100；把实现里的字号读法钉死成常量 14.0（或别的档）时红
// - C5：顺序锚——同一帧里既获得焦点又有输入时先清零后置位；两个写点顺序
//   颠倒时红
// - 快照 3 张：预填聚焦（无钮）/ 密码 64 宽键入后（无钮）/ 单行 64 宽聚焦
//   有字（无清除钮）
//
// 夹具前提（40-acceptance §0）：
// - 三个宽度夹具都**不关无名检查**。单行走「`text_edit_with_hint` + 固定宽
//   窄子界面」：框宽随可用宽收缩、等于子界面宽（设计期探针实测子界面宽
//   62–80 时逐个相等）。不走 `text_edit_with_width`——那个入口没有占位
//   文本参数，节点恒无名，预置文本也无名，会撞 kittest 的无名控件检查。
//   密码与搜索走宽度变体、带占位文本
// - 边界宽度只用整数：egui 把文本框宽度取整到整像素，小数边界在集成层
//   测不出（69.99 / 70.01 只出现在模块内单测的纯函数里）
// - 驱动协议（现役家族手法）：聚焦 / 键入 / 失焦 / 调用方帧间改写之后
//   `run()` 两次；同帧摆拍与中键粘贴只 `run()` 一次——带输入事件的帧里
//   egui 请求零延迟重绘，每次请求产出两帧收尾，`run()` 到重绘延迟非零才
//   停；钮在事件帧的下一帧挂节点，一次 `run()` 已越过它
// - 「查无节点」一律 `query_by_label(..).is_none()`——`get_by_label` 查无
//   即 panic，是假红
// - 断言只在 `run()` 收敛后读节点：`step()` 取走队列里全部事件、逐事件各跑
//   一帧，`key_press` 一次入队按下与抬起两个事件
// ===========================================================================

// 宽度（只用整数——egui 把文本框宽度取整到整像素，小数边界在集成层测不出）
const GATE_OFFICIAL_MIN: f32 = 64.0; // 官方 TextControlThemeMinWidth（generic.xaml:97）
const GATE_THRESHOLD: f32 = 70.0; // 5 × 14 的派生值——写字面，不引用实现常量
const GATE_ABOVE: f32 = 71.0;
// t-all-r1-M2 回修补张：字号基准是运行时读的正文字号。正文档字号改成 20 时
// 阈值跟着变成 100（5 × 20）——同样写字面
const GATE_BODY_FONT_SIZE: f32 = 20.0;
const GATE_FONT_THRESHOLD: f32 = 100.0;
const GATE_FONT_ABOVE: f32 = 101.0;
const LABEL_CLEAR: &str = "清除";
const LABEL_REVEAL: &str = "显示密码";
const LABEL_SEARCH: &str = "搜索";

/// 返回 rect 宽的捕获 Cell（闭包不可变捕获——tests/text_edit_width.rs
/// `RectCell` 同型手法；这里只捕宽）
type WidthCell = Rc<Cell<f32>>;

/// 单行宽度夹具：`text_edit_with_hint` 放进宽 `width`、高 32 的子界面，框宽
/// 随可用宽收缩、等于子界面宽。无名检查保持开启（占位文本入口的节点有名）
fn te_narrow_harness(
    text: &str,
    width: f32,
) -> (egui_kittest::Harness<'static, String>, WidthCell) {
    te_narrow_harness_body_size(text, width, None)
}

/// [`te_narrow_harness`] 的字号变体：`body_size = Some(s)` 时把主题的正文档字号
/// （`src/style.rs` 字阶表里的 `TextStyle::Body` 槽）改成 s——宽度判定的字号基准
/// 运行时读的就是它；`None` 时与 [`te_narrow_harness`] 完全相同
fn te_narrow_harness_body_size(
    text: &str,
    width: f32,
    body_size: Option<f32>,
) -> (egui_kittest::Harness<'static, String>, WidthCell) {
    let rect_w: WidthCell = Rc::new(Cell::new(0.0));
    let sink = rect_w.clone();
    let harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .allow_missing_glyphs()
        .with_context_setup(move |ctx| {
            egui_fluent2::install_styles(ctx);
            // egui 0.37 无 Context::style_mut，双主题同改走 all_styles_mut
            ctx.all_styles_mut(|style| {
                style.visuals.text_cursor.blink = false;
                if let Some(size) = body_size {
                    style
                        .text_styles
                        .get_mut(&egui::TextStyle::Body)
                        .expect("主题字阶表里有正文档")
                        .size = size;
                }
            });
        })
        .build_ui_state(
            move |ui, text: &mut String| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 32.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let r = egui_fluent2::text_edit_with_hint(ui, text, "占位文本");
                            sink.set(r.rect.width());
                        },
                    );
                });
            },
            String::from(text),
        );
    (harness, rect_w)
}

/// 密码宽度夹具：`password_edit_with_width`，带占位文本（无名检查保持开启）
fn pw_width_harness(
    state: PwState,
    width: f32,
) -> (egui_kittest::Harness<'static, PwState>, WidthCell) {
    let rect_w: WidthCell = Rc::new(Cell::new(0.0));
    let sink = rect_w.clone();
    let harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .allow_missing_glyphs()
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            // egui 0.37 无 Context::style_mut，双主题同改走 all_styles_mut
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, st: &mut PwState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let r = egui_fluent2::password_edit_with_width(
                        ui,
                        &mut st.text,
                        "占位文本",
                        &mut st.reveal_visible,
                        width,
                    );
                    sink.set(r.rect.width());
                });
            },
            state,
        );
    (harness, rect_w)
}

/// 搜索宽度夹具：`search_line_edit_with_width`，带占位文本「搜索…」
fn search_width_harness(
    text: &str,
    width: f32,
) -> (egui_kittest::Harness<'static, String>, WidthCell) {
    let rect_w: WidthCell = Rc::new(Cell::new(0.0));
    let sink = rect_w.clone();
    let harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .allow_missing_glyphs()
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            // egui 0.37 无 Context::style_mut，双主题同改走 all_styles_mut
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, text: &mut String| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let r = egui_fluent2::search_line_edit_with_width(ui, text, "搜索…", width);
                    sink.set(r.response.rect.width());
                });
            },
            String::from(text),
        );
    (harness, rect_w)
}

/// 逐键 Backspace 删到空（上限 10 次——防呆；循环后断言确已为空，防夹具
/// 假绿）。每次按键后 `run()` 两次：`key_press` 一次入队按下与抬起两个
/// 事件，按下帧删字符，钮到下一帧才摘节点
fn backspace_until_empty(harness: &mut egui_kittest::Harness<'static, PwState>) {
    for _ in 0..10 {
        if harness.state().text.is_empty() {
            break;
        }
        harness.key_press(egui::Key::Backspace);
        harness.run();
        harness.run();
    }
    assert!(
        harness.state().text.is_empty(),
        "前提：Backspace 已删空（实测文本 {:?}）",
        harness.state().text
    );
}

// ---- W 组：宽度门槛（主红 W1 / W3 / W5 + 防修过头锚 W2 / W4 / W6 + 字号基准锚
//      W7）----

#[test]
fn width_gate_single_line_clear_button_hidden_at_64_and_70() {
    // W1 单行清除钮窄框无钮（两段：64、70；窄子界面夹具，不关无名检查）
    let (mut harness, rect_w) = te_narrow_harness("草稿", GATE_OFFICIAL_MIN);
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run();
    harness.run();
    assert_eq!(
        rect_w.get(),
        GATE_OFFICIAL_MIN,
        "前提：返回 rect 宽 == 64（子界面宽）"
    );
    assert!(
        harness.query_by_label(LABEL_CLEAR).is_none(),
        "框宽 64：聚焦且有字也无清除钮"
    );

    let (mut harness, rect_w) = te_narrow_harness("草稿", GATE_THRESHOLD);
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run();
    harness.run();
    assert_eq!(
        rect_w.get(),
        GATE_THRESHOLD,
        "前提：返回 rect 宽 == 70（子界面宽）"
    );
    assert!(
        harness.query_by_label(LABEL_CLEAR).is_none(),
        "框宽 70（恰等阈值）：无清除钮"
    );
}

#[test]
fn width_gate_single_line_clear_button_shown_at_71() {
    // W2 单行清除钮宽框有钮（防修过头）
    let (mut harness, rect_w) = te_narrow_harness("草稿", GATE_ABOVE);
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run();
    harness.run();
    assert_eq!(
        rect_w.get(),
        GATE_ABOVE,
        "前提：返回 rect 宽 == 71（子界面宽）"
    );
    assert!(
        harness.query_by_label(LABEL_CLEAR).is_some(),
        "框宽 71：有清除钮"
    );
}

#[test]
fn width_gate_threshold_follows_theme_body_font_size() {
    // W7 阈值随主题正文字号变（t-all-r1-M2 回修补张）：字号基准是运行时读的
    // 正文字号，不是写死的常量。正文档字号改成 20 → 阈值变成 100：框宽 100
    // （恰等阈值）无钮、101 有钮。把实现里的字号读法钉死成常量 14.0，这条必红
    // （变异实测：t2b/mut/expected-vs-actual.log 的补张行）
    for (width, has_button, why) in [
        (
            GATE_FONT_THRESHOLD,
            false,
            "框宽 100（恰等 5 × 20）：无清除钮",
        ),
        (GATE_FONT_ABOVE, true, "框宽 101：有清除钮"),
    ] {
        let (mut harness, rect_w) =
            te_narrow_harness_body_size("草稿", width, Some(GATE_BODY_FONT_SIZE));
        let body_size = harness
            .ctx
            .style_of(harness.ctx.theme())
            .text_styles
            .get(&egui::TextStyle::Body)
            .map(|font| font.size);
        assert_eq!(
            body_size,
            Some(GATE_BODY_FONT_SIZE),
            "前提：主题正文档字号 == 20（实测 {:?}）",
            body_size
        );
        harness.get_by_role(Role::TextInput).click(); // 聚焦
        harness.run();
        harness.run();
        assert_eq!(
            rect_w.get(),
            width,
            "前提：返回 rect 宽 == {width}（子界面宽）"
        );
        assert_eq!(
            harness.query_by_label(LABEL_CLEAR).is_some(),
            has_button,
            "{why}"
        );
    }
}

#[test]
fn width_gate_password_reveal_button_hidden_at_64_and_70() {
    // W3 密码显隐钮窄框无钮（两段：64、70；空框 → 聚焦 → 键入「a」；每段先
    // 断言 rect 宽 == 传值）
    let (mut harness, rect_w) = pw_width_harness(pw_state("", false), GATE_OFFICIAL_MIN);
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦
    harness.run();
    harness.run();
    harness.get_by_role(Role::PasswordInput).type_text("a");
    harness.run();
    harness.run();
    assert_eq!(
        rect_w.get(),
        GATE_OFFICIAL_MIN,
        "前提：返回 rect 宽 == 64（传值）"
    );
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "框宽 64：键入后也无显隐钮"
    );

    let (mut harness, rect_w) = pw_width_harness(pw_state("", false), GATE_THRESHOLD);
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦
    harness.run();
    harness.run();
    harness.get_by_role(Role::PasswordInput).type_text("a");
    harness.run();
    harness.run();
    assert_eq!(
        rect_w.get(),
        GATE_THRESHOLD,
        "前提：返回 rect 宽 == 70（传值）"
    );
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "框宽 70（恰等阈值）：键入后无显隐钮"
    );
}

#[test]
fn width_gate_password_reveal_button_shown_at_71() {
    // W4 密码显隐钮宽框有钮（防修过头）
    let (mut harness, rect_w) = pw_width_harness(pw_state("", false), GATE_ABOVE);
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦
    harness.run();
    harness.run();
    harness.get_by_role(Role::PasswordInput).type_text("a");
    harness.run();
    harness.run();
    assert_eq!(rect_w.get(), GATE_ABOVE, "前提：返回 rect 宽 == 71（传值）");
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_some(),
        "框宽 71：键入后有显隐钮"
    );
}

#[test]
fn width_gate_search_clear_button_hidden_at_70() {
    // W5 搜索清除钮窄框无钮（搜索钮恒显，不受门槛影响）
    let (mut harness, rect_w) = search_width_harness("关键词", GATE_THRESHOLD);
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run();
    harness.run();
    assert_eq!(
        rect_w.get(),
        GATE_THRESHOLD,
        "前提：返回 rect 宽 == 70（传值）"
    );
    assert!(
        harness.query_by_label(LABEL_CLEAR).is_none(),
        "框宽 70：无清除钮"
    );
    assert!(
        harness.query_by_label(LABEL_SEARCH).is_some(),
        "搜索钮恒显，不受门槛影响"
    );
}

#[test]
fn width_gate_search_clear_button_shown_at_71() {
    // W6 搜索清除钮宽框有钮（防修过头）
    let (mut harness, rect_w) = search_width_harness("关键词", GATE_ABOVE);
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run();
    harness.run();
    assert_eq!(rect_w.get(), GATE_ABOVE, "前提：返回 rect 宽 == 71（传值）");
    assert!(
        harness.query_by_label(LABEL_CLEAR).is_some(),
        "框宽 71：有清除钮"
    );
}

// ---- C 组：显隐钮内容条件（主红 C1–C4 + 顺序锚 C5；场景照 10-ui §1.4
//      状态表 S1–S11）----

#[test]
fn typed_content_reveal_button_appears_only_after_typing() {
    // C1 键入才出钮（S1 → S2 → S3 → S4）
    let mut harness = pw_harness(pw_state("", false));
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "S1 空框聚焦：无钮"
    );
    harness.get_by_role(Role::PasswordInput).type_text("a");
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_some(),
        "S2 键入后：有钮"
    );
    backspace_until_empty(&mut harness);
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "S3 删空：无钮"
    );
    harness.get_by_role(Role::PasswordInput).type_text("b");
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_some(),
        "S4 再键入：有钮"
    );
}

#[test]
fn prefilled_password_focus_keeps_reveal_button_hidden() {
    // C2 预填聚焦不出钮（S6 → S7 → S8）
    let mut harness = pw_harness(pw_state("密码123", false));
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦（预填）
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "S6 预填后聚焦：无钮"
    );
    harness.get_by_role(Role::PasswordInput).type_text("x");
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "S7 聚焦后续键：仍无钮"
    );
    backspace_until_empty(&mut harness);
    assert!(harness.state().text.is_empty(), "前提：已删空");
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "删空：无钮（位已清零）"
    );
    harness.get_by_role(Role::PasswordInput).type_text("y");
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_some(),
        "S8 删空再键入：有钮"
    );
}

#[test]
fn refocus_does_not_show_reveal_button() {
    // C3 重新聚焦不出钮（S9）
    let mut harness = pw_harness(pw_state("", false));
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦
    harness.run();
    harness.run();
    harness.get_by_role(Role::PasswordInput).type_text("a");
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_some(),
        "前提：键入后有钮"
    );
    harness.key_press(egui::Key::Enter); // 单行框回车失焦
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "Enter 失焦：无钮"
    );
    harness.get_by_role(Role::PasswordInput).click(); // 重新聚焦
    harness.run();
    harness.run();
    assert!(
        harness.get_by_role(Role::PasswordInput).is_focused(),
        "前提：已重新聚焦"
    );
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "S9 重新聚焦：无钮"
    );
}

#[test]
fn caller_write_while_focused_does_not_show_reveal_button_including_same_frame() {
    // C4 聚焦期间调用方改写不出钮（S11 / S7 / S4——置位只认输入事件；
    //    调用方改写 = harness.state_mut().text = ..，探针同款手法
    //    probe-gate.log:80）
    let mut harness = pw_harness(pw_state("", false));
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "前提：空框聚焦无钮"
    );
    harness.state_mut().text = "自动填充".to_owned(); // 调用方在两帧之间改写
    harness.run();
    harness.run();
    assert!(
        !harness.state().text.is_empty(),
        "前提：文本已被调用方改写为非空"
    );
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "S11 聚焦期间调用方把空填成非空：无钮"
    );
    harness.get_by_role(Role::PasswordInput).type_text("x");
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "S7 在调用方填入的内容上续键：仍无钮"
    );
    // C4 两段同帧摆拍——state_mut().text = .. 之后紧跟 type_text，再一次
    // run：两者落在同一帧。两段各自从「位为假」起步，各自独立判别「空判读
    // 调用开始时的文本」（探针 probe-gate.log:110、:112）
    harness.state_mut().text = String::new(); // 同帧清空：调用方清空，同帧有键入（起点文本非空、位假）
    harness.get_by_role(Role::PasswordInput).type_text("y");
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_some(),
        "同帧：调用方清空 + 键入 → 有钮（调用开始时为空）"
    );
    harness.state_mut().text = String::new(); // 出钮之后调用方清空
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "出钮之后调用方清空：无钮"
    );
    harness.state_mut().text = "同帧填入".to_owned(); // 同帧填入：调用方把空填成非空，同帧有键入（起点文本空、位假）
    harness.get_by_role(Role::PasswordInput).type_text("x");
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "同帧：调用方填入 + 键入 → 无钮（调用开始时已非空）"
    );
    harness.state_mut().text = String::new(); // 收尾：回常规路径——调用方清空，隔帧再键入
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_none(),
        "前提：调用方清空后无钮"
    );
    harness.get_by_role(Role::PasswordInput).type_text("y");
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_some(),
        "S4 调用方清空后隔帧键入：有钮"
    );
}

#[test]
fn middle_paste_on_unfocused_empty_box_shows_reveal_button() {
    // C5 未聚焦的空框上中键粘贴出钮（顺序锚；探针 probe-gate.log:102-103）
    let mut harness = pw_harness(pw_state("", false));
    let center = harness.get_by_role(Role::PasswordInput).rect().center(); // 另起一个未聚焦的空框夹具
    harness.hover_at(center);
    harness.event(egui::Event::MiddleClickPaste {
        pos: center,
        text: "粘贴".to_owned(),
    });
    harness.run();
    assert!(
        harness.get_by_role(Role::PasswordInput).is_focused(),
        "前提：中键粘贴已授焦"
    );
    assert!(!harness.state().text.is_empty(), "前提：粘贴内容已写入");
    assert_eq!(
        harness.state().text,
        "粘贴",
        "前提：粘贴内容原样写入（事件未命中则文本仍空）"
    );
    assert!(
        harness.query_by_label(LABEL_REVEAL).is_some(),
        "同帧获得焦点并有输入：先清零后置位，有钮"
    );
}

// ---- 快照：门槛两头的画面（40-acceptance §二「新增 3 张」）----

/// 密码窄框快照夹具：现役 `pw_snap_harness` 的驱动面 + 宽度变体
fn pw_snap_width_harness(state: PwState, width: f32) -> egui_kittest::Harness<'static, PwState> {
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
            move |ui, st: &mut PwState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::password_edit_with_width(
                        ui,
                        &mut st.text,
                        "占位文本",
                        &mut st.reveal_visible,
                        width,
                    );
                });
            },
            state,
        )
}

/// 单行窄框快照夹具：`te_narrow_harness` 同款的窄子界面 + 现役 `build_snap`
/// 的快照驱动面（`common::snapshot_opts` / `common::context_setup` / 光标
/// 闪烁关）；无名检查保持开启
fn te_narrow_snap_harness(text: &str, width: f32) -> egui_kittest::Harness<'static, String> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .with_theme(egui::Theme::Dark)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, text: &mut String| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 32.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            egui_fluent2::text_edit_with_hint(ui, text, "占位文本");
                        },
                    );
                });
            },
            String::from(text),
        )
}

#[test]
fn snapshot_password_dark_prefilled_focus() {
    // 预置「密码123」+ 点击聚焦 + 指针移出：右缘无钮、让位回到 10、聚焦下划线在
    let mut harness = pw_snap_harness(pw_state("密码123", false));
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦（预填）
    harness.hover_at(egui::pos2(160.0, 88.0)); // 指针移出（框外底部空白）
    harness.run();
    harness.run();
    pw_snap(harness, "password-dark-prefilled-focus");
}

#[test]
fn snapshot_password_dark_narrow_typed() {
    // password_edit_with_width(.., 64.0)：空框 → 点击聚焦 → 键入「密码」→
    // 指针移出——框宽 64、框完整、无钮
    let mut harness = pw_snap_width_harness(pw_state("", false), GATE_OFFICIAL_MIN);
    harness.get_by_role(Role::PasswordInput).click(); // 聚焦
    harness.run();
    harness.run();
    harness.get_by_role(Role::PasswordInput).type_text("密码");
    harness.run();
    harness.run();
    harness.hover_at(egui::pos2(160.0, 88.0)); // 指针移出（框外底部空白）
    harness.run();
    harness.run();
    pw_snap(harness, "password-dark-narrow-typed");
}

#[test]
fn snapshot_text_edit_dark_narrow_focus_typed() {
    // 窄子界面夹具（宽 64 里的 text_edit_with_hint），预置「草稿」+ Tab 聚焦
    // （现役 focused 手法）：框宽 64、无清除钮、文字不被挤压
    let harness = te_narrow_snap_harness("草稿", GATE_OFFICIAL_MIN);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    snap(harness, "text-edit-dark-narrow-focus-typed");
}
