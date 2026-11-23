//! AutoSuggestBox 断言与快照（迭代㉒——规格权威
//! .temp/changes/2026-11-19-splitbutton-autosuggest/20-autosuggest.md，值前置
//! 照分文档测试面：常量 374/gap 2、键入开层、导航链、边界回落、Escape/Tab
//! 还原、Enter/点击提交、Reason 三值（last-seen 模型）、还原 Reason 无重复
//! 上报（ASB-12）、清除钮 UserInput 档、键入清选中、弹层项不进焦点链
//! （ASB-11）、GotFocus 可见性门、失焦通道（r2-I1 edit 透传））。
//!
//! 确定性来源与 combo_box.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / RENDER_LOCK 快照串行）；弹层时序规范照 popup.rs
//! 家规：开层 → run() 收敛（sizing pass + 两帧可见）→ 断言/快照。
//!
//! **信号帧纪律**（text_changed / chosen / submitted 是逐帧单发信号，state
//! 持每帧末值）：事件后用 `run_steps(1)` 精确落信号帧断言；`run()` 会跑
//! 到收敛（多帧），只用于弹层可见性与终态探针。键盘事件每帧一发
//! （text_edit 家规帧节奏同源）；`Node::click()` 是 hover+press+release
//! 三事件逐帧处理——`run_steps(3)` 恰落释放帧（clicked() 信号帧）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

/// wgpu 头less 设备全局串行（.cargo/config.toml RUST_TEST_THREADS=1 已兜底，
/// 本锁保底快照段——combo_box.rs 家规）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

// ---------------------------------------------------------------------------
// 常量断言（层 1——值前置，20-autosuggest 测试面「常量断言」组）
// ---------------------------------------------------------------------------

/// 弹层参数逐字（官方 AutoSuggestListMaxHeight 374 / AutoSuggestListMargin
/// "0,2,0,2" 的 gap 承载——本库 gap 2 只承载上间隙，r2-M5 取舍坑注）
#[test]
fn suggest_list_constants_match_spec() {
    assert_eq!(
        egui_fluent2::SUGGEST_LIST_MAX_HEIGHT,
        374.0,
        "建议列表高上限 = 官方 AutoSuggestListMaxHeight 374"
    );
    assert_eq!(
        egui_fluent2::SUGGEST_LIST_GAP,
        2.0,
        "弹层 gap = 官方 Margin 0,2,0,2 承载 2（只上间隙——r2-M5）"
    );
}

// ---------------------------------------------------------------------------
// harness（行为断言）
// ---------------------------------------------------------------------------

/// 测试建议集（T = String——ASB-9 owned 信号面的 Clone 约束即编译面断言）
fn suggestions() -> Vec<egui_fluent2::Suggestion<String>> {
    vec![
        egui_fluent2::Suggestion {
            label: "选项甲".to_owned(),
            value: "值甲".to_owned(),
        },
        egui_fluent2::Suggestion {
            label: "选项乙".to_owned(),
            value: "值乙".to_owned(),
        },
        egui_fluent2::Suggestion {
            label: "选项丙".to_owned(),
            value: "值丙".to_owned(),
        },
    ]
}

/// 信号袋：reason/chosen/submitted/list_open 取**每帧末值**（信号帧纪律见
/// 模块 doc）；lost_focus 是边沿信号，锁存（失焦后多帧推进仍可断言）。
#[derive(Default)]
struct AsbState {
    text: String,
    reason: Option<egui_fluent2::TextChangeReason>,
    chosen: Option<String>,
    submitted: Option<(String, Option<String>)>,
    list_open: bool,
    lost_focus: bool,
}

fn build() -> egui_kittest::Harness<'static, AsbState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        // a11y 名检查关闭：公开 API 无 hint 参数（官方 AutomationProperties.Name
        // 默认空直译——ASB.cpp §277-283 转发机制的正源默认）——TextInput 无
        // label/placeholder 是预期形态，非缺名缺陷
        .with_accessibility_check(false)
        .with_size(egui::vec2(480.0, 300.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut AsbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    // 对照件与本体同横排（层外安全位——combo_box 互斥测试同款：
                    // 纵排下对照件整行落弹层覆盖区内，合成点击被弹层截胡）
                    ui.horizontal(|ui| {
                        // 调用方每帧全量供给（即时模式口径——防抖归调用方，ASB-Q1）
                        let r = egui_fluent2::auto_suggest_box(
                            ui,
                            &mut state.text,
                            suggestions().into_iter(),
                        );
                        state.reason = r.text_changed;
                        state.chosen = r.chosen;
                        state.submitted = r.submitted.map(|s| (s.query, s.chosen_suggestion));
                        state.list_open = r.suggestion_list_open;
                        if r.edit.lost_focus() {
                            state.lost_focus = true;
                        }
                        // 失焦通道对照件：Tab 焦点照走的落点 / 点击外部失焦的来源
                        if ui.button("后续钮").clicked() { /* 演示对照件 */ }
                    });
                });
            },
            AsbState::default(),
        )
}

/// 聚焦 + 键入（信号帧收尾——模块 doc 信号帧纪律）：返回时 harness 停在
/// 键入信号帧，state.reason/text 为该帧值；弹层可见探针须再 run() 收敛。
fn focus_and_type(harness: &mut egui_kittest::Harness<'static, AsbState>, typed: &str) {
    harness.get_by_role(Role::TextInput).focus();
    harness.run_steps(1); // 授焦帧（gained_focus；文本空不触 GotFocus 开层）
    harness.get_by_role(Role::TextInput).type_text(typed);
    harness.run_steps(1); // 键入信号帧
}

/// 点击并落释放帧（kittest `step()` 一次取走**全部**排队事件、逐事件一帧
/// ——click() 的 hover+press+release 三事件在**一次 run_steps(1)** 内跑完，
/// 落点即 clicked() 信号帧；多补 run_steps 反而落在信号帧之后）
fn click_item(harness: &mut egui_kittest::Harness<'static, AsbState>, label: &str) {
    harness.get_by_label(label).click();
    harness.run_steps(1);
}

/// 单事件按键（down 帧后停——信号帧纪律；kittest step 逐事件一帧，key_press
/// 的 down+up 同入队占两帧会把 down 帧信号冲掉）。断言后用 [`release_key`]
/// 补 up 帧完成按键。
fn press_key(harness: &mut egui_kittest::Harness<'static, AsbState>, key: egui::Key) {
    harness.key_down(key);
    harness.run_steps(1); // down 帧 = 信号帧
}

fn release_key(harness: &mut egui_kittest::Harness<'static, AsbState>, key: egui::Key) {
    harness.key_up(key);
    harness.run_steps(1); // up 帧（完成按键；信号已在上帧断言）
}

// ---------------------------------------------------------------------------
// 行为断言（20-autosuggest 测试面逐组）
// ---------------------------------------------------------------------------

/// 键入开层：键入文本 → text_changed = UserInput + list_open 帧末真值；
/// 收敛后建议可见（popup 两帧可见口径）。
#[test]
fn typing_opens_list_with_user_input_reason() {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    assert_eq!(harness.state().text, "选项");
    assert_eq!(
        harness.state().reason,
        Some(egui_fluent2::TextChangeReason::UserInput),
        "键入 = UserInput 档（信号帧）"
    );
    assert!(harness.state().list_open, "开层命令 + 建议非空 → 帧末真值");
    harness.run();
    assert!(
        harness.query_by_label("选项甲").is_some(),
        "键入后建议应出现（层开——popup 两帧可见）"
    );
}

/// 导航链：Down×2（每帧一发）→ 选中随导航、label 写回、chosen = 项值
/// （导航写文本——官方 §2380 UpdateTextOnSelect 直译）。
#[test]
fn navigation_writes_label_and_carries_chosen() {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    press_key(&mut harness, egui::Key::ArrowDown); // -1 → 0（down 帧 = 信号帧）
    assert_eq!(
        harness.state().text,
        "选项甲",
        "导航写文本：label 直写（UpdateTextOnSelect 恒 true 档）"
    );
    assert_eq!(
        harness.state().chosen,
        Some("值甲".to_owned()),
        "chosen = 项值（owned）"
    );
    assert_eq!(
        harness.state().reason,
        Some(egui_fluent2::TextChangeReason::SuggestionChosen),
        "导航写回 = SuggestionChosen 档"
    );
    release_key(&mut harness, egui::Key::ArrowDown);
    press_key(&mut harness, egui::Key::ArrowDown); // 0 → 1
    assert_eq!(harness.state().text, "选项乙");
    assert_eq!(harness.state().chosen, Some("值乙".to_owned()));
    release_key(&mut harness, egui::Key::ArrowDown);
}

/// 边界回落：0 处 Up → 文本还原为键入原文 + 取消选中 + 层**不关**
/// （官方 §1109 直译——还原 Reason 归 ProgrammaticChange）。
#[test]
fn boundary_restore_reverts_text_and_keeps_list_open() {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    press_key(&mut harness, egui::Key::ArrowDown); // 进 0（文本 = 选项甲）
    release_key(&mut harness, egui::Key::ArrowDown);
    press_key(&mut harness, egui::Key::ArrowUp); // 0 处向上 → 边界回落
    assert_eq!(
        harness.state().text,
        "选项",
        "边界回落还原 m_userTypedText 缓冲"
    );
    assert_eq!(
        harness.state().reason,
        Some(egui_fluent2::TextChangeReason::ProgrammaticChange),
        "还原写回 = ProgrammaticChange（官方 §1101/1109 直译——ASB-12）"
    );
    assert!(
        harness.state().list_open,
        "边界回落层不关（官方无关层动作）"
    );
    assert!(harness.state().chosen.is_none(), "取消选中（选中归 -1）");
    release_key(&mut harness, egui::Key::ArrowUp);
}

/// Escape：还原缓冲 + 关层 + 焦点回文本框（官方 §1134-1147 直译——
/// egui begin_pass 清焦后控件内显式 refocus）。
#[test]
fn escape_restores_closes_and_keeps_focus() {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    harness.run(); // 弹层可见（层关探针前置：item 在树）
    press_key(&mut harness, egui::Key::ArrowDown); // 文本 = 选项甲
    release_key(&mut harness, egui::Key::ArrowDown);
    assert!(harness.query_by_label("选项甲").is_some(), "前置：层开可见");
    press_key(&mut harness, egui::Key::Escape); // down 帧 = 还原信号帧
    assert_eq!(harness.state().text, "选项", "Escape 还原缓冲");
    assert_eq!(
        harness.state().reason,
        Some(egui_fluent2::TextChangeReason::ProgrammaticChange),
        "Escape 还原 = ProgrammaticChange（官方 §1137 直译——ASB-12）"
    );
    assert!(!harness.state().list_open, "Escape 关层");
    release_key(&mut harness, egui::Key::Escape);
    harness.run(); // 关闭类断言双帧推进（popup 家规）
    assert!(
        harness.query_by_label("选项甲").is_none(),
        "层关探针（item 缺席）"
    );
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "焦点回文本框（官方 Focus(Keyboard)；egui begin_pass 清焦后控件内 refocus）"
    );
}

/// Tab：还原 + 关层 + **不拦**（焦点照走到下一控件——官方 §1127-1146
/// 不 Handled 直译）。
#[test]
fn tab_restores_closes_and_focus_moves_on() {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(1);
    harness.key_press(egui::Key::Tab);
    harness.run_steps(1); // 信号帧（还原 + 关层；Tab 焦点转移帧末落定）
    assert_eq!(
        harness.state().text,
        "选项",
        "Tab 还原（与 Escape 共用还原段）"
    );
    assert!(!harness.state().list_open, "Tab 关层");
    assert!(
        harness.get_by_label("后续钮").is_focused(),
        "Tab 焦点照走（不 Handled——落到下一控件）"
    );
}

/// Enter 提交（无选中）：query = 当前文本、chosen_suggestion = None、关层。
#[test]
fn enter_submits_query_without_selection() {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    press_key(&mut harness, egui::Key::Enter); // down 帧 = 提交信号帧
    assert_eq!(
        harness.state().submitted,
        Some(("选项".to_owned(), None)),
        "无选中提交：query = 文本框当前文本、chosen_suggestion = None"
    );
    assert!(harness.state().chosen.is_none());
    assert!(!harness.state().list_open, "提交后关层（官方 §874）");
    release_key(&mut harness, egui::Key::Enter);
}

/// Enter 提交（有选中）：query = 导航写回后的文本、chosen_suggestion = 项值；
/// chosen 与 submitted 同帧各持一份（r2-M7 双 Some 指引）。
#[test]
fn enter_submits_with_selection() {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    press_key(&mut harness, egui::Key::ArrowDown);
    release_key(&mut harness, egui::Key::ArrowDown);
    press_key(&mut harness, egui::Key::ArrowDown);
    release_key(&mut harness, egui::Key::ArrowDown); // 选中 1（文本 = 选项乙）
    press_key(&mut harness, egui::Key::Enter); // down 帧 = 提交信号帧
    assert_eq!(
        harness.state().submitted,
        Some(("选项乙".to_owned(), Some("值乙".to_owned()))),
        "有选中提交：QueryText = 当前文本 + ChosenSuggestion = 项值"
    );
    assert_eq!(
        harness.state().chosen,
        Some("值乙".to_owned()),
        "同帧双 Some 各持一份独立 Clone（r2-M7）"
    );
    assert!(!harness.state().list_open);
    release_key(&mut harness, egui::Key::Enter);
}

/// 点击提交：点建议项 → chosen 与 submitted 同帧携带（owned 值两份独立
/// Clone——官方 SuggestionChosen + QuerySubmitted 双事件直译）+ 文本写回
/// + 关层。
#[test]
fn item_click_carries_chosen_and_submitted_same_frame() {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    harness.run(); // 弹层可见
    click_item(&mut harness, "选项丙");
    assert_eq!(
        harness.state().chosen,
        Some("值丙".to_owned()),
        "点击帧 chosen = 项值"
    );
    assert_eq!(
        harness.state().submitted,
        Some(("选项丙".to_owned(), Some("值丙".to_owned()))),
        "点击帧 submitted 同帧携带（官方异步提交链的即时模式等价）"
    );
    assert_eq!(harness.state().text, "选项丙", "UpdateTextOnSelect 写回");
    assert!(!harness.state().list_open, "点击后关层（官方 §874）");
    harness.run();
    assert!(
        harness.query_by_label("选项丙").is_none(),
        "层关探针（item 缺席）"
    );
}

/// Reason 三值（last-seen 模型）：调用方帧间改 text = ProgrammaticChange
/// （键入 = UserInput、导航 = SuggestionChosen 两档由上文各测试覆盖）。
#[test]
fn caller_write_reports_programmatic_change() {
    let mut harness = build();
    harness.run(); // settle（last_seen 同步空串）
    harness.state_mut().text = "程序写入".to_owned(); // 帧间调用方改 text
    harness.run_steps(1); // 信号帧
    assert_eq!(
        harness.state().reason,
        Some(egui_fluent2::TextChangeReason::ProgrammaticChange),
        "调用方帧间改 text = ProgrammaticChange（last-seen 值模型——number_box 同型）"
    );
    harness.run_steps(1);
    assert_eq!(
        harness.state().reason,
        None,
        "last-seen 同步后同值帧不重复上报"
    );
}

/// 还原 Reason 无重复上报（ASB-12）：Escape 还原帧 ProgrammaticChange，
/// 下一帧无重复（库内写回后 last-seen 同步）。
#[test]
fn restore_reason_reported_once() {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    press_key(&mut harness, egui::Key::ArrowDown); // 文本 = 选项甲
    release_key(&mut harness, egui::Key::ArrowDown);
    press_key(&mut harness, egui::Key::Escape); // 还原帧
    assert_eq!(
        harness.state().reason,
        Some(egui_fluent2::TextChangeReason::ProgrammaticChange),
        "还原帧如实上报（官方 m_ignoreTextChanges 只拦 TextBox 回环、app 面照发）"
    );
    release_key(&mut harness, egui::Key::Escape);
    assert_eq!(
        harness.state().reason,
        None,
        "下帧无重复上报（last-seen 同步——ASB-12）"
    );
}

/// 清除钮（text_edit 案 B 白得）：点击 → text_changed = UserInput 档
/// （官方 DeleteButton 在 TextBox 模板内——ASB-12）+ 缓冲归零（随后 Escape
/// 还原对空串）。
#[test]
fn clear_button_reports_user_input_and_zeroes_buffer() {
    let mut harness = build();
    harness.get_by_role(Role::TextInput).click(); // 聚焦
    harness.run(); // 点击三帧走完 + settle（焦点持久信号）
    harness.get_by_role(Role::TextInput).type_text("选项");
    harness.run_steps(1); // 键入信号帧
    assert_eq!(
        harness.state().reason,
        Some(egui_fluent2::TextChangeReason::UserInput),
        "前置：键入 = UserInput"
    );
    harness.run(); // 清除钮可见（聚焦+非空滞后一帧——text_edit 案 B 时点表）
    assert!(
        harness.query_by_label("清除").is_some(),
        "聚焦+非空时清除钮可见（text_edit 现役白得）"
    );
    click_item(&mut harness, "清除"); // 同一三帧节奏（释放帧 = clicked() 信号帧）
    assert_eq!(harness.state().text, "", "清除钮清空");
    assert_eq!(
        harness.state().reason,
        Some(egui_fluent2::TextChangeReason::UserInput),
        "清空 = UserInput 档（官方 DeleteButton → TextBox TextChanged → UserInput 链——ASB-12）"
    );
    // 缓冲归零：Escape 还原对空串（还原为键入原文 = 空串——写回无值变化）
    press_key(&mut harness, egui::Key::Escape);
    release_key(&mut harness, egui::Key::Escape);
    assert_eq!(harness.state().text, "", "缓冲同步空串——Escape 还原对空串");
}

/// 键入清选中：键盘选中态下继续键入 → 选中取消（chosen 归 None——官方
/// §484-496 直译）；键入追加在光标处（导航写回已移末尾——§2689）。
#[test]
fn typing_clears_keyboard_selection() {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    press_key(&mut harness, egui::Key::ArrowDown); // 选中 0
    assert!(harness.state().chosen.is_some(), "前置：导航帧携带 chosen");
    release_key(&mut harness, egui::Key::ArrowDown);
    harness.get_by_role(Role::TextInput).type_text("2"); // 光标已在末尾 → 追加
    harness.run_steps(1); // 键入信号帧
    assert_eq!(
        harness.state().text,
        "选项甲2",
        "键入追加在光标处（导航写回已移末尾）"
    );
    assert_eq!(
        harness.state().reason,
        Some(egui_fluent2::TextChangeReason::UserInput),
        "键入 = UserInput"
    );
    assert!(
        harness.state().chosen.is_none(),
        "键入清选中（官方 §484-496：UserInput 时 SelectedIndex = -1）"
    );
}

/// 弹层项不进焦点链（ASB-11）：列表开态下 Tab → 焦点不落 item
/// （`Sense::CLICK` 常量纯 click 非 focusable——button.rs caption 陷阱
/// 手法），直落弹层外下一控件（若 item 可聚焦，Tab 首发必落首项）。
#[test]
fn list_items_never_take_focus() {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    harness.run(); // 弹层可见
    assert!(harness.query_by_label("选项甲").is_some(), "前置：层开可见");
    harness.key_press(egui::Key::Tab); // 首发：可聚焦 item 将截住焦点
    harness.run();
    assert!(
        harness.get_by_label("后续钮").is_focused(),
        "Tab 越过弹层直落下一控件（焦点链不进弹层——ASB-11②③）"
    );
    assert!(
        harness.query_by_label("选项甲").is_none(),
        "Tab 关层（还原段照走——弹层项从未进入焦点链）"
    );
}

/// GotFocus 可见性门（r2-M6）：有文本聚焦 → 层开（建议非空才实际呈现）。
#[test]
fn got_focus_with_text_opens_list() {
    let mut harness = build();
    harness.state_mut().text = "选项".to_owned();
    harness.run(); // last-seen 同步帧（caller write）
    harness.get_by_role(Role::TextInput).focus();
    harness.run_steps(1); // gained_focus 信号帧
    assert!(
        harness.state().list_open,
        "GotFocus + 有文本 → 开层命令帧末真值"
    );
    harness.run();
    assert!(
        harness.query_by_label("选项甲").is_some(),
        "GotFocus + 有文本 + 建议非空 → 层开（官方 §933-978；统一走可见性门）"
    );
}

/// 失焦通道（r2-I1）：点击外部失焦 → `r.edit.lost_focus() = true`（锁存）
/// + 层关（LostFocus 行为；blur 提交惯用法载体）。
#[test]
fn blur_reports_lost_focus_and_closes_list() {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    harness.run(); // 弹层可见
    assert!(harness.state().list_open, "前置：层开");
    harness.get_by_label("后续钮").click(); // 点击外部（可聚焦控件夺焦）
    harness.run(); // 点击三帧走完 + settle
    assert!(
        harness.state().lost_focus,
        "失焦通道：edit.lost_focus() 透传（r2-I1——blur 提交惯用法载体）"
    );
    assert!(
        !harness.state().list_open,
        "LostFocus 关层（官方 §885-926）"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（20-autosuggest 测试面：列表开态三档——未选中 / 选中 / hover）
// ---------------------------------------------------------------------------

/// 列表开态基础 harness（聚焦 + 键入「选项」+ 弹层收敛可见）
fn open_harness() -> egui_kittest::Harness<'static, AsbState> {
    let mut harness = build();
    focus_and_type(&mut harness, "选项");
    harness.run();
    harness
}

fn snap(mut harness: egui_kittest::Harness<'static, AsbState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

/// 列表开态·未选中（弹层 gap 2 上间隙 + layer_bg + 1px 描边 + item 无底）
#[test]
fn snapshot_auto_suggest_box_dark_open_unselected() {
    let mut harness = open_harness();
    harness.remove_cursor();
    harness.run();
    snap(harness, "auto-suggest-box-dark-open-unselected");
}

/// 列表开态·选中（首项 hover_bg 淡底——库内选中索引 + 视觉档表达，
/// 不借 egui 焦点——ASB-11）
#[test]
fn snapshot_auto_suggest_box_dark_open_selected() {
    let mut harness = open_harness();
    harness.key_press(egui::Key::ArrowDown); // 选中 0（文本 = 选项甲）
    harness.run();
    harness.remove_cursor();
    harness.run();
    snap(harness, "auto-suggest-box-dark-open-selected");
}

/// 列表开态·hover（次项 hover_bg 淡底——指针 hover 档；合成光标不入图）
#[test]
fn snapshot_auto_suggest_box_dark_open_hover() {
    let mut harness = open_harness();
    let center = harness.get_by_label("选项乙").rect().center();
    harness.hover_at(center);
    harness.run();
    harness.set_render_cursor(false);
    snap(harness, "auto-suggest-box-dark-open-hover");
}
