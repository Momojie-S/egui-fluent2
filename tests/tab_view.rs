//! tab_view 行为断言 + 规格值断言 + 快照矩阵（迭代规格
//! .temp/changes/2026-11-19-tab-view/）。
//!
//! 断言十条（40-acceptance #1/#2/#3/#4/#5/#6/#7/#8/#15 + palette #9 经
//! tests/palette.rs）+ 规格值断言（二十三常量值前置块照 50-plan == 40
//! 同源逐字）+ 快照矩阵 9 张（dark×6 + light×3，#10）。迭代㊻ 追加：溢出滚动
//! 断言 38 条（前缀 `tso_`，其中读字形色的六条带 `tso_glyph_` 前缀）+ 快照 8 张
//! （`tab-view-overflow-*`）；关页签、加页签相关的断言由测试自己换页签集。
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
use std::time::Duration;

use egui::accesskit::Role;
use egui::{
    Key, Layout, Modifiers, MouseWheelSource, MouseWheelUnit, Rect, Theme, TouchPhase, UiBuilder,
    Vec2, Vec2b, ViewportId, pos2, vec2,
};
use egui_kittest::kittest::{NodeT, Queryable};

use egui_fluent2::{DARK, ScrollViewer, TabItem, TabWidthMode};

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

// ---------------------------------------------------------------------------
// 溢出滚动断言（迭代㊻，.temp/changes/2026-12-12-tabbar-overflow/；测试名前缀
// `tso_`）。载体代号与期望值逐字取 10-ui §10，值前置块照 50-plan §3：夹具 =
// CentralPanel 里直调 tab_view、深色主题、兜底字体链、像素比 1.0（载体 L、M
// 例外，见各自 builder）；面板两层 8 像素内边距 → 内容起点 (16,16)、可用宽 =
// 窗宽 − 32；页签标题「标签0」起编号、全部可关可用。整数边缘（16、66、101…）
// 逐值相等。helper 随消费它的断言写入（用不到的 helper 是死代码告警）。
//
// 点击规程 `tso_click_at`：移入、按下、松开三个事件逐帧，再 `run()` 收敛。滚动
// 钮没有无障碍节点——钮的矩形由「条区矩形 + 常量」推出（`tso_inc_rect`）。
// ---------------------------------------------------------------------------

/// 溢出夹具状态袋：页签集与宽度档住在这里（关页签后由测试删项——删项归
/// 调用方）。`TabWidthMode` 没有实现 Default，这里手写（mode 取 Equal）
struct TsoState {
    selected: usize,
    closed: Vec<usize>,
    added: usize,
    content_runs: usize,
    /// 内容闭包里按自动 id 存的计数抄到这里（ID1 用）
    content_probe: u32,
    tabs: Vec<TabItem>,
    mode: TabWidthMode,
}

impl TsoState {
    /// 状态袋构造：给定页签集与初始选中下标，宽度档取 Equal
    fn new(tabs: Vec<TabItem>, selected: usize) -> Self {
        Self {
            selected,
            closed: Vec::new(),
            added: 0,
            content_runs: 0,
            content_probe: 0,
            tabs,
            mode: TabWidthMode::Equal,
        }
    }
}

/// 「标签0」起的页签集：全部可关、全部可用（10-ui §10.1）
fn tso_tabs(n: usize) -> Vec<TabItem> {
    tso_named_tabs(n, "标签")
}

/// 「{prefix}0」起的页签集（载体 M 右边用「乙签」——两边标签不重名，测试
/// 才点得准）
fn tso_named_tabs(n: usize, prefix: &str) -> Vec<TabItem> {
    (0..n)
        .map(|i| TabItem::new(format!("{prefix}{i}")))
        .collect()
}

/// 「A」「B」…起的短标题页签集（载体 F）。选中项右缘的期望值 201 是「滚到视区
/// 右缘再让出加宽量 5」推出来的，与标题长短无关；长标题的页签比视区宽，读数要
/// 另算（10-ui §10.1）
fn tso_short_tabs(n: usize) -> Vec<TabItem> {
    (0..n)
        .map(|i| TabItem::new(char::from(b'A' + i as u8).to_string()))
        .collect()
}

/// 溢出夹具：与现役 build_tabs 同构（allow_missing_glyphs / snapshot_opts /
/// context_setup / CentralPanel 直调 tab_view）。页签集与宽度档读 state，测试
/// 能在两帧之间换项集、切宽度档；step_dt = Some 时走 with_step_dt
#[allow(clippy::too_many_arguments)]
fn tso_build(
    size: Vec2,
    theme: Theme,
    mode: TabWidthMode,
    tabs: Vec<TabItem>,
    selected: usize,
    with_close: bool,
    with_add: bool,
    step_dt: Option<f32>,
) -> egui_kittest::Harness<'static, TsoState> {
    let mut state = TsoState::new(tabs, selected);
    state.mode = mode;
    tso_harness(size, theme, with_close, with_add, step_dt, state, false)
}

/// 载体 L 专用：窗 300×240，内容闭包换成一个不给盐的纵向 ScrollViewer
/// （max_height(90.0)、auto_shrink(false, true)），里面 20 行「行0」–「行19」
fn tso_build_l(tabs: Vec<TabItem>, selected: usize) -> egui_kittest::Harness<'static, TsoState> {
    tso_harness(
        vec2(300.0, 240.0),
        Theme::Dark,
        true,
        true,
        None,
        TsoState::new(tabs, selected),
        true,
    )
}

/// 两个 builder 共用的夹具主体：scrolled_content = true 时内容闭包是载体 L 的
/// 滚动视图，否则只有一行标签。内容闭包另带一处探针（不占界面）：按内容区
/// 子界面的自动 id 存一个每帧加一的计数——id 变了它就归零（ID1 用）
#[allow(clippy::too_many_arguments)]
fn tso_harness(
    size: Vec2,
    theme: Theme,
    with_close: bool,
    with_add: bool,
    step_dt: Option<f32>,
    state: TsoState,
    scrolled_content: bool,
) -> egui_kittest::Harness<'static, TsoState> {
    let mut builder = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(size)
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup);
    if let Some(dt) = step_dt {
        builder = builder.with_step_dt(dt);
    }
    builder.build_ui_state(
        move |ui, state: &mut TsoState| {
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
                    state.mode,
                    &state.tabs,
                    on_close.as_mut(),
                    on_add.as_mut(),
                    |ui, sel| {
                        state.content_runs += 1;
                        let probe_id = ui.auto_id_with("tso_probe");
                        let count = ui.ctx().memory_mut(|mem| {
                            let count = mem.data.get_temp::<u32>(probe_id).unwrap_or(0) + 1;
                            mem.data.insert_temp(probe_id, count);
                            count
                        });
                        state.content_probe = count;
                        if scrolled_content {
                            // 不给盐的纵向滚动视图——「可滚动的页签内容」的常用写法
                            ScrollViewer::new()
                                .vertical()
                                .max_height(90.0)
                                .auto_shrink(Vec2b::new(false, true))
                                .show(ui, |ui| {
                                    for i in 0..20 {
                                        ui.label(format!("行{i}"));
                                    }
                                });
                        } else {
                            ui.label(format!("内容区：第 {sel} 页"));
                        }
                    },
                );
            });
        },
        state,
    )
}

/// 载体 M 专用：窗 640×120，CentralPanel 里并排两个不给盐的 scope（各 300
/// 宽，起点 (16,16) 与 (324,16)——16 来自 CentralPanel 的内边距），各调一次
/// tab_view；状态是两个 TsoState（下标 0 左、1 右）
fn tso_build_m(
    left: Vec<TabItem>,
    right: Vec<TabItem>,
) -> egui_kittest::Harness<'static, Vec<TsoState>> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(640.0, 120.0))
        .with_theme(Theme::Dark)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut Vec<TsoState>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    for (side, panel) in state.iter_mut().enumerate() {
                        ui.scope_builder(
                            UiBuilder::new()
                                .max_rect(Rect::from_min_size(
                                    pos2(16.0 + 308.0 * side as f32, 16.0),
                                    vec2(300.0, 90.0),
                                ))
                                .layout(Layout::top_down(egui::Align::Min)),
                            |ui| {
                                // panel 是这一侧的状态袋：闭包按字段各自捕获
                                let tag = if side == 0 { "左" } else { "右" };
                                let mut on_close: Option<Box<dyn FnMut(usize)>> =
                                    Some(Box::new(|idx: usize| panel.closed.push(idx)));
                                let mut on_add: Option<Box<dyn FnMut()>> =
                                    Some(Box::new(|| panel.added += 1));
                                egui_fluent2::tab_view(
                                    ui,
                                    &mut panel.selected,
                                    TabWidthMode::Equal,
                                    &panel.tabs,
                                    on_close.as_mut(),
                                    on_add.as_mut(),
                                    |ui, sel| {
                                        panel.content_runs += 1;
                                        ui.label(format!("{tag}内容 {sel}"));
                                    },
                                );
                            },
                        );
                    }
                });
            },
            vec![TsoState::new(left, 0), TsoState::new(right, 0)],
        )
}

/// 节点矩形写成 [左, 上, 宽, 高]
fn tso_quad(rect: Rect) -> [f32; 4] {
    [rect.left(), rect.top(), rect.width(), rect.height()]
}

/// 页签节点矩形 [左, 上, 宽, 高]（状态类型任意——载体 M 的状态是 Vec<TsoState>）
fn tso_tab<S>(h: &egui_kittest::Harness<'static, S>, label: &str) -> [f32; 4] {
    tso_quad(h.get_by_role_and_label(Role::Tab, label).rect())
}

/// 页签节点左缘
fn tso_tab_left<S>(h: &egui_kittest::Harness<'static, S>, label: &str) -> f32 {
    h.get_by_role_and_label(Role::Tab, label).rect().left()
}

/// 页签节点右缘
fn tso_tab_right<S>(h: &egui_kittest::Harness<'static, S>, label: &str) -> f32 {
    h.get_by_role_and_label(Role::Tab, label).rect().right()
}

/// 条区（Role::TabList）节点矩形——单个条区的载体用；载体 M 有两个条区，
/// 那里取 get_all_by_role(Role::TabList).next()
fn tso_strip<S>(h: &egui_kittest::Harness<'static, S>) -> Rect {
    h.get_by_role(Role::TabList).rect()
}

/// 加页签钮节点矩形（与滚动钮不同——它有无障碍节点）
fn tso_add<S>(h: &egui_kittest::Harness<'static, S>) -> Rect {
    h.get_by_role_and_label(Role::Button, ADD_LABEL).rect()
}

/// 右滚动钮矩形，由条区矩形 + 常量推出：顶 = 条区底 − 1（底线行）− 下内距 −
/// 钮高；左缘 = 视区右缘 + 内侧内距，视区右缘 = 条区右缘 − 加页签钮保留宽 −
/// （外侧内距 + 钮宽 + 内侧内距）。载体 M 的条区矩形由调用方给
fn tso_inc_rect_in(strip: Rect, with_add: bool) -> Rect {
    let reserve = if with_add {
        egui_fluent2::TAB_ADD_PADDING_LEFT + egui_fluent2::TAB_ADD_WIDTH
    } else {
        0.0
    };
    let container = egui_fluent2::TAB_SCROLL_BUTTON_PADDING_OUTER
        + egui_fluent2::TAB_SCROLL_BUTTON_WIDTH
        + egui_fluent2::TAB_SCROLL_BUTTON_PADDING_INNER;
    Rect::from_min_size(
        pos2(
            strip.right() - reserve - container + egui_fluent2::TAB_SCROLL_BUTTON_PADDING_INNER,
            strip.bottom()
                - 1.0
                - egui_fluent2::TAB_SCROLL_BUTTON_PADDING_BOTTOM
                - egui_fluent2::TAB_SCROLL_BUTTON_HEIGHT,
        ),
        vec2(
            egui_fluent2::TAB_SCROLL_BUTTON_WIDTH,
            egui_fluent2::TAB_SCROLL_BUTTON_HEIGHT,
        ),
    )
}

/// 右滚动钮矩形（单个条区的载体）
fn tso_inc_rect<S>(h: &egui_kittest::Harness<'static, S>, with_add: bool) -> Rect {
    tso_inc_rect_in(tso_strip(h), with_add)
}

/// 点击规程：移入 → 按下 → 松开三个事件逐帧（step 一次出三帧）→ run 收敛
fn tso_click_at<S>(h: &mut egui_kittest::Harness<'static, S>, pos: egui::Pos2) {
    h.hover_at(pos);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    h.step();
    h.run();
}

/// 条区上的纵向滚轮规程（[T-sv] wheel_scroll 同构：先零增量 Start 再带增量
/// Move，增量 (0,−60)）；指针先移到 (150,40)。shift = true 时按下 Shift 修饰键
/// （输入状态里真的按着），并且两个滚轮事件自带 SHIFT；发完 run 收敛
fn tso_wheel_on_strip(h: &mut egui_kittest::Harness<'static, TsoState>, shift: bool) {
    h.hover_at(pos2(150.0, 40.0));
    let modifiers = if shift {
        Modifiers::SHIFT
    } else {
        Modifiers::NONE
    };
    if shift {
        h.event(egui::Event::ModifiersChanged(Modifiers::SHIFT));
    }
    for (phase, delta) in [
        (TouchPhase::Start, Vec2::ZERO),
        (TouchPhase::Move, vec2(0.0, -60.0)),
    ] {
        h.event(egui::Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta,
            phase,
            source: MouseWheelSource::Wheel,
            modifiers,
        });
    }
    if shift {
        h.event(egui::Event::ModifiersChanged(Modifiers::NONE));
    }
    h.run();
}

/// C1 十枚公开常量值前置逐字（50-plan §3.2；滚动钮几何、步进、按住重复、两端
/// 判定阈值）
#[test]
fn tso_ten_constants_match_spec() {
    assert_eq!(egui_fluent2::TAB_SCROLL_BUTTON_WIDTH, 32.0);
    assert_eq!(egui_fluent2::TAB_SCROLL_BUTTON_HEIGHT, 24.0);
    assert_eq!(egui_fluent2::TAB_SCROLL_BUTTON_FONT_SIZE, 8.0);
    assert_eq!(egui_fluent2::TAB_SCROLL_BUTTON_PADDING_OUTER, 8.0);
    assert_eq!(egui_fluent2::TAB_SCROLL_BUTTON_PADDING_INNER, 3.0);
    assert_eq!(egui_fluent2::TAB_SCROLL_BUTTON_PADDING_BOTTOM, 3.0);
    assert_eq!(egui_fluent2::TAB_SCROLL_STEP, 50.0);
    assert_eq!(egui_fluent2::TAB_SCROLL_REPEAT_DELAY_SECS, 0.05);
    assert_eq!(egui_fluent2::TAB_SCROLL_REPEAT_INTERVAL_SECS, 0.10);
    assert_eq!(egui_fluent2::TAB_SCROLL_EDGE_THRESHOLD, 0.1);
}

/// G1 溢出几何（载体 A：窗 300×120、Equal、6 项、双回调）：条区 [16,16] 268×41；
/// 首个页签 [66,24] 100×32（视区左缘 59 + 首端内距 7）；末项「标签5」左缘 566；
/// 加页签钮钉在条区右端 [252,29] 32×24；Tab 节点 6 个（10-ui §10.2）
#[test]
fn tso_overflow_geometry() {
    let mut harness = tso_build(
        vec2(300.0, 120.0),
        Theme::Dark,
        TabWidthMode::Equal,
        tso_tabs(6),
        0,
        true,
        true,
        None,
    );
    harness.run();
    assert_eq!(
        tso_quad(tso_strip(&harness)),
        [16.0, 16.0, 268.0, 41.0],
        "G1：条区矩形 [左, 上, 宽, 高]"
    );
    assert_eq!(
        tso_tab(&harness, "标签0"),
        [66.0, 24.0, 100.0, 32.0],
        "G1：首个页签「标签0」矩形"
    );
    assert_eq!(
        tso_tab_left(&harness, "标签5"),
        566.0,
        "G1：末项「标签5」左缘"
    );
    assert_eq!(
        tso_quad(tso_add(&harness)),
        [252.0, 29.0, 32.0, 24.0],
        "G1：加页签钮矩形（钉在条区右端）"
    );
    assert_eq!(
        harness.query_all_by_role(Role::Tab).count(),
        6,
        "G1：Tab 节点数"
    );
}

/// G2 零漂移锚（载体 D：窗 640×120）：五项恰容走直排——「标签0」左缘 16、
/// 「标签4」右缘 589、加页签钮左缘 592；换成六项即进滚动路径——「标签0」左缘 66
#[test]
fn tso_fits_takes_direct_layout() {
    let mut harness = tso_build(
        vec2(640.0, 120.0),
        Theme::Dark,
        TabWidthMode::Equal,
        tso_tabs(5),
        0,
        true,
        true,
        None,
    );
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        16.0,
        "G2 五项：「标签0」左缘（直排，从条区左缘起排）"
    );
    assert_eq!(
        tso_tab_right(&harness, "标签4"),
        589.0,
        "G2 五项：「标签4」右缘"
    );
    assert_eq!(
        tso_add(&harness).left(),
        592.0,
        "G2 五项：加页签钮左缘（末项右缘 + 3）"
    );

    harness.state_mut().tabs = tso_tabs(6);
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        66.0,
        "G2 六项：「标签0」左缘（进滚动路径）"
    );
}

/// G3 缺陷回归（载体 B：窗 960×120、Equal、10 项与 12 项各一次）：溢出时点
/// 「+」能加页（现役加页签钮被挤出可点范围），钮钉在条区右端 [912,29]
#[test]
fn tso_add_button_clickable_when_overflow() {
    for n in [10, 12] {
        let mut harness = tso_build(
            vec2(960.0, 120.0),
            Theme::Dark,
            TabWidthMode::Equal,
            tso_tabs(n),
            0,
            true,
            true,
            None,
        );
        harness.run();
        harness
            .get_by_role_and_label(Role::Button, ADD_LABEL)
            .click();
        harness.run();
        assert_eq!(
            harness.state().added,
            1,
            "G3 载体 B × {n}：点加页签钮后 on_add 计数"
        );
        let add = tso_quad(tso_add(&harness));
        assert_eq!(
            (add[0], add[1]),
            (912.0, 29.0),
            "G3 载体 B × {n}：加页签钮左上角"
        );
    }
}

/// ID1 自动 id 跨路径一致（载体 K：窗 480×120；4 项 → 6 项 → 4 项，直排 →
/// 滚动 → 直排）：内容里按自动 id 存的计数不丢。内容闭包每帧把「上次的值 +
/// 1」存回并抄进 content_probe，三步之后计数恒等于内容闭包执行次数（真实数字
/// 随帧数变，断言是相等比较）
#[test]
fn tso_content_id_stable_across_paths() {
    let mut harness = tso_build(
        vec2(480.0, 120.0),
        Theme::Dark,
        TabWidthMode::Equal,
        tso_tabs(4),
        0,
        true,
        true,
        None,
    );
    harness.run();
    harness.state_mut().tabs = tso_tabs(6);
    harness.run();
    harness.state_mut().tabs = tso_tabs(4);
    harness.run();
    let probe = harness.state().content_probe as usize;
    let runs = harness.state().content_runs;
    assert_eq!(
        probe, runs,
        "ID1：三步之后按自动 id 存的计数应等于内容闭包执行次数（计数归零 = 切路径时自动 id 变了）"
    );
}

/// ID2 条区的滚动状态不与别处撞号：页签内容里放一个不给盐的滚动视图（载体
/// L）、同一个父界面里并排两个 tab_view（载体 M），三处滚动互不影响。载体 L：
/// 点右钮一次「标签0」左缘 16；内容页滚轮后「行19」上移 300 以上；再点九次
/// 「标签5」贴视区右缘 [101,24]、「标签0」左缘 −399、「行19」矩形不变。载体
/// M：点左条区右钮一次，左「标签0」左缘 16、右「乙签0」左缘 374（不动）
#[test]
fn tso_scroll_state_isolated() {
    // (a) 载体 L：条区溢出 + 页签内容是一个不给盐的纵向滚动视图
    let mut harness = tso_build_l(tso_tabs(6), 0);
    harness.run();
    let inc = tso_inc_rect(&harness, true).center();
    tso_click_at(&mut harness, inc);
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        16.0,
        "ID2 载体 L：点右钮一次后「标签0」左缘（偏移 50）"
    );
    let before = harness.get_by_label("行19").rect();
    harness.hover_at(pos2(150.0, 110.0));
    harness.step();
    harness.event(egui::Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, -5000.0),
        phase: TouchPhase::Move,
        source: MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    });
    harness.run_steps(12);
    let scrolled = harness.get_by_label("行19").rect();
    assert!(
        before.top() - scrolled.top() >= 300.0,
        "ID2 载体 L：内容页滚轮后「行19」上移量应 ≥ 300（撞号时内容页滚不动），实测 {}",
        before.top() - scrolled.top()
    );
    for _ in 0..9 {
        let inc = tso_inc_rect(&harness, true).center();
        tso_click_at(&mut harness, inc);
    }
    assert_eq!(
        tso_tab(&harness, "标签5"),
        [101.0, 24.0, 100.0, 32.0],
        "ID2 载体 L：再点右钮九次后「标签5」矩形（贴视区右缘）"
    );
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        -399.0,
        "ID2 载体 L：再点右钮九次后「标签0」左缘（偏移 465）"
    );
    let after = harness.get_by_label("行19").rect();
    assert_eq!(
        tso_quad(after),
        tso_quad(scrolled),
        "ID2 载体 L：条区滚到贴右端后「行19」矩形应与内容页滚到底时相同"
    );

    // (b) 载体 M：同一个父界面下并排两个 tab_view（宿主都是不给盐的 scope）
    let mut harness = tso_build_m(tso_tabs(6), tso_named_tabs(6, "乙签"));
    harness.run();
    let left_strip = harness
        .get_all_by_role(Role::TabList)
        .next()
        .expect("载体 M：左侧条区在档")
        .rect();
    tso_click_at(&mut harness, tso_inc_rect_in(left_strip, true).center());
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        16.0,
        "ID2 载体 M：点左条区右钮一次后左「标签0」左缘（偏移 50）"
    );
    assert_eq!(
        tso_tab_left(&harness, "乙签0"),
        374.0,
        "ID2 载体 M：点左条区右钮一次后右「乙签0」左缘应不动（撞号时跟着动）"
    );
}

/// X3 Shift + 纵向滚轮滚条区（载体 A；egui 默认行为，条区进了滚动载体才成立）：
/// 指针移到 (150,40)，按下 Shift、发零增量开始事件与增量 (0,−60) 的移动事件、
/// 松开 Shift，run 收敛后「标签0」左缘 6（偏移 60）
#[test]
fn tso_shift_wheel_scrolls_strip() {
    let mut harness = tso_build(
        vec2(300.0, 120.0),
        Theme::Dark,
        TabWidthMode::Equal,
        tso_tabs(6),
        0,
        true,
        true,
        None,
    );
    harness.run();
    tso_wheel_on_strip(&mut harness, true);
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        6.0,
        "X3：Shift + 滚轮、run 收敛后「标签0」左缘"
    );
}

// ---------------------------------------------------------------------------
// 阶段二（T2-1）：滚动钮、步进与按住重复、重入归零——N 组 12 条 + B4 + X2 +
// 守卫条 X4。期望值逐字取 10-ui §10，驱动逐字取 50-plan §3.4。
//
// 取图规程 `tso_render`：RENDER_LOCK 串行 → set_render_cursor(false)（合成光标
// 不入图）→ run → render。按住规程 `tso_press_at`：只入队按下事件并走一帧，记
// 第 0 帧；按住期间只 `step()`、绝不 `run()`——按住时控件每帧请求重画，`run()`
// 会一直步进到超限报错。测 50 / 100 毫秒的按住重复用步长 5 毫秒（kittest 默认
// 步长 0.25 秒）。页签节点矩形读的是画面，比偏移读数晚一帧（20-api E6）——
// 按住断言的取样帧都取在两次重复之间。
//
// 滚动钮没有无障碍节点：钮态读字形色（启用 `text_secondary`、禁用
// `text_muted`），几何读悬停底 / 按住底的精确色包围盒。取色范围用半开整数区间
// [x0,x1) × [y0,y1)；按住底的搜索范围上界取 y=56，不含底线行——深色下
// `pressed_bg` 与 `border_default` 同值，带上就成了空断言。
// ---------------------------------------------------------------------------

/// 按住断言的帧步长 5 毫秒（载体 A、C、G 的按住段）
const TSO_STEP_DT: f32 = 0.005;

/// 载体 A 的左滚动钮 / 右滚动钮取色范围（半开整数区间 [x0,x1) × [y0,y1)；
/// 钮 32×24，左钮 [24,29]、右钮 [209,29]——10-ui §10.2）。载体 C 与载体 A 同几何
const TSO_DEC_RANGE: [u32; 4] = [24, 56, 29, 53];
const TSO_INC_RANGE: [u32; 4] = [209, 241, 29, 53];

/// 载体 A：窗 300×120、Equal、6 项、双回调；`step_dt` 传 Some 时用于按住断言
fn tso_build_a(step_dt: Option<f32>) -> egui_kittest::Harness<'static, TsoState> {
    tso_build(
        vec2(300.0, 120.0),
        Theme::Dark,
        TabWidthMode::Equal,
        tso_tabs(6),
        0,
        true,
        true,
        step_dt,
    )
}

/// 载体 C：窗 300×120、Equal、4 项、双回调（按住到贴右端——滚动上限 265）
fn tso_build_c(step_dt: Option<f32>) -> egui_kittest::Harness<'static, TsoState> {
    tso_build(
        vec2(300.0, 120.0),
        Theme::Dark,
        TabWidthMode::Equal,
        tso_tabs(4),
        0,
        true,
        true,
        step_dt,
    )
}

/// 载体 G：窗 300×120、Equal、20 项、双回调、步长 5 毫秒（按住重复节奏、
/// 重画预约）
fn tso_build_g() -> egui_kittest::Harness<'static, TsoState> {
    tso_build(
        vec2(300.0, 120.0),
        Theme::Dark,
        TabWidthMode::Equal,
        tso_tabs(20),
        0,
        true,
        true,
        Some(TSO_STEP_DT),
    )
}

/// 左滚动钮矩形，由条区矩形 + 常量推出（滚动钮没有无障碍节点）：左缘 = 条区
/// 左缘 + 外侧内距；顶 = 条区底 − 1（底线行）− 下内距 − 钮高
fn tso_dec_rect<S>(h: &egui_kittest::Harness<'static, S>) -> Rect {
    let strip = tso_strip(h);
    Rect::from_min_size(
        pos2(
            strip.left() + egui_fluent2::TAB_SCROLL_BUTTON_PADDING_OUTER,
            strip.bottom()
                - 1.0
                - egui_fluent2::TAB_SCROLL_BUTTON_PADDING_BOTTOM
                - egui_fluent2::TAB_SCROLL_BUTTON_HEIGHT,
        ),
        vec2(
            egui_fluent2::TAB_SCROLL_BUTTON_WIDTH,
            egui_fluent2::TAB_SCROLL_BUTTON_HEIGHT,
        ),
    )
}

/// 只入队按下事件并走一帧——按住期间的第 0 帧（N7、N8、N10–N12）
fn tso_press_at<S>(h: &mut egui_kittest::Harness<'static, S>, pos: egui::Pos2) {
    h.event(egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    h.step();
}

/// 按住推进：逐 `step()` 到第 `total` 帧；给了 `move_at` 时，那一帧先把指针移到
/// `to`（N11、N12 的「按住期间指针移动」驱动）
fn tso_hold_steps<S>(
    h: &mut egui_kittest::Harness<'static, S>,
    total: usize,
    move_at: Option<usize>,
    to: egui::Pos2,
) {
    for k in 1..=total {
        if move_at == Some(k) {
            h.hover_at(to);
        }
        h.step();
    }
}

/// 半开整数区间 [x0,x1) × [y0,y1) 内等于 `c` 的像素数
fn tso_rgb_count(
    img: &image::RgbaImage,
    x0: u32,
    x1: u32,
    y0: u32,
    y1: u32,
    c: egui::Color32,
) -> usize {
    let mut n = 0;
    for y in y0..y1.min(img.height()) {
        for x in x0..x1.min(img.width()) {
            n += (img.get_pixel(x, y).0 == c.to_array()) as usize;
        }
    }
    n
}

/// 同一范围内颜色 `c` 的精确色包围盒（最小 x、最小 y、最大 x + 1、最大 y + 1）；
/// 范围内没有这种颜色时为 None
fn tso_rgb_bbox(
    img: &image::RgbaImage,
    x0: u32,
    x1: u32,
    y0: u32,
    y1: u32,
    c: egui::Color32,
) -> Option<Rect> {
    let (mut xa, mut ya, mut xb, mut yb) = (u32::MAX, u32::MAX, 0, 0);
    for y in y0..y1.min(img.height()) {
        for x in x0..x1.min(img.width()) {
            if img.get_pixel(x, y).0 == c.to_array() {
                xa = xa.min(x);
                ya = ya.min(y);
                xb = xb.max(x + 1);
                yb = yb.max(y + 1);
            }
        }
    }
    (xb > 0).then(|| Rect::from_min_max(pos2(xa as f32, ya as f32), pos2(xb as f32, yb as f32)))
}

/// 钮范围内的字形色断言：「有」= 像素数 > 0，「无」= 像素数 == 0（像素个数随
/// 字体源变，不入断言——10-ui §10.4）
fn tso_assert_glyph(
    img: &image::RgbaImage,
    range: [u32; 4],
    color: egui::Color32,
    color_name: &str,
    present: bool,
    what: &str,
) {
    let [x0, x1, y0, y1] = range;
    let n = tso_rgb_count(img, x0, x1, y0, y1, color);
    let want = if present { "> 0" } else { "== 0" };
    assert!(
        (n > 0) == present,
        "{what}：范围 [{x0},{x1}) × [{y0},{y1}) 内 {color_name} 像素数 {n}（期望 {want}）"
    );
}

/// 行 `y` 上 `xs` 各列的像素都等于 `c`（X2 底线分段的逐点取色）
fn tso_assert_row(
    img: &image::RgbaImage,
    y: u32,
    xs: &[u32],
    c: egui::Color32,
    color_name: &str,
    what: &str,
) {
    for &x in xs {
        let px = img.get_pixel(x, y).0;
        assert_eq!(
            px,
            c.to_array(),
            "{what}：行 y={y} 处 x={x} 的像素（期望 {color_name}）"
        );
    }
}

/// 取图：RENDER_LOCK 串行 + set_render_cursor(false) + run 收敛 + render
fn tso_render<S>(h: &mut egui_kittest::Harness<'static, S>) -> image::RgbaImage {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    h.set_render_cursor(false);
    h.run();
    h.render().expect("渲染成功")
}

/// 同上但不 run——按住期间用（按住期间只 `step()`）
fn tso_render_held<S>(h: &mut egui_kittest::Harness<'static, S>) -> image::RgbaImage {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    h.set_render_cursor(false);
    h.render().expect("渲染成功")
}

/// 根视口本帧的重画预约（egui 公开输出 `ViewportOutput::repaint_delay`；没有
/// 预约时是 `Duration::MAX`）
fn tso_repaint_delay<S>(h: &egui_kittest::Harness<'static, S>) -> Duration {
    h.output()
        .viewport_output
        .get(&ViewportId::ROOT)
        .map_or(Duration::MAX, |o| o.repaint_delay)
}

/// N1 单次步进 50（载体 A）：点右钮三次「标签0」左缘依次 16 / −34 / −84；再点
/// 左钮一次回到 −34。第二段：按下与松开落在同一帧的点击也走一步——「标签0」左缘
/// 16（真窗口里一帧长于一次点击时，egui 把两帧之间到达的事件并在同一帧处理）
#[test]
fn tso_step_fifty() {
    let mut harness = tso_build_a(None);
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    for (k, want) in [16.0, -34.0, -84.0].into_iter().enumerate() {
        tso_click_at(&mut harness, pos);
        assert_eq!(
            tso_tab_left(&harness, "标签0"),
            want,
            "N1：点右钮第 {} 次后「标签0」左缘",
            k + 1
        );
    }
    let pos = tso_dec_rect(&harness).center();
    tso_click_at(&mut harness, pos);
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        -34.0,
        "N1：再点左钮一次后「标签0」左缘"
    );

    // 第二段（整体级评审探针转写）：按下与松开落在同一帧的点击也要步进一次。真窗口
    // 的一帧长于点击时长时（卡顿、低帧率、远程桌面），egui 把两帧之间到达的事件并在
    // 下一帧一起处理。`h.event()` 是排队、每个事件各出一帧，凑不成同帧；按下与松开
    // 两个事件直接塞进下一帧的原始输入（X5 同法）
    let mut harness = tso_build_a(None);
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    harness
        .input_mut()
        .events
        .extend([tso_button(pos, true), tso_button(pos, false)]);
    harness.step();
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        16.0,
        "N1 第二段：按下与松开落在同一帧的点击后「标签0」左缘"
    );
}

/// N2 贴左端（载体 A、偏移 0）：左钮禁用——左钮范围有 `text_muted`、无
/// `text_secondary`；右钮启用，相反。点禁用的左钮无位移
#[test]
fn tso_glyph_at_start_left_disabled() {
    let mut harness = tso_build_a(None);
    let img = tso_render(&mut harness);
    tso_assert_glyph(
        &img,
        TSO_DEC_RANGE,
        DARK.text_muted,
        "text_muted",
        true,
        "N2：左钮范围（贴左端，禁用）",
    );
    tso_assert_glyph(
        &img,
        TSO_DEC_RANGE,
        DARK.text_secondary,
        "text_secondary",
        false,
        "N2：左钮范围（贴左端，禁用）",
    );
    tso_assert_glyph(
        &img,
        TSO_INC_RANGE,
        DARK.text_secondary,
        "text_secondary",
        true,
        "N2：右钮范围（贴左端，启用）",
    );
    tso_assert_glyph(
        &img,
        TSO_INC_RANGE,
        DARK.text_muted,
        "text_muted",
        false,
        "N2：右钮范围（贴左端，启用）",
    );
    let pos = tso_dec_rect(&harness).center();
    tso_click_at(&mut harness, pos);
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        66.0,
        "N2：点禁用的左钮后「标签0」左缘"
    );
}

/// N3 中部两个都可用（载体 A、偏移 50）：左、右钮范围都有 `text_secondary`、
/// 都无 `text_muted`
#[test]
fn tso_glyph_in_middle_both_enabled() {
    let mut harness = tso_build_a(None);
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    tso_click_at(&mut harness, pos);
    let img = tso_render(&mut harness);
    tso_assert_glyph(
        &img,
        TSO_DEC_RANGE,
        DARK.text_secondary,
        "text_secondary",
        true,
        "N3：左钮范围（中部，启用）",
    );
    tso_assert_glyph(
        &img,
        TSO_DEC_RANGE,
        DARK.text_muted,
        "text_muted",
        false,
        "N3：左钮范围（中部，启用）",
    );
    tso_assert_glyph(
        &img,
        TSO_INC_RANGE,
        DARK.text_secondary,
        "text_secondary",
        true,
        "N3：右钮范围（中部，启用）",
    );
    tso_assert_glyph(
        &img,
        TSO_INC_RANGE,
        DARK.text_muted,
        "text_muted",
        false,
        "N3：右钮范围（中部，启用）",
    );
}

/// N4 贴右端（载体 A；点右钮十次：450 → 第十次夹到滚动上限 465）：末项「标签5」
/// 完整贴视区右缘 [101,24]；左钮启用（有 `text_secondary`、无 `text_muted`），
/// 右钮禁用，相反
#[test]
fn tso_glyph_at_end_right_disabled() {
    let mut harness = tso_build_a(None);
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    for _ in 0..10 {
        tso_click_at(&mut harness, pos);
    }
    let img = tso_render(&mut harness);
    assert_eq!(
        tso_tab(&harness, "标签5"),
        [101.0, 24.0, 100.0, 32.0],
        "N4：点右钮十次后末项「标签5」矩形（贴视区右缘）"
    );
    tso_assert_glyph(
        &img,
        TSO_DEC_RANGE,
        DARK.text_secondary,
        "text_secondary",
        true,
        "N4：左钮范围（贴右端，启用）",
    );
    tso_assert_glyph(
        &img,
        TSO_DEC_RANGE,
        DARK.text_muted,
        "text_muted",
        false,
        "N4：左钮范围（贴右端，启用）",
    );
    tso_assert_glyph(
        &img,
        TSO_INC_RANGE,
        DARK.text_muted,
        "text_muted",
        true,
        "N4：右钮范围（贴右端，禁用）",
    );
    tso_assert_glyph(
        &img,
        TSO_INC_RANGE,
        DARK.text_secondary,
        "text_secondary",
        false,
        "N4：右钮范围（贴右端，禁用）",
    );
}

/// N5 悬停底与两枚钮的几何（载体 A）：悬停底的精确色包围盒 = 钮矩形——两个等式
/// 都断言，字面值是值前置的规格值，helper 等式说的是「包围盒就是钮矩形」这条
/// 关系（只写 helper 的话常量被改时两边一起变，几何就只剩 C1 一个杀手）。悬停
/// 禁用的左钮无悬停底
#[test]
fn tso_hover_fill_and_button_geometry() {
    let mut harness = tso_build_a(None);
    harness.run();

    // 偏移 0：悬停右钮（启用）
    let inc = tso_quad(tso_inc_rect(&harness, true));
    harness.hover_at(tso_inc_rect(&harness, true).center());
    let img = tso_render(&mut harness);
    let bbox = tso_rgb_bbox(&img, 206, 252, 16, 57, DARK.hover_bg).map(tso_quad);
    assert_eq!(
        bbox,
        Some([209.0, 29.0, 32.0, 24.0]),
        "N5：偏移 0 悬停右钮，范围 [206,252)×[16,57) 内 hover_bg 包围盒（字面值）"
    );
    assert_eq!(
        bbox,
        Some(inc),
        "N5：偏移 0 悬停右钮，hover_bg 包围盒应等于 tso_inc_rect 推出的右钮矩形"
    );

    // 偏移 50：点右钮一次后悬停左钮（启用）
    let pos = tso_inc_rect(&harness, true).center();
    tso_click_at(&mut harness, pos);
    let dec = tso_quad(tso_dec_rect(&harness));
    harness.hover_at(tso_dec_rect(&harness).center());
    let img = tso_render(&mut harness);
    let bbox = tso_rgb_bbox(&img, 16, 59, 16, 57, DARK.hover_bg).map(tso_quad);
    assert_eq!(
        bbox,
        Some([24.0, 29.0, 32.0, 24.0]),
        "N5：偏移 50 悬停左钮，范围 [16,59)×[16,57) 内 hover_bg 包围盒（字面值）"
    );
    assert_eq!(
        bbox,
        Some(dec),
        "N5：偏移 50 悬停左钮，hover_bg 包围盒应等于 tso_dec_rect 推出的左钮矩形"
    );

    // 回到偏移 0：悬停禁用的左钮——无悬停底
    let pos = tso_dec_rect(&harness).center();
    tso_click_at(&mut harness, pos);
    harness.hover_at(tso_dec_rect(&harness).center());
    let img = tso_render(&mut harness);
    assert_eq!(
        tso_rgb_count(&img, 16, 59, 16, 57, DARK.hover_bg),
        0,
        "N5：偏移 0 悬停禁用的左钮，范围 [16,59)×[16,57) 内 hover_bg 像素数"
    );
}

/// N6 按住底（载体 A）：按住右钮，范围 [206,252)×[16,56)（不含底线行）内
/// `pressed_bg` 精确色包围盒 = 右钮矩形；范围内无 `hover_bg`
#[test]
fn tso_pressed_fill_bbox() {
    let mut harness = tso_build_a(None);
    harness.run();
    let inc = tso_quad(tso_inc_rect(&harness, true));
    let pos = tso_inc_rect(&harness, true).center();
    harness.hover_at(pos);
    harness.step();
    harness.drag_at(pos);
    harness.run_steps(3);
    let img = tso_render_held(&mut harness);
    let bbox = tso_rgb_bbox(&img, 206, 252, 16, 56, DARK.pressed_bg).map(tso_quad);
    assert_eq!(
        bbox,
        Some([209.0, 29.0, 32.0, 24.0]),
        "N6：按住右钮，范围 [206,252)×[16,56) 内 pressed_bg 包围盒（字面值）"
    );
    assert_eq!(
        bbox,
        Some(inc),
        "N6：按住右钮，pressed_bg 包围盒应等于 tso_inc_rect 推出的右钮矩形"
    );
    assert_eq!(
        tso_rgb_count(&img, 206, 252, 16, 56, DARK.hover_bg),
        0,
        "N6：按住右钮，范围 [206,252)×[16,56) 内 hover_bg 像素数"
    );
}

/// N7 按住重复节奏（载体 G、步长 5 毫秒）：按下沿先滚一步，停 50 毫秒后每 100
/// 毫秒再滚一步——第 7 / 20 / 42 / 62 帧「标签0」左缘 16 / −34 / −84 / −134
#[test]
fn tso_repeat_rhythm() {
    let mut harness = tso_build_g();
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    harness.hover_at(pos);
    harness.step();
    tso_press_at(&mut harness, pos); // 第 0 帧
    let mut frame = 0;
    for (at, want) in [(7, 16.0), (20, -34.0), (42, -84.0), (62, -134.0)] {
        while frame < at {
            harness.step();
            frame += 1;
        }
        assert_eq!(
            tso_tab_left(&harness, "标签0"),
            want,
            "N7：按住右钮第 {at} 帧「标签0」左缘"
        );
    }
}

/// N8 按住期间靠重画预约续帧（载体 G、步长 5 毫秒）：到下一次重复前逐帧预约，
/// 到点帧立即重画，松开并收敛后回到零请求。第三段（载体 C、步长 5 毫秒）：按住
/// 右钮按到头之后不再预约——钮转禁用，按住状态随之取消。第四段（载体 P、步长 5
/// 毫秒）：钮到头转禁用后、在点击窗口内加一项让它重新启用——重新起头的那一帧请求
/// 立即重画（这一帧没有别的重画来源）
#[test]
fn tso_hold_repaint_scheduling() {
    let ms50 = Duration::from_millis(50);

    // 第一、二段：载体 G
    let mut harness = tso_build_g();
    harness.run();
    assert_eq!(
        tso_repaint_delay(&harness),
        Duration::MAX,
        "N8：收敛后的重画预约（没有预约）"
    );
    let pos = tso_inc_rect(&harness, true).center();
    harness.hover_at(pos);
    harness.step();
    tso_press_at(&mut harness, pos); // 第 0 帧
    let mut delays = [Duration::MAX; 15];
    // 下标 = 帧号（第 1 到第 14 帧）
    for d in &mut delays[1..=14] {
        harness.step();
        *d = tso_repaint_delay(&harness);
    }
    let d = delays[3];
    assert!(
        d > Duration::ZERO && d < ms50,
        "N8：按住第 3 帧的重画预约 {d:?}，应大于 0 且小于 50 毫秒"
    );
    assert_eq!(
        delays[11],
        Duration::ZERO,
        "N8：按住第 11 帧（重复到点的那一帧）的重画预约"
    );
    let d = delays[14];
    assert!(d > ms50, "N8：按住第 14 帧的重画预约 {d:?}，应大于 50 毫秒");
    harness.drop_at(pos);
    harness.run();
    assert_eq!(
        tso_repaint_delay(&harness),
        Duration::MAX,
        "N8：松开并 run 收敛后的重画预约"
    );

    // 第三段：载体 C，按住右钮不松开直到末项贴右端（钮没有节点，用末项矩形判到头）
    let mut harness = tso_build_c(Some(TSO_STEP_DT));
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    harness.hover_at(pos);
    harness.step();
    tso_press_at(&mut harness, pos); // 第 0 帧
    let at_end = [101.0, 24.0, 100.0, 32.0];
    let mut reached = false;
    for _ in 0..200 {
        harness.step();
        if tso_tab(&harness, "标签3") == at_end {
            reached = true;
            break;
        }
    }
    assert!(
        reached,
        "N8：载体 C 按住右钮，200 帧内末项「标签3」应贴右端（滚动钮没有节点，用末项矩形判到头）"
    );
    for j in 1..=40 {
        harness.step();
        assert_eq!(
            tso_repaint_delay(&harness),
            Duration::MAX,
            "N8：末项贴右端后第 {j} 帧的重画预约（按到头之后不再预约）"
        );
    }
    assert_eq!(
        tso_tab(&harness, "标签3"),
        at_end,
        "N8：末项贴右端后第 40 帧「标签3」矩形"
    );

    // 第四段（载体 P：窗 300×120、按内容定宽、短标题 A–F 六项、选中倒数第二项 E、无
    // 回调、步长 5 毫秒）：按住右钮按到头（钮转禁用），在 egui 的 0.8 秒点击窗口内由
    // 程序加一项（没有输入事件）——钮重新启用、按住重新起头。到头后选中项 E 加宽 5 仍
    // 完整落在视区里：滚入请求发了，滚动区看到目标已在视区内就不滚、也不请求重画；
    // 这一帧也没有输入事件——让下一帧立即到来的是按下沿那一句请求立即重画（没有它，
    // 下一帧改由按住期间的预约调度，要等 50 毫秒）。判到头：重画预约连续两帧「没有
    // 预约」（钮转禁用、按住判定断开、不再预约）
    let mut harness = tso_build(
        vec2(300.0, 120.0),
        Theme::Dark,
        TabWidthMode::SizeToContent,
        tso_short_tabs(6),
        4,
        false,
        false,
        Some(TSO_STEP_DT),
    );
    harness.run();
    let pos = tso_inc_rect(&harness, false).center();
    harness.hover_at(pos);
    harness.step();
    tso_press_at(&mut harness, pos); // 第 0 帧
    let mut reached = false;
    let mut idle = 0;
    for _ in 0..200 {
        harness.step();
        if tso_repaint_delay(&harness) == Duration::MAX {
            idle += 1;
            if idle == 2 {
                reached = true;
                break;
            }
        } else {
            idle = 0;
        }
    }
    assert!(
        reached,
        "N8：载体 P 按住右钮，200 帧内应按到头（钮转禁用后连续两帧没有重画预约）"
    );
    harness.state_mut().tabs.push(TabItem::new("G"));
    harness.step();
    assert_eq!(
        tso_repaint_delay(&harness),
        Duration::ZERO,
        "N8 第四段：钮到头后加一项、钮重新启用的那一帧的重画预约（按住重新起头，请求立即重画）"
    );
}

/// N9 重新进入滚动路径的头三帧（载体 A，6 → 2 → 4 项；指针落在左钮上重入）：
/// 偏移归零、头三帧画面不露旧偏移——每帧「标签0」左缘 66。第 1 帧取图读钮态
/// （读字形色，不读悬停底——两枚钮刚出现的那一帧读不到悬停，20-api E21）：左钮
/// 禁用（有 `text_muted`、无 `text_secondary`），右钮启用，相反
#[test]
fn tso_glyph_reentry_zeroes_offset_frames() {
    let mut harness = tso_build_a(None);
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    for _ in 0..9 {
        tso_click_at(&mut harness, pos);
    }
    harness.hover_at(pos2(150.0, 100.0));
    harness.step();
    harness.state_mut().tabs.truncate(2);
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        16.0,
        "N9：截到 2 项后「标签0」左缘（直排）"
    );
    harness.state_mut().tabs = tso_tabs(4);
    let dec = tso_dec_rect(&harness).center();
    harness.hover_at(dec);
    for k in 1..=3 {
        harness.step();
        assert_eq!(
            tso_tab_left(&harness, "标签0"),
            66.0,
            "N9：换回 4 项、指针落在左钮上后第 {k} 帧「标签0」左缘"
        );
        if k == 1 {
            let img = tso_render_held(&mut harness);
            tso_assert_glyph(
                &img,
                TSO_DEC_RANGE,
                DARK.text_muted,
                "text_muted",
                true,
                "N9：归零头一帧左钮范围（禁用）",
            );
            tso_assert_glyph(
                &img,
                TSO_DEC_RANGE,
                DARK.text_secondary,
                "text_secondary",
                false,
                "N9：归零头一帧左钮范围（禁用）",
            );
            tso_assert_glyph(
                &img,
                TSO_INC_RANGE,
                DARK.text_muted,
                "text_muted",
                false,
                "N9：归零头一帧右钮范围（启用）",
            );
            tso_assert_glyph(
                &img,
                TSO_INC_RANGE,
                DARK.text_secondary,
                "text_secondary",
                true,
                "N9：归零头一帧右钮范围（启用）",
            );
        }
    }
}

/// N10 长按不断（载体 A、步长 5 毫秒）：在右钮中心按下不松开——按住超过 egui
/// 的点击时限（0.8 秒）仍步进、按压底色仍在。第 165 帧（0.825 秒）「标签0」左缘
/// −384（偏移 450，还差一步到头），范围 [206,252)×[16,56) 内 `pressed_bg` 包围盒
/// = 右钮矩形（只比字面值——几何由 N5、N6 钉，这里读的是按压底还在不在）；
/// 第 180 帧末项「标签5」贴右端 [101,24]
#[test]
fn tso_hold_beyond_click_window_keeps_stepping() {
    let mut harness = tso_build_a(Some(TSO_STEP_DT));
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    tso_press_at(&mut harness, pos); // 第 0 帧
    harness.run_steps(165);
    let img = tso_render_held(&mut harness);
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        -384.0,
        "N10：按住右钮第 165 帧「标签0」左缘（偏移 450）"
    );
    assert_eq!(
        tso_rgb_bbox(&img, 206, 252, 16, 56, DARK.pressed_bg).map(tso_quad),
        Some([209.0, 29.0, 32.0, 24.0]),
        "N10：按住右钮第 165 帧，范围 [206,252)×[16,56) 内 pressed_bg 包围盒"
    );
    harness.run_steps(15);
    assert_eq!(
        tso_tab(&harness, "标签5"),
        [101.0, 24.0, 100.0, 32.0],
        "N10：按住右钮第 180 帧末项「标签5」矩形（贴右端）"
    );
}

/// N11 指针移出钮面不断（载体 A、步长 5 毫秒，两段）：按住期间指针移出钮面、
/// 在钮面内离按下点 14 点（到钮中心），重复都不断。第一段：右钮中心按下，第 5 帧
/// 指针移到内容区 (150,100)。第二段：在右钮左缘里 2 像素 (211,41) 按下，第 5 帧
/// 指针移到右钮中心 (225,41)。两段第 60 帧「标签0」左缘都是 −134（偏移 200，
/// 与指针不动相同）
#[test]
fn tso_hold_survives_pointer_leaving_button() {
    // 第一段：第 5 帧指针移到页签内容区（钮面之外），不松开
    let mut harness = tso_build_a(Some(TSO_STEP_DT));
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    tso_press_at(&mut harness, pos);
    tso_hold_steps(&mut harness, 60, Some(5), pos2(150.0, 100.0));
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        -134.0,
        "N11 第一段：按住右钮、第 5 帧指针移出钮面，第 60 帧「标签0」左缘"
    );

    // 第二段：在右钮左缘里 2 像素按下，第 5 帧在钮面内右移 14 点（到钮中心）
    let mut harness = tso_build_a(Some(TSO_STEP_DT));
    harness.run();
    let inc = tso_inc_rect(&harness, true);
    tso_press_at(&mut harness, pos2(inc.left() + 2.0, inc.center().y));
    tso_hold_steps(&mut harness, 60, Some(5), inc.center());
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        -134.0,
        "N11 第二段：按住右钮、第 5 帧指针在钮面内右移 14 点，第 60 帧「标签0」左缘"
    );
}

/// N12 按住中断即停、不恢复（载体 A、步长 5 毫秒，三段）：松开、按住期间钮消失、
/// 指针离开窗口，重复都停止；钮回来、指针不变也不恢复。第一段：右钮中心按下、第 5
/// 帧指针移到内容区，第 20 帧左缘 −34（偏移 100）→ 清空页签（指针不在条区，两枚
/// 钮消失）、走六帧 → 换回 6 项、走 60 帧：左缘 66（按住已断，偏移 0）。第二段：
/// 第 20 帧左缘 −34 → 发 `PointerGone`、走 60 帧：仍是 −34。第三段：第 20 帧左缘
/// −34 → 只发松开事件（不发 `PointerGone`——指针仍停在钮上、仍在窗口里）、走
/// 40 帧：仍是 −34
#[test]
fn tso_hold_ends_on_release_button_gone_or_pointer_leaves() {
    // 第一段：按住期间清空页签（两枚钮消失），再换回 6 项（钮回来），一直按着不松开
    let mut harness = tso_build_a(Some(TSO_STEP_DT));
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    tso_press_at(&mut harness, pos);
    tso_hold_steps(&mut harness, 20, Some(5), pos2(150.0, 100.0));
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        -34.0,
        "N12 第一段：按住右钮、第 5 帧指针拖出条区，第 20 帧「标签0」左缘"
    );
    harness.state_mut().tabs.clear();
    harness.run_steps(6);
    harness.state_mut().tabs = tso_tabs(6);
    harness.run_steps(60);
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        66.0,
        "N12 第一段：按住期间清空又换回 6 项、钮回来后第 60 帧「标签0」左缘"
    );

    // 第二段：指针离开窗口（PointerGone），主键不松开
    let mut harness = tso_build_a(Some(TSO_STEP_DT));
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    tso_press_at(&mut harness, pos);
    tso_hold_steps(&mut harness, 20, None, pos);
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        -34.0,
        "N12 第二段：按住右钮第 20 帧「标签0」左缘"
    );
    harness.event(egui::Event::PointerGone);
    harness.run_steps(60);
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        -34.0,
        "N12 第二段：指针离开窗口后第 60 帧「标签0」左缘（偏移没再动）"
    );

    // 第三段：松开（只入队松开事件——指针仍停在钮上、仍在窗口里），偏移不再变
    let mut harness = tso_build_a(Some(TSO_STEP_DT));
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    tso_press_at(&mut harness, pos);
    tso_hold_steps(&mut harness, 20, None, pos);
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        -34.0,
        "N12 第三段：按住右钮第 20 帧「标签0」左缘"
    );
    harness.event(egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    harness.run_steps(40);
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        -34.0,
        "N12 第三段：松开后第 40 帧「标签0」左缘（偏移没再动）"
    );
}

/// B4 离开再回到滚动路径：偏移归零（载体 A，6 → 2 → 6 项）。六项点右钮两次
/// （偏移 100）→ 指针移出条区 → 截到 2 项（放得下，直排，「标签0」左缘 16）→
/// 加回 6 项：偏移从 0 开始（「标签0」左缘 66，不是旧偏移 100 的 −34）
///
/// 第二段（主控裁定：stale step 修复，t2-r1 R1-M1）：步进量在按下帧入队、下一帧的
/// 载体闭包尾部才写回。入队那一帧的下一帧条区恰好回直排（这一帧没有写回通道）时，
/// 入队的步进量不能留在跨帧状态里——否则重入时被写出去，偏移成了那一步（实测 16）
/// 而不是 0。驱动：按下右钮（第 0 帧步进量入队）→ 指针移到内容区 → 截到 2 项 →
/// 松开 → 加回 6 项：「标签0」左缘 66。指针要先移出条区再截项——冻结之后，指针
/// 在条区内缩项会留在滚动路径上（写回通道还在，走不到这个缺口）
#[test]
fn tso_reentry_zero_offset() {
    let mut harness = tso_build_a(None);
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    for _ in 0..2 {
        tso_click_at(&mut harness, pos);
    }
    harness.hover_at(pos2(150.0, 100.0));
    harness.step();
    harness.state_mut().tabs.truncate(2);
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        16.0,
        "B4：截到 2 项后「标签0」左缘（直排）"
    );
    harness.state_mut().tabs = tso_tabs(6);
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        66.0,
        "B4：加回 6 项后「标签0」左缘（偏移归零）"
    );

    // 第二段：步长 5 毫秒——按下后 5 毫秒就截项，还没到第一次重复，入队的只有
    // 按下沿那一步（50）
    let mut harness = tso_build_a(Some(TSO_STEP_DT));
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    let out = pos2(150.0, 100.0); // 内容区——条区之外
    tso_press_at(&mut harness, pos); // 第 0 帧：步进量入队
    harness.hover_at(out);
    harness.state_mut().tabs.truncate(2);
    harness.step(); // 第 1 帧：指针不在条区，不冻结——直排，没有写回通道
    harness.event(tso_button(out, false)); // 松开事件自带位置——落在内容区
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        16.0,
        "B4 第二段：按下右钮后立刻截到 2 项，「标签0」左缘（直排）"
    );
    harness.state_mut().tabs = tso_tabs(6);
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        66.0,
        "B4 第二段：加回 6 项后「标签0」左缘（陈旧步进量不写出去，偏移归零）"
    );
}

/// X2 底线分段（载体 A；让位段只作用于视区之内）：行 y=56 上逐点取色——偏移 0
/// 时 x=16、67、164、283 是底线色、x=100 是选中底色；偏移 50 时 x=16、58、114、
/// 283 是底线色、x=100 是选中底色；偏移 150 时 x=16、58、100、283 都是底线色
#[test]
fn tso_bottom_line_segments() {
    let mut harness = tso_build_a(None);
    let img = tso_render(&mut harness);
    tso_assert_row(
        &img,
        56,
        &[16, 67, 164, 283],
        DARK.border_default,
        "底线色 border_default",
        "X2：偏移 0",
    );
    tso_assert_row(
        &img,
        56,
        &[100],
        DARK.tab_selected_bg,
        "选中底色 tab_selected_bg",
        "X2：偏移 0",
    );
    let pos = tso_inc_rect(&harness, true).center();
    tso_click_at(&mut harness, pos);
    let img = tso_render(&mut harness);
    tso_assert_row(
        &img,
        56,
        &[16, 58, 114, 283],
        DARK.border_default,
        "底线色 border_default",
        "X2：偏移 50",
    );
    tso_assert_row(
        &img,
        56,
        &[100],
        DARK.tab_selected_bg,
        "选中底色 tab_selected_bg",
        "X2：偏移 50",
    );
    for _ in 0..2 {
        tso_click_at(&mut harness, pos);
    }
    let img = tso_render(&mut harness);
    tso_assert_row(
        &img,
        56,
        &[16, 58, 100, 283],
        DARK.border_default,
        "底线色 border_default",
        "X2：偏移 150",
    );
}

/// X4（守卫条）不带修饰键的纵向滚轮不滚条区（载体 A；egui 默认行为——横向
/// 滚动区不响应不带修饰键的纵向滚轮）：同 X3 的驱动、不带 Shift，run 收敛后
/// 「标签0」左缘仍是 66。没有先行红：任何实现之前它都通过，不计入红条数
#[test]
fn tso_plain_wheel_does_not_scroll_strip() {
    let mut harness = tso_build_a(None);
    harness.run();
    tso_wheel_on_strip(&mut harness, false);
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        66.0,
        "X4：不带 Shift 的滚轮、run 收敛后「标签0」左缘"
    );
}

// ---------------------------------------------------------------------------
// 阶段三（T3-1）：滚入视区 + 冻结——B 组 5 条（B1、B2、B3、B5、B6）+ F 组 6 条 +
// X1、X5，与溢出滚动快照 8 张。期望值逐字取 10-ui §10，驱动逐字取 50-plan §3.4。
//
// 滚入视区：选中下标变了、条区布局变了（未冻结）滚选中项；聚焦项变了滚聚焦项。
// 目标矩形左右各加宽 5（选中底外扩量），滚法取 egui 的 scroll_to_rect（哪一侧露出
// 去就朝那一侧滚）。
//
// 关页签规程 `tso_close_first`：点首个关闭钮节点（指针因此停在条区内）→ run → 测试
// 删首项 → run。冻结只在「项数减少、指针在条区内」时成立；要它不成立，先 hover_at
// 到内容区再改项集（F2）。
//
// 快照（40-acceptance §二）：窗 300×120，名 `tab-view-overflow-{theme}-{state}`，
// 一张一个测试函数、名字统一含 `snapshot_tab_view_overflow`。基线在断言全绿之后才
// 生成（T3-3）——那之前跑这个测试目标要带过滤词，不带过滤会因缺基线红一次、在
// tests/snapshots/ 落 8 张 .new.png。
// ---------------------------------------------------------------------------

/// 载体 D：窗 640×120、Equal、`n` 项、双回调（5 项恰容走直排、6 项起溢出）
fn tso_build_d(n: usize) -> egui_kittest::Harness<'static, TsoState> {
    tso_build(
        vec2(640.0, 120.0),
        Theme::Dark,
        TabWidthMode::Equal,
        tso_tabs(n),
        0,
        true,
        true,
        None,
    )
}

/// 载体 E：窗 300×120、Equal、8 项、双回调（滚入视区）
fn tso_build_e(selected: usize) -> egui_kittest::Harness<'static, TsoState> {
    tso_build(
        vec2(300.0, 120.0),
        Theme::Dark,
        TabWidthMode::Equal,
        tso_tabs(8),
        selected,
        true,
        true,
        None,
    )
}

/// 载体 F：窗 300×120、SizeToContent、短标题 A–H 八项、双回调
fn tso_build_f(selected: usize) -> egui_kittest::Harness<'static, TsoState> {
    tso_build(
        vec2(300.0, 120.0),
        Theme::Dark,
        TabWidthMode::SizeToContent,
        tso_short_tabs(8),
        selected,
        true,
        true,
        None,
    )
}

/// 页签节点宽
fn tso_tab_width<S>(h: &egui_kittest::Harness<'static, S>, label: &str) -> f32 {
    tso_tab(h, label)[2]
}

/// 在条区内关掉首个页签：点首个关闭钮节点 → run → 调用方删首项 → run（指针留在
/// 条区内——冻结断言 F1、F3–F6 的共用驱动）
fn tso_close_first(h: &mut egui_kittest::Harness<'static, TsoState>) {
    h.get_all_by_label(CLOSE_LABEL)
        .next()
        .expect("首个关闭钮在档")
        .click();
    h.run();
    h.state_mut().tabs.remove(0);
    h.run();
}

/// 主键按下 / 松开事件（位置 `pos`——按下、松开事件都自带位置，会把指针挪过去）
fn tso_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// 载体 D 六项的右滚动钮取色范围（半开整数区间；视区 [59,546]，右钮左缘 546 + 3）
const TSO_INC_RANGE_D: [u32; 4] = [549, 581, 29, 53];

/// 溢出滚动快照：RENDER_LOCK 串行 + set_render_cursor(false) + run 收敛 + snapshot
fn tso_snap(mut harness: egui_kittest::Harness<'static, TsoState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

/// B1 初始选中的页签滚入视区（载体 E，初始选中第 8 项）：末项「标签7」贴视区右缘
/// [101,24] 100×32
#[test]
fn tso_bring_initial_selected() {
    let mut harness = tso_build_e(7);
    harness.run();
    assert_eq!(
        tso_tab(&harness, "标签7"),
        [101.0, 24.0, 100.0, 32.0],
        "B1：初始选中第 8 项「标签7」矩形（贴视区右缘）"
    );
}

/// B2 方向键移动的聚焦项滚入视区（载体 E）：「标签0」聚焦后连按六次右方向键，第 k
/// 次后聚焦项「标签{k}」贴视区右缘 [101,24] 100×32
#[test]
fn tso_bring_focused_on_arrow() {
    let mut harness = tso_build_e(0);
    harness.get_by_role_and_label(Role::Tab, "标签0").focus();
    harness.run();
    for k in 1..=6 {
        harness.key_press(Key::ArrowRight);
        harness.run();
        assert_eq!(
            tso_tab(&harness, &format!("标签{k}")),
            [101.0, 24.0, 100.0, 32.0],
            "B2：第 {k} 次右方向键后聚焦项「标签{k}」矩形（贴视区右缘）"
        );
    }
}

/// B3 点只露出一半的页签（载体 E；点 (186,40)——「标签1」在视区里只露出右半）：
/// 选中它并把它滚入视区
#[test]
fn tso_click_partial_tab_brings_in() {
    let mut harness = tso_build_e(0);
    harness.run();
    tso_click_at(&mut harness, pos2(186.0, 40.0));
    assert_eq!(harness.state().selected, 1, "B3：点 (186,40) 后 selected");
    assert_eq!(
        tso_tab(&harness, "标签1"),
        [101.0, 24.0, 100.0, 32.0],
        "B3：点 (186,40) 后「标签1」矩形（贴视区右缘）"
    );
}

/// B5 SizeToContent 档溢出时滚入（载体 F：短标题 A–H，选中「D」）：「D」右缘
/// 201.00 ± 0.5、左缘 > 59（完整在视区里）；「A」左缘 < 59（在视区外——确实滚过）
#[test]
fn tso_size_to_content_overflow() {
    let mut harness = tso_build_f(3);
    harness.run();
    let d = harness.get_by_role_and_label(Role::Tab, "D").rect();
    assert!(
        (d.right() - 201.0).abs() < 0.5,
        "B5：「D」右缘 {}，应 201.00 ± 0.5",
        d.right()
    );
    assert!(d.left() > 59.0, "B5：「D」左缘 {}，应 > 59.00", d.left());
    assert!(
        tso_tab_left(&harness, "A") < 59.0,
        "B5：「A」左缘 {}，应 < 59.00",
        tso_tab_left(&harness, "A")
    );
}

/// B6 条区布局变化后把选中项滚回（载体 A，6 → 7 项）：点右钮六次把选中首项滚出
/// 视区（偏移 300，「标签0」左缘 −234）→ 调用方加一项、run 收敛：偏移 2，「标签0」
/// 左缘 64（加宽后的左缘贴视区左缘）
#[test]
fn tso_layout_change_brings_selected() {
    let mut harness = tso_build_a(None);
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    for _ in 0..6 {
        tso_click_at(&mut harness, pos);
    }
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        -234.0,
        "B6：六项点右钮六次后「标签0」左缘（选中项在视区外）"
    );
    harness.state_mut().tabs = tso_tabs(7);
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        64.0,
        "B6：加到七项后「标签0」左缘（滚回视区）"
    );
}

/// F1 指针在条区内关页签：宽度冻结、滚动钮留显（载体 C）。关到 3 项：「标签1」左缘
/// 66、宽 100，右钮启用（有 `text_secondary`）；关到 2 项：左缘仍 66、宽仍 100，
/// 两枚钮都有 `text_muted`（留显、都禁用）；指针移出条区后才变宽——「标签2」左缘
/// 16、「标签3」右缘 249
#[test]
fn tso_glyph_close_in_strip_freezes() {
    let mut harness = tso_build_c(None);
    tso_close_first(&mut harness);
    let img = tso_render(&mut harness);
    assert_eq!(
        tso_tab_left(&harness, "标签1"),
        66.0,
        "F1：关到 3 项时「标签1」左缘"
    );
    assert_eq!(
        tso_tab_width(&harness, "标签1"),
        100.0,
        "F1：关到 3 项时「标签1」宽"
    );
    tso_assert_glyph(
        &img,
        TSO_INC_RANGE,
        DARK.text_secondary,
        "text_secondary",
        true,
        "F1：3 项时右钮范围 [209,241)×[29,53)（留显、启用）",
    );

    tso_close_first(&mut harness);
    let img = tso_render(&mut harness);
    assert_eq!(
        tso_tab_left(&harness, "标签2"),
        66.0,
        "F1：关到 2 项时「标签2」左缘"
    );
    assert_eq!(
        tso_tab_width(&harness, "标签2"),
        100.0,
        "F1：关到 2 项时「标签2」宽"
    );
    tso_assert_glyph(
        &img,
        TSO_DEC_RANGE,
        DARK.text_muted,
        "text_muted",
        true,
        "F1：2 项时左钮范围 [24,56)×[29,53)（留显、禁用）",
    );
    tso_assert_glyph(
        &img,
        TSO_INC_RANGE,
        DARK.text_muted,
        "text_muted",
        true,
        "F1：2 项时右钮范围 [209,241)×[29,53)（留显、禁用）",
    );

    harness.hover_at(pos2(150.0, 100.0));
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签2"),
        16.0,
        "F1：指针移出条区后「标签2」左缘"
    );
    assert_eq!(
        tso_tab_right(&harness, "标签3"),
        249.0,
        "F1：指针移出条区后「标签3」右缘"
    );
}

/// F2（守卫条）指针不在条区时关页签：当帧重算、不冻结（载体 C）。指针停在内容区、
/// 截到 2 项后只走一帧：不溢出，「标签0」左缘 16（冻结时会停在 66）；run 收敛后
/// 「标签1」右缘 249。没有先行红：冻结没实现时它本来就通过，不计入红条数——它守
/// 的是「冻结时不看指针在不在条区」
#[test]
fn tso_close_outside_strip_recomputes() {
    let mut harness = tso_build_c(None);
    harness.hover_at(pos2(150.0, 100.0));
    harness.run();
    harness.state_mut().tabs.truncate(2);
    harness.step();
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        16.0,
        "F2：截到 2 项后只走一帧「标签0」左缘（当帧重算，没有冻结）"
    );
    harness.run();
    assert_eq!(
        tso_tab_right(&harness, "标签1"),
        249.0,
        "F2：run 收敛后「标签1」右缘"
    );
}

/// F3 冻结期间按当前项数重算放得下：两枚滚动钮都禁用、留显（载体 D，六项关到
/// 四项）：左钮范围 [24,56)×[29,53)、右钮范围 [549,581)×[29,53) 都有 `text_muted`、
/// 都无 `text_secondary`；点左钮「标签2」不动（左缘仍 66）；指针移出后「标签2」
/// 左缘 16、「标签5」右缘 589
#[test]
fn tso_glyph_frozen_fits_both_disabled() {
    let mut harness = tso_build_d(6);
    tso_close_first(&mut harness);
    tso_close_first(&mut harness);
    let img = tso_render(&mut harness);
    tso_assert_glyph(
        &img,
        TSO_DEC_RANGE,
        DARK.text_muted,
        "text_muted",
        true,
        "F3：4 项时左钮范围 [24,56)×[29,53)（留显、禁用）",
    );
    tso_assert_glyph(
        &img,
        TSO_INC_RANGE_D,
        DARK.text_muted,
        "text_muted",
        true,
        "F3：4 项时右钮范围 [549,581)×[29,53)（留显、禁用）",
    );
    tso_assert_glyph(
        &img,
        TSO_DEC_RANGE,
        DARK.text_secondary,
        "text_secondary",
        false,
        "F3：4 项时左钮范围（留显、禁用）",
    );
    tso_assert_glyph(
        &img,
        TSO_INC_RANGE_D,
        DARK.text_secondary,
        "text_secondary",
        false,
        "F3：4 项时右钮范围（留显、禁用）",
    );
    let pos = tso_dec_rect(&harness).center();
    tso_click_at(&mut harness, pos);
    assert_eq!(
        tso_tab_left(&harness, "标签2"),
        66.0,
        "F3：点禁用的左钮后「标签2」左缘（无位移）"
    );
    harness.hover_at(pos2(320.0, 100.0));
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签2"),
        16.0,
        "F3：指针移出条区后「标签2」左缘"
    );
    assert_eq!(
        tso_tab_right(&harness, "标签5"),
        589.0,
        "F3：指针移出条区后「标签5」右缘"
    );
}

/// F4 冻结期间宽度档变化：解除冻结并重算（载体 C）。条区内关到 2 项（冻结中，
/// 「标签2」左缘 66）→ 切到 SizeToContent：「标签2」左缘 16（回到直排）
#[test]
fn tso_frozen_mode_switch_unfreezes() {
    let mut harness = tso_build_c(None);
    tso_close_first(&mut harness);
    tso_close_first(&mut harness);
    assert_eq!(
        tso_tab_left(&harness, "标签2"),
        66.0,
        "F4：关到 2 项时「标签2」左缘（冻结中，仍在滚动路径）"
    );
    harness.state_mut().mode = TabWidthMode::SizeToContent;
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签2"),
        16.0,
        "F4：切到 SizeToContent 后「标签2」左缘（解除冻结、回到直排）"
    );
}

/// F5 放得下的直排条区同样冻结（载体 I：窗 480×120、三项恰容）。条区内关 1 项：
/// 「标签2」右缘仍是 291.33 ± 0.01（等分宽 137.67 不变；不冻结时当帧变 429）；
/// 指针移出后右缘 429（等分宽 206.5）
#[test]
fn tso_direct_layout_freezes_width() {
    let mut harness = tso_build(
        vec2(480.0, 120.0),
        Theme::Dark,
        TabWidthMode::Equal,
        tso_tabs(3),
        0,
        true,
        true,
        None,
    );
    tso_close_first(&mut harness);
    let right = tso_tab_right(&harness, "标签2");
    assert!(
        (right - 291.333).abs() < 0.01,
        "F5：关 1 项后「标签2」右缘 {right}，应 291.333 ± 0.01（宽度冻结）"
    );
    harness.hover_at(pos2(240.0, 100.0));
    harness.run();
    assert_eq!(
        tso_tab_right(&harness, "标签2"),
        429.0,
        "F5：指针移出条区后「标签2」右缘"
    );
}

/// F6 冻结期间项数增加：解除并重算（载体 D，六项条区内关到四项，再加到五项）。
/// 关到 4 项：「标签2」左缘 66（冻结中，仍在滚动路径）；换成五项（指针仍在条区
/// 内）：「标签0」左缘 16（解除冻结、回到直排）
#[test]
fn tso_add_while_frozen_unfreezes() {
    let mut harness = tso_build_d(6);
    tso_close_first(&mut harness);
    tso_close_first(&mut harness);
    assert_eq!(
        tso_tab_left(&harness, "标签2"),
        66.0,
        "F6：关到 4 项时「标签2」左缘（冻结中，仍在滚动路径）"
    );
    harness.state_mut().tabs = tso_tabs(5);
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        16.0,
        "F6：换成五项后「标签0」左缘（解除冻结、回到直排）"
    );
}

/// X1 极窄条区（载体 H：窗 132×120）：视区宽钳到 0，不 panic；选中项仍被滚入——
/// 「标签0」左缘 64（加宽后的左缘贴视区左缘，偏移 2）
#[test]
fn tso_narrow_strip_brings_selected() {
    let mut harness = tso_build(
        vec2(132.0, 120.0),
        Theme::Dark,
        TabWidthMode::Equal,
        tso_tabs(6),
        0,
        true,
        true,
        None,
    );
    harness.run();
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        64.0,
        "X1：极窄条区「标签0」左缘（视区宽钳到 0，选中项仍被滚入）"
    );
}

/// 同一帧里落下「指针移到右钮、按下、右方向键」三个事件（载体 A、步长 5 毫秒），
/// 之后逐帧走五帧、松开、run 收敛。`drop_focused` = 第 2 帧前把项集截到只剩第 0 项
/// （对照组）。三个事件直接塞进下一帧的原始输入——`h.event()` 是排队、每个事件
/// 各出一帧，凑不成同帧
fn tso_same_frame(drop_focused: bool) -> egui_kittest::Harness<'static, TsoState> {
    let mut harness = tso_build_a(Some(TSO_STEP_DT));
    harness.get_by_role_and_label(Role::Tab, "标签0").focus();
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    harness.input_mut().events.extend([
        egui::Event::PointerMoved(pos),
        tso_button(pos, true),
        egui::Event::Key {
            key: Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        },
    ]);
    harness.step();
    for k in 1..=5 {
        if drop_focused && k == 2 {
            harness.state_mut().tabs.truncate(1);
        }
        harness.step();
    }
    harness.input_mut().events.push(tso_button(pos, false));
    harness.run();
    harness
}

/// X5 同帧步进优先：步进先写回，滚入顺延、落点正确（载体 A）。「标签0」聚焦后，
/// 同一帧落下「指针移到右钮、按下、右方向键」：聚焦项移到「标签1」，这一帧也有
/// 一步步进。五帧后松开、run：「标签1」贴视区右缘 [101,24]——顺延的滚入等上一次
/// 写回落到排版上才发，位移不多算一个步进量（不等的话落到 [51,24]）。对照组：
/// 第 2 帧前把项集截到只剩第 0 项——顺延的请求取出时复核下标，不 panic，「标签0」
/// 左缘 66
#[test]
fn tso_same_frame_step_then_deferred_bring() {
    let harness = tso_same_frame(false);
    assert_eq!(
        tso_tab(&harness, "标签1"),
        [101.0, 24.0, 100.0, 32.0],
        "X5 主组：同帧步进 + 右方向键、五帧后松开，「标签1」矩形（贴视区右缘）"
    );
    let harness = tso_same_frame(true);
    assert_eq!(
        tso_tab_left(&harness, "标签0"),
        66.0,
        "X5 对照组：顺延期间聚焦项被删，「标签0」左缘"
    );
}

// ---- 溢出滚动快照 8 张（窗 300×120；深色 7 张 + 浅色 1 张）----

/// dark-start：载体 A、偏移 0——两端各一枚滚动钮，左钮禁用、右钮启用
#[test]
fn snapshot_tab_view_overflow_dark_start() {
    tso_snap(tso_build_a(None), "tab-view-overflow-dark-start");
}

/// dark-mid：点右钮一次（偏移 50），指针移到内容区——两枚钮都启用，视区左缘处
/// 页签被裁成直边
#[test]
fn snapshot_tab_view_overflow_dark_mid() {
    let mut harness = tso_build_a(None);
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    tso_click_at(&mut harness, pos);
    harness.hover_at(pos2(150.0, 100.0));
    tso_snap(harness, "tab-view-overflow-dark-mid");
}

/// dark-end：点右钮十次（偏移 465，贴右端），指针移到内容区——右钮禁用、左钮启用，
/// 末项右翼片完整
#[test]
fn snapshot_tab_view_overflow_dark_end() {
    let mut harness = tso_build_a(None);
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    for _ in 0..10 {
        tso_click_at(&mut harness, pos);
    }
    harness.hover_at(pos2(150.0, 100.0));
    tso_snap(harness, "tab-view-overflow-dark-end");
}

/// dark-inc-hover：指针悬停右钮——悬停底、圆角 4
#[test]
fn snapshot_tab_view_overflow_dark_inc_hover() {
    let mut harness = tso_build_a(None);
    harness.run();
    harness.hover_at(tso_inc_rect(&harness, true).center());
    tso_snap(harness, "tab-view-overflow-dark-inc-hover");
}

/// dark-dec-pressed：指针按住左钮（先点右钮两次滚到中部让左钮启用）。按住期间只
/// `step()`、绝不 `run()`；**第三次 `step()` 之后必须立刻取图**——此时偏移 50、
/// 左钮启用、有按下底；再多走一步重复就到点，读数归 0、左钮转禁用、按下底消失
#[test]
fn snapshot_tab_view_overflow_dark_dec_pressed() {
    let mut harness = tso_build_a(None);
    harness.run();
    let pos = tso_inc_rect(&harness, true).center();
    for _ in 0..2 {
        tso_click_at(&mut harness, pos);
    }
    let dec = tso_dec_rect(&harness).center();
    harness.hover_at(dec);
    harness.step();
    harness.drag_at(dec);
    harness.set_render_cursor(false);
    harness.run_steps(3);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.snapshot("tab-view-overflow-dark-dec-pressed");
}

/// dark-focused：载体 E，「标签0」聚焦后按一次右方向键——聚焦项「标签1」停在视区
/// 右缘 [101,24]，焦点环整圈、不被视区裁
#[test]
fn snapshot_tab_view_overflow_dark_focused() {
    let mut harness = tso_build_e(0);
    harness.get_by_role_and_label(Role::Tab, "标签0").focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.snapshot("tab-view-overflow-dark-focused");
}

/// dark-size-to-content：载体 F（短标题 A–H），选中「D」——页签在视区里被裁，选中项
/// 完整
#[test]
fn snapshot_tab_view_overflow_dark_size_to_content() {
    tso_snap(tso_build_f(3), "tab-view-overflow-dark-size-to-content");
}

/// light-start：载体 A、浅色主题、偏移 0——同 dark-start
#[test]
fn snapshot_tab_view_overflow_light_start() {
    let harness = tso_build(
        vec2(300.0, 120.0),
        Theme::Light,
        TabWidthMode::Equal,
        tso_tabs(6),
        0,
        true,
        true,
        None,
    );
    tso_snap(harness, "tab-view-overflow-light-start");
}
