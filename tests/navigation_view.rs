//! navigation_view 行为断言 + 规格值断言 + 快照矩阵（迭代规格
//! .temp/changes/2026-11-20-navigation-view/）。
//!
//! 断言十七条（40-acceptance #1-#11/#15 + 常量/码位值前置 + 三核实项探针
//! 行为化）+ 快照矩阵 10 张（dark×6 + light×4，#12）。
//!
//! 确定性来源与 tab_view.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死主题）；无动画全直拍（官方项底/前景态全
//! Setter 瞬时——research A.7；指示器官方 600ms 为显式偏离砍档）。
//! 测试时序规范：click() 只入队，run 后状态才翻（click → run → 断言）；
//! hover = hover_at 项文本列中心 → run → set_render_cursor(false)；
//! pressed = hover_at → drag_at 按下不释放 → run；focused = focus() 直连
//! （指针不入场）；children-expanded = 点击 chevron 驱动（Memory 自持
//! 展开态无测试侧注入面，点击是唯一路径）；chevron 点击 = PointerMoved +
//! PointerButton 按放合成事件直塞（chevron 无 a11y 节点，Node::click 同构
//! 手法）。焦点锁时序：focus() → run 一帧落定（set_focus_lock_filter 次帧
//! 生效——tab_view 教训入档）→ key → run。
//! WidgetInfo selected 断言通道 = `accesskit_node().toggled()`（egui 落
//! Toggled——research C.3 沿用）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::{Role, Toggled};
use egui::{Key, PointerButton, Pos2, Theme, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};

use egui_fluent2::{NAV_CHEVRON_HIT_WIDTH, NavigationItem};

/// 钉死文案（导航项 header 文本即 ListItem 节点 label；汉堡钮 label 为
/// 组件内联常量口径——20-api 零独立 label 常量）
const NAV1: &str = "主页";
const NAV2: &str = "收藏";
const NAV_CHILD1: &str = "子项甲";
const NAV_CHILD2: &str = "子项乙";
const NAV3: &str = "关于";
const FOOTER1: &str = "设置";
const HAMBURGER_LABEL: &str = "导航";

/// 键盘焦点链测试集文案（乙 disabled——跳过逻辑载体）
const FOCUS_A: &str = "甲";
const FOCUS_B: &str = "乙";
const FOCUS_C: &str = "丙";
const FOCUS_F: &str = "丁";

/// 钉死 helper 状态袋（50-plan 逐字）：pane_open/selected 调用方持；
/// invoked 回调捕获；pane_width = pane 容器 Response 宽捕获（验收 #1/#6
/// 载体）
#[derive(Default)]
struct NavState {
    pane_open: bool,
    selected: Vec<usize>,
    invoked: Vec<Vec<usize>>,
    pane_width: f32,
}

/// 默认三项 + footer 一项（50-plan helper 逐字）：主页（icon PAGE）/
/// 收藏（icon SEARCH，两子项）/ 关于；footer 设置（icon SETTINGS）
fn default_items() -> Vec<NavigationItem> {
    vec![
        NavigationItem::new(NAV1).icon(egui_fluent2::icon::PAGE),
        NavigationItem::new(NAV2)
            .icon(egui_fluent2::icon::SEARCH)
            .push_child(NavigationItem::new(NAV_CHILD1))
            .push_child(NavigationItem::new(NAV_CHILD2)),
        NavigationItem::new(NAV3),
    ]
}

fn default_footer() -> Vec<NavigationItem> {
    vec![NavigationItem::new(FOOTER1).icon(egui_fluent2::icon::SETTINGS)]
}

fn build() -> egui_kittest::Harness<'static, NavState> {
    build_with(Theme::Dark, true, vec![0])
}

/// 主题 + 初始 pane_open + 初始 selected 参数化（50-plan helper——快照与
/// 行为断言载体）
fn build_with(
    theme: Theme,
    pane_open: bool,
    selected: Vec<usize>,
) -> egui_kittest::Harness<'static, NavState> {
    build_custom(
        theme,
        pane_open,
        selected,
        default_items(),
        default_footer(),
        true,
    )
}

/// on_invoke=None 变体（验收 #9 后半）
fn build_no_invoke() -> egui_kittest::Harness<'static, NavState> {
    build_custom(
        Theme::Dark,
        true,
        vec![0],
        default_items(),
        default_footer(),
        false,
    )
}

/// 键盘焦点链测试集：甲 / 乙（disabled）/ 丙 + footer 丁（无图标无子项
/// ——箭头跳过 disabled 断言载体）
fn build_focus_set() -> egui_kittest::Harness<'static, NavState> {
    build_custom(
        Theme::Dark,
        true,
        Vec::new(),
        vec![
            NavigationItem::new(FOCUS_A),
            NavigationItem::new(FOCUS_B).enabled(false),
            NavigationItem::new(FOCUS_C),
        ],
        vec![NavigationItem::new(FOCUS_F)],
        true,
    )
}

/// 全参数化 helper：项集 / footer 集 / 双回调开关（None 分支走 Box<dyn
/// FnMut> 统一类型避免分支类型发散——tab_view 同构）
#[allow(clippy::type_complexity)]
fn build_custom(
    theme: Theme,
    pane_open: bool,
    selected: Vec<usize>,
    items: Vec<NavigationItem>,
    footer: Vec<NavigationItem>,
    with_invoke: bool,
) -> egui_kittest::Harness<'static, NavState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(560.0, 400.0))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut NavState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let mut on_invoke: Option<Box<dyn FnMut(&[usize])>> = if with_invoke {
                        Some(Box::new(|path: &[usize]| {
                            state.invoked.push(path.to_vec());
                        }))
                    } else {
                        None
                    };
                    let resp = egui_fluent2::navigation_view(
                        ui,
                        &mut state.pane_open,
                        &mut state.selected,
                        &items,
                        &footer,
                        on_invoke.as_mut(),
                        |ui| {
                            ui.label("内容区");
                        },
                    );
                    state.pane_width = resp.rect.width();
                });
            },
            NavState {
                pane_open,
                selected,
                ..Default::default()
            },
        )
}

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（RDP 会话对并发 GPU
/// 实例敏感）——快照渲染经此锁全局串行（tests/tab_view.rs 家规）；
/// 断言测试不渲染、不受影响
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 任意坐标合成点击（chevron 无 a11y 节点不可 Node::click——kittest
/// PointerMoved + PointerButton 按放同构手法）
fn click_at(harness: &mut egui_kittest::Harness<'static, NavState>, pos: Pos2) {
    harness.event(egui::Event::PointerMoved(pos));
    harness.event(egui::Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::default(),
    });
    harness.event(egui::Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::default(),
    });
}

/// 项文本列中心（hover/pressed 规程用——载体项无子项无 chevron，整行
/// 即文本列）
fn item_center(harness: &egui_kittest::Harness<'static, NavState>, label: &str) -> Pos2 {
    let rect = harness.get_by_role_and_label(Role::ListItem, label).rect();
    rect.center()
}

/// chevron 命中区中心（命中格 = 项右缘 40px 全高——点击隔离断言与
/// children-expanded 快照规程用）
fn chevron_center(harness: &egui_kittest::Harness<'static, NavState>, label: &str) -> Pos2 {
    let rect = harness.get_by_role_and_label(Role::ListItem, label).rect();
    Pos2::new(rect.right() - NAV_CHEVRON_HIT_WIDTH * 0.5, rect.center().y)
}

// ---------------------------------------------------------------------------
// 规格值断言（40-acceptance #1/#2；值前置代码块照 50-plan == 20-api 同源逐字）
// ---------------------------------------------------------------------------

/// #1 十八常量值前置（50-plan 代码块逐字；20-api 单一真源）
#[test]
fn eighteen_constants_match_spec() {
    assert_eq!(egui_fluent2::NAV_PANE_OPEN_WIDTH, 320.0);
    assert_eq!(egui_fluent2::NAV_PANE_COMPACT_WIDTH, 48.0);
    assert_eq!(egui_fluent2::NAV_ITEM_MIN_HEIGHT, 36.0);
    assert_eq!(egui_fluent2::NAV_ITEM_MARGIN_HORIZONTAL, 4.0);
    assert_eq!(egui_fluent2::NAV_ITEM_MARGIN_VERTICAL, 2.0);
    assert_eq!(egui_fluent2::NAV_ITEM_CORNER_RADIUS, 8.0);
    assert_eq!(egui_fluent2::NAV_ITEM_INDENT, 31.0);
    assert_eq!(egui_fluent2::NAV_ITEM_ICON_SIZE, 16.0);
    assert_eq!(egui_fluent2::NAV_ITEM_NO_ICON_COLUMN, 8.0);
    assert_eq!(egui_fluent2::NAV_INDICATOR_WIDTH, 3.0);
    assert_eq!(egui_fluent2::NAV_INDICATOR_HEIGHT, 16.0);
    assert_eq!(egui_fluent2::NAV_INDICATOR_RADIUS, 2.0);
    assert_eq!(egui_fluent2::NAV_CHEVRON_SIZE, 12.0);
    assert_eq!(egui_fluent2::NAV_CHEVRON_FONT_SIZE, 8.0);
    assert_eq!(egui_fluent2::NAV_CHEVRON_HIT_WIDTH, 40.0);
    assert_eq!(egui_fluent2::NAV_HAMBURGER_MIN_WIDTH, 40.0);
    assert_eq!(egui_fluent2::NAV_HAMBURGER_MIN_HEIGHT, 36.0);
    assert_eq!(egui_fluent2::NAV_CONTENT_CORNER_RADIUS, 8.0);
}

/// #2 icons 码位：NAV_MENU = E700（红先——真新增一枚，26→27）
#[test]
fn nav_menu_icon_codepoint() {
    assert_eq!(egui_fluent2::icon::NAV_MENU, '\u{E700}');
}

/// #1 规格值：项 rect 高 == 36.0（载体 = 项 label rect 高——ListItem 节点
/// 即项本体 interact 节点）；pane 展开宽 == 320.0（载体 = 状态袋捕获 pane
/// 区宽）。
#[test]
fn item_spec_height() {
    let mut harness = build();
    harness.run();
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListItem, NAV1)
            .rect()
            .height(),
        36.0,
        "导航项高 = NAV_ITEM_MIN_HEIGHT"
    );
    assert_eq!(
        harness.state().pane_width,
        320.0,
        "pane 展开宽 = NAV_PANE_OPEN_WIDTH"
    );
}

// ---------------------------------------------------------------------------
// 行为断言（40-acceptance #3/#4/#5/#6/#7/#8/#9/#10/#15 + 三核实项探针）
// ---------------------------------------------------------------------------

/// #3 选择行为：初始 selected=[0] → 点击第二项（有子项）→ selected==[1]
/// 且子树展开翻转（置选中 + 翻展开一体——官方 invoke 语义；展开翻转载体
/// = 子项 label 在档性）→ 点击第三项（无子项）→ selected==[2] 且子树
/// 已收起（再点再翻）。
#[test]
fn select_by_click() {
    let mut harness = build();
    harness.run();
    assert_eq!(harness.state().selected, vec![0], "初始 selected=[0]");
    assert!(
        harness.query_by_label(NAV_CHILD1).is_none(),
        "初始子树收起（子项 label 不在档）"
    );
    harness.get_by_role_and_label(Role::ListItem, NAV2).click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        vec![1],
        "点击第二项置 selected=[1]"
    );
    assert!(
        harness.query_by_label(NAV_CHILD1).is_some(),
        "点击有子项项同时翻转展开（官方 invoke 语义一体）"
    );
    harness.get_by_role_and_label(Role::ListItem, NAV3).click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        vec![2],
        "点击第三项置 selected=[2]"
    );
}

/// #4 chevron 命中隔离：点有子项项的 chevron → 子项 label 在档性翻转
/// （展开载体）但 selected 不变且 on_invoke 未发（状态袋三证）。
#[test]
fn chevron_isolated() {
    let mut harness = build();
    harness.run();
    assert!(harness.query_by_label(NAV_CHILD1).is_none(), "初始收起");
    let pos = chevron_center(&harness, NAV2);
    click_at(&mut harness, pos);
    harness.run();
    assert!(
        harness.query_by_label(NAV_CHILD1).is_some(),
        "chevron 点击只翻展开"
    );
    assert_eq!(harness.state().selected, vec![0], "selected 不变");
    assert!(harness.state().invoked.is_empty(), "on_invoke 未发");
}

/// #5 汉堡钮：点击 → pane_open 翻转（状态袋）；展开↔折叠两态布局切换
/// （pane 区宽 320↔48 载体）。
#[test]
fn hamburger_toggles() {
    let mut harness = build();
    harness.run();
    assert!(harness.state().pane_open, "初始展开");
    assert_eq!(harness.state().pane_width, 320.0);
    harness
        .get_by_role_and_label(Role::Button, HAMBURGER_LABEL)
        .click();
    harness.run();
    assert!(!harness.state().pane_open, "点击翻转 pane_open");
    assert_eq!(harness.state().pane_width, 48.0, "折叠态 pane 区宽 = 48");
    harness
        .get_by_role_and_label(Role::Button, HAMBURGER_LABEL)
        .click();
    harness.run();
    assert!(harness.state().pane_open, "再点回展开");
    assert_eq!(harness.state().pane_width, 320.0);
}

/// #6 折叠态收容：pane_open=false → 项标题 label 查不到（48 列无标题）
/// + pane 区宽 == 48.0；子项 label 仍查不到（展开态折叠下不展开）。
#[test]
fn collapsed_no_labels() {
    let mut harness = build_with(Theme::Dark, false, vec![0]);
    harness.run();
    assert_eq!(
        harness.state().pane_width,
        48.0,
        "折叠宽 = NAV_PANE_COMPACT_WIDTH"
    );
    assert_eq!(
        harness.query_all_by_label(NAV1).count(),
        0,
        "折叠态项标题 label 查不到"
    );
    assert_eq!(
        harness.query_all_by_label(NAV_CHILD1).count(),
        0,
        "子项 label 折叠态不在档"
    );
    assert_eq!(
        harness.query_all_by_role(Role::ListItem).count(),
        4,
        "四项节点仍在档（主页/收藏/关于/设置——折叠只收标题不收节点）"
    );
}

/// #7 子项缩进：展开后子项 rect 左缘 == 父项 rect 左缘 + 31.0（载体 =
/// a11y 节点 rect 父子差——控件不外泄布局 rect；官方 c_itemIndentation
/// 每层深度直译）。
#[test]
fn child_indent_31() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, NAV2).click();
    harness.run();
    let parent = harness.get_by_role_and_label(Role::ListItem, NAV2).rect();
    let child = harness
        .get_by_role_and_label(Role::ListItem, NAV_CHILD1)
        .rect();
    assert!(
        (child.left() - parent.left() - 31.0).abs() <= 1.0,
        "子项左缘 - 父项左缘 = NAV_ITEM_INDENT 31（实测差 {}）",
        child.left() - parent.left()
    );
}

/// #8 键盘 ↑/↓ 移焦（焦点锁时序——focus 后先 run 一帧落定 filter 再按键）：
/// 第二项 ↓ → 第三项 focused 且 selected 不变（移焦非选择）；↑ 回邻项；
/// ↑ 自首项回绕到末项（footer 设置）；↓ 自末项回绕到首项。
#[test]
fn arrow_focus_moves() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, NAV2).focus();
    harness.run(); // 聚焦落定（焦点锁次帧生效——tab_view 教训）
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, NAV3)
            .is_focused(),
        "ArrowDown 移焦点到下邻（非选择）"
    );
    assert_eq!(
        harness.state().selected,
        vec![0],
        "↑/↓ 焦点移动不改变 selected"
    );

    harness.get_by_role_and_label(Role::ListItem, NAV2).focus();
    harness.run();
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, NAV1)
            .is_focused(),
        "ArrowUp 移焦点到上邻"
    );

    harness.get_by_role_and_label(Role::ListItem, NAV1).focus();
    harness.run();
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, FOOTER1)
            .is_focused(),
        "ArrowUp 自首项回绕到末项（footer 设置）"
    );

    harness.key_press(Key::ArrowDown);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, NAV1)
            .is_focused(),
        "ArrowDown 自末项回绕到首项"
    );
}

/// #8 后半 Home/End：Home → 首项 focused；End → 末项（footer）focused
/// （官方 NV.cpp §3004-3011 确证存在——与 TabView 相反勿互推）。
#[test]
fn home_end_focus() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, NAV2).focus();
    harness.run();
    harness.key_press(Key::Home);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, NAV1)
            .is_focused(),
        "Home 焦点移首项"
    );
    harness.key_press(Key::End);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, FOOTER1)
            .is_focused(),
        "End 焦点移末项（footer）"
    );
}

/// #8 后半父项 Space：聚焦父项 key Space → 子项 label 在档性翻转（展开
/// 载体）且焦点不动（官方左模式语义——合成点击不改焦点；置选中 + 翻
/// 展开一体同点击路径）。
#[test]
fn parent_space_toggles_expand() {
    let mut harness = build();
    harness.run();
    assert!(harness.query_by_label(NAV_CHILD1).is_none());
    harness.get_by_role_and_label(Role::ListItem, NAV2).focus();
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert!(
        harness.query_by_label(NAV_CHILD1).is_some(),
        "Space 翻转展开（聚焦合成点击）"
    );
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, NAV2)
            .is_focused(),
        "父项 Space 不移焦"
    );
    assert_eq!(
        harness.state().selected,
        vec![1],
        "Space 合成点击置选中（官方 invoke 语义同点击）"
    );
}

/// #10 决策 10 载体：↑/↓ 跳过 disabled 项回绕（焦点集乙 disabled）；
/// 点击 disabled 项不置选中。
#[test]
fn disabled_skipped_by_arrows() {
    let mut harness = build_focus_set();
    harness.run();
    harness
        .get_by_role_and_label(Role::ListItem, FOCUS_A)
        .focus();
    harness.run();
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, FOCUS_C)
            .is_focused(),
        "ArrowDown 跳过 disabled 乙"
    );
    assert!(
        !harness
            .get_by_role_and_label(Role::ListItem, FOCUS_B)
            .is_focused(),
        "disabled 项不被聚焦"
    );
    harness
        .get_by_role_and_label(Role::ListItem, FOCUS_B)
        .click();
    harness.run();
    assert!(
        harness.state().selected.is_empty(),
        "点击 disabled 项不置选中（无 selected 初值集）"
    );
}

/// #9 invoke 回调：点项 → on_invoke 收 path；已选中项再点 → 回调恒发
/// （官方 ItemInvoked 语义）；on_invoke=None 无 panic。
#[test]
fn invoke_always_fires() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, NAV1).click();
    harness.run();
    assert_eq!(
        harness.state().invoked,
        vec![vec![0]],
        "已选中项再点回调恒发"
    );
    harness.get_by_role_and_label(Role::ListItem, NAV3).click();
    harness.run();
    assert_eq!(harness.state().invoked, vec![vec![0], vec![2]]);

    let mut harness = build_no_invoke();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, NAV2).click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        vec![1],
        "on_invoke=None 点击照常置选中，无 panic"
    );
}

/// #10 越界路径清空：selected=[99] → run → 不 panic、状态袋读回空 Vec
/// （控件每帧清空写回——设计裁定，语义与 TabView clamp 不同）、无选中
/// 指示器（载体 = 首项 toggled False）；后续点击照常置路径。
#[test]
fn out_of_range_path_cleared() {
    let mut harness = build_with(Theme::Dark, true, vec![99]);
    harness.run();
    assert_eq!(
        harness.state().selected,
        Vec::<usize>::new(),
        "越界路径每帧清空写回（调用方勿缓存副本）"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListItem, NAV1)
            .accesskit_node()
            .toggled(),
        Some(Toggled::False),
        "无有效选中（指示器不显示的语义载体）"
    );
    harness.get_by_role_and_label(Role::ListItem, NAV3).click();
    harness.run();
    assert_eq!(harness.state().selected, vec![2], "清空后点击照常置路径");
}

/// #15 footer 项不参与选中：点击 footer 项 → on_invoke 收哨兵路径
/// [usize::MAX, 0] 且 selected 不变、指示器不动（载体 = 首项选中态保持
/// ——设计裁定：footer 只发回调，官方可选中语义坑注申报）。
#[test]
fn footer_not_selectable() {
    let mut harness = build();
    harness.run();
    harness
        .get_by_role_and_label(Role::ListItem, FOOTER1)
        .click();
    harness.run();
    assert_eq!(
        harness.state().invoked,
        vec![vec![usize::MAX, 0]],
        "footer 哨兵编码 [usize::MAX, k]"
    );
    assert_eq!(
        harness.state().selected,
        vec![0],
        "footer 点击不改 selected"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListItem, NAV1)
            .accesskit_node()
            .toggled(),
        Some(Toggled::True),
        "选中指示器不动（首项选中态保持）"
    );
}

/// #11 a11y：Navigation 容器、List×2（主列表加 footer 列表）、带 label 的
/// ListItem×4、Main 内容区四 role 在档；汉堡钮 Button「导航」且为唯一
/// Button 节点（chevron 无独立节点）；选中项 toggled 通道。
#[test]
fn a11y_roles() {
    let mut harness = build();
    harness.run();
    assert_eq!(
        harness.get_all_by_role(Role::Navigation).count(),
        1,
        "外层容器 Role::Navigation 唯一"
    );
    assert_eq!(
        harness.get_all_by_role(Role::List).count(),
        2,
        "项列表 Role::List（主列表 + footer 列表）"
    );
    assert_eq!(
        harness.get_all_by_role(Role::ListItem).count(),
        4,
        "ListItem×4"
    );
    for label in [NAV1, NAV2, NAV3, FOOTER1] {
        let node = harness.get_by_role_and_label(Role::ListItem, label);
        assert_eq!(
            node.accesskit_node().role(),
            Role::ListItem,
            "项节点 Role = ListItem + label = {label}"
        );
    }
    assert_eq!(
        harness.get_all_by_role(Role::Main).count(),
        1,
        "内容区 Role::Main 在档"
    );
    assert_eq!(
        harness.get_all_by_role(Role::Button).count(),
        1,
        "Button 仅汉堡钮一枚（chevron 手绘无独立节点）"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Button, HAMBURGER_LABEL)
            .accesskit_node()
            .role(),
        Role::Button,
        "汉堡钮 Role::Button + label「导航」"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListItem, NAV1)
            .accesskit_node()
            .toggled(),
        Some(Toggled::True),
        "选中项 selected 态挂点（toggled 通道）"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListItem, NAV3)
            .accesskit_node()
            .toggled(),
        Some(Toggled::False),
        "非选中项 toggled False"
    );
}

/// 核实项探针（结论回填 10-ui）：
/// 1. per-path 展开态 id 稳定——选中切换/重选不扰动展开标记（temp 键 =
///    path 派生 id，与布局序无关）；
/// 2. 已展开父项再点 → 展开翻转收起（官方 invoke 再点再翻语义）；
/// 3. 折叠态展开标记保留——收 pane 子项消失、重开 pane 子树自动展开
///    （自持 temp 未清）。
#[test]
fn expand_state_stability() {
    // 探针 1 + 2：展开 → 选中切走 → 展开保留；已展开父项再点 → 收起
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, NAV2).click();
    harness.run();
    assert!(harness.query_by_label(NAV_CHILD1).is_some(), "父项点击展开");
    harness.get_by_role_and_label(Role::ListItem, NAV1).click();
    harness.run();
    assert!(
        harness.query_by_label(NAV_CHILD1).is_some(),
        "选中切走后展开态保留（per-path temp 稳定）"
    );
    harness.get_by_role_and_label(Role::ListItem, NAV2).click();
    harness.run();
    assert!(
        harness.query_by_label(NAV_CHILD1).is_none(),
        "已展开父项再点收起（再点再翻）"
    );

    // 探针 3：折叠保留展开标记——收 pane 子项消失，开 pane 子项复现
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, NAV2).click();
    harness.run();
    assert!(harness.query_by_label(NAV_CHILD1).is_some());
    harness
        .get_by_role_and_label(Role::Button, HAMBURGER_LABEL)
        .click();
    harness.run();
    assert_eq!(
        harness.query_all_by_label(NAV_CHILD1).count(),
        0,
        "折叠态子项不渲染（展开标记保留）"
    );
    harness
        .get_by_role_and_label(Role::Button, HAMBURGER_LABEL)
        .click();
    harness.run();
    assert!(
        harness.query_by_label(NAV_CHILD1).is_some(),
        "重开 pane 子树自动展开（自持 temp 未清）"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #12）：10 张 = dark×6（rest-selected /
// pane-collapsed / hover / pressed / focused / children-expanded）+
// light×4（rest-selected / hover / children-expanded / pane-collapsed），
// 名 `nav-view-{theme}-{state}`。
//
// 逐张构造参数钉死（50-plan 快照清单）：rest-selected = build() 直拍
// （pane_open=true + 初始 selected=[0]）；pane-collapsed =
// build_with(theme, false, [0]) 直拍；hover/pressed = build() 指针态异
// （hover_at 文本列中心 → run → set_render_cursor(false)；pressed 加
// drag_at 按下不释放）；focused = focus() 直连（选中项——焦点环 + 指示
// 器让位 3px）；children-expanded = build_with(.., [1, 0]) 初始子项选中
// + 点击「收藏」chevron 驱动展开（Memory 自持态点击是唯一路径）→
// remove_cursor 清指针（防父项 hover 档入图）。无动画全直拍。多快照
// RENDER_LOCK 串行家规。
// ---------------------------------------------------------------------------

fn snap(mut harness: egui_kittest::Harness<'static, NavState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

/// hover 态规程：hover_at 项文本列中心 → run → set_render_cursor(false)
/// （指针 hover 必须在、合成光标不入图家规）
fn nav_hovered(theme: Theme) -> egui_kittest::Harness<'static, NavState> {
    let mut harness = build_with(theme, true, vec![0]);
    harness.run();
    let pos = item_center(&harness, NAV3);
    harness.hover_at(pos);
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// pressed 态规程（menu_item_pressed 家规）：hover_at → drag_at 同点按下
/// 不释放 → run → set_render_cursor(false)
fn nav_pressed(theme: Theme) -> egui_kittest::Harness<'static, NavState> {
    let mut harness = build_with(theme, true, vec![0]);
    harness.run();
    let pos = item_center(&harness, NAV3);
    harness.hover_at(pos);
    harness.drag_at(pos); // 按下不释放
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// focused 态规程（check_box focused 家规）：focus() 直连——指针不入场，
/// 焦点环独占图（焦点项 = 选中项：焦点环 + 指示器让位 3px 同图）
fn nav_focused() -> egui_kittest::Harness<'static, NavState> {
    let harness = build();
    harness.get_by_role_and_label(Role::ListItem, NAV1).focus();
    harness
}

/// children-expanded 态规程：build_with(.., vec![1, 0])（子项甲选中）→
/// 点击「收藏」chevron 驱动展开 → remove_cursor 清指针（防父项 hover 档
/// 入图）→ run 稳定
fn nav_children_expanded(theme: Theme) -> egui_kittest::Harness<'static, NavState> {
    let mut harness = build_with(theme, true, vec![1, 0]);
    harness.run();
    let pos = chevron_center(&harness, NAV2);
    click_at(&mut harness, pos);
    harness.remove_cursor();
    harness.run();
    harness
}

// ---- dark 6 张 ----

/// dark-rest-selected：展开档，首项选中（指示器）+ 普通项 + 有子项项
/// chevron 收 + footer 项 + 内容区
#[test]
fn snapshot_nav_view_dark_rest_selected() {
    snap(build(), "nav-view-dark-rest-selected");
}

/// dark-pane-collapsed：48 图标列（标题不画、子项不渲染）
#[test]
fn snapshot_nav_view_dark_pane_collapsed() {
    snap(
        build_with(Theme::Dark, false, vec![0]),
        "nav-view-dark-pane-collapsed",
    );
}

/// dark-hover：hover 普通项（hover_bg 档）
#[test]
fn snapshot_nav_view_dark_hover() {
    snap(nav_hovered(Theme::Dark), "nav-view-dark-hover");
}

/// dark-pressed：按下普通项（pressed_bg + 前景退 secondary）
#[test]
fn snapshot_nav_view_dark_pressed() {
    snap(nav_pressed(Theme::Dark), "nav-view-dark-pressed");
}

/// dark-focused：键盘焦点选中项（焦点环 + 指示器上移 3px 让位）
#[test]
fn snapshot_nav_view_dark_focused() {
    snap(nav_focused(), "nav-view-dark-focused");
}

/// dark-children-expanded：子项展开（缩进 31 + chevron 翻转 + 子项选中
/// 态指示器）
#[test]
fn snapshot_nav_view_dark_children_expanded() {
    snap(
        nav_children_expanded(Theme::Dark),
        "nav-view-dark-children-expanded",
    );
}

// ---- light 4 张 ----

#[test]
fn snapshot_nav_view_light_rest_selected() {
    snap(
        build_with(Theme::Light, true, vec![0]),
        "nav-view-light-rest-selected",
    );
}

#[test]
fn snapshot_nav_view_light_hover() {
    snap(nav_hovered(Theme::Light), "nav-view-light-hover");
}

#[test]
fn snapshot_nav_view_light_children_expanded() {
    snap(
        nav_children_expanded(Theme::Light),
        "nav-view-light-children-expanded",
    );
}

#[test]
fn snapshot_nav_view_light_pane_collapsed() {
    snap(
        build_with(Theme::Light, false, vec![0]),
        "nav-view-light-pane-collapsed",
    );
}
