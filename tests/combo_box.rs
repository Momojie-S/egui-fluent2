//! combo_box 行为断言 + 规格值断言 + 快照矩阵（迭代规格
//! .temp/changes/2026-11-17-combo-box/）。
//!
//! 断言六条（40-acceptance #1/#2/#3/#5/#6/#14）+ combo_item toggled 单测
//! （#4）+ 规格值断言（#6/#7）+ 快照矩阵 13 张（dark×11 + light×2，#8）。
//!
//! 确定性来源与 popup.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死主题）。
//! 测试时序规范（40-acceptance 尾注）：开弹层 → `run()` 收敛 → 断言/快照；
//! 关闭类断言统一双帧推进 `run(); run()`；item-hover-selected 的查询走
//! role+label 辨析通道（层开已选态按钮与 item 同名，按名查双匹配 panic——
//! 探针 I 实证 item=MenuItem / 按钮=ComboBox 按角色唯一）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};

#[derive(PartialEq, Clone, Debug)]
enum Choice {
    Red,
    Green,
    Blue,
}

/// 钉死 helper：甲（placeholder「选择一个颜色」，三色项）+ 乙（placeholder
/// 「尺寸」，单项「小号」）——互斥断言用；Choice 值袋断言选择语义。
#[derive(Default)]
struct ComboState {
    choice_a: Option<Choice>,
    choice_b: Option<Choice>,
}

fn build() -> egui_kittest::Harness<'static, ComboState> {
    build_with_theme(egui::Theme::Dark)
}

/// 钉死 helper 主体（快照主题手段——check_box 家规；light 两张复用）
fn build_with_theme(theme: egui::Theme) -> egui_kittest::Harness<'static, ComboState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut ComboState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::combo_box(
                        ui,
                        &mut state.choice_a,
                        "选择一个颜色",
                        [
                            (Choice::Red, "红色"),
                            (Choice::Green, "绿色"),
                            (Choice::Blue, "蓝色"),
                        ],
                    );
                    egui_fluent2::combo_box(
                        ui,
                        &mut state.choice_b,
                        "尺寸",
                        [(Choice::Red, "小号")],
                    );
                });
            },
            ComboState::default(),
        )
}

// ---------------------------------------------------------------------------
// combo_item 单测（40-acceptance #4：toggled 正向断言载体——层开+已选场景在
// combo_box helper 下按钮与 item 同名双匹配，规避设计见 50-plan 双匹配规避节）
// ---------------------------------------------------------------------------

#[test]
fn combo_item_toggled_assertion() {
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(200.0, 120.0))
        .with_theme(egui::Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, _s: &mut ()| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::combo_item(ui, "红色", true);
                    egui_fluent2::combo_item(ui, "绿色", false);
                });
            },
            (),
        );
    harness.run();
    assert_eq!(
        harness.get_by_label("红色").accesskit_node().toggled(),
        Some(Toggled::True),
        "selected item 应写 WidgetInfo::selected(true)"
    );
    assert_ne!(
        harness.get_by_label("绿色").accesskit_node().toggled(),
        Some(Toggled::True)
    );
}

// ---------------------------------------------------------------------------
// 行为断言（40-acceptance #1/#2/#3/#5/#14）
// ---------------------------------------------------------------------------

/// #1 开关：点关闭态按钮 → 弹层渲染（层内 item 可查）；Escape → 双帧后层关。
#[test]
fn combo_opens_and_escapes() {
    let mut harness = build();
    harness.get_by_label("选择一个颜色").click();
    harness.run();
    assert!(
        harness.query_by_label("红色").is_some(),
        "点击按钮后层内 item 应可查询"
    );
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run(); // 双帧推进：关闭当帧层仍渲染、a11y 树仍含层内容
    assert!(
        harness.query_by_label("红色").is_none(),
        "Escape 后层内 item 应消失（层关）"
    );
}

/// #2 选择：点层内 item → `*selected` 更新 + 层关（未选中项「蓝色」缺席探针
/// ——选中项与按钮 label 同名恒在场）+ 关闭态按钮 label 更新为选中项。
#[test]
fn item_click_selects_and_closes() {
    let mut harness = build();
    harness.get_by_label("选择一个颜色").click(); // 开层（按钮=placeholder，绿色唯一）
    harness.run();
    harness.get_by_label("绿色").click();
    harness.run();
    harness.run();
    assert_eq!(
        harness.state().choice_a,
        Some(Choice::Green),
        "点项应置 *selected = Some(对应值)"
    );
    assert!(
        harness.query_by_label("蓝色").is_none(),
        "层应关（未选中项缺席——层关探针）"
    );
    assert!(
        harness.query_by_label("绿色").is_some(),
        "关闭态按钮 label 应更新为选中项（层关后唯一）"
    );
}

/// #5 placeholder：无选中时关闭态 a11y label 为 placeholder 文本、item 名不在树。
#[test]
fn placeholder_shown_when_none() {
    let mut harness = build();
    harness.run();
    assert!(
        harness.query_by_label("选择一个颜色").is_some(),
        "无选中时按钮 a11y label = placeholder"
    );
    assert!(
        harness.query_by_label("红色").is_none(),
        "层关且无选中——item 名不应出现在树"
    );
}

/// #3 互斥：独立 harness 甲乙横排同行（`ui.horizontal` 层外安全位——纵排下乙
/// 整行落甲弹层覆盖区内，合成点击被弹层截胡误选甲首项，r2-I1 探针实锤）。
/// 开甲 → 点乙关闭态 → 甲关乙开（Memory 单实例）、甲未被误选。
#[test]
fn mutex_two_combos() {
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(egui::Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state: &mut ComboState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        egui_fluent2::combo_box(
                            ui,
                            &mut state.choice_a,
                            "选择一个颜色",
                            [
                                (Choice::Red, "红色"),
                                (Choice::Green, "绿色"),
                                (Choice::Blue, "蓝色"),
                            ],
                        );
                        egui_fluent2::combo_box(
                            ui,
                            &mut state.choice_b,
                            "尺寸",
                            [(Choice::Red, "小号")],
                        );
                    });
                });
            },
            ComboState::default(),
        );
    harness.get_by_label("选择一个颜色").click(); // 开甲
    harness.run();
    harness.get_by_label("尺寸").click(); // 点乙关闭态（层外安全位）
    harness.run();
    harness.run(); // 双帧：甲在点击当帧多渲染一帧（r1-M2）
    assert!(
        harness.query_by_label("红色").is_none(),
        "甲弹层应关（Memory 单实例互斥）"
    );
    assert!(harness.query_by_label("小号").is_some(), "乙弹层应开");
    assert!(
        harness.state().choice_a.is_none(),
        "甲未被误选（层外安全位成立）"
    );
}

/// #6 撑宽：丙 harness 长项场景（label 文本宽 > 锚宽）→ 弹层超锚宽（判据
/// `item_rect.width() + 12.0 > anchor_rect.width()`）且未顶窗宽封顶。
#[test]
fn long_item_expands_popup() {
    /// 丙长项：20 字 CJK 串（内置字体替换形 ≈7px@14px → 文本 ≈140，
    /// +34 预算 ≈174 > 锚宽 ≈94，且 174 < 320 窗宽——双向判据均留量）
    const LONG_LABEL: &str = "这个选项的文本特别长用来验证弹层可以撑开";
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(egui::Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state: &mut ComboState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::combo_box(
                        ui,
                        &mut state.choice_a,
                        "选择一个颜色",
                        [
                            (Choice::Red, "红色"),
                            (Choice::Green, LONG_LABEL),
                            (Choice::Blue, "蓝色"),
                        ],
                    );
                });
            },
            ComboState::default(),
        );
    harness.get_by_label("选择一个颜色").click();
    harness.run();
    // 多帧收敛：预算顶 min_rect 下帧放大、Area 尺寸逐帧自锁
    harness.run();
    harness.run();
    harness.run();
    let anchor_rect = harness.get_by_label("选择一个颜色").rect();
    let item_rect = harness.get_by_label(LONG_LABEL).rect();
    assert!(
        item_rect.width() + 12.0 > anchor_rect.width(),
        "长项应撑开弹层超锚宽（丙 item 本体 {} + 12 vs 锚宽 {}）",
        item_rect.width(),
        anchor_rect.width()
    );
    assert!(
        item_rect.width() + 12.0 < 320.0,
        "丙项本体 + 12 < 窗宽 320（未顶窗宽封顶）"
    );
}

/// #14 Enter 提交：开层 → ArrowDown 聚焦首项 → Enter → `*selected` 更新 + 层关
/// （机制 = 聚焦 Sense::click 控件 FAKE_PRIMARY_CLICKED 白得——零编排补件；
/// 层关探针 = 未选中项「蓝色」缺席）。
#[test]
fn enter_submits_focused_item() {
    let mut harness = build();
    harness.get_by_label("选择一个颜色").click();
    harness.run();
    harness.key_press(egui::Key::ArrowDown); // 聚焦首项「红色」
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
    harness.run();
    assert_eq!(
        harness.state().choice_a,
        Some(Choice::Red),
        "Enter 应提交焦点项"
    );
    assert!(
        harness.query_by_label("蓝色").is_none(),
        "提交后层应关（未选中项缺席探针）"
    );
}

// ---------------------------------------------------------------------------
// 规格值断言（40-acceptance #6/#7；载体 a11y rect——combo_box 返回 () 无内部
// state 出口，弹层内宽经 item 本体宽 + 沟 10 + 弹层 stroke 2 反推 = +12）
// ---------------------------------------------------------------------------

#[test]
fn combo_geometry_matches_spec() {
    let mut harness = build();
    // 甲开层（「选择一个颜色」锚宽 ≈94 > 80——真实宽度语义）
    harness.get_by_label("选择一个颜色").click();
    harness.run();
    // 关闭态（层关时 get_by_label("选择一个颜色").rect() 唯一；层开时按钮
    // label 仍 placeholder、与 item 名不同——唯一）
    let anchor_rect = harness.get_by_label("选择一个颜色").rect();
    let item_a_rect = harness.get_by_label("红色").rect();
    let item_b_rect = harness.get_by_label("绿色").rect();
    assert_eq!(anchor_rect.height(), 32.0, "关闭态高 = COMBO_HEIGHT");
    assert!(anchor_rect.width() >= 64.0, "关闭态宽 >= COMBO_MIN_WIDTH");
    // 弹层外宽 == 锚件宽：item 本体 + 沟 10（5×2）+ 弹层 stroke 2 = +12
    //（双向精确、容差 ≤0.5——单向 >= 挡不住超宽回漂，r2-C1）
    assert!(
        (item_a_rect.width() + 12.0 - anchor_rect.width()).abs() <= 0.5,
        "弹层与锚件同宽（决策 6）：item {} + 12 vs 锚 {}",
        item_a_rect.width(),
        anchor_rect.width()
    );
    // combo_item 规格（红/绿相邻对——乙仅一项提供不了相邻对，r2-M-3）
    assert_eq!(
        item_a_rect.height(),
        28.0,
        "item 高 = 12 + 行高 16（决策 14）"
    );
    assert_eq!(
        item_b_rect.top() - item_a_rect.bottom(),
        4.0,
        "项距 = COMBO_ITEM_MARGIN 上下 2+2"
    );
    // 乙开层（「尺寸」锚宽 ≈66 < 80 钉下限场景）
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    harness.get_by_label("尺寸").click();
    harness.run();
    let item_size_rect = harness.get_by_label("小号").rect();
    assert!(
        (item_size_rect.width() + 12.0 - egui_fluent2::COMBO_POPUP_MIN_WIDTH).abs() <= 0.5,
        "弹层下限 COMBO_POPUP_MIN_WIDTH=80（决策 6）"
    );
    // pill 动画参数常量（决策 10 值前置）
    assert_eq!(egui_fluent2::COMBO_PILL_PRESSED_SCALE, 0.625);
    assert_eq!(egui_fluent2::COMBO_PILL_SCALE_ANIM_SECS, 0.167);
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #8）：13 张 = dark×11（closed-rest / closed-hover /
// closed-focus / closed-pressed / closed-disabled / open / item-hover /
// item-selected / item-hover-selected / item-focused / rich）+ light×2
// （closed-rest / open），名 `combo-{theme}-{state}`。
//
// 逐态规程（40-acceptance 时序规范）：closed-rest/closed-disabled 无指针直接
// 快照（disabled = 独立 harness，add_enabled_ui(false) 包甲——build_disabled
// 家规 tests/popup.rs）；closed-hover = hover_at 关闭态中心 → run →
// set_render_cursor(false)；closed-focus = key Tab 聚焦甲 → run（指针不入场
// ——check_box focused 家规）；closed-pressed = hover_at 中心 → 按下不释放 →
// run；open = 点按钮 → run 收敛 → remove_cursor → run（主 helper 未选态——
// rich 差异公式依赖）；item-hover = 开层 → hover「红色」中心 → run →
// set_render_cursor(false)（menu_item_hovered 家规——未选态纯 hover 无
// pill）；item-selected / item-hover-selected 先建选中态（state_mut 注入
// Some(Red) → run → get_by_label("红色").click() 开层——层关时唯一）；
// item-hover-selected 的查询走 role+label 辨析（层开同名双匹配，探针 I）；
// item-focused = opened 规程 + ArrowDown 一发 → run（menu_item_focused 家规）。
// rich = 独立横排 harness（甲乙 + disabled 行三者横排同排——层外安全位）。
// ---------------------------------------------------------------------------

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——快照渲染经此锁全局串行（tests/check_box.rs
/// 家规）；断言测试不渲染、不受影响
static RENDER_LOCK: Mutex<()> = Mutex::new(());

fn snap(mut harness: egui_kittest::Harness<'static, ComboState>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

/// open 态规程（popup.rs opened 家规）：点关闭态按钮 → run() 收敛（sizing
/// pass + fade-in）→ remove_cursor → run()（合成光标消失、hover 清）
fn opened(theme: egui::Theme) -> egui_kittest::Harness<'static, ComboState> {
    let mut harness = build_with_theme(theme);
    harness.get_by_label("选择一个颜色").click();
    harness.run();
    harness.remove_cursor();
    harness.run();
    harness
}

/// closed-hover 态规程：hover 关闭态中心 → run → set_render_cursor(false)
///（指针 hover 必须在——拍 hover 底色档本身；合成光标不入图）
fn closed_hovered() -> egui_kittest::Harness<'static, ComboState> {
    let mut harness = build();
    let center = harness.get_by_label("选择一个颜色").rect().center();
    harness.hover_at(center);
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// closed-focus 态规程（check_box focused 家规）：key Tab 聚焦甲（首交互控件
/// ——指针不入场，焦点环独占图）
fn closed_focused() -> egui_kittest::Harness<'static, ComboState> {
    let mut harness = build();
    harness.key_press(egui::Key::Tab);
    harness.run();
    harness
}

/// closed-pressed 态规程（menu_item_pressed 家规）：hover_at 关闭态中心 →
/// drag_at 同点按下不释放——按钮 pressed 静态换色档、无动画，按下不释放帧
/// 静态确定
fn closed_pressed() -> egui_kittest::Harness<'static, ComboState> {
    let harness = build();
    let center = harness.get_by_label("选择一个颜色").rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    harness
}

/// item-hover 态规程（menu_item_hovered 家规）：开层 → hover「红色」item 中心
/// → run → set_render_cursor(false)（主 helper 未选态——纯 hover 档无 pill）
fn item_hovered() -> egui_kittest::Harness<'static, ComboState> {
    let mut harness = build();
    harness.get_by_label("选择一个颜色").click();
    harness.run();
    let center = harness.get_by_label("红色").rect().center();
    harness.hover_at(center);
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// 选中态注入（item-selected / item-hover-selected / rich 前缀，r5-I-1）：
/// state_mut 注入 choice_a = Some(Red) → run（按钮 label 变「红色」）→
/// get_by_label("红色").click() 开层（层关时唯一——item 未渲染）→ run() 收敛
fn opened_selected() -> egui_kittest::Harness<'static, ComboState> {
    let mut harness = build();
    harness.state_mut().choice_a = Some(Choice::Red);
    harness.run();
    harness.get_by_label("红色").click();
    harness.run();
    harness
}

/// item-focused 态规程（menu_item_focused 家规逐字同款）：opened 规程 +
/// key ArrowDown 一发 → run——键盘焦点在首项、指针不入弹层
fn item_focused() -> egui_kittest::Harness<'static, ComboState> {
    let mut harness = opened(egui::Theme::Dark);
    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    harness
}

/// disabled 变体 harness（build_disabled 家规 tests/popup.rs：add_enabled_ui
/// (false) 包甲——乙照常）
fn build_disabled() -> egui_kittest::Harness<'static, ComboState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(egui::Theme::Dark)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut ComboState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        egui_fluent2::combo_box(
                            ui,
                            &mut state.choice_a,
                            "选择一个颜色",
                            [
                                (Choice::Red, "红色"),
                                (Choice::Green, "绿色"),
                                (Choice::Blue, "蓝色"),
                            ],
                        );
                    });
                    egui_fluent2::combo_box(
                        ui,
                        &mut state.choice_b,
                        "尺寸",
                        [(Choice::Red, "小号")],
                    );
                });
            },
            ComboState::default(),
        )
}

/// rich 独立横排 harness（r1-M12/r3-I1：甲乙 + disabled 行三者横排同排
/// `ui.horizontal` 层外安全位——纵排下 disabled 行与乙按钮整行落甲弹层矩形内
/// 被完全遮挡、判据载体失效；disabled 档走 combo_item 公开扩展点直绘作
/// text_muted 呈现载体——弹层内容自含、无逐项 disabled 入口）
fn build_rich() -> egui_kittest::Harness<'static, ComboState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(egui::Theme::Dark)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut ComboState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        egui_fluent2::combo_box(
                            ui,
                            &mut state.choice_a,
                            "选择一个颜色",
                            [
                                (Choice::Red, "红色"),
                                (Choice::Green, "绿色"),
                                (Choice::Blue, "蓝色"),
                            ],
                        );
                        egui_fluent2::combo_box(
                            ui,
                            &mut state.choice_b,
                            "尺寸",
                            [(Choice::Red, "小号")],
                        );
                        ui.add_enabled_ui(false, |ui| {
                            egui_fluent2::combo_item(ui, "绿色", false);
                        });
                    });
                });
            },
            ComboState::default(),
        )
}

// ---- dark 11 张 ----

/// closed 态：无指针注入、直接快照
#[test]
fn snapshot_combo_dark_closed_rest() {
    snap(build(), "combo-dark-closed-rest");
}

#[test]
fn snapshot_combo_dark_closed_hover() {
    snap(closed_hovered(), "combo-dark-closed-hover");
}

#[test]
fn snapshot_combo_dark_closed_focus() {
    snap(closed_focused(), "combo-dark-closed-focus");
}

#[test]
fn snapshot_combo_dark_closed_pressed() {
    snap(closed_pressed(), "combo-dark-closed-pressed");
}

#[test]
fn snapshot_combo_dark_closed_disabled() {
    snap(build_disabled(), "combo-dark-closed-disabled");
}

#[test]
fn snapshot_combo_dark_open() {
    snap(opened(egui::Theme::Dark), "combo-dark-open");
}

#[test]
fn snapshot_combo_dark_item_hover() {
    snap(item_hovered(), "combo-dark-item-hover");
}

#[test]
fn snapshot_combo_dark_item_selected() {
    let mut harness = opened_selected();
    harness.remove_cursor();
    harness.run(); // PointerGone 清 hover——纯 selected 档 + pill（r1-M3）
    snap(harness, "combo-dark-item-selected");
}

#[test]
fn snapshot_combo_dark_item_hover_selected() {
    let mut harness = opened_selected();
    // 层开已选态关闭态按钮同名「红色」，按名查双匹配 panic（探针 I 实测同名
    // 节点 2 个）——role+label 辨析唯一（item=MenuItem、按钮=ComboBox）
    let center = harness
        .get_by_role_and_label(Role::MenuItem, "红色")
        .rect()
        .center();
    harness.hover_at(center);
    harness.run();
    harness.set_render_cursor(false);
    snap(harness, "combo-dark-item-hover-selected");
}

#[test]
fn snapshot_combo_dark_item_focused() {
    snap(item_focused(), "combo-dark-item-focused");
}

#[test]
fn snapshot_combo_dark_rich() {
    let mut harness = build_rich();
    harness.state_mut().choice_a = Some(Choice::Red);
    harness.run(); // 按钮 label 变「红色」
    harness.get_by_label("红色").click(); // 层关时唯一：item 未渲染、disabled 行是「绿色」、乙按钮是「尺寸」
    harness.run(); // 收敛
    harness.remove_cursor();
    harness.run();
    snap(harness, "combo-dark-rich");
}

// ---- light 2 张 ----

#[test]
fn snapshot_combo_light_closed_rest() {
    snap(
        build_with_theme(egui::Theme::Light),
        "combo-light-closed-rest",
    );
}

#[test]
fn snapshot_combo_light_open() {
    snap(opened(egui::Theme::Light), "combo-light-open");
}
