//! setting_expander 行为断言 + 规格值断言 + 快照矩阵（迭代规格
//! .temp/changes/2026-11-18-settings-expander/）。
//!
//! 断言八条（40-acceptance #1/#2/#3 经 palette.rs/#4/#5/#6/#7/#8）+
//! 规格值断言（十三常量值前置块照 50-plan == 40 同源逐字）+ 快照矩阵
//! 9 张（dark×6 + light×3，#9）。
//!
//! 确定性来源与 setting_card.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死主题）；宽窗 520 保证 header 四列横排成立。
//! 测试时序规范：**展开动画收敛式**——click() 只入队，run() 跑到动画
//! 锚清除后状态才翻且子项区终态确定（click → run → 断言）；初始展开
//! 构造（build_with(.., true)）无动画锚、直拍终态确定（r1-M4）；header
//! 坐标点击一律 click_accesskit（r1-I4：节点中心落 Content 槽 toggle
//! 命中带内，坐标 click 会点到 toggle；click_accesskit 走 AccessKit
//! Action::Click 与坐标无关）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

/// 钉死文案（header 文本即本体 label；desc 段节点不同名不撞——决策 12）
const HEADER: &str = "分组设置";
const DESC: &str = "展开查看组内设置项";
const CONTENT_TOGGLE: &str = "组内开关";
const ITEM_STATIC: &str = "静态子项";
const ITEM_CLICKABLE: &str = "可点击子项";

/// 钉死 helper 状态袋（expanded 调用方持——官方 IsExpanded DP 直译；
/// item_height 经 items 闭包捕获子项 Response rect 高入袋——静态子项
/// Group 无名、其段节点 rect 是文本高非卡高，r1-I5 载体修正）
#[derive(Default)]
struct ExpanderState {
    expanded: bool,
    item_clicked: bool,
    content_clicked: bool,
    item_height: f32,
}

fn build() -> egui_kittest::Harness<'static, ExpanderState> {
    build_with(egui::Theme::Dark, false)
}

/// 主题 + 初始展开态参数化（快照 expanded 三张与 light 三张的载体）
fn build_with(theme: egui::Theme, expanded: bool) -> egui_kittest::Harness<'static, ExpanderState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(520.0, 400.0))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut ExpanderState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::settings_expander(
                        ui,
                        &mut state.expanded,
                        HEADER,
                        Some(DESC),
                        Some(egui_fluent2::icon::SETTINGS),
                        Some(|ui: &mut egui::Ui| {
                            // toggle_switch_labeled 自由函数直调（r1-M8：
                            // Response 不实现 Widget，ui.add 不可编译；点击
                            // 翻转在函数内自完成；紧凑迭代改名迁移——原
                            // toggle_switch 三参签名拆两形态）
                            egui_fluent2::toggle_switch_labeled(
                                ui,
                                &mut state.content_clicked,
                                CONTENT_TOGGLE,
                            );
                        }),
                        |ui: &mut egui::Ui| {
                            let item = egui_fluent2::settings_expander_item(
                                ui,
                                false,
                                ITEM_STATIC,
                                None::<&str>,
                                None::<char>,
                                None::<fn(&mut egui::Ui)>,
                            );
                            state.item_height = item.rect.height();
                            if egui_fluent2::settings_expander_item(
                                ui,
                                true,
                                ITEM_CLICKABLE,
                                None::<&str>,
                                None::<char>,
                                None::<fn(&mut egui::Ui)>,
                            )
                            .clicked()
                            {
                                state.item_clicked = true;
                            }
                        },
                    );
                });
            },
            ExpanderState {
                expanded,
                ..Default::default()
            },
        )
}

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（RDP 会话对并发 GPU
/// 实例敏感）——快照渲染经此锁全局串行（tests/setting_card.rs 家规）；
/// 断言测试不渲染、不受影响
static RENDER_LOCK: Mutex<()> = Mutex::new(());

// ---------------------------------------------------------------------------
// 规格值断言（40-acceptance #1/#2；值前置代码块照 50-plan == 40 同源逐字）
// ---------------------------------------------------------------------------

/// #2 icons 码位：CHEVRON_UP = E70E（真新增——红先；E70F 是 EDIT 本库
/// 现役、勿与相邻码位混引，r1-M3）。
#[test]
fn chevron_up_codepoint_matches_spec() {
    assert_eq!(egui_fluent2::icon::CHEVRON_UP, '\u{E70E}');
}

/// #1 十三常量值前置（50-plan 代码块逐字；探针已定论可行——十三维持，
/// 降级路径未触发）。
#[test]
fn thirteen_constants_match_spec() {
    assert_eq!(egui_fluent2::SETTINGS_EXPANDER_HEADER_MIN_HEIGHT, 68.0);
    assert_eq!(egui_fluent2::SETTINGS_EXPANDER_CHEVRON_SIZE, 32.0);
    assert_eq!(egui_fluent2::SETTINGS_EXPANDER_CHEVRON_ICON_SIZE, 16.0);
    assert_eq!(egui_fluent2::SETTINGS_EXPANDER_CHEVRON_MARGIN_RIGHT, 8.0);
    assert_eq!(egui_fluent2::SETTINGS_EXPANDER_CONTENT_MIN_HEIGHT, 16.0);
    assert_eq!(egui_fluent2::SETTINGS_EXPANDER_CONTENT_LIFT, 2.0);
    assert_eq!(egui_fluent2::SETTINGS_EXPANDER_ANIM_SECS_EXPAND, 0.333);
    assert_eq!(
        egui_fluent2::SETTINGS_EXPANDER_KEY_SPLINE_EXPAND,
        (0.0, 0.0, 0.0, 1.0)
    );
    assert_eq!(egui_fluent2::SETTINGS_EXPANDER_ITEM_MIN_HEIGHT, 52.0);
    assert_eq!(egui_fluent2::SETTINGS_EXPANDER_ITEM_PADDING_LEFT, 58.0);
    assert_eq!(egui_fluent2::SETTINGS_EXPANDER_ITEM_PADDING_VERTICAL, 8.0);
    assert_eq!(egui_fluent2::SETTINGS_EXPANDER_ITEM_PADDING_RIGHT, 44.0);
    assert_eq!(
        egui_fluent2::SETTINGS_EXPANDER_ITEM_PADDING_CLICKABLE_RIGHT,
        16.0
    );
}

// ---------------------------------------------------------------------------
// 行为断言（40-acceptance #4/#5/#6/#7/#8 + #1 恒高；展开动画收敛式）
// ---------------------------------------------------------------------------

/// #4 开合行为（展开语义断言通道 = 节点树出现/消失，决策 11）：初始
/// expanded=false 收起（子项 label 查不到）→ click_accesskit header →
/// run → expanded=true 且子项 label 在档 → 再 click_accesskit → run →
/// false 且查不到。
#[test]
fn collapse_expand_cycle() {
    let mut harness = build();
    harness.run();
    assert!(
        !harness.state().expanded,
        "初始 expanded=false（官方 IsExpanded DP 默认直译）"
    );
    assert!(
        harness.query_by_label(ITEM_STATIC).is_none(),
        "收起态子项不在节点树"
    );
    harness.get_by_label(HEADER).click_accesskit();
    harness.run();
    assert!(harness.state().expanded, "点击 header 后 expanded 翻 true");
    assert!(
        harness.query_by_label(ITEM_STATIC).is_some(),
        "展开后子项 label 在节点树"
    );
    harness.get_by_label(HEADER).click_accesskit();
    harness.run();
    assert!(!harness.state().expanded, "再点击后 expanded 翻回 false");
    assert!(
        harness.query_by_label(ITEM_STATIC).is_none(),
        "收起后子项 label 查不到（布局瞬缩 + 闭包不执行）"
    );
}

/// #5 键盘提交：focus() 直连 → key Space → expanded 翻（header 行是
/// Group 角色非 Button——get_by_label 直连；Space/Enter 白得家族机制）。
#[test]
fn keyboard_space_expands() {
    let mut harness = build();
    harness.get_by_label(HEADER).focus();
    harness.key_press(egui::Key::Space);
    harness.run();
    assert!(harness.state().expanded, "Space 提交焦点 header 行（白得）");
}

/// #5 键盘 Enter 同构（40-acceptance #5「Enter 同样白得」单列断言）。
#[test]
fn keyboard_enter_expands() {
    let mut harness = build();
    harness.get_by_label(HEADER).focus();
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(harness.state().expanded, "Enter 提交焦点 header 行（白得）");
}

/// #6 子项档命中隔离：展开 → click 可点击子项 → item_clicked=true 且
/// expanded 不变（子项点击不冒泡容器——双状态袋断言）。
#[test]
fn item_click_isolated() {
    let mut harness = build();
    harness.get_by_label(HEADER).click_accesskit();
    harness.run();
    assert!(harness.state().expanded, "前置：展开态");
    harness.get_by_label(ITEM_CLICKABLE).click();
    harness.run();
    assert!(harness.state().item_clicked, "可点击子项 clicked() 翻 flag");
    assert!(
        harness.state().expanded,
        "子项点击不触发容器 expanded 翻转（命中隔离）"
    );
}

/// #7 Content 右槽命中隔离：click 闭包内开关 → content_clicked 翻且
/// expanded 不翻（setting_card 命中隔离先例同款断言）。
#[test]
fn content_click_isolated() {
    let mut harness = build();
    harness.get_by_label(HEADER).click_accesskit();
    harness.run();
    assert!(harness.state().expanded, "前置：展开态");
    harness.get_by_label(CONTENT_TOGGLE).click();
    harness.run();
    assert!(
        harness.state().content_clicked,
        "Content 槽内开关点击生效（toggle 翻转）"
    );
    assert!(
        harness.state().expanded,
        "Content 内控件点击不触发容器 expanded 翻转（命中隔离）"
    );
}

/// #6 规格值：静态子项 rect 高 == 52.0（载体 = items 闭包捕获的子项
/// Response rect——r1-I5；展开动画收敛后读终态）。
#[test]
fn item_spec_height() {
    let mut harness = build();
    harness.get_by_label(HEADER).click_accesskit();
    harness.run();
    assert_eq!(
        harness.state().item_height,
        52.0,
        "静态子项高 = SETTINGS_EXPANDER_ITEM_MIN_HEIGHT"
    );
}

/// #8 a11y：header 行 Role=Group + label=header 文本（唯一命中）+ desc
/// 段节点 Role=Label 在档（官方 Group + Name=Header 直译；chevron 装饰
/// 无节点——不适用断言，读图辅证）。
#[test]
fn a11y_group_header() {
    let mut harness = build();
    harness.run();
    let group = harness.get_by_role_and_label(Role::Group, HEADER);
    assert_eq!(
        group.accesskit_node().role(),
        Role::Group,
        "header 行本体 Role = Group + label = header 文本"
    );
    let desc = harness.get_by_role_and_label(Role::Label, DESC);
    assert_eq!(
        desc.accesskit_node().role(),
        Role::Label,
        "desc 段节点在档（Role::Label——settings_card 可点击态 description
        保留先例同构）"
    );
}

/// #1 规格值：header 行 rect 高 == 68.0（收起态单行恒等；载体 = 本体
/// Group label rect）。
#[test]
fn hit_height_68() {
    let harness = build();
    let rect = harness.get_by_role_and_label(Role::Group, HEADER).rect();
    assert_eq!(
        rect.height(),
        68.0,
        "header 行高 = SETTINGS_EXPANDER_HEADER_MIN_HEIGHT"
    );
    assert!(
        rect.width() >= 148.0,
        "header 行宽 = 整行撑满（≥ 家族卡最小宽兜底）"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #9）：9 张 = dark×6（collapsed / expanded /
// collapsed-hover / collapsed-pressed / collapsed-focused / expanded-
// focused）+ light×3（collapsed / expanded / expanded-hover），名
// `setting-expander-{theme}-{state}`。
//
// 逐张构造参数钉死（50-plan 快照清单）：collapsed = build()（初始
// expanded=false）直拍；expanded = build_with(Dark, true) 初始展开直拍
//（动画锚无、终态确定——r1-M4）；collapsed-hover/pressed/focused =
// build() 仅指针/焦点态异（hover_at header 行左半中心——避开 Content
// 槽 toggle 命中带，r1-I4 口径）；expanded-focused = build_with(Dark,
// true) + focus() 直连；light 三张 = build_with(Light, ..) 参数化。
//
// 逐态规程：rest 直拍；hover = hover_at → run → set_render_cursor(false)
//（指针 hover 必须在、合成光标不入图家规）；pressed = hover_at → 按下
// 不释放（drag_at 同点）→ run；focused = focus() 直连 → run（指针不入
// 场，焦点环独占图）；多快照 RENDER_LOCK 串行家规。
// ---------------------------------------------------------------------------

fn snap(mut harness: egui_kittest::Harness<'static, ExpanderState>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行；run() 会跑到
    // 动画收敛（展开 333ms 收敛于终态 / hover 淡入收敛终态色——快照确定）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

/// header 行左半中心（hover/pressed 规程用——避开 Content 槽 toggle
/// 命中带，r2-M5 先例同款）
fn header_left_half_center(harness: &egui_kittest::Harness<'static, ExpanderState>) -> egui::Pos2 {
    let rect = harness.get_by_role_and_label(Role::Group, HEADER).rect();
    egui::pos2(rect.left() + rect.width() * 0.25, rect.center().y)
}

/// collapsed-hover 态规程：hover header 左半中心 → run →
/// set_render_cursor(false)
fn collapsed_hovered() -> egui_kittest::Harness<'static, ExpanderState> {
    let mut harness = build();
    let pos = header_left_half_center(&harness);
    harness.hover_at(pos);
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// collapsed-pressed 态规程（menu_item_pressed 家规）：hover_at 左半中心
/// → drag_at 同点按下不释放——header pressed 底档（前景不退档，r1-I6）
fn collapsed_pressed() -> egui_kittest::Harness<'static, ExpanderState> {
    let mut harness = build();
    let pos = header_left_half_center(&harness);
    harness.hover_at(pos);
    harness.drag_at(pos); // 按下不释放：无对应 drop_at
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// focused 态规程（check_box focused 家规）：focus() 直连——指针不入场，
/// 焦点环独占图
fn focused(theme: egui::Theme, expanded: bool) -> egui_kittest::Harness<'static, ExpanderState> {
    let harness = build_with(theme, expanded);
    harness.get_by_label(HEADER).focus();
    harness
}

/// expanded-hover 态规程：初始展开构造 + hover header 左半中心（light
/// expanded-hover 载体）
fn expanded_hovered(theme: egui::Theme) -> egui_kittest::Harness<'static, ExpanderState> {
    let mut harness = build_with(theme, true);
    let pos = header_left_half_center(&harness);
    harness.hover_at(pos);
    harness.run();
    harness.set_render_cursor(false);
    harness
}

// ---- dark 6 张 ----

/// dark-collapsed：收起全槽（icon + desc + content 槽 toggle）
#[test]
fn snapshot_setting_expander_dark_collapsed() {
    snap(build(), "setting-expander-dark-collapsed");
}

/// dark-expanded：初始展开（items 闭包内两枚子项一静一可点）
#[test]
fn snapshot_setting_expander_dark_expanded() {
    snap(
        build_with(egui::Theme::Dark, true),
        "setting-expander-dark-expanded",
    );
}

/// dark-collapsed-hover：header hover 档（前景不退档）
#[test]
fn snapshot_setting_expander_dark_collapsed_hover() {
    snap(collapsed_hovered(), "setting-expander-dark-collapsed-hover");
}

/// dark-collapsed-pressed：header 按下不释放（pressed 底 + 前景恒
/// text_primary——官方 ExpanderHeaderForegroundPressed=Primary 直译）
#[test]
fn snapshot_setting_expander_dark_collapsed_pressed() {
    snap(
        collapsed_pressed(),
        "setting-expander-dark-collapsed-pressed",
    );
}

/// dark-collapsed-focused：focus() 直连（焦点环在图）
#[test]
fn snapshot_setting_expander_dark_collapsed_focused() {
    snap(
        focused(egui::Theme::Dark, false),
        "setting-expander-dark-collapsed-focused",
    );
}

/// dark-expanded-focused：初始展开 + 焦点环（环角 4 贴 header 行 rect）
#[test]
fn snapshot_setting_expander_dark_expanded_focused() {
    snap(
        focused(egui::Theme::Dark, true),
        "setting-expander-dark-expanded-focused",
    );
}

// ---- light 3 张 ----

#[test]
fn snapshot_setting_expander_light_collapsed() {
    snap(
        build_with(egui::Theme::Light, false),
        "setting-expander-light-collapsed",
    );
}

#[test]
fn snapshot_setting_expander_light_expanded() {
    snap(
        build_with(egui::Theme::Light, true),
        "setting-expander-light-expanded",
    );
}

#[test]
fn snapshot_setting_expander_light_expanded_hover() {
    snap(
        expanded_hovered(egui::Theme::Light),
        "setting-expander-light-expanded-hover",
    );
}
