//! navigation_bar 行为断言 + 规格值断言（迭代规格
//! `.temp/changes/2026-11-23-navigation-bar/`；T1 栏本体 + T2 栏级滑动
//! 动画阶段）。
//!
//! 断言面（40-acceptance 归属：T1 = #1 二十二常量 / #2 布局锚（栏宽恒等
//! 式 / 项格 rect / footer 锚底 / 项间距 / 区间距下限 / 长词省略不撑宽）/
//! #5 选中语义 / #6 键盘（navigation_view 亲缘口径——移焦不换选）/
//! #8 a11y 五组；T2 = #7 动画锚八条——锚边沿触发/首滑直落/settled 归位/
//! 中断重设/瞬切档/同值无迁移）。指示器/图标/文字几何探针（#3/#4）与
//! squash-stretch 两段几何解算 = src 模块内单元测试（手绘元素无 a11y
//! 节点，pub(crate) 探针集成面够不到——segmented 先例同构）；快照 13 张
//! 归 T3 阶段（50-plan §0.4 阶段划分）。
//!
//! 确定性来源与 segmented.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死主题；替换形口径——内置字体链无 CJK 与图标
//! 字形，读图层知晓）。T2 动画断言追加钉 time 管线与像素采样通道（详见
//! T2 节首注释块）。
//!
//! 测试时序规范：click() 只入队，run 后状态才翻（click → run → 断言）；
//! focus() 后先 run 一帧（焦点锁 set_focus_lock_filter 次帧生效——
//! tab_view 教训）。WidgetInfo selected 断言通道 =
//! `accesskit_node().toggled()`（egui 落 Toggled 非 Selected——框架 gap
//! ，tab_view/segmented/navigation_view 同口径）。动画路径帧推进一律
//! 钉 time + step()/run_steps()（run() 在持续 repaint 下超 max_steps
//! 会 panic——pivot 先例口径；T2 settled 断言用 run() 时动画已收敛无
//! repaint 风险）。

use std::sync::{Mutex, PoisonError};

use egui::accesskit::{Role, Toggled};
use egui::{Key, Theme, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};

use egui_fluent2::{
    NAV_BAR_ICON_DISABLED_OPACITY, NAV_BAR_ICON_REST_OPACITY, NAV_BAR_ICON_SIZE, NAV_BAR_ICON_TOP,
    NAV_BAR_INDICATOR_HEIGHT, NAV_BAR_INDICATOR_PRESSED_HEIGHT, NAV_BAR_INDICATOR_PRESSED_TOP,
    NAV_BAR_INDICATOR_RADIUS, NAV_BAR_INDICATOR_TOP, NAV_BAR_INDICATOR_WIDTH,
    NAV_BAR_ITEM_CORNER_RADIUS, NAV_BAR_ITEM_FONT_SIZE, NAV_BAR_ITEM_HEIGHT, NAV_BAR_ITEM_SPACING,
    NAV_BAR_ITEM_WIDTH, NAV_BAR_MARGIN_HORIZONTAL, NAV_BAR_PADDING_VERTICAL,
    NAV_BAR_SECTION_SPACING, NAV_BAR_SLIDE_IN_SECS, NAV_BAR_SLIDE_OUT_SECS, NAV_BAR_TEXT_HEIGHT,
    NAV_BAR_TEXT_TOP, NavBar, NavBarItem, nav_bar,
};

/// 夹具钉定（40-acceptance「测试夹具钉定」逐字）：主区四项英文短词
/// （Home / Apps / Videos / 一长词项「Application Settings」——长词项为
/// 单行省略载体）+ footer 两项（Library = selectable、Help =
/// selectable=false——qfw demo 直译布局）；图标码位取现役 `icons::icon`
/// 集（语义非逐字对照 qfw demo——本件 icons 零新增）。
const HOME: &str = "Home";
const APPS: &str = "Apps";
const VIDEOS: &str = "Videos";
const SETTINGS_LONG: &str = "Application Settings";
const LIBRARY: &str = "Library";
const HELP: &str = "Help";

fn fixture_items() -> Vec<NavBarItem> {
    vec![
        NavBarItem::new(egui_fluent2::icon::PAGE, HOME),
        NavBarItem::new(egui_fluent2::icon::GLOBE, APPS),
        NavBarItem::new(egui_fluent2::icon::MONITOR, VIDEOS),
        NavBarItem::new(egui_fluent2::icon::SETTINGS, SETTINGS_LONG),
    ]
}

fn fixture_footer() -> Vec<NavBarItem> {
    vec![
        NavBarItem::new(egui_fluent2::icon::IMPORT, LIBRARY),
        NavBarItem::new(egui_fluent2::icon::INFO, HELP).selectable(false),
    ]
}

/// disabled 中项变体（键盘跳过 / disabled 点击不响应断言载体——第二项
/// `enabled=false`，40-acceptance 夹具钉定「disabled 场景变体构造」）
fn disabled_middle_items() -> Vec<NavBarItem> {
    fixture_items()
        .into_iter()
        .enumerate()
        .map(|(i, item)| if i == 1 { item.enabled(false) } else { item })
        .collect()
}

/// helper 状态袋（selected 调用方持 + on_invoke 回调捕获 + bar_width
/// 栏宽恒等式断言载体——40-acceptance #2「状态袋捕获栏 rect 宽」）
#[derive(Default)]
struct NavState {
    selected: Option<usize>,
    invoked: Vec<usize>,
    bar_width: f32,
}

/// 全参数化 helper（行为断言载体——builder 形态）
fn build_full(
    theme: Theme,
    selected: Option<usize>,
    items: Vec<NavBarItem>,
    footer: Vec<NavBarItem>,
    with_invoke: bool,
) -> egui_kittest::Harness<'static, NavState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(240.0, 480.0))
        .with_theme(theme)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut NavState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let on_invoke: Option<Box<dyn FnMut(usize)>> = if with_invoke {
                        Some(Box::new(|k: usize| state.invoked.push(k)))
                    } else {
                        None
                    };
                    let resp = NavBar::new(items.clone())
                        .footer_items(footer.clone())
                        .show(ui, &mut state.selected, on_invoke);
                    state.bar_width = resp.rect.width();
                });
            },
            NavState {
                selected,
                invoked: Vec::new(),
                bar_width: 0.0,
            },
        )
}

fn build_with(
    theme: Theme,
    selected: Option<usize>,
    items: Vec<NavBarItem>,
) -> egui_kittest::Harness<'static, NavState> {
    build_full(theme, selected, items, fixture_footer(), true)
}

fn build() -> egui_kittest::Harness<'static, NavState> {
    build_with(Theme::Dark, None, fixture_items())
}

fn build_selected(selected: Option<usize>) -> egui_kittest::Harness<'static, NavState> {
    build_with(Theme::Dark, selected, fixture_items())
}

/// nav_bar 薄函数直驱（便捷入口同驱载体——签名面消费锚）
fn build_thin(selected: Option<usize>) -> egui_kittest::Harness<'static, NavState> {
    let items = fixture_items();
    let footer = fixture_footer();
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(240.0, 480.0))
        .with_theme(Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut NavState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let on_invoke: Option<Box<dyn FnMut(usize)>> =
                        Some(Box::new(|k: usize| state.invoked.push(k)));
                    let resp = nav_bar(ui, &mut state.selected, &items, &footer, on_invoke);
                    state.bar_width = resp.rect.width();
                });
            },
            NavState {
                selected,
                invoked: Vec::new(),
                bar_width: 0.0,
            },
        )
}

/// 紧张窗构造（区间距下限 regime 载体——窗高 360 → 栏高 328（kittest
/// harness 包装 Frame `outer_margin(8)` + egui CentralPanel 内建 Frame
/// `inner_margin(8)` = 16/边、上下合计 32——两层复合口径出处 kittest
/// app_kind.rs / egui frame.rs，segmented s3-r1 N-s3-1 同款；rect 探针
/// 实测口径）。栏高 328 落在两临界之间：**重叠真临界 374**（= 下限生
/// 效临界 378 − 区间距 4——实距 < 0 两区相叠）与**下限生效临界 378**
/// （按实现公式分解：主区列高 249 = padding 5 + 4×58 + 3×4；378 =
/// 249 + 区间距 4 + footer 列高 120 + padding 5——T1-M4 勘正：原注释
/// 「253+4+120+1」中 253 已含区间距再 +4 重复计、「+1」应为 padding 5
/// ）：锚底 footer 首项顶 = 栏底 − 5 − footer 列高 120，低于下限线 =
/// 主区末项底 + 4——无下限实现两区实距 −46 重叠（判别力实证），下限
/// 实现托起托至下限线实距恰 4）。`None` 实参走 turbofish
/// `None::<Box<dyn FnMut(usize)>>`（20-api doc 申报口径实证）。
fn build_tight(selected: Option<usize>) -> egui_kittest::Harness<'static, NavState> {
    let items = fixture_items();
    let footer = fixture_footer();
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(240.0, 360.0))
        .with_theme(Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut NavState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = NavBar::new(items.clone())
                        .footer_items(footer.clone())
                        .show(ui, &mut state.selected, None::<Box<dyn FnMut(usize)>>);
                    state.bar_width = resp.rect.width();
                });
            },
            NavState {
                selected,
                invoked: Vec::new(),
                bar_width: 0.0,
            },
        )
}

// ---------------------------------------------------------------------------
// 规格值断言（40-acceptance #1；值前置代码块照 50-plan T1 块逐字）
// ---------------------------------------------------------------------------

/// #1 二十二常量值前置（50-plan T1 代码块逐字——40-acceptance #1 单一
/// 真源；红档 = 编译失败：常量缺席即功能缺失）。
#[test]
fn twenty_two_constants_match_spec() {
    assert_eq!(NAV_BAR_ITEM_WIDTH, 64.0);
    assert_eq!(NAV_BAR_ITEM_HEIGHT, 58.0);
    assert_eq!(NAV_BAR_ICON_SIZE, 20.0);
    assert_eq!(NAV_BAR_ICON_TOP, 13.0);
    assert_eq!(NAV_BAR_TEXT_TOP, 32.0);
    assert_eq!(NAV_BAR_TEXT_HEIGHT, 26.0);
    assert_eq!(NAV_BAR_ITEM_FONT_SIZE, 11.0);
    assert_eq!(NAV_BAR_ITEM_CORNER_RADIUS, 5.0);
    assert_eq!(NAV_BAR_INDICATOR_WIDTH, 4.0);
    assert_eq!(NAV_BAR_INDICATOR_HEIGHT, 24.0);
    assert_eq!(NAV_BAR_INDICATOR_RADIUS, 2.0);
    assert_eq!(NAV_BAR_INDICATOR_TOP, 16.0);
    assert_eq!(NAV_BAR_INDICATOR_PRESSED_TOP, 19.0);
    assert_eq!(NAV_BAR_INDICATOR_PRESSED_HEIGHT, 18.0);
    assert_eq!(NAV_BAR_MARGIN_HORIZONTAL, 4.0);
    assert_eq!(NAV_BAR_PADDING_VERTICAL, 5.0);
    assert_eq!(NAV_BAR_SECTION_SPACING, 4.0);
    assert_eq!(NAV_BAR_ITEM_SPACING, 4.0);
    assert_eq!(NAV_BAR_ICON_REST_OPACITY, 0.6);
    assert_eq!(NAV_BAR_ICON_DISABLED_OPACITY, 0.4); // 存档断言值——不参与绘制
    assert_eq!(NAV_BAR_SLIDE_OUT_SECS, 0.2);
    assert_eq!(NAV_BAR_SLIDE_IN_SECS, 0.4);
}

// ---------------------------------------------------------------------------
// 行为断言——布局锚（40-acceptance #2）
// ---------------------------------------------------------------------------

/// #2 栏宽恒等式（状态袋捕获栏 rect 宽 == 2×边距 + 项宽——推导值锁，
/// NB-5 防栏宽常量双真源引入）。
#[test]
fn bar_width_identity() {
    let mut harness = build();
    harness.run();
    let want = 2.0 * NAV_BAR_MARGIN_HORIZONTAL + NAV_BAR_ITEM_WIDTH;
    assert_eq!(
        harness.state().bar_width,
        want,
        "栏宽 == 2×NAV_BAR_MARGIN_HORIZONTAL + NAV_BAR_ITEM_WIDTH = {want}（推导恒等锁）"
    );
    assert_eq!(harness.state().bar_width, 72.0, "推导值 72（qfw 布局实宽）");
}

/// #2 项格 rect 64×58（a11y rect 通道——物理像素取整 1px 容差，
/// segmented 先例口径）+ 项间距 4（相邻项 rect 顶差 62 = 58+4）。
#[test]
fn item_rects_64x58_and_spacing() {
    let mut harness = build();
    harness.run();
    let home = harness.get_by_role_and_label(Role::ListItem, HOME).rect();
    let apps = harness.get_by_role_and_label(Role::ListItem, APPS).rect();
    let videos = harness.get_by_role_and_label(Role::ListItem, VIDEOS).rect();
    assert!(
        (home.width() - NAV_BAR_ITEM_WIDTH).abs() <= 1.0
            && (home.height() - NAV_BAR_ITEM_HEIGHT).abs() <= 1.0,
        "项格 rect 64×58：{}×{}",
        home.width(),
        home.height()
    );
    let delta = apps.top() - home.top();
    assert!(
        (delta - (NAV_BAR_ITEM_HEIGHT + NAV_BAR_ITEM_SPACING)).abs() <= 1.0,
        "相邻项顶差 62（项高 58 + 项间距 4）：{delta}"
    );
    let delta2 = videos.top() - apps.top();
    assert!(
        (delta2 - (NAV_BAR_ITEM_HEIGHT + NAV_BAR_ITEM_SPACING)).abs() <= 1.0,
        "项间距逐对恒 4：{delta2}"
    );
}

/// #2 footer 区锚底（footer 末项 rect 底 == 栏 rect 底 − padding 5——
/// qfw bottomLayout AlignBottom 直译）+ 区间距下限（主区末项 rect 底 +
/// 4 <= footer 首项 rect 顶——最小间距语义锚 r1-R1-I3：footer 锚底 +
/// 栏高占满形态下两区实距随栏高伸缩、恒值断言不可达改下限锚）。
#[test]
fn footer_anchor_and_section_spacing_floor() {
    let mut harness = build();
    harness.run();
    let nav_rect = harness.get_by_role(Role::Navigation).rect();
    let settings = harness
        .get_by_role_and_label(Role::ListItem, SETTINGS_LONG)
        .rect();
    let help = harness.get_by_role_and_label(Role::Button, HELP).rect();
    assert!(
        (help.bottom() - (nav_rect.bottom() - NAV_BAR_PADDING_VERTICAL)).abs() <= 1.0,
        "footer 末项底 == 栏 rect 底 − 5（锚底）：{} vs {}",
        help.bottom(),
        nav_rect.bottom() - NAV_BAR_PADDING_VERTICAL
    );
    let library = harness
        .get_by_role_and_label(Role::ListItem, LIBRARY)
        .rect();
    assert!(
        library.top() >= settings.bottom() + NAV_BAR_SECTION_SPACING - 1.0,
        "区间距下限：footer 首项顶 {} >= 主区末项底 {} + 4",
        library.top(),
        settings.bottom()
    );
}

/// #2 区间距下限·紧张 regime（t1-r1 T1-C1 修复断言——判别力锚，窗高
/// 360 = [`build_tight`]）。实测换算（rect 探针实测口径）：栏 rect =
/// [16,16]–[88,344]（栏高 328）；主区末项（Application Settings）底 =
/// 265；锚底 footer 首项顶 = 344−5−120 = 219 < 下限线 265+4 = 269 →
/// 下限托起生效。断言双锚：①实距 == `NAV_BAR_SECTION_SPACING` 恰值
/// （托起态恒恰值——r1-R1-I3「恰值」的紧张侧对偶；无下限实现此值 =
/// 219−265 = −46，判别力实证红）；②footer 末项（Help）底 389 > 栏底
/// 344（锚底让位证据——溢出部分由父容器 clip rect 纵向裁剪，防「裁
/// 主区」类替代实现假绿）。判别力：常量零消费（锚底直落）双断言均
/// 红；常量消费且换值时实距随常量名走、断言绿（实现消费常量的正确
/// 表现）。
#[test]
fn section_spacing_floor_enforced_tight_window() {
    let mut harness = build_tight(None);
    harness.run();
    let nav_rect = harness.get_by_role(Role::Navigation).rect();
    let settings = harness
        .get_by_role_and_label(Role::ListItem, SETTINGS_LONG)
        .rect();
    let library = harness
        .get_by_role_and_label(Role::ListItem, LIBRARY)
        .rect();
    let help = harness.get_by_role_and_label(Role::Button, HELP).rect();
    let gap = library.top() - settings.bottom();
    assert!(
        (gap - NAV_BAR_SECTION_SPACING).abs() <= 1.0,
        "紧张窗实距 == SECTION_SPACING 恰值（下限托起生效）：{gap} vs {}",
        NAV_BAR_SECTION_SPACING
    );
    assert!(
        help.bottom() > nav_rect.bottom(),
        "紧张窗锚底让位：footer 末项底 {} 溢出栏底 {}（父 clip rect 裁剪语义）",
        help.bottom(),
        nav_rect.bottom()
    );
}

/// #2 长词项不撑宽（夹具长词项 rect 宽仍 64——单行省略锚，qfw
/// setFixedSize 直译）。
#[test]
fn long_text_item_stays_64_wide() {
    let mut harness = build();
    harness.run();
    let w = harness
        .get_by_role_and_label(Role::ListItem, SETTINGS_LONG)
        .rect()
        .width();
    assert!(
        (w - NAV_BAR_ITEM_WIDTH).abs() <= 1.0,
        "长词「{SETTINGS_LONG}」项宽仍 64（单行省略）：{w}"
    );
}

// ---------------------------------------------------------------------------
// 行为断言——选中语义（40-acceptance #5）
// ---------------------------------------------------------------------------

/// #5 初始 None → run → 全项 rest（toggled 全 False）、*selected 仍 None
/// （qfw `_currentRouteKey=None` 直译）。
#[test]
fn initial_none_all_rest() {
    let mut harness = build();
    harness.run();
    assert_eq!(harness.state().selected, None, "初始 None");
    for label in [HOME, APPS, VIDEOS, SETTINGS_LONG, LIBRARY] {
        assert_eq!(
            harness
                .get_by_role_and_label(Role::ListItem, label)
                .accesskit_node()
                .toggled(),
            Some(Toggled::False),
            "初始 None → {label} toggled=False（全项 rest）"
        );
    }
}

/// #5 点击第 2 项 → *selected == Some(1) 且 on_invoke 收 1。
#[test]
fn click_selects_and_invokes() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, APPS).click();
    harness.run();
    assert_eq!(harness.state().selected, Some(1), "点击第二项 → Some(1)");
    assert_eq!(harness.state().invoked, vec![1], "on_invoke 恒发收 1");
}

/// #5 点已选项 → *selected 不变且 on_invoke 照发（恒发锚——qfw onClick
/// 槽直连直译；官方 ItemInvoked「even if it's already selected」亲缘）。
#[test]
fn click_selected_again_still_invokes() {
    let mut harness = build_selected(Some(1));
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, APPS).click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(1),
        "点已选项索引不变（无动画同值语义）"
    );
    assert_eq!(
        harness.state().invoked,
        vec![1],
        "点已选 on_invoke 照发（恒发锚）"
    );
}

/// #5 selectable=false 项（Help）点击 → *selected 不变且 on_invoke 收其
/// 索引（qfw `_onWidgetClicked` `if widget.isSelectable` 直译——只回调
/// 不换选）。
#[test]
fn selectable_false_click_only_invokes() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::Button, HELP).click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        None,
        "selectable=false 点击不写 selected"
    );
    assert_eq!(
        harness.state().invoked,
        vec![5],
        "selectable=false 点击回调仍发（索引 5 = 4 主区 + footer 第 2 项）"
    );
}

/// #5 footer 项点击（Library）→ *selected == Some(n)（跨两区连续索引锚
/// ——n = items.len() = 4）。
#[test]
fn footer_click_selects_continuous_index() {
    let mut harness = build();
    harness.run();
    harness
        .get_by_role_and_label(Role::ListItem, LIBRARY)
        .click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(4),
        "footer 首项 → Some(4)（跨两区连续索引——items.len() 锚）"
    );
    assert_eq!(harness.state().invoked, vec![4], "footer 点击回调收 4");
}

/// #5 Some(99) 越界 → run → 读回 Some(n+m−1)（clamp 保「Some⇒有效」
/// 不变量——家族口径；n+m−1 = 4+2−1 = 5）。
#[test]
fn clamp_out_of_range() {
    let mut harness = build_selected(Some(99));
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(5),
        "Some(99) 每帧 clamp 到 n+m-1 = 5"
    );
}

/// #5 空两区（items=[] + footer=[]）→ run → 不 panic、*selected 不动
/// （Some(5) 保持——clamp 不执行）、零尺寸占位（无 Navigation 节点——
/// 空两区跳过栏分配分支，r3-R3-M2 carve-out）。
#[test]
fn empty_both_sections_inert() {
    let mut harness = build_full(Theme::Dark, Some(5), Vec::new(), Vec::new(), true);
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(5),
        "空两区不动 *selected（clamp 不执行）"
    );
    assert_eq!(
        harness.query_all_by_role(Role::Navigation).count(),
        0,
        "空两区无 Navigation 节点（零尺寸占位——不进栏分配分支）"
    );
    assert_eq!(
        harness.query_all_by_role(Role::List).count(),
        0,
        "空两区无 List 节点（两区均不渲染）"
    );
}

/// #5 disabled 项点击 → 不换选、on_invoke 不发（Sense::hover 不注册
/// 点击——nav_view 先例）。
#[test]
fn disabled_click_inert() {
    let mut harness = build_with(Theme::Dark, None, disabled_middle_items());
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, APPS).click();
    harness.run();
    assert_eq!(harness.state().selected, None, "disabled 点击不换选");
    assert!(
        harness.state().invoked.is_empty(),
        "disabled 点击 on_invoke 不发"
    );
}

/// #5 选中落 disabled 项（构造 enabled=false 第二项 + selected=Some(1)
/// → run）→ *selected 保持 Some(1)、该项 a11y toggled 通道在档（选中
/// 事实保持——指示器隐视觉归 disabled-selected 快照 + 探针模块单测）。
#[test]
fn selected_on_disabled_item_kept() {
    let mut harness = build_with(Theme::Dark, Some(1), disabled_middle_items());
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(1),
        "选中落 disabled 项 → *selected 保持（不自动迁移不清空）"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListItem, APPS)
            .accesskit_node()
            .toggled(),
        Some(Toggled::True),
        "disabled 选中项 a11y selected 通道在档（选中事实保持）"
    );
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, APPS)
            .accesskit_node()
            .is_disabled(),
        "disabled 项 enabled=false 透传（is_disabled 通道）"
    );
}

/// nav_bar 薄函数与 builder 等价（便捷入口同驱——点击写回 + 栏宽恒等式
/// 复锁；签名面消费锚）。
#[test]
fn nav_bar_thin_function_equivalent() {
    let mut harness = build_thin(None);
    harness.run();
    assert_eq!(harness.state().bar_width, 72.0, "薄函数栏宽恒等式复锁");
    harness.get_by_role_and_label(Role::ListItem, APPS).click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(1),
        "薄函数点击写回 Some(1)（与 builder 同驱）"
    );
    assert_eq!(harness.state().invoked, vec![1], "薄函数回调同驱");
}

// ---------------------------------------------------------------------------
// 行为断言——键盘（40-acceptance #6；navigation_view 亲缘口径——移焦
// 不换选，与 pivot ←/→ 换选相反勿互推）
// ---------------------------------------------------------------------------

/// #6 第 1 项 focus() → run 一帧（filter 次帧生效）→ ArrowDown → 焦点移
/// 第 2 项且 *selected 不变（移焦不换选锚——官方
/// SelectionFollowsFocus=Disabled 直译）。
#[test]
fn keyboard_arrow_down_moves_focus_not_selection() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, HOME).focus();
    harness.run(); // 聚焦落定（焦点锁次帧生效——tab_view 教训）
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, APPS)
            .is_focused(),
        "ArrowDown 移焦到下一项"
    );
    assert_eq!(
        harness.state().selected,
        None,
        "移焦不换选（*selected 不变——官方 SelectionFollowsFocus=Disabled）"
    );
}

/// #6 回绕（egui 化裁定——navigation_view 同款申报）：末项 ArrowDown →
/// 焦点回绕首项；首项 ArrowUp → 焦点回绕末项（跨两区连续序列）。
#[test]
fn keyboard_wraps_across_sections() {
    let mut harness = build();
    harness.run();
    // 末项（Help——footer 区，Button role）ArrowDown → 回绕首项 Home
    harness.get_by_role_and_label(Role::Button, HELP).focus();
    harness.run();
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, HOME)
            .is_focused(),
        "末项 ArrowDown 回绕首项（跨两区连续序列）"
    );
    // 首项 ArrowUp → 回绕末项 Help
    harness.get_by_role_and_label(Role::ListItem, HOME).focus();
    harness.run();
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Button, HELP)
            .is_focused(),
        "首项 ArrowUp 回绕末项（footer 区——跨两区）"
    );
}

/// #6 聚焦项 Home / End 移焦首/末 enabled 项（跨两区、跳过 disabled——
/// navigation_view 直译；移焦非换选——与 Pivot Home/End 换选语义相反；
/// Home/End 生效前提 = 有聚焦项——无聚焦 no-op 结构口径同 ↑/↓）。
/// 载体 = 首项 disabled 变体：Home → 焦点移 Apps（跳过 disabled 首项）；
/// End → 焦点移 Help（末 enabled）。
#[test]
fn keyboard_home_end_moves_focus() {
    let items = vec![
        NavBarItem::new(egui_fluent2::icon::PAGE, HOME).enabled(false),
        NavBarItem::new(egui_fluent2::icon::GLOBE, APPS),
        NavBarItem::new(egui_fluent2::icon::MONITOR, VIDEOS),
        NavBarItem::new(egui_fluent2::icon::SETTINGS, SETTINGS_LONG),
    ];
    let mut harness = build_with(Theme::Dark, None, items);
    harness.run();
    // 先聚焦任意项（Home/End 生效前提——无聚焦结构 no-op）
    harness
        .get_by_role_and_label(Role::ListItem, VIDEOS)
        .focus();
    harness.run();
    harness.key_press(Key::Home);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, APPS)
            .is_focused(),
        "Home 移焦首个 enabled 项（跳过 disabled 首项）"
    );
    harness.key_press(Key::End);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Button, HELP)
            .is_focused(),
        "End 移焦末个 enabled 项（footer 区 Help）"
    );
    assert_eq!(
        harness.state().selected,
        None,
        "Home/End 移焦非换选（与 Pivot 相反——勿互推）"
    );
}

/// #6 无聚焦项方向键 no-op（结构上无聚焦项即无入口）：焦点与 *selected
/// 均不变。
#[test]
fn keyboard_no_focus_noop() {
    let mut harness = build();
    harness.run();
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert_eq!(
        harness
            .query_all_by_role(Role::ListItem)
            .filter(|n| n.is_focused())
            .count(),
        0,
        "无聚焦项 ArrowDown → 无项获焦（no-op）"
    );
    assert_eq!(harness.state().selected, None, "方向键不写选中");
}

/// #6 相邻 disabled → 步进跳过（家族口径）：第二项 disabled，首项
/// ArrowDown → 焦点直落第三项。
#[test]
fn keyboard_skips_disabled() {
    let mut harness = build_with(Theme::Dark, None, disabled_middle_items());
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, HOME).focus();
    harness.run();
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, VIDEOS)
            .is_focused(),
        "ArrowDown 跳过 disabled 第二项聚焦第三项"
    );
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, HOME)
            .is_focused(),
        "ArrowUp 反向同构跳过 disabled"
    );
}

/// #6 Space 合成点击（Sense::click 自带白得）：selectable 项写回 + 回调；
/// selectable=false 项只回调不换选（与 #5 点击同通道）。
#[test]
fn keyboard_space_synthesizes_click() {
    // selectable 项：Space → 写回 + 回调
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, APPS).focus();
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(1),
        "Space 合成点击写回 Some(1)（selectable 项）"
    );
    assert_eq!(harness.state().invoked, vec![1], "Space 回调恒发");

    // selectable=false 项：Space → 只回调
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::Button, HELP).focus();
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(
        harness.state().selected,
        None,
        "Space 在 selectable=false 项不写 selected"
    );
    assert_eq!(
        harness.state().invoked,
        vec![5],
        "Space 回调仍发（selectable=false 只回调）"
    );
}

// ---------------------------------------------------------------------------
// 行为断言——a11y（40-acceptance #8 五组：Navigation / 双 List /
// ListItem+Toggled / Button / disabled）
// ---------------------------------------------------------------------------

/// #8 a11y 五组在档：容器 Role::Navigation；主区 List + footer 区独立
/// List（双 List 分容器）；可选项 ListItem + label + toggled 通道；
/// selectable=false 项 Role::Button；disabled 项 enabled=false。
#[test]
fn a11y_structure() {
    let items = disabled_middle_items();
    let mut harness = build_full(Theme::Dark, Some(0), items, fixture_footer(), true);
    harness.run();
    // 一：容器 Navigation 在档
    harness.get_by_role(Role::Navigation);
    // 二：双 List（主区 + footer 区）
    assert_eq!(
        harness.query_all_by_role(Role::List).count(),
        2,
        "主区 + footer 区两个 Role::List（双 List 分容器）"
    );
    // 三：ListItem + label + toggled（selected 落 Toggled——框架 gap）
    let first = harness.get_by_role_and_label(Role::ListItem, HOME);
    assert_eq!(
        first.accesskit_node().toggled(),
        Some(Toggled::True),
        "选中项 toggled=True（Toggled 通道）"
    );
    // 四：selectable=false 项落 Role::Button（本库语义化偏离锚）
    harness.get_by_role_and_label(Role::Button, HELP);
    // 五：disabled 项 enabled=false（is_disabled 通道）
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, APPS)
            .accesskit_node()
            .is_disabled(),
        "disabled 项 enabled=false 透传"
    );
    // footer 区可选项在档（Library ListItem——footer 项参与选中语义载体）
    harness.get_by_role_and_label(Role::ListItem, LIBRARY);
}

// ---------------------------------------------------------------------------
// 行为断言——栏级滑动动画（40-acceptance #7；T2 阶段。qfw ScaleSlideAnimation
// (Vertical) squash-stretch 两段式直译——出段 200ms Bezier(0.9,0.1,1,0.2) +
// 入段 400ms Bezier(0.1,0.9,0.2,1.0)，总程 600ms）
//
// 观测通道（手绘指示器无 a11y 节点——像素采样 = `Harness::render()` 返回
// RgbaImage 直读，button.rs `rect_contains_rgb` 同族；时序 = 钉 time 管线
// ——progress/settings-expander 先例「钉定持久生效」：`input_mut().time`
// 钉定值跨帧驻留（`RawInput::take` 保留 time——egui raw_input.rs L135，
// 不重钉则时间静止），帧推进 = 逐帧重钉 `pin_step(t)`。click() 的
// hover/press/release 三事件在一次 `step()` 内逐事件各跑一帧且三帧同刻
// （同一钉定值）——release 帧即写回帧，锚起点 T0 = 该钉定值）。
//
// 时序纪律（红档假红修正留档）：T1 交付面点击写回在 show() 绘制**之后**
// 执行——release 帧渲染仍是写回前旧态；T2 实现将点击处理前置到绘制前
// （同帧锚在场的前提），release 帧即飞行起点帧（elapsed 0）。判别性红
// 一律锚定在**写回可见帧**的飞行像素（出段初目标项自身指示器压制 /
// 跨空档插值覆盖 / 出段终点全伸展），不以写回前旧态为判别红（那是写
// 回时点假象非动画功能缺失——假红先修测试纪律）。飞行时点全部走锚起
// 点 + 钉定偏移：T0+0.05（出段初 k≈0.03，指示器仍在旧位）/ T0+0.25
// （入段初，插值位跨空档）/ T0+0.65（总程 0.6 已过，settled）。
//
// 几何锚（build() 240×480 窗、两层 margin 16/边——build_tight 注释同款
// 口径）：栏 rect [16,16]–[88,464]；content_left = 20；指示器 x 20..24
// （采样 x=22 中心列，圆角带外）；主区顶 = 栏顶 + padding 5 = 21；项 i
// 顶 = 21 + 62i（项高 58 + 项间距 4）；指示器顶 = 项顶 + 16 → 项 0/1/2
// = 37/99/161，中心 y = 项顶 + 28 → 49/111/173；项 0–1 指示器间空档
// 61..99（采样 y=80）、项 1–2 空档 123..161（采样 y=140——settled 态空档
// 无 accent，飞行期 squash-stretch 伸长覆盖空档，判定位）。
// ---------------------------------------------------------------------------

/// wgpu 渲染串行锁（content_dialog/segmented 同款家规——RDP 会话对并发
/// GPU 实例敏感，渲染经此全局串行；纯逻辑断言不受影响）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// dark 主题 accent（palette.rs DARK.accent = rgb(0x00, 0x78, 0xD4)——
/// 指示器色，像素精确比对）
const DARK_ACCENT: [u8; 3] = [0x00, 0x78, 0xD4];

/// 指示器采样列 x（content_left 20 + 宽 4 中心 22）
const IND_X: f32 = 22.0;
/// 项 i 指示器中心 y（主区顶 21 + 62i + 16 顶锚 + 12 半高）
fn ind_center_y(i: usize) -> f32 {
    21.0 + 62.0 * i as f32 + 28.0
}
/// 项 0–1 指示器间空档采样 y（61..99 中点偏下）
const GAP01_Y: f32 = 80.0;
/// 项 1–2 指示器间空档采样 y（123..161 中点）
const GAP12_Y: f32 = 140.0;

/// 钉 time 推一帧（钉定值跨帧驻留——`RawInput::take` 保留 time，不重钉
/// 则时间静止；帧推进 = 逐帧重钉。同一 `step()` 内的多个事件帧共用同一
/// 钉定值）
fn pin_step(harness: &mut egui_kittest::Harness<'static, NavState>, t: f64) {
    harness.input_mut().time = Some(t);
    harness.step();
}

/// 像素 accent 比对（中心列单点——圆角带外全色，button.rs 精确 RGB 比对
/// 同款）
fn accent_at(img: &image::RgbaImage, x: f32, y: f32) -> bool {
    let px = img.get_pixel(x.round() as u32, y.round() as u32);
    [px[0], px[1], px[2]] == DARK_ACCENT
}

/// 动画开关参数化构造（`.indicator_animation(false)` 瞬切档载体——T1
/// helpers 无此 builder 钮，T2 增设；其余同 [`build_full`]）
fn build_animation(
    theme: Theme,
    selected: Option<usize>,
    anim_on: bool,
) -> egui_kittest::Harness<'static, NavState> {
    let items = fixture_items();
    let footer = fixture_footer();
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(240.0, 480.0))
        .with_theme(theme)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut NavState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = NavBar::new(items.clone())
                        .footer_items(footer.clone())
                        .indicator_animation(anim_on)
                        .show(ui, &mut state.selected, None::<Box<dyn FnMut(usize)>>);
                    state.bar_width = resp.rect.width();
                });
            },
            NavState {
                selected,
                invoked: Vec::new(),
                bar_width: 0.0,
            },
        )
}

/// #7 首帧直落：构造 `selected=Some(0)` 直拍 → settled 无锚（无旧位可
/// 迁——指示器落位项 0、空档与新项无 accent、稳态零 repaint）。
#[test]
fn t2_constructed_selected_settles_first_frame() {
    let mut harness = build_selected(Some(0));
    pin_step(&mut harness, 1.0);
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染首帧")
    };
    assert!(
        accent_at(&img, IND_X, ind_center_y(0)),
        "构造 Some(0) 直拍：指示器 settled 落项 0（首帧直落）"
    );
    assert!(
        !accent_at(&img, IND_X, GAP01_Y) && !accent_at(&img, IND_X, ind_center_y(1)),
        "首帧直落：空档与新项无 accent（无迁移在飞）"
    );
    assert_eq!(
        harness.run(),
        1,
        "稳态零 repaint（无锚无动画——run 单帧即收敛）"
    );
}

/// #7 首滑直落：`selected=None` 点击首次选中 → 直落终态无锚（qfw
/// prevItem is None 分支直译——nb.py L411-415；无滑行起点不编造）。
#[test]
fn t2_first_select_direct_settle_no_anchor() {
    let mut harness = build();
    pin_step(&mut harness, 1.0); // 布局帧
    harness.get_by_role_and_label(Role::ListItem, HOME).click();
    pin_step(&mut harness, 2.0); // 三事件帧同刻 2.0：release 帧写回 Some(0)（prev=None → 无锚同帧直落）
    pin_step(&mut harness, 2.05); // 写回可见帧（T0 偏移 0.05——首滑直落则此帧已 settled）
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染")
    };
    assert!(
        accent_at(&img, IND_X, ind_center_y(0)),
        "首次选中直落终态：指示器落项 0（无滑行起点不编造）"
    );
    assert!(
        !accent_at(&img, IND_X, GAP01_Y),
        "首滑直落：空档无 accent（无滑行）"
    );
    assert_eq!(harness.run(), 1, "首滑直落无动画：run 单帧收敛");
    assert_eq!(harness.state().selected, Some(0), "写回同驱");
}

/// #7 点击换选同帧锚在场 + squash-stretch 中段覆盖 + 收敛落位：点击第 2
/// 项 → 锚在场（出段初飞行指示器在旧位、目标项自身指示器被过渡态压制
/// ——判别红：无锚实现此处应有 accent）→ 入段初指示器插值位在旧新之间
/// （跨空档覆盖——判别红：无锚实现已瞬切落新位）→ run 至收敛锚清除指
/// 示器落新项。
#[test]
fn t2_click_migration_anchor_in_flight_and_settle() {
    let mut harness = build_selected(Some(0));
    pin_step(&mut harness, 1.0); // 布局帧
    harness.get_by_role_and_label(Role::ListItem, APPS).click();
    pin_step(&mut harness, 2.0); // 三事件帧同刻 2.0：release 帧写回 + 锚起点 T0=2.0
    pin_step(&mut harness, 2.05); // elapsed 0.05——出段初（k≈0.03 指示器仍在旧位）
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染出段初帧")
    };
    assert!(
        accent_at(&img, IND_X, ind_center_y(0)),
        "锚在场：飞行指示器自旧项起步（出段初在旧位）"
    );
    assert!(
        !accent_at(&img, IND_X, ind_center_y(1)),
        "锚在场：目标项自身指示器被过渡态压制（isAboutSelected 守卫直译——
        无锚实现同帧已瞬切落新项，此处必有 accent，判别红锚）"
    );
    assert!(
        !accent_at(&img, IND_X, GAP01_Y),
        "出段初尚未掠过空档（伸长刚起步）"
    );
    pin_step(&mut harness, 2.25); // elapsed 0.25——入段初（出段 0.2 已过）
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染飞行帧")
    };
    assert!(
        accent_at(&img, IND_X, GAP01_Y),
        "锚在场插值：指示器跨项 0–1 空档（插值位在旧新之间——settled 判定位）"
    );
    assert!(
        accent_at(&img, IND_X, ind_center_y(1)) && !accent_at(&img, IND_X, ind_center_y(0)),
        "入段初：新项位已覆盖、旧项位已离开"
    );
    pin_step(&mut harness, 2.65); // elapsed 0.65 > 0.6 总程——settled
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染收敛帧")
    };
    assert!(
        accent_at(&img, IND_X, ind_center_y(1)),
        "收敛落位：指示器落新项（settled）"
    );
    assert!(
        !accent_at(&img, IND_X, GAP01_Y) && !accent_at(&img, IND_X, ind_center_y(0)),
        "锚清除：空档与旧项无 accent（插值消失——indicator_rect == 新项几何）"
    );
    assert_eq!(harness.run(), 1, "锚清除后零 repaint（入段到位为准）");
    assert_eq!(harness.state().selected, Some(1), "写回同驱");
}

/// #7 调用方程序写回同通道 + 出段终态全伸展：外部改 `*selected` 0→2 →
/// 同帧锚在场（判别红：无锚实现同帧已瞬切落新位）；出段终点（elapsed
/// == `NAV_BAR_SLIDE_OUT_SECS`）指示器伸长覆盖两目标间距（37..185
/// ——squash-stretch 语义），入段收缩落位。
#[test]
fn t2_programmatic_writeback_same_channel_full_stretch() {
    let mut harness = build_selected(Some(0));
    pin_step(&mut harness, 1.0); // 布局帧
    harness.state_mut().selected = Some(2); // 程序写回（与点击同通道）
    pin_step(&mut harness, 2.0); // 锚起点 T0=2.0（写回可见帧——本路径无事件帧）
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染写回帧")
    };
    assert!(
        accent_at(&img, IND_X, ind_center_y(0)) && !accent_at(&img, IND_X, ind_center_y(2)),
        "程序写回同帧锚在场：飞行自旧位起步、目标项自身指示器压制
        （无锚实现瞬切：新位 accent、旧位无——判别红锚）"
    );
    pin_step(&mut harness, 2.2); // elapsed 0.2 == 出段终点（伸长顶点）
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染出段终点帧")
    };
    for (tag, y) in [
        ("旧项位", ind_center_y(0)),
        ("空档 0–1", GAP01_Y),
        ("途经项 1", ind_center_y(1)),
        ("空档 1–2", GAP12_Y),
        ("新项位", ind_center_y(2)),
    ] {
        assert!(
            accent_at(&img, IND_X, y),
            "出段终点全伸展覆盖两目标间距（37..185）：{tag} y={y} 应有 accent"
        );
    }
    pin_step(&mut harness, 2.65); // elapsed 0.65——settled
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染收敛帧")
    };
    assert!(
        accent_at(&img, IND_X, ind_center_y(2))
            && !accent_at(&img, IND_X, GAP01_Y)
            && !accent_at(&img, IND_X, GAP12_Y)
            && !accent_at(&img, IND_X, ind_center_y(0))
            && !accent_at(&img, IND_X, ind_center_y(1)),
        "run 至收敛落位：指示器落项 2、其余位全清（锚清除）"
    );
}

/// #7 动画中断重设锚：飞行中途再点击 → 锚重设自新迁移起点（旧目标项 1
/// 的指示器几何——qfw `_stopIndicatorAnimation` 先瞬时 settle 旧迁移再
/// restart 直译），旧旧位 vacated，新段伸展后落位项 2。
#[test]
fn t2_interrupt_resets_anchor_to_new_target() {
    let mut harness = build_selected(Some(0));
    pin_step(&mut harness, 1.0); // 布局帧
    harness.get_by_role_and_label(Role::ListItem, APPS).click();
    pin_step(&mut harness, 2.0); // 第一段锚 T0=2.0（0→1）
    pin_step(&mut harness, 2.05); // 第一段飞行中（elapsed 0.05）
    harness
        .get_by_role_and_label(Role::ListItem, VIDEOS)
        .click();
    pin_step(&mut harness, 3.0); // 三事件帧同刻 3.0：release 重设锚 T1'=3.0（1→2）
    pin_step(&mut harness, 3.05); // elapsed 0.05——重设锚出段初（写回可见帧）
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染重设帧")
    };
    assert!(
        accent_at(&img, IND_X, ind_center_y(1)),
        "中断重设：新锚自旧目标项 1 指示器几何起步（stop+restart 直译）"
    );
    assert!(
        !accent_at(&img, IND_X, ind_center_y(2)),
        "重设锚：新目标项自身指示器压制（过渡态接管——无锚实现瞬切此处必有
        accent，判别红锚）"
    );
    assert!(
        !accent_at(&img, IND_X, ind_center_y(0)),
        "重设锚：旧旧位（项 0）vacated——迁移链无残留"
    );
    pin_step(&mut harness, 3.2); // elapsed 0.2——新段出段终点（1→2 段伸展）
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染新段伸展帧")
    };
    assert!(
        accent_at(&img, IND_X, ind_center_y(1))
            && accent_at(&img, IND_X, GAP12_Y)
            && accent_at(&img, IND_X, ind_center_y(2)),
        "新段出段终点：项 1→2 间距全伸展（99..185）"
    );
    assert!(
        !accent_at(&img, IND_X, ind_center_y(0)) && !accent_at(&img, IND_X, GAP01_Y),
        "新段伸展未回掠项 0 区（重设无残留相位）"
    );
    pin_step(&mut harness, 3.65); // elapsed 0.65——settled
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染收敛帧")
    };
    assert!(
        accent_at(&img, IND_X, ind_center_y(2))
            && !accent_at(&img, IND_X, ind_center_y(0))
            && !accent_at(&img, IND_X, ind_center_y(1)),
        "中断重设收敛：指示器落项 2（新目标几何）"
    );
}

/// #7 `.indicator_animation(false)` 瞬切档：点击换选直落新项（锚不在场
/// ——qfw setIndicatorAnimationEnabled(False) 分支直译），写回可见帧与
/// 飞行时段帧同态 settled、无飞行无 repaint（对照
/// `t2_click_migration_anchor_in_flight_and_settle` 同时间轴的飞行像素）。
#[test]
fn t2_animation_disabled_snaps_instantly() {
    let mut harness = build_animation(Theme::Dark, Some(0), false);
    pin_step(&mut harness, 1.0); // 布局帧
    harness.get_by_role_and_label(Role::ListItem, APPS).click();
    pin_step(&mut harness, 2.0); // 三事件帧同刻 2.0：release 帧写回（瞬切无锚）
    pin_step(&mut harness, 2.05); // 写回可见帧（对照飞行测试此帧在旧位飞行）
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染瞬切帧")
    };
    assert!(
        accent_at(&img, IND_X, ind_center_y(1)),
        "瞬切档：换选指示器直落新项（无飞行起点）"
    );
    assert!(
        !accent_at(&img, IND_X, ind_center_y(0)) && !accent_at(&img, IND_X, GAP01_Y),
        "瞬切档：旧位与空档无 accent（无飞行）"
    );
    pin_step(&mut harness, 2.25); // 飞行时段帧——瞬切档下与上帧同态
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染后帧")
    };
    assert!(
        accent_at(&img, IND_X, ind_center_y(1)) && !accent_at(&img, IND_X, GAP01_Y),
        "瞬切档：后续帧 settled 同态（无插值在飞）"
    );
    assert_eq!(harness.run(), 1, "瞬切档零 repaint（无锚）");
    assert_eq!(harness.state().selected, Some(1), "瞬切档写回同驱");
}

/// #7 点已选同值无迁移无动画：点已选项 → 无锚（run 单帧收敛）、指示器
/// settled 同位、on_invoke 照发（恒发——qfw 同键 no-op 直译 nb.py L402）。
#[test]
fn t2_click_same_selected_no_migration() {
    let mut harness = build_selected(Some(1));
    pin_step(&mut harness, 1.0); // 布局帧
    harness.get_by_role_and_label(Role::ListItem, APPS).click();
    pin_step(&mut harness, 2.0); // 三事件帧同刻 2.0：release 帧写回同值（no-op 不设锚）
    pin_step(&mut harness, 2.05); // 写回可见帧（同值迁移不成立、无锚）
    let img = {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.render().expect("渲染")
    };
    assert!(
        accent_at(&img, IND_X, ind_center_y(1)),
        "点已选同值：指示器 settled 同位"
    );
    assert!(
        !accent_at(&img, IND_X, GAP01_Y) && !accent_at(&img, IND_X, ind_center_y(0)),
        "点已选同值：无迁移无动画（空档与旧位无 accent）"
    );
    assert_eq!(
        harness.run(),
        1,
        "同值无迁移：run 单帧收敛（无锚无 repaint）"
    );
    assert_eq!(harness.state().selected, Some(1), "同值写回不变");
    assert_eq!(
        harness.state().invoked,
        vec![1],
        "同值 on_invoke 照发（恒发锚）"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #9——dark 10 + light 3，`snapshot_navigation_bar_*`
// 函数与行为断言同文件承载；命名 navigation-bar-{theme}-{state}；夹具 =
// fixture_items() + fixture_footer() 钉定集（长词项 / Help selectable=false
// 随夹具在阵）；动画态全部 settled 直拍——构造直拍（首帧直落裁定）/
// hover_at·按下不释放单 run 前景瞬时档，中态不拍——40-acceptance「测试
// 时序规范」；多快照 RENDER_LOCK 串行家规；selectable=false 无专属快照
// ——r1-R1-I4 砍伪载体，其形态锚随 rest-selected 在阵）
// ---------------------------------------------------------------------------

/// 快照专用 helper（40-acceptance「测试时序规范」直拍口径）：240×480 标
/// 准窗（与行为断言 build() 同尺寸——夹具同源）；无状态袋（快照无断言
/// 读数需求）；`on_invoke` 传 `None::<fn(usize)>`（turbofish——E0283，
/// 快照无回调消费）。
fn build_snap(
    theme: Theme,
    selected: Option<usize>,
    items: Vec<NavBarItem>,
    footer: Vec<NavBarItem>,
) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(240.0, 480.0))
        .with_theme(theme)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui(move |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                let mut sel = selected;
                NavBar::new(items.clone())
                    .footer_items(footer.clone())
                    .show(ui, &mut sel, None::<fn(usize)>);
            });
        })
}

/// hover 规程：hover_at 项中心 → run 一帧（底块与图标透明度瞬时变——
/// 单 run 直拍确定性前提，40-acceptance 时序规范）→ 合成光标不入图
/// （pivot 先例）
fn snap_hover(h: &mut egui_kittest::Harness<'static, ()>, label: &str) {
    let pos = h
        .get_by_role_and_label(Role::ListItem, label)
        .rect()
        .center();
    h.hover_at(pos);
    h.run();
    h.set_render_cursor(false);
}

/// pressed 规程：hover_at → drag_at 按下不释放（无对应 drop_at）→ run
/// （底色与图标透明度瞬时变——无动画通道，单 run 直拍；按下不 release
/// 不换选）→ 合成光标不入图
fn snap_press(h: &mut egui_kittest::Harness<'static, ()>, label: &str) {
    let pos = h
        .get_by_role_and_label(Role::ListItem, label)
        .rect()
        .center();
    h.hover_at(pos);
    h.drag_at(pos);
    h.run();
    h.set_render_cursor(false);
}

/// #9 dark rest-selected：构造 `selected=Some(0)` 直拍（首帧直落裁定——
/// 无动画无迁移；堆叠形态 + 左缘指示器 + 未选中图标 0.6 退后主载体——
/// 视觉验收点 1/4/7/12：Help selectable=false 项形态锚随本张在阵）
#[test]
fn snapshot_navigation_bar_dark_rest_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, Some(0), fixture_items(), fixture_footer());
    harness.run();
    harness.snapshot("navigation-bar-dark-rest-selected");
}

/// #9 dark hover-unselected：hover 第二项（未选中——hover_bg 底块 + 图标
/// 0.6 变全强度，视觉验收点 2/7 载体）
#[test]
fn snapshot_navigation_bar_dark_hover_unselected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, Some(0), fixture_items(), fixture_footer());
    harness.run();
    snap_hover(&mut harness, APPS);
    harness.snapshot("navigation-bar-dark-hover-unselected");
}

/// #9 dark pressed-unselected：按下不释放第二项（未选中——pressed_bg 底
/// 块 + 文字退 Secondary + 图标回 0.6；Subtle 两型 dark 下 pressed 亮于
/// hover 是正确形态，视觉验收点 3 载体）
#[test]
fn snapshot_navigation_bar_dark_pressed_unselected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, Some(0), fixture_items(), fixture_footer());
    harness.run();
    snap_press(&mut harness, APPS);
    harness.snapshot("navigation-bar-dark-pressed-unselected");
}

/// #9 dark selected-hover：hover 已选项（selected+hover 升深 pressed_bg
/// 官方 Tertiary 直译 + 指示器不变，视觉验收点 5 载体）
#[test]
fn snapshot_navigation_bar_dark_selected_hover() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, Some(0), fixture_items(), fixture_footer());
    harness.run();
    snap_hover(&mut harness, HOME);
    harness.snapshot("navigation-bar-dark-selected-hover");
}

/// #9 dark selected-pressed：按下不释放已选项（底回退 hover_bg + 指示器
/// 收缩 y19/高 18 双变化同帧 + 图标恒全强度——r1-R1-I1，视觉验收点 6
/// 载体）
#[test]
fn snapshot_navigation_bar_dark_selected_pressed() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, Some(0), fixture_items(), fixture_footer());
    harness.run();
    snap_press(&mut harness, HOME);
    harness.snapshot("navigation-bar-dark-selected-pressed");
}

/// #9 dark disabled：第二项 `enabled=false` + `selected=Some(0)` 直拍
/// （40-acceptance 时序规范钉定口径——整项灰化 text_muted + 框架弱化，
/// 视觉验收点 8 载体）
#[test]
fn snapshot_navigation_bar_dark_disabled() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(
        Theme::Dark,
        Some(0),
        disabled_middle_items(),
        fixture_footer(),
    );
    harness.run();
    harness.snapshot("navigation-bar-dark-disabled");
}

/// #9 dark disabled-selected：第二项 `enabled=false` + `selected=Some(1)`
/// 直拍（选中落 disabled 项的 settled 形态——指示器隐 + 全灰化档，
/// 选中事实由索引与 a11y 通道保持，视觉验收点 8 载体）
#[test]
fn snapshot_navigation_bar_dark_disabled_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(
        Theme::Dark,
        Some(1),
        disabled_middle_items(),
        fixture_footer(),
    );
    harness.run();
    harness.snapshot("navigation-bar-dark-disabled-selected");
}

/// #9 dark focus：第一项 `.focus()` 直连 → run 一帧（焦点锁次帧生效——
/// 行为断言同规程）→ 快照（指针不入场，焦点环独占图——视觉验收点 9
/// 载体）
#[test]
fn snapshot_navigation_bar_dark_focus() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, Some(0), fixture_items(), fixture_footer());
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, HOME).focus();
    harness.run();
    harness.snapshot("navigation-bar-dark-focus");
}

/// #9 dark second-selected：构造 `selected=Some(1)` 直拍（换选 settled
/// 终态——指示器落新项 y16 位正确性锚，视觉验收点 10 载体）
#[test]
fn snapshot_navigation_bar_dark_second_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, Some(1), fixture_items(), fixture_footer());
    harness.run();
    harness.snapshot("navigation-bar-dark-second-selected");
}

/// #9 dark footer-selected：构造 `selected=Some(4)` 直拍（footer 首项
/// Library——索引 = items.len() 跨区连续锚；底区锚底 + 区空档可辨，视觉
/// 验收点 11 载体）
#[test]
fn snapshot_navigation_bar_dark_footer_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, Some(4), fixture_items(), fixture_footer());
    harness.run();
    harness.snapshot("navigation-bar-dark-footer-selected");
}

/// #9 light rest-selected：dark rest-selected 同构造主题参数化（light 底
/// 块方向翻转 + 指示器 accent 色可辨，视觉验收点 13 载体）
#[test]
fn snapshot_navigation_bar_light_rest_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Light, Some(0), fixture_items(), fixture_footer());
    harness.run();
    harness.snapshot("navigation-bar-light-rest-selected");
}

/// #9 light hover-unselected：dark hover-unselected 同构造主题参数化
/// （light hover_bg 深系底块——视觉验收点 13 载体）
#[test]
fn snapshot_navigation_bar_light_hover_unselected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Light, Some(0), fixture_items(), fixture_footer());
    harness.run();
    snap_hover(&mut harness, APPS);
    harness.snapshot("navigation-bar-light-hover-unselected");
}

/// #9 light selected-hover：dark selected-hover 同构造主题参数化
/// （light 升深方向直译——视觉验收点 13 载体）
#[test]
fn snapshot_navigation_bar_light_selected_hover() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Light, Some(0), fixture_items(), fixture_footer());
    harness.run();
    snap_hover(&mut harness, HOME);
    harness.snapshot("navigation-bar-light-selected-hover");
}
