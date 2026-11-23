//! tab_view 行为断言 + 规格值断言 + 快照矩阵（迭代规格
//! .temp/changes/2026-11-19-tab-view/）。
//!
//! 断言十条（40-acceptance #1/#2/#3/#4/#5/#6/#7/#8/#15 + palette #9 经
//! tests/palette.rs）+ 规格值断言（二十三常量值前置块照 50-plan == 40
//! 同源逐字）+ 快照矩阵 9 张（dark×6 + light×3，#10）。
//!
//! 确定性来源与 setting_expander.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死主题）；无动画全直拍（官方四态瞬时——research
//! A.8，无收敛式负担）。测试时序规范：click() 只入队，run 后状态才翻
//! （click → run → 断言）；hover = hover_at 项文本列中心（避开关闭钮命中
//! 区右 32px）→ run → set_render_cursor(false)（指针 hover 必须在、合成
//! 光标不入图家规）；pressed = hover_at → drag_at 按下不释放 → run；
//! focused = focus() 直连（指针不入场，焦点环独占图）。WidgetInfo selected
//! 断言通道 = `accesskit_node().toggled()`（egui 落 Toggled——research C.3）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui::{Key, Theme, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};

use egui_fluent2::{TabItem, TabWidthMode};

/// 钉死文案（tab 项 header 文本即 Tab 节点 label；关闭钮/Add 钮 label 为
/// 组件内联常量口径——20-api 零独立 label 常量）
const TAB1: &str = "文件";
const TAB2: &str = "编辑";
const TAB3: &str = "视图长标题项";
const CLOSE_LABEL: &str = "关闭";
const ADD_LABEL: &str = "新建标签页";

/// 全 enabled 三项（键盘 ←/→ 焦点移动断言载体——默认集第三项 disabled，
/// 跳过逻辑归 disabled_tab_skipped 专测）
const FOCUS_A: &str = "甲";
const FOCUS_B: &str = "乙";
const FOCUS_C: &str = "丙";

/// 钉死 helper 状态袋（selected 调用方持——官方 SelectedIndex DP 直译；
/// closed/added 回调捕获；content_runs = content 闭包执行计数，len=0
/// 断言载体）
#[derive(Default)]
struct TabState {
    selected: usize,
    closed: Vec<usize>,
    added: usize,
    content_runs: usize,
}

/// 默认三项（50-plan helper 逐字）：文件（icon PAGE，closable 默认 true）/
/// 编辑（closable 显式 true）/ 视图长标题项（closable false + enabled
/// false——disabled 行为载体）
fn default_tabs() -> Vec<TabItem> {
    vec![
        TabItem::new(TAB1).icon(egui_fluent2::icon::PAGE),
        TabItem::new(TAB2).closable(true),
        TabItem::new(TAB3).closable(false).enabled(false),
    ]
}

/// 全 enabled 三项（无 icon，键盘焦点链测试专用集）
fn focus_tabs() -> Vec<TabItem> {
    vec![
        TabItem::new(FOCUS_A),
        TabItem::new(FOCUS_B),
        TabItem::new(FOCUS_C),
    ]
}

fn build() -> egui_kittest::Harness<'static, TabState> {
    build_with(Theme::Dark, 0, TabWidthMode::Equal)
}

/// 主题 + 初始 selected + 宽度档参数化（50-plan helper——快照与行为断言
/// 载体）
fn build_with(
    theme: Theme,
    selected: usize,
    mode: TabWidthMode,
) -> egui_kittest::Harness<'static, TabState> {
    build_tabs(theme, selected, mode, default_tabs(), true, true)
}

/// 全参数化 helper：tabs 项集 / 双回调开关（None 分支走 `None::<fn>` 语义
/// ——Box<dyn FnMut> 统一类型避免分支类型发散）
#[allow(clippy::too_many_arguments)]
fn build_tabs(
    theme: Theme,
    selected: usize,
    mode: TabWidthMode,
    tabs: Vec<TabItem>,
    with_close: bool,
    with_add: bool,
) -> egui_kittest::Harness<'static, TabState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(480.0, 320.0))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut TabState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let mut on_close: Option<Box<dyn FnMut(usize)>> = if with_close {
                        Some(Box::new(|idx: usize| state.closed.push(idx)))
                    } else {
                        None
                    };
                    let mut on_add: Option<Box<dyn FnMut()>> = if with_add {
                        Some(Box::new(|| state.added += 1))
                    } else {
                        None
                    };
                    egui_fluent2::tab_view(
                        ui,
                        &mut state.selected,
                        mode,
                        &tabs,
                        on_close.as_mut(),
                        on_add.as_mut(),
                        |ui, sel| {
                            state.content_runs += 1;
                            ui.label(format!("内容区：第 {sel} 页"));
                        },
                    );
                });
            },
            TabState {
                selected,
                ..Default::default()
            },
        )
}

/// len=0 变体（验收 #3 后半）：无项 + Add 在场 + 初始 selected=7
fn build_empty() -> egui_kittest::Harness<'static, TabState> {
    build_tabs(Theme::Dark, 7, TabWidthMode::Equal, Vec::new(), true, true)
}

/// 双回调 None 变体（验收 #4/#5 后半）
fn build_no_callbacks() -> egui_kittest::Harness<'static, TabState> {
    build_tabs(
        Theme::Dark,
        0,
        TabWidthMode::Equal,
        default_tabs(),
        false,
        false,
    )
}

/// 全 enabled 三项（键盘 ←/→ 焦点移动集）
fn build_focusable() -> egui_kittest::Harness<'static, TabState> {
    build_tabs(
        Theme::Dark,
        0,
        TabWidthMode::Equal,
        focus_tabs(),
        true,
        true,
    )
}

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（RDP 会话对并发 GPU
/// 实例敏感）——快照渲染经此锁全局串行（tests/setting_expander.rs 家规）；
/// 断言测试不渲染、不受影响
static RENDER_LOCK: Mutex<()> = Mutex::new(());

// ---------------------------------------------------------------------------
// 规格值断言（40-acceptance #1/#9；值前置代码块照 50-plan == 40 同源逐字）
// ---------------------------------------------------------------------------

/// #1 二十三常量值前置（50-plan 代码块逐字；翼片探针已定论可行——二十三
/// 维持，直角缺口降级路径未触发）。
#[test]
fn twenty_three_constants_match_spec() {
    assert_eq!(egui_fluent2::TAB_ITEM_MIN_HEIGHT, 32.0);
    assert_eq!(egui_fluent2::TAB_ITEM_CORNER_RADIUS, 8.0);
    assert_eq!(egui_fluent2::TAB_ITEM_MIN_WIDTH, 100.0);
    assert_eq!(egui_fluent2::TAB_ITEM_MAX_WIDTH, 240.0);
    assert_eq!(egui_fluent2::TAB_WING_SIZE, 4.0);
    assert_eq!(egui_fluent2::TAB_BOTTOM_LINE_INSET, 2.0);
    assert_eq!(egui_fluent2::TAB_SELECTED_OVERLAP, 1.0);
    assert_eq!(egui_fluent2::TAB_ICON_SIZE, 16.0);
    assert_eq!(egui_fluent2::TAB_ICON_MARGIN_RIGHT, 10.0);
    assert_eq!(egui_fluent2::TAB_SEPARATOR_MARGIN_VERTICAL, 8.0);
    assert_eq!(egui_fluent2::TAB_ITEM_PADDING_LEFT, 8.0);
    assert_eq!(egui_fluent2::TAB_ITEM_PADDING_VERTICAL, 3.0);
    assert_eq!(egui_fluent2::TAB_ITEM_PADDING_RIGHT_CLOSE, 4.0);
    assert_eq!(egui_fluent2::TAB_ITEM_PADDING_RIGHT_PLAIN, 8.0);
    assert_eq!(egui_fluent2::TAB_ITEM_FONT_SIZE, 12.0);
    assert_eq!(egui_fluent2::TAB_BUTTON_FONT_SIZE, 12.0);
    assert_eq!(egui_fluent2::TAB_CLOSE_WIDTH, 32.0);
    assert_eq!(egui_fluent2::TAB_CLOSE_HEIGHT, 24.0);
    assert_eq!(egui_fluent2::TAB_CLOSE_MARGIN_LEFT, 4.0);
    assert_eq!(egui_fluent2::TAB_ADD_WIDTH, 32.0);
    assert_eq!(egui_fluent2::TAB_ADD_HEIGHT, 24.0);
    assert_eq!(egui_fluent2::TAB_ADD_PADDING_LEFT, 3.0);
    assert_eq!(egui_fluent2::TAB_ADD_PADDING_BOTTOM, 3.0);
}

/// #1 规格值：tab 项 rect 高 == 32.0（载体 = 项 label rect 高——Tab 节点
/// 即项本体 interact 节点）。
#[test]
fn item_spec_height() {
    let mut harness = build();
    harness.run();
    let rect = harness.get_by_role_and_label(Role::Tab, TAB1).rect();
    assert_eq!(
        rect.height(),
        32.0,
        "tab 项高 = TAB_ITEM_MIN_HEIGHT（条区 Padding 顶 8 + 项 32 + 底线 1）"
    );
}

// ---------------------------------------------------------------------------
// 行为断言（40-acceptance #2/#3/#4/#5/#6/#7/#8/#15）
// ---------------------------------------------------------------------------

/// #2 选择行为：初始 selected=0（第一项 toggled=True）→ 点击第二项 →
/// selected==1 且第一项 toggled 翻转 False / 第二项 True；点击不触发
/// on_close（closed 空）。
#[test]
fn select_by_click() {
    let mut harness = build();
    harness.run();
    assert_eq!(harness.state().selected, 0, "初始 selected=0");
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Tab, TAB1)
            .accesskit_node()
            .toggled(),
        Some(egui::accesskit::Toggled::True),
        "初始第一项 selected 态（toggled 通道——research C.3）"
    );
    harness.get_by_role_and_label(Role::Tab, TAB2).click();
    harness.run();
    assert_eq!(harness.state().selected, 1, "点击第二项置 selected=1");
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Tab, TAB1)
            .accesskit_node()
            .toggled(),
        Some(egui::accesskit::Toggled::False),
        "第一项 selected 态翻转"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Tab, TAB2)
            .accesskit_node()
            .toggled(),
        Some(egui::accesskit::Toggled::True),
        "第二项进入选中态"
    );
    assert!(
        harness.state().closed.is_empty(),
        "选择点击不触发 on_close（回调面隔离）"
    );
}

/// #3 恒有选中钳制：selected=5 → 钳 2；usize::MAX → 钳 2（状态袋读回）；
/// len=0 时 selected 不动（7 保持）且 content 闭包不执行（content_runs
/// == 0——无选中项即无内容）。
#[test]
fn clamp_out_of_range() {
    let mut harness = build_with(Theme::Dark, 5, TabWidthMode::Equal);
    harness.run();
    assert_eq!(harness.state().selected, 2, "越界 5 钳到 len-1=2");

    let mut harness = build_with(Theme::Dark, usize::MAX, TabWidthMode::Equal);
    harness.run();
    assert_eq!(harness.state().selected, 2, "usize::MAX 钳到 len-1=2");

    let mut harness = build_empty();
    harness.run();
    assert_eq!(
        harness.state().selected,
        7,
        "len=0 时 selected 不动（不钳制不写 0——调用方状态保留）"
    );
    assert_eq!(
        harness.state().content_runs,
        0,
        "len=0 时 content 闭包不执行（无选中项即无内容）"
    );
    assert_eq!(
        harness.query_all_by_role(Role::Tab).count(),
        0,
        "len=0 时无 Tab 节点（条区仅底线 + Add 钮）"
    );
}

/// #4 关闭回调 + 命中隔离：点第二项关闭钮（注册序 = 项序，nth(1)）→
/// closed 收 [1] 且 selected 不变（关点不切所在 tab——状态袋双证）；
/// on_close=None 构造点击无 panic 无副作用。
#[test]
fn close_isolated() {
    let mut harness = build();
    harness.run();
    harness
        .get_all_by_label(CLOSE_LABEL)
        .nth(1)
        .expect("第二项关闭钮在档")
        .click();
    harness.run();
    assert_eq!(harness.state().closed, vec![1], "on_close 收第二项下标 1");
    assert_eq!(
        harness.state().selected,
        0,
        "关闭钮命中隔离：点击关闭钮不切换所在 tab"
    );

    let mut harness = build_no_callbacks();
    harness.run();
    harness
        .get_all_by_label(CLOSE_LABEL)
        .nth(1)
        .expect("on_close=None 时关闭钮仍在档")
        .click();
    harness.run();
    assert!(
        harness.state().closed.is_empty() && harness.state().selected == 0,
        "on_close=None 点击关闭钮无 panic 无副作用"
    );
}

/// #5 Add 回调：点 Add 钮 → added 计数 +1；on_add=None 时 Add 钮不渲染
/// （条区尾无「新建标签页」节点）。
#[test]
fn add_callback() {
    let mut harness = build();
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, ADD_LABEL)
        .click();
    harness.run();
    assert_eq!(harness.state().added, 1, "on_add 计数 +1（控件不自动加项）");

    let mut harness = build_no_callbacks();
    harness.run();
    assert_eq!(
        harness
            .query_all_by_role_and_label(Role::Button, ADD_LABEL)
            .count(),
        0,
        "on_add=None 时 Add 钮不渲染"
    );
}

/// #6 宽度档：Equal 下三项等宽（载体 = Tab 节点 rect 宽——a11y 节点
/// bounding box 与状态袋捕获同源）且落在 clamp [100, 240]；SizeToContent
/// 下长标题项宽 > 短标题项宽（自然宽）。
#[test]
fn equal_width_clamped() {
    let mut harness = build_tabs(
        Theme::Dark,
        0,
        TabWidthMode::Equal,
        vec![
            TabItem::new(FOCUS_A),
            TabItem::new(FOCUS_B),
            TabItem::new(FOCUS_C),
        ],
        true,
        true,
    );
    harness.run();
    let w1 = harness
        .get_by_role_and_label(Role::Tab, FOCUS_A)
        .rect()
        .width();
    let w2 = harness
        .get_by_role_and_label(Role::Tab, FOCUS_B)
        .rect()
        .width();
    let w3 = harness
        .get_by_role_and_label(Role::Tab, FOCUS_C)
        .rect()
        .width();
    // a11y bounding box 是物理像素取整后的 rect（kittest rect() 除回 ppp）
    // ——相邻项各 1e-5 级取整差，等宽断言带 1px 容差
    assert!(
        (w1 - w2).abs() <= 1.0,
        "Equal 档三项等宽（甲/乙）：{w1} vs {w2}"
    );
    assert!(
        (w2 - w3).abs() <= 1.0,
        "Equal 档三项等宽（乙/丙）：{w2} vs {w3}"
    );
    assert!(
        (100.0..=240.0).contains(&w1),
        "等分宽落在 clamp [TAB_ITEM_MIN_WIDTH, TAB_ITEM_MAX_WIDTH]：{w1}"
    );
}

#[test]
fn size_to_content_natural_width() {
    // 同构两项（同 closable、同无图标）只差标题长度——自然宽随文本长增长
    let mut harness = build_tabs(
        Theme::Dark,
        0,
        TabWidthMode::SizeToContent,
        vec![TabItem::new(FOCUS_A), TabItem::new("相当长的标签标题文本")],
        true,
        true,
    );
    harness.run();
    let short = harness
        .get_by_role_and_label(Role::Tab, FOCUS_A)
        .rect()
        .width();
    let long = harness
        .get_by_role_and_label(Role::Tab, "相当长的标签标题文本")
        .rect()
        .width();
    assert!(
        long > short,
        "SizeToContent 长标题项宽（{long}）> 短标题项宽（{short}）"
    );
}

/// #7 键盘 ←/→ 焦点移动（全 enabled 集）：第二项 focus() → run 落定 →
/// ArrowRight → 第三项获焦点且 selected 不变（移焦点非选择直译）；第二
/// 项 ArrowLeft → 第一项；第一项 ArrowLeft 回绕到第三项。时序注：focus
/// 与按键间 run() 落定一帧——方向键焦点锁（set_focus_lock_filter）聚焦
/// 次帧生效（slider 同款机制），同帧连发会被 egui 内建空间导航抢先。
#[test]
fn arrow_focus_moves() {
    let mut harness = build_focusable();
    harness.run();
    harness.get_by_role_and_label(Role::Tab, FOCUS_B).focus();
    harness.run(); // 聚焦落定（焦点锁次帧生效）
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Tab, FOCUS_C)
            .is_focused(),
        "ArrowRight 移焦点到右邻（非选择）"
    );
    assert_eq!(harness.state().selected, 0, "←/→ 焦点移动不改变 selected");

    harness.get_by_role_and_label(Role::Tab, FOCUS_B).focus();
    harness.run();
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Tab, FOCUS_A)
            .is_focused(),
        "ArrowLeft 移焦点到左邻"
    );

    harness.get_by_role_and_label(Role::Tab, FOCUS_A).focus();
    harness.run();
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Tab, FOCUS_C)
            .is_focused(),
        "ArrowLeft 自首项回绕到末项"
    );
}

/// #7 后半 + #15 前半：Space 确认选择（聚焦合成点击白得）。
#[test]
fn space_selects_focused_tab() {
    let mut harness = build_focusable();
    harness.run();
    harness.get_by_role_and_label(Role::Tab, FOCUS_B).focus();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(
        harness.state().selected,
        1,
        "Space 提交焦点 tab 选择（白得）"
    );
}

/// #15 disabled 项行为（默认集第三项 enabled=false）：点击 → selected
/// 不变；第二项 ArrowRight 跳过 disabled 第三项回绕到第一项；a11y 节点
/// enabled=false 透传（is_disabled 通道）。
#[test]
fn disabled_tab_skipped() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::Tab, TAB3).click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        0,
        "点击 disabled 项不改变 selected（点击不响应）"
    );
    assert!(
        harness
            .get_by_role_and_label(Role::Tab, TAB3)
            .accesskit_node()
            .is_disabled(),
        "a11y 节点 enabled=false 透传（Disabled 落树）"
    );

    harness.get_by_role_and_label(Role::Tab, TAB2).focus();
    harness.run(); // 聚焦落定（焦点锁次帧生效——arrow_focus_moves 时序注）
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness.get_by_role_and_label(Role::Tab, TAB1).is_focused(),
        "ArrowRight 跳过 disabled 第三项回绕到第一项"
    );
    assert!(
        !harness.get_by_role_and_label(Role::Tab, TAB3).is_focused(),
        "disabled 项不被 ←/→ 聚焦"
    );
}

/// #8 a11y：条区 TabList 唯一命中；Tab×3 节点在档（label = 标题）；关闭
/// 钮 Button「关闭」×2（文件/编辑均 closable）、Add 钮 Button「新建标签
/// 页」在档；内容区 TabPanel 在档。
#[test]
fn a11y_roles() {
    let mut harness = build();
    harness.run();
    assert_eq!(
        harness.get_all_by_role(Role::TabList).count(),
        1,
        "条区 TabList 唯一"
    );
    assert_eq!(harness.get_all_by_role(Role::Tab).count(), 3, "Tab×3");
    for label in [TAB1, TAB2, TAB3] {
        let node = harness.get_by_role_and_label(Role::Tab, label);
        assert_eq!(
            node.accesskit_node().role(),
            Role::Tab,
            "项节点 Role = Tab + label = {label}"
        );
    }
    assert_eq!(
        harness
            .get_all_by_role_and_label(Role::Button, CLOSE_LABEL)
            .count(),
        2,
        "关闭钮 Button「关闭」×2（closable 项数）"
    );
    assert_eq!(
        harness
            .get_all_by_role_and_label(Role::Button, ADD_LABEL)
            .count(),
        1,
        "Add 钮 Button「新建标签页」在档"
    );
    assert_eq!(
        harness.get_all_by_role(Role::TabPanel).count(),
        1,
        "内容区 TabPanel 在档（连内容区封装——决策 4）"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #10）：9 张 = dark×6（rest / selected-hover /
// pressed / close-hover / focused / size-to-content）+ light×3（rest /
// selected-hover / pressed），名 `tab-view-{theme}-{state}`。
//
// 逐张构造参数钉死（50-plan 快照清单）：rest = build() 直拍；
// selected-hover = hover_at 选中项文本列中心（right-40 避开关闭钮命中区
// 32px）；pressed = hover_at 未选中项 → drag_at 按下不释放；close-hover =
// hover_at 第二项关闭钮中心 → run → set_render_cursor(false)；focused =
// focus() 直连；size-to-content = build_with(.., SizeToContent) 直拍；
// light 三张 = build_with(Light, ..) 参数化。无动画全直拍（官方四态瞬时
// ——research A.8）。多快照 RENDER_LOCK 串行家规。
// ---------------------------------------------------------------------------

fn snap(mut harness: egui_kittest::Harness<'static, TabState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

/// 项文本列中心（hover/pressed 规程用——right-40 避开关闭钮命中区右
/// 32px + margin 4，命中隔离先例同款）
fn item_text_center(harness: &egui_kittest::Harness<'static, TabState>, label: &str) -> egui::Pos2 {
    let rect = harness.get_by_role_and_label(Role::Tab, label).rect();
    egui::pos2(rect.right() - 40.0, rect.center().y)
}

/// 第二项关闭钮中心（close-hover 规程用——注册序 = 项序，nth(1)）
fn close_center(harness: &egui_kittest::Harness<'static, TabState>) -> egui::Pos2 {
    harness
        .get_all_by_label(CLOSE_LABEL)
        .nth(1)
        .expect("第二项关闭钮在档")
        .rect()
        .center()
}

/// selected-hover 态规程：hover 选中项文本列中心 → run →
/// set_render_cursor(false)
fn selected_hovered(theme: Theme) -> egui_kittest::Harness<'static, TabState> {
    let mut harness = build_with(theme, 0, TabWidthMode::Equal);
    let pos = item_text_center(&harness, TAB1);
    harness.hover_at(pos);
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// pressed 态规程（menu_item_pressed 家规）：hover_at 未选中项文本列中心
/// → drag_at 同点按下不释放
fn tab_pressed(theme: Theme) -> egui_kittest::Harness<'static, TabState> {
    let mut harness = build_with(theme, 0, TabWidthMode::Equal);
    let pos = item_text_center(&harness, TAB2);
    harness.hover_at(pos);
    harness.drag_at(pos); // 按下不释放：无对应 drop_at
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// focused 态规程（check_box focused 家规）：focus() 直连——指针不入场，
/// 焦点环独占图
fn tab_focused() -> egui_kittest::Harness<'static, TabState> {
    let harness = build();
    harness.get_by_role_and_label(Role::Tab, TAB1).focus();
    harness
}

// ---- dark 6 张 ----

/// dark-rest：选中项 0（icon + closable）+ 未选中项 2（closable / 非
/// closable disabled）
#[test]
fn snapshot_tab_view_dark_rest() {
    snap(build(), "tab-view-dark-rest");
}

/// dark-selected-hover：hover 选中项——底/前景均不变档实证
#[test]
fn snapshot_tab_view_dark_selected_hover() {
    snap(
        selected_hovered(Theme::Dark),
        "tab-view-dark-selected-hover",
    );
}

/// dark-pressed：按下未选中项（pressed 底 + 前景退 muted）
#[test]
fn snapshot_tab_view_dark_pressed() {
    snap(tab_pressed(Theme::Dark), "tab-view-dark-pressed");
}

/// dark-close-hover：hover 关闭钮——Subtle hover 底（selected-hover/
/// pressed 同款规程：run 落定后合成光标不入图）
#[test]
fn snapshot_tab_view_dark_close_hover() {
    let mut harness = build();
    let pos = close_center(&harness);
    harness.hover_at(pos);
    harness.run();
    harness.set_render_cursor(false);
    snap(harness, "tab-view-dark-close-hover");
}

/// dark-focused：键盘焦点选中项（焦点环环角 4）
#[test]
fn snapshot_tab_view_dark_focused() {
    snap(tab_focused(), "tab-view-dark-focused");
}

/// dark-size-to-content：SizeToContent 档自然宽对比 Equal 等分
#[test]
fn snapshot_tab_view_dark_size_to_content() {
    snap(
        build_with(Theme::Dark, 0, TabWidthMode::SizeToContent),
        "tab-view-dark-size-to-content",
    );
}

// ---- light 3 张 ----

#[test]
fn snapshot_tab_view_light_rest() {
    snap(
        build_with(Theme::Light, 0, TabWidthMode::Equal),
        "tab-view-light-rest",
    );
}

#[test]
fn snapshot_tab_view_light_selected_hover() {
    snap(
        selected_hovered(Theme::Light),
        "tab-view-light-selected-hover",
    );
}

#[test]
fn snapshot_tab_view_light_pressed() {
    snap(tab_pressed(Theme::Light), "tab-view-light-pressed");
}
