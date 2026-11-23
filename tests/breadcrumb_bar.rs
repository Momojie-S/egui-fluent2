//! breadcrumb_bar 行为断言 + 规格值断言（迭代规格
//! `.temp/changes/2026-11-23-breadcrumb-bar/`；T1 栏本体阶段——下拉归
//! T2，快照归 T3）。
//!
//! 断言面（40-acceptance 归属：T1 = #1 八常量 / #4 布局锚（bar 宽拉伸 /
//! 项命中区宽恒等式 / 项高恒等式 / 长词省略不撑破 / 划分完备性 / 溢出态
//! 相对断言）/ #5 点击行为 / #7 键盘（官方集直译——移焦跳隐藏段 + 到端
//! 停不回绕，Home/End 无）/ #8 a11y 五组；#2 palette 两槽归 T0
//! （tests/palette.rs 已档）；#3 溢出探针数值面 = src 模块内单元测试
//! （探针纯函数自构造夹具——40 夹具钉定节两层载体分离口径）；#6 下拉
//! 行为归 T2；#9 快照归 T3）。
//!
//! 确定性来源与 navigation_bar.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死主题；替换形口径——内置字体链无 CJK 与图标
//! 字形，读图层知晓）。
//!
//! 测试时序规范：click() 只入队，run 后状态才翻（click → run → 断言）；
//! focus() 后先 run 一帧（焦点锁 set_focus_lock_filter 次帧生效——
//! tab_view 教训）。a11y disabled 断言通道 =
//! `accesskit_node().is_disabled()`（egui fill_accesskit_node_common
//! `!enabled → set_disabled`——pivot/segmented 同口径）。
//!
//! 夹具钉定（40-acceptance「测试夹具钉定」）：五项英文路径词
//! Home / Projects / egui-fluent2 / docs / breadcrumb-bar.md——末项为
//! 当前项静态文本；全显载体 = set_size 钉窗宽 800（内容宽 768，远大于
//! 五项自然宽和——实测约 440px，r2-M-G）；溢出载体 = 钉宽 200 child Ui
//! （allocate_ui_with_layout——恒定紧张 regime，断言判别力前置锚）；
//! 溢出态断言全相对（隐藏集大小由真实渲染宽决定，设计期不可判定）。
//! 全部夹具单实例（BB-19 同 id scope 单实例约束一致）。

mod common;

use egui::accesskit::Role;
use egui::{Key, Margin, Theme, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};

use egui_fluent2::{
    BREADCRUMB_CHEVRON_PADDING, BREADCRUMB_DROPDOWN_ITEM_MARGIN, BREADCRUMB_DROPDOWN_ITEM_PADDING,
    BREADCRUMB_DROPDOWN_MAX_HEIGHT, BREADCRUMB_DROPDOWN_MAX_WIDTH, BREADCRUMB_DROPDOWN_MIN_HEIGHT,
    BREADCRUMB_DROPDOWN_PRESENTER_PADDING, BREADCRUMB_ELLIPSIS_PADDING, BREADCRUMB_ITEM_PADDING,
    BreadcrumbItem, breadcrumb_bar,
};
use std::sync::{Mutex, PoisonError};

// ---- 夹具（40-acceptance 夹具钉定逐字——五项英文路径词，末项当前项）----

const HOME: &str = "Home";
const PROJECTS: &str = "Projects";
const EGUI_FLUENT2: &str = "egui-fluent2";
const DOCS: &str = "docs";
const CURRENT: &str = "breadcrumb-bar.md";

/// 交互项面（items[..n-1]——末项静态文本节点不在此列）
const ANCESTORS: [&str; 4] = [HOME, PROJECTS, EGUI_FLUENT2, DOCS];

fn fixture_items() -> Vec<BreadcrumbItem> {
    vec![
        BreadcrumbItem::new(HOME),
        BreadcrumbItem::new(PROJECTS),
        BreadcrumbItem::new(EGUI_FLUENT2),
        BreadcrumbItem::new(DOCS),
        BreadcrumbItem::new(CURRENT),
    ]
}

/// 状态袋（回调捕获 + 布局锚载体——40 #4「kittest 状态袋捕获 bar/项
/// rect——a11y rect 通道」；galley 实量 = 与控件同形管线捕获（同字体/
/// 同 Truncate 预算——命中区宽恒等式与项高恒等式的期望值载体））
#[derive(Default)]
struct CrumbState {
    invoked: Vec<usize>,
    bar_width: f32,
    avail_width: f32,
    galley_widths: Vec<f32>,
    galley_heights: Vec<f32>,
}

/// bar 驱动（容器 ui 内调用——全显载体直驱 / 溢出载体经钉宽 child Ui）。
/// 文本字号 14 = FONT_SIZE_BODY（spec.rs pub(crate)——值 = tokens.md
/// 字阶真源，控件直消费；测试同值捕获 = 恒等式期望值的单一来源）。
fn run_bar(ui: &mut egui::Ui, state: &mut CrumbState, items: &[BreadcrumbItem], with_invoke: bool) {
    state.galley_widths = items
        .iter()
        .map(|it| {
            it.text
                .clone()
                .size(14.0)
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Truncate),
                    ui.available_width(),
                    egui::TextStyle::Body,
                )
                .size()
                .x
        })
        .collect();
    state.galley_heights = items
        .iter()
        .map(|it| {
            it.text
                .clone()
                .size(14.0)
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Truncate),
                    ui.available_width(),
                    egui::TextStyle::Body,
                )
                .size()
                .y
        })
        .collect();
    state.avail_width = ui.available_width();
    let cb: Option<Box<dyn FnMut(usize)>> = if with_invoke {
        let invoked = &mut state.invoked;
        Some(Box::new(move |k: usize| invoked.push(k)))
    } else {
        None
    };
    let resp = breadcrumb_bar(ui, items, cb);
    state.bar_width = resp.rect.width();
}

/// 全显载体（r2-M-G）：窗宽 800 → 内容宽 768，远大于五项自然宽和
/// （内置字体实测栏内容横跨约 367px——五项命中宽与四枚 chevron 块合计
/// ）——保证五项全显、无溢出歧义。
fn build_full(with_invoke: bool) -> egui_kittest::Harness<'static, CrumbState> {
    let items = fixture_items();
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(800.0, 300.0))
        .with_theme(Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut CrumbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    run_bar(ui, state, &items, with_invoke);
                });
            },
            CrumbState::default(),
        )
}

/// 溢出载体（恒紧张 regime）：钉宽 200 child Ui（40 夹具钉定「钉宽 200
/// 的 child Ui」逐字）。galley 实量在 child Ui 内捕获（可用宽 = 200 与
/// 控件预算同面）。
fn build_overflow(with_invoke: bool) -> egui_kittest::Harness<'static, CrumbState> {
    build_pinned(200.0, with_invoke)
}

/// 钉宽可调溢出载体（紧夹具构造载体——teaching_tip T5「实测校核后定」
/// 先例手法）：`pinned` = child Ui 钉宽（该宽即 bar 可用宽）。
fn build_pinned(pinned: f32, with_invoke: bool) -> egui_kittest::Harness<'static, CrumbState> {
    let items = fixture_items();
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(800.0, 300.0))
        .with_theme(Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut CrumbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let mut child = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(egui::Rect::from_min_size(
                                ui.cursor().min,
                                Vec2::new(pinned, 100.0),
                            ))
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    run_bar(&mut child, state, &items, with_invoke);
                });
            },
            CrumbState::default(),
        )
}

fn build() -> egui_kittest::Harness<'static, CrumbState> {
    build_full(true)
}

/// ui 级 disabled 变体（40 #5——`ui.disable()` 框架通道）。
fn build_disabled() -> egui_kittest::Harness<'static, CrumbState> {
    let items = fixture_items();
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(800.0, 300.0))
        .with_theme(Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut CrumbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.disable();
                    run_bar(ui, state, &items, true);
                });
            },
            CrumbState::default(),
        )
}

/// 单项变体（40 #5——末位 = 首位 = 当前项，单静态文本）
fn build_single() -> egui_kittest::Harness<'static, CrumbState> {
    let items = vec![BreadcrumbItem::new(HOME)];
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(800.0, 300.0))
        .with_theme(Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut CrumbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    run_bar(ui, state, &items, true);
                });
            },
            CrumbState::default(),
        )
}

/// 空集变体（40 #5——零尺寸占位早退）
fn build_empty() -> egui_kittest::Harness<'static, CrumbState> {
    let items: Vec<BreadcrumbItem> = Vec::new();
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(800.0, 300.0))
        .with_theme(Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut CrumbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    run_bar(ui, state, &items, true);
                });
            },
            CrumbState::default(),
        )
}

/// 可交互项节点集（Role::Button、label != "More"——按 rect x 升序），
/// 返回 (x, label) 对（划分完备性锚与键盘落点相对锚的共用载体）。
fn crumb_buttons(harness: &egui_kittest::Harness<'_, CrumbState>) -> Vec<(f32, String)> {
    let mut buttons: Vec<(f32, String)> = harness
        .get_all_by_role(Role::Button)
        .map(|n| {
            (
                n.rect().left(),
                n.accesskit_node().label().unwrap_or_default(),
            )
        })
        .filter(|(_, label)| label != "More")
        .collect();
    buttons.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("rect left 恒有限"));
    buttons
}

// ---------------------------------------------------------------------------
// #1 常量组（值逐字自 20-api 常量节——八枚全 pub）
// ---------------------------------------------------------------------------

#[test]
fn constants_match_spec() {
    assert_eq!(BREADCRUMB_ITEM_PADDING, Vec2::new(1.0, 3.0));
    assert_eq!(BREADCRUMB_CHEVRON_PADDING, Vec2::new(2.0, 0.0));
    assert_eq!(BREADCRUMB_ELLIPSIS_PADDING, 3.0);
    assert_eq!(BREADCRUMB_DROPDOWN_ITEM_PADDING, (11.0, 7.0, 11.0, 9.0));
    assert_eq!(BREADCRUMB_DROPDOWN_ITEM_MARGIN, Vec2::new(5.0, 3.0));
    // presenter padding：横 0 纵 2（egui Margin 整型字段——segmented
    // Margin 常量整结构断言先例同口径；值语义 = 横 0 纵 2）
    assert_eq!(
        BREADCRUMB_DROPDOWN_PRESENTER_PADDING,
        Margin {
            left: 0,
            right: 0,
            top: 2,
            bottom: 2,
        }
    );
    assert_eq!(BREADCRUMB_DROPDOWN_MIN_HEIGHT, 40.0);
    assert_eq!(BREADCRUMB_DROPDOWN_MAX_HEIGHT, 504.0);
    // 第 9 枚（T2 实现期核实项 1 得值随动——官方 FlyoutThemeMaxWidth
    // 直译，BB-5 兑现；红 = 编译失败常量缺席）
    assert_eq!(BREADCRUMB_DROPDOWN_MAX_WIDTH, 456.0);
}

// ---------------------------------------------------------------------------
// #4 布局锚
// ---------------------------------------------------------------------------

/// bar rect 宽 == 分配时 available_width（拉伸锚——官方 Stretch 直译；
/// a11y Navigation 节点 rect 同面）。
#[test]
fn bar_container_stretches_available_width() {
    let mut harness = build();
    harness.run();
    assert_eq!(
        harness.state().bar_width,
        harness.state().avail_width,
        "bar 返回 rect 宽 == available_width（拉伸）"
    );
    let nav = harness.get_by_role(Role::Navigation).rect();
    assert_eq!(
        nav.width(),
        harness.state().avail_width,
        "Navigation 容器 rect 宽 == available_width"
    );
}

/// 项命中区宽 == 文本 galley 宽 + `BREADCRUMB_ITEM_PADDING` 横和 2（不
/// 含尾挂 chevron——BB-3）；项高 == max galley 高 + 纵和 6（BB-16 恒等式
/// 不锁绝对值）；连续项 gap 一致（chevron 块宽统一——块左缘 == 命中区
/// 右缘邻接的集成面锚，块几何数值面归模块内 chevron_rect 单测）；长词
/// 项省略不撑破容器。
#[test]
fn item_hit_rect_matches_galley_and_padding() {
    let mut harness = build();
    harness.run();
    let (galley_widths, max_galley_h) = {
        let s = harness.state();
        (
            s.galley_widths.clone(),
            s.galley_heights
                .iter()
                .cloned()
                .fold(f32::NEG_INFINITY, f32::max),
        )
    };
    let buttons: Vec<(f32, String)> = crumb_buttons(&harness);
    assert_eq!(buttons.len(), 4, "全显态四个可交互项");
    for (idx, (_, label)) in buttons.iter().enumerate() {
        let node = harness.get_by_role_and_label(Role::Button, label.as_str());
        let rect = node.rect();
        let i = ANCESTORS
            .iter()
            .position(|s| *s == label.as_str())
            .expect("夹具项");
        assert_eq!(idx, i, "x 序 == items 序（全显态）");
        assert_eq!(
            rect.width(),
            galley_widths[i] + BREADCRUMB_ITEM_PADDING.x * 2.0,
            "{label} 命中区宽 == galley + padding 横和 2（不含 chevron）"
        );
        assert_eq!(
            rect.height(),
            max_galley_h + BREADCRUMB_ITEM_PADDING.y * 2.0,
            "{label} 项高 == max galley 高 + padding 纵和 6"
        );
    }
    // 连续项 gap 一致（chevron 块宽统一——含末交互项与当前项之间；
    // gap = 下一项左缘 − 上一项右缘）
    let mut edges: Vec<(f32, f32)> = harness
        .get_all_by_role(Role::Button)
        .map(|n| {
            let r = n.rect();
            (r.left(), r.right())
        })
        .collect();
    let st = harness.get_by_role_and_label(Role::TextRun, CURRENT).rect();
    edges.push((st.left(), st.right()));
    let gaps: Vec<f32> = edges.windows(2).map(|w| w[1].0 - w[0].1).collect();
    for (k, g) in gaps.iter().enumerate() {
        assert_eq!(
            *g, gaps[0],
            "项间 gap 全等（chevron 块宽统一——结构邻接锚；pair {k}）"
        );
    }
    // 长词项省略不撑破容器：全项 rect 在 bar rect 内
    let bar = harness.get_by_role(Role::Navigation).rect();
    let st = harness.get_by_role_and_label(Role::TextRun, CURRENT).rect();
    assert!(
        st.right() <= bar.right() + 1e-3,
        "当前项（长路径词）rect 不撑破容器"
    );
}

/// 划分完备性锚（r2-M-H）：inline 可见项按 rect x 升序的 name 序列 ==
/// 夹具 items 序列的后缀（全显态 = 全前缀段 [HOME..DOCS]；溢出态 =
/// 尾段后缀——杀探针入参错序/错侧隐藏类集成缺陷）。
#[test]
fn partition_completeness_visible_items_are_items_suffix() {
    // 全显：可见交互段 == ANCESTORS 全序列
    let mut harness = build();
    harness.run();
    let names: Vec<String> = crumb_buttons(&harness)
        .into_iter()
        .map(|(_, l)| l)
        .collect();
    let full: Vec<String> = ANCESTORS.iter().map(|s| s.to_string()).collect();
    assert_eq!(names, full, "全显态可见交互段 == items[..n-1] 全序列");

    // 溢出：可见交互段 == ANCESTORS 的后缀（尾段）且非空
    let mut harness = build_overflow(true);
    harness.run();
    let names: Vec<String> = crumb_buttons(&harness)
        .into_iter()
        .map(|(_, l)| l)
        .collect();
    let full: Vec<String> = ANCESTORS.iter().map(|s| s.to_string()).collect();
    assert!(!names.is_empty(), "溢出态可见交互段非空");
    assert!(
        full.ends_with(names.as_slice()),
        "溢出态可见交互段 == items 序列后缀（got {names:?} vs {full:?}）"
    );
}

/// 溢出态相对断言（钉宽 200 夹具——隐藏集大小设计期不可判定，全相对）：
/// ellipsis 命中区在场（"More" 节点 rect 在 bar 内）+ 存在隐藏项（逐
/// name 在场性查询得隐藏集非空）+ 当前项在场且全部可见项 rect 右缘 ≤
/// bar rect 右缘（BB-17 渲染保证坐标式锚——r2-I-A 勘正不加 ellipsis 宽）。
#[test]
fn overflow_renders_ellipsis_and_hides_items() {
    let mut harness = build_overflow(true);
    harness.run();
    let bar = harness.get_by_role(Role::Navigation).rect();
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "More")
            .is_some(),
        "溢出态 ellipsis 在场（\"More\" 节点）"
    );
    let more = harness.get_by_role_and_label(Role::Button, "More").rect();
    assert!(
        more.left() >= bar.left() - 1e-3
            && more.right() <= bar.right() + 1e-3
            && more.top() >= bar.top() - 1e-3
            && more.bottom() <= bar.bottom() + 1e-3,
        "More 命中区在 bar rect 内"
    );
    let visible: Vec<String> = crumb_buttons(&harness)
        .into_iter()
        .map(|(_, l)| l)
        .collect();
    let hidden = ANCESTORS
        .iter()
        .filter(|s| !visible.contains(&s.to_string()))
        .count();
    assert!(hidden > 0, "溢出态存在隐藏项（隐藏集非空）");
    assert!(
        harness
            .query_by_role_and_label(Role::TextRun, CURRENT)
            .is_some(),
        "溢出态当前项（末位）恒可见"
    );
    let st = harness.get_by_role_and_label(Role::TextRun, CURRENT).rect();
    assert!(
        st.right() <= bar.right() + 1e-3,
        "当前项 rect 右缘 ≤ bar 右缘（BB-17 溢出渲染保证）"
    );
    for (_, label) in crumb_buttons(&harness) {
        let r = harness
            .get_by_role_and_label(Role::Button, label.as_str())
            .rect();
        assert!(
            r.right() <= bar.right() + 1e-3,
            "{label} rect 右缘 ≤ bar 右缘（可见段 + ellipsis ≤ 容器宽）"
        );
    }
}

/// 紧张态右缘锚（v7 勘正 I-t1-1——40 #4 依据句的判别载体，无余量红利
/// 构造）：钉宽 250 child Ui。内置字体实量校核（measured，同 200 夹具
/// 一套度量）：ellipsis 命中区 13 + chevron 块 10、祖先命中 39.59 /
/// 52.5 / 78.69 / 30.75、末项命中 125.78。判别窗口推导——
/// · 旧纯命中宽口径：constraint = 250−13 = 237（末项无截断）、
///   keep-from-end 初始 125.78+13=138.78、j=3 收 169.53、j=2 收
///   235.22+13=248.22 ≤ 250、j=1 加 52.5 = 300.72 > 250 拒 → 可见段 =
///   ellipsis+egui-fluent2+docs+末项，渲染宽 248.22 + 3×10 = 278.22 >
///   250 → 渲染右缘 294.22 超 bar 右缘 266 达 28.22px——**右缘锚必红**；
/// · v7 含-chevron 预算口径：预算即渲染单位，拒绝点前移 j=2（初始
///   125.78+23=148.78、j=3 收 189.53、j=2 加 88.69 = 278.22 > 250 拒）
///   → 可见段 = ellipsis+docs+末项，渲染宽 = 预算和 189.53 ≤ 250 绿。
/// 判别窗口 [248.22, 278.22)（j=1 接受上界 ~ j=0 拒绝下界，随字形度量
/// 平移）——250 居窗口内；字形度量漂移时此夹具会响亮失败（regime 翻转
/// 或锚红），届时按同法重测窗口（40 夹具钉定「实测校核」口径）。
#[test]
fn overflow_tight_fixture_right_edge_within_bar() {
    let mut harness = build_pinned(250.0, true);
    harness.run();
    let bar = harness.get_by_role(Role::Navigation).rect();
    assert_eq!(
        bar.width(),
        harness.state().avail_width,
        "紧夹具 bar 宽 == 钉宽（250 regime 确认）"
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "More")
            .is_some(),
        "紧张态 ellipsis 在场"
    );
    let visible: Vec<String> = crumb_buttons(&harness)
        .into_iter()
        .map(|(_, l)| l)
        .collect();
    let full: Vec<String> = ANCESTORS.iter().map(|s| s.to_string()).collect();
    assert!(
        !visible.is_empty() && full.ends_with(visible.as_slice()),
        "可见交互段 == items 序列后缀（got {visible:?}）"
    );
    let hidden = ANCESTORS
        .iter()
        .filter(|s| !visible.contains(&s.to_string()))
        .count();
    assert!(hidden > 0, "紧张态存在隐藏项（隐藏集非空）");
    // 末可见项 = 末项（当前项恒可见；末项无 chevron → 其命中区右缘 =
    // 渲染右缘——v7 口径下 keep-from-end 接受判定直接保证不超容器）
    let st = harness.get_by_role_and_label(Role::TextRun, CURRENT).rect();
    assert!(
        st.right() <= bar.right() + 1e-3,
        "末可见项 rect 右缘 ≤ bar rect 右缘（v7 预算 = 渲染步进单位保证；\
         纯命中宽口径下此锚必红——I-t1-1 判别锚）"
    );
}

// ---------------------------------------------------------------------------
// #5 点击行为
// ---------------------------------------------------------------------------

/// 点击第 2 项 → 回调收 1；点击第 4 项 → 收 3（原始索引透传）。
#[test]
fn click_invokes_original_index() {
    let mut harness = build();
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, PROJECTS)
        .click();
    harness.run();
    assert_eq!(harness.state().invoked, vec![1], "点击第 2 项 → 收 1");
    harness.get_by_role_and_label(Role::Button, DOCS).click();
    harness.run();
    assert_eq!(
        harness.state().invoked,
        vec![1, 3],
        "点击第 4 项 → 收 3（原始索引）"
    );
}

/// 点击末位（当前项）→ 回调不发（BB-7 结构性无事件通道锚——不注册
/// click interact）。
#[test]
fn click_current_item_no_event() {
    let mut harness = build();
    harness.run();
    harness
        .get_by_role_and_label(Role::TextRun, CURRENT)
        .click();
    harness.run();
    assert!(
        harness.state().invoked.is_empty(),
        "点击当前项回调不发（静态文本无 click 通道）"
    );
}

/// `on_item_clicked = None` 构造（turbofish `None::<fn(usize)>`——E0283
/// 口径实证）→ 点击可交互项不 panic（只展示合法消费面）。
#[test]
fn none_callback_click_no_panic() {
    let items = fixture_items();
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(800.0, 300.0))
        .with_theme(Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, _state: &mut ()| {
                egui::CentralPanel::default().show(ui, |ui| {
                    breadcrumb_bar(ui, &items, None::<fn(usize)>);
                });
            },
            (),
        );
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, PROJECTS)
        .click();
    harness.run();
}

/// ui 级 disabled（`ui.disable()`）→ 点击不响应不回调 + enabled=false
/// 透传（40 #8——注册照常，r2-M-D）。
#[test]
fn ui_disabled_no_response_and_a11y_passthrough() {
    let mut harness = build_disabled();
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, PROJECTS)
        .click();
    harness.run();
    assert!(
        harness.state().invoked.is_empty(),
        "ui 级 disabled 点击不回调"
    );
    for label in ANCESTORS {
        assert!(
            harness
                .get_by_role_and_label(Role::Button, label)
                .accesskit_node()
                .is_disabled(),
            "{label} enabled=false 透传（注册照常）"
        );
    }
    assert!(
        harness
            .get_by_role(Role::Navigation)
            .accesskit_node()
            .is_disabled(),
        "Navigation 容器 enabled=false 透传"
    );
}

/// 空集 → 零尺寸占位早退（不 panic、无 Navigation 容器无可交互节点）。
#[test]
fn empty_items_zero_placeholder() {
    let mut harness = build_empty();
    harness.run();
    assert_eq!(
        harness.state().bar_width,
        0.0,
        "空集零尺寸占位（返回 rect 宽 0——40 #5「零尺寸占位」直接断言，\
         t1-r1 M-t1-4 补行）"
    );
    assert!(
        harness.query_by_role(Role::Navigation).is_none(),
        "空集不渲染栏容器（早退）"
    );
    assert!(
        harness.query_all_by_role(Role::Button).count() == 0,
        "空集无可交互节点"
    );
}

/// 单项 → 单静态文本：无 chevron 无 ellipsis（"More" 缺席锚）、无可
/// 交互节点（键盘无入口——合法态）。
#[test]
fn single_item_static_only() {
    let mut harness = build_single();
    harness.run();
    assert!(
        harness.query_all_by_role(Role::Button).count() == 0,
        "单项无可交互节点"
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "More")
            .is_none(),
        "单项无 ellipsis（\"More\" 缺席锚）"
    );
    assert!(
        harness
            .query_by_role_and_label(Role::TextRun, HOME)
            .is_some(),
        "单项 = 末位静态文本在场"
    );
}

// ---------------------------------------------------------------------------
// #7 键盘（官方集直译——四方互斥锚，勿互推）
// ---------------------------------------------------------------------------

/// 第 1 项 focus() → run 一帧（filter 次帧生效）→ ArrowRight → 焦点移
/// 第 2 项且回调不发（移焦不换选不移位锚——本件无写回面，回调不发即锚）。
#[test]
fn keyboard_arrow_right_moves_focus_no_callback() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::Button, HOME).focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Button, PROJECTS)
            .is_focused(),
        "ArrowRight 移焦第 2 项"
    );
    assert!(
        harness.state().invoked.is_empty(),
        "移焦不发回调（移焦不换选不移位）"
    );
}

/// ArrowLeft 反向同构：第 2 项 ← → 第 1 项。
#[test]
fn keyboard_arrow_left_reverse() {
    let mut harness = build();
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, PROJECTS)
        .focus();
    harness.run();
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Button, HOME)
            .is_focused(),
        "ArrowLeft 移焦上一项"
    );
}

/// 末可见项 ArrowRight → 焦点不动（到端停不回绕锚——官方无回绕）。
#[test]
fn keyboard_stop_at_end_no_wrap() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::Button, DOCS).focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Button, DOCS)
            .is_focused(),
        "末可见项 ArrowRight 焦点不动（到端停不回绕）"
    );
}

/// 溢出夹具：ellipsis focus → ArrowRight → 焦点直跳首个可见项（跳隐藏
/// 段锚——中间隐藏项无节点不经过，相对锚：落点 = 非 More 的 x 最小
/// Button；结构上隐藏项无 interact 节点不可达）。
#[test]
fn keyboard_overflow_jumps_hidden_segment() {
    let mut harness = build_overflow(true);
    harness.run();
    harness.get_by_role_and_label(Role::Button, "More").focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    let buttons = crumb_buttons(&harness);
    let first_visible = &buttons[0].1;
    let focused = harness
        .get_all_by_role(Role::Button)
        .find(|n| n.is_focused());
    let focused_label = focused
        .as_ref()
        .and_then(|n| n.accesskit_node().label())
        .map(|l| l.to_string());
    assert_eq!(
        focused_label.as_deref(),
        Some(first_visible.as_str()),
        "ellipsis ArrowRight 直跳首可见项（跳隐藏段——got {focused_label:?} want {first_visible:?}）"
    );
    assert!(harness.state().invoked.is_empty(), "跳隐藏段移焦不发回调");
}

/// Tab 逐项停靠 + 当前项静态文本不在 Tab 序（官方 LastItem 态塌缩等价）。
#[test]
fn keyboard_tab_traverses_and_skips_static_text() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::Button, HOME).focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Button, PROJECTS)
            .is_focused(),
        "Tab 按项序逐项停靠"
    );
    // 从末交互项 Tab：焦点离开 bar，当前项静态文本不在 Tab 序不被聚焦
    harness.get_by_role_and_label(Role::Button, DOCS).focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert!(
        !harness
            .get_by_role_and_label(Role::TextRun, CURRENT)
            .is_focused(),
        "当前项静态文本不在 Tab 序"
    );
}

/// 聚焦项 Enter / Space 合成点击（与点击同通道——回调收原始索引）。
#[test]
fn keyboard_enter_space_synthesize_click() {
    let mut harness = build();
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, PROJECTS)
        .focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().invoked, vec![1], "Enter 合成点击 → 收 1");
    harness
        .get_by_role_and_label(Role::Button, EGUI_FLUENT2)
        .focus();
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(harness.state().invoked, vec![1, 2], "Space 合成点击 → 收 2");
}

/// 无聚焦项 → 方向键 no-op（结构成立——无聚焦无移焦无回调）。
#[test]
fn keyboard_no_focus_noop() {
    let mut harness = build();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert!(
        harness.state().invoked.is_empty(),
        "无聚焦方向键 no-op（回调不发）"
    );
    assert!(
        harness
            .query_all_by_role(Role::Button)
            .all(|n| !n.is_focused()),
        "无聚焦方向键不移焦"
    );
}

// ---------------------------------------------------------------------------
// #8 a11y（BB-11）
// ---------------------------------------------------------------------------

/// bar 容器 Navigation；可交互项 Button + label = 项 text；当前项静态
/// 文本节点 + label = 项 text（Button/静态文本分流锚——BB-7 的 a11y 面；
/// role 载体 = `Role::TextRun`——accesskit 0.16 起 `StaticText` 更名
/// `Label`、0.25 无旧名变体，`TextRun` 为 `InlineTextBox` 后身非其更名
/// 后身；选它因 egui 管线对 Label 节点 label 走 value 通路断按名查询，
/// TextRun 走 name 通路正常且同属不可点击分类——勘正随实现坑注）；
/// ellipsis Button + label == "More"（溢出载体——ellipsis 仅溢出态在场）。
#[test]
fn a11y_roles_and_labels() {
    // 全显载体：Navigation + Button 分流 + 静态文本分流
    let mut harness = build();
    harness.run();
    harness.get_by_role(Role::Navigation); // 容器节点在场（缺席 get panic）
    for label in ANCESTORS {
        let node = harness.get_by_role_and_label(Role::Button, label);
        assert_eq!(
            node.accesskit_node().role(),
            Role::Button,
            "{label} Role::Button"
        );
        assert!(
            !node.accesskit_node().is_disabled(),
            "{label} enabled 恒 true（enabled 面）"
        );
    }
    let current = harness
        .get_by_role_and_label(Role::TextRun, CURRENT)
        .accesskit_node();
    assert_eq!(
        current.role(),
        Role::TextRun,
        "当前项 Role::TextRun（不可交互静态文本分流）"
    );

    // 溢出载体：ellipsis 节点 Button 角色 + "More" label（官方自动化名
    // 直译——get_by_role_and_label 双条件命中即锚，缺席即 panic 红）
    let mut overflow = build_overflow(true);
    overflow.run();
    let _more = overflow
        .get_by_role_and_label(Role::Button, "More")
        .accesskit_node();
}

// ---------------------------------------------------------------------------
// #6 下拉行为（T2——Popup 自构造 + 自定义行；40 #6 相对断言——索引由
//      首帧隐藏集派生，不硬编码）
// ---------------------------------------------------------------------------

/// 首帧隐藏集（40 #6 相对锚数据源）：bar 面可见交互项的补集——隐藏项
/// 在 bar 面不注册节点（结构性不在 a11y 树），查询不到即隐藏。**空间
/// 区隔**：可见段按「Button 节点 rect 中心落在 Navigation 容器 rect
/// 内」判定——层开帧下拉行节点（label = 隐藏项名）也在 a11y 树，仅按
/// label 在场性判定会被其污染（隐藏集误算为空——首跑实测踩坑修正）。
fn hidden_set(harness: &egui_kittest::Harness<'_, CrumbState>) -> Vec<&'static str> {
    let bar = harness.get_by_role(Role::Navigation).rect();
    let visible: Vec<String> = harness
        .get_all_by_role(Role::Button)
        .map(|n| (n.rect(), n.accesskit_node().label().unwrap_or_default()))
        .filter(|(rect, label)| *label != "More" && bar.contains(rect.center()))
        .map(|(_, label)| label)
        .collect();
    ANCESTORS
        .iter()
        .filter(|s| !visible.contains(&s.to_string()))
        .copied()
        .collect()
}

/// 下拉行节点集（Role::Button、label 属隐藏集——bar 面不注册该名，
/// 查询命中即锚 40 #8「下拉行 Role::Button + label = 项 text」组），
/// 按 rect top 升序（行序查询载体——首行 = 最小 top）。
fn dropdown_rows(harness: &egui_kittest::Harness<'_, CrumbState>) -> Vec<(f32, String)> {
    let bar = harness.get_by_role(Role::Navigation).rect();
    let hidden: Vec<String> = hidden_set(harness)
        .into_iter()
        .map(str::to_string)
        .collect();
    let mut rows: Vec<(f32, String)> = harness
        .get_all_by_role(Role::Button)
        .map(|n| {
            (
                n.rect().top(),
                n.accesskit_node().label().unwrap_or_default(),
            )
        })
        .filter(|(_, label)| hidden.contains(label))
        .filter(|(top, _)| *top > bar.bottom())
        .collect();
    rows.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("rect top 恒有限"));
    rows
}

/// 层关判别（隐藏项 name 的 Button 节点全部消失——下拉行唯一来源是
/// 弹层，节点消失即层关）。
fn assert_dropdown_closed(harness: &egui_kittest::Harness<'_, CrumbState>) {
    let hidden = hidden_set(harness);
    assert!(!hidden.is_empty(), "层关判别前提：溢出态隐藏集非空");
    for name in &hidden {
        assert!(
            harness
                .query_by_role_and_label(Role::Button, name)
                .is_none(),
            "层关（下拉行节点 {name} 消失）"
        );
    }
}

/// 下拉开层行序（40 #6 第一条）：溢出夹具点击 ellipsis → run 收敛
/// （popup.md「开 → run 收敛 → 断言」时序）→ 层在场 + 行序 ==
/// 隐藏项逆序（逐行 name 序 == 隐藏集 items 索引降序——首行 name =
/// 隐藏集中索引最大项【相对锚——r1-I2；官方 hidden 升序经逆序复制
/// 直译】）。
#[test]
fn dropdown_opens_with_reverse_order_rows() {
    let mut harness = build_overflow(true);
    harness.run();
    let hidden = hidden_set(&harness);
    assert!(!hidden.is_empty(), "溢出夹具隐藏集非空（前提）");
    harness.get_by_role_and_label(Role::Button, "More").click();
    harness.run();
    let rows = dropdown_rows(&harness);
    assert!(!rows.is_empty(), "层在场（下拉行节点在档）");
    let got: Vec<&str> = rows.iter().map(|(_, l)| l.as_str()).collect();
    let want: Vec<&str> = hidden.iter().rev().copied().collect();
    assert_eq!(
        got, want,
        "行序 == 隐藏集 items 索引降序（逆序复制——首行 = 最靠近可见段的隐藏项）"
    );
    // 行间纵距恒等（行距全由 margin 纵和 6 承担——item_spacing.y = 0
    // 坑注的实测对账面；相邻行 top 差 = 行本体高 + margin 纵和）
    for pair in rows.windows(2) {
        let gap = pair[1].0 - pair[0].0;
        assert!(
            gap > BREADCRUMB_DROPDOWN_ITEM_MARGIN.y * 2.0,
            "行间纵距含 margin 纵和 6（item_spacing.y = 0——勿叠默认项距；got {gap}）"
        );
    }
    let gaps: Vec<f32> = rows.windows(2).map(|w| w[1].0 - w[0].0).collect();
    for (k, g) in gaps.iter().enumerate() {
        assert_eq!(*g, gaps[0], "行间纵距全等（行同构——pair {k}）");
    }
}

/// 点击下拉首行 → 层关 + 回调收首行 name 对应项的 items 原始索引
/// （40 #6 第二条——相对锚：隐藏项原始索引透传，消费方无需感知溢出
/// 态，BB-12）。关闭类断言双帧推进 `run(); run()`（popup 家规）。
#[test]
fn dropdown_row_click_closes_and_invokes_original_index() {
    let mut harness = build_overflow(true);
    harness.run();
    harness.get_by_role_and_label(Role::Button, "More").click();
    harness.run();
    let rows = dropdown_rows(&harness);
    assert!(!rows.is_empty(), "层开（前提）");
    let first_row = rows[0].1.clone();
    let original = ANCESTORS
        .iter()
        .position(|s| *s == first_row.as_str())
        .expect("首行 name 对应 items 原始索引");
    harness
        .get_by_role_and_label(Role::Button, first_row.as_str())
        .click();
    harness.run();
    harness.run();
    assert_eq!(
        harness.state().invoked,
        vec![original],
        "回调收首行 name 对应项的 items 原始索引（{first_row} → {original}）"
    );
    assert_dropdown_closed(&harness);
}

/// Escape 关层（40 #6 第三条——双帧推进 run(); run() 家规）。
#[test]
fn dropdown_escape_closes() {
    let mut harness = build_overflow(true);
    harness.run();
    harness.get_by_role_and_label(Role::Button, "More").click();
    harness.run();
    assert!(!dropdown_rows(&harness).is_empty(), "层开（前提）");
    harness.key_press(Key::Escape);
    harness.run();
    harness.run();
    assert_dropdown_closed(&harness);
}

/// 点层外安全位 → 层关且该位控件照常触发（40 #6 冒烟一行——popup
/// 家族「层外控件照常触发」语义随基建，不重复断言基建已测面；安全位
/// = bar 面末可见交互项，其 rect 在 bar 行内不被下方展开的弹层覆盖）。
#[test]
fn dropdown_click_outside_closes_and_outside_control_fires() {
    let mut harness = build_overflow(true);
    harness.run();
    let outside = crumb_buttons(&harness)
        .last()
        .expect("溢出态可见交互项非空")
        .1
        .clone();
    harness.get_by_role_and_label(Role::Button, "More").click();
    harness.run();
    assert!(!dropdown_rows(&harness).is_empty(), "层开（前提）");
    harness
        .get_by_role_and_label(Role::Button, outside.as_str())
        .click();
    harness.run();
    harness.run();
    let original = ANCESTORS
        .iter()
        .position(|s| *s == outside.as_str())
        .expect("安全位原始索引");
    assert_eq!(
        harness.state().invoked,
        vec![original],
        "层外控件照常触发（回调收其原始索引）"
    );
    assert_dropdown_closed(&harness);
}

/// 宽度可变载体（40 夹具钉定节第三枚——r5-I-G）：与全显载体同形态
/// （bar 画于窗口根 Ui、容器宽 = 窗口内容宽——`set_size` 只作用于
/// 窗口、改不了钉宽 child 的可用宽，溢出解除驱动链不走钉宽溢出载体
/// ），宽度走 `set_size` 序列驱动。窄端窗宽 232 → 内容宽 200（与溢出
/// 载体同紧张度数值——全显载体同款 panel margin 差 32）。
fn build_resizable(with_invoke: bool) -> egui_kittest::Harness<'static, CrumbState> {
    let items = fixture_items();
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(232.0, 300.0))
        .with_theme(Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut CrumbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    run_bar(ui, state, &items, with_invoke);
                });
            },
            CrumbState::default(),
        )
}

/// 溢出解除双断言（40 #6 第四条——宽度可变载体四轮弧线，r1-M3 行为
/// 锚）：窄端 200 点击 ellipsis 开层（run 收敛层开——M-6-1 消歧）→
/// set_size 放宽至全显定值 → run → 隐藏集空 → ellipsis 不在场且弹层
/// 当帧不渲染（关层判别由再收窄步承担——M-6-1 诚实表述）→ 再 set_size
/// 收窄至 200 → run → ellipsis 在场且弹层不在场（不自行复开——r1-M3
/// 清锚锚：未清锚缺陷下 keep_popup_open 命中旧键、下拉行节点在场 →
/// 本锚必红）。
#[test]
fn overflow_release_closes_dropdown_and_no_reopen() {
    let mut harness = build_resizable(true);
    // 窄端 200（构造即窄端）：ellipsis 在场
    harness.run();
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "More")
            .is_some(),
        "窄端 200 ellipsis 在场（前提）"
    );
    // 点击 ellipsis 开层（run 收敛层开）
    harness.get_by_role_and_label(Role::Button, "More").click();
    harness.run();
    assert!(!dropdown_rows(&harness).is_empty(), "层开（前提）");
    // set_size 放宽至全显定值（同全显载体 800）→ run → 隐藏集空
    harness.set_size(Vec2::new(800.0, 300.0));
    harness.run();
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "More")
            .is_none(),
        "宽端 ellipsis 不在场（溢出解除——BB-10 每帧重算）"
    );
    let visible: Vec<String> = crumb_buttons(&harness)
        .into_iter()
        .map(|(_, l)| l)
        .collect();
    assert_eq!(
        visible.len(),
        ANCESTORS.len(),
        "宽端全显（隐藏集空——全四项在场）"
    );
    // 再 set_size 收窄至 200 → run → ellipsis 在场且弹层不在场
    // （不自行复开——r1-M3 清锚锚）
    harness.set_size(Vec2::new(232.0, 300.0));
    harness.run();
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "More")
            .is_some(),
        "再收窄 ellipsis 在场（溢出态恢复）"
    );
    let hidden = hidden_set(&harness);
    assert!(!hidden.is_empty(), "再收窄隐藏集非空（前提）");
    for name in &hidden {
        assert!(
            harness
                .query_by_role_and_label(Role::Button, name)
                .is_none(),
            "弹层不在场（清锚——ellipsis 重新在场不自复开，{name} 行缺席）"
        );
    }
}

/// 下拉 presenter 宽度——内容自适应锚（t2-r1 I-t2-1 常设断言）：溢出
/// 夹具开层 → 首行命中区宽 == 最长隐藏行文本宽 + 行 padding 横和 22
/// （presenter 总宽 = 文本宽 + 34 的申报模型展开——总宽含 stroke 2 与
/// 行 margin 横和 10；40 #6 随动句「内容自适应 + 456 封顶」的常设
/// 面）。容差 1.0 = area rect 物理像素取整（round_ui）+ 浮点预算链。
/// 修复前实测行宽 578（default_area_size 顶宽自锁）vs 模型 98.7——
/// red-t2-fix.log 红档在案。
#[test]
fn dropdown_presenter_width_matches_content_model() {
    let mut harness = build_overflow(true);
    harness.run();
    let hidden = hidden_set(&harness);
    assert!(!hidden.is_empty(), "溢出夹具隐藏集非空（前提）");
    harness.get_by_role_and_label(Role::Button, "More").click();
    harness.run();
    let rows = dropdown_rows(&harness);
    assert!(!rows.is_empty(), "层开（前提）");
    let galley_widths = harness.state().galley_widths.clone();
    let max_text_w = hidden
        .iter()
        .filter_map(|name| ANCESTORS.iter().position(|s| s == name))
        .map(|i| galley_widths[i])
        .fold(f32::NEG_INFINITY, f32::max);
    let model_row_w =
        max_text_w + BREADCRUMB_DROPDOWN_ITEM_PADDING.0 + BREADCRUMB_DROPDOWN_ITEM_PADDING.2;
    let got = harness
        .get_by_role_and_label(Role::Button, rows[0].1.as_str())
        .rect()
        .width();
    assert!(
        (got - model_row_w).abs() < 1.0,
        "下拉行命中区宽 {got} 应 == 最长隐藏行文本 {max_text_w} + padding 横和 22 \
         = {model_row_w}（内容自适应模型——I-t2-1）"
    );
    assert!(
        got <= BREADCRUMB_DROPDOWN_MAX_WIDTH - 34.0 + 2.0,
        "行宽 {got} 在上限口径内（presenter 总宽 ≤ 456 的行通道推论——\
         短词夹具不触顶，真触发面见 capped 测试）"
    );
}

/// 下拉 presenter 宽度——456 封顶锚（t2-r1 I-t2-1 常设断言第二枚）：
/// 钉宽 500 child Ui + 超长路径词首项（自然宽超 `MAX_ROW_TEXT_WIDTH`
/// 预算 422）→ 双条件必真、超长项被隐藏 → 行文本 Truncate(422)（省略
/// 号字形替换后 galley 实宽略小于预算——绝对值不进断言面，与 40 #3
/// 「探针自构造、渲染几何实量」两层分离口径同构）、presenter 总宽 =
/// max_text_w + 34 ≤ 456——**预算封顶即上限封顶**。断言 = 通道上限
/// （行宽 ≤ 422 + 22）+ 截断生效（行宽逼近预算顶）。独立夹具（仅本
/// 测试——40 夹具钉定节五项路径词共用面不受影响）。
#[test]
fn dropdown_presenter_width_capped_at_max_width() {
    const LONG_PATH: &str = "C:\\Users\\Administrator\\Documents\\Projects\
        \\egui-fluent2\\src\\widgets\\breadcrumb_bar.rs";
    let items = vec![
        BreadcrumbItem::new(LONG_PATH),
        BreadcrumbItem::new(HOME),
        BreadcrumbItem::new(PROJECTS),
        BreadcrumbItem::new(DOCS),
        BreadcrumbItem::new(CURRENT),
    ];
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(800.0, 300.0))
        .with_theme(Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut CrumbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let mut child = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(egui::Rect::from_min_size(
                                ui.cursor().min,
                                Vec2::new(500.0, 100.0),
                            ))
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    run_bar(&mut child, state, &items, true);
                });
            },
            CrumbState::default(),
        );
    harness.run();
    let bar = harness.get_by_role(Role::Navigation).rect();
    // 前提：超长项被隐藏（bar 面不在场）
    let long_hidden_bar_side = harness
        .get_all_by_role(Role::Button)
        .filter(|n| {
            n.accesskit_node().label().as_deref() == Some(LONG_PATH)
                && bar.contains(n.rect().center())
        })
        .count();
    assert_eq!(long_hidden_bar_side, 0, "超长项被折叠进下拉（隐藏前提）");
    harness.get_by_role_and_label(Role::Button, "More").click();
    harness.run();
    // 超长项下拉行在层内（label = 全文本——label 面不走 galley 截断）
    let row = harness
        .get_by_role_and_label(Role::Button, LONG_PATH)
        .rect();
    assert!(row.top() > bar.bottom(), "超长项行在弹层内（bar 面下方）");
    let want = BREADCRUMB_DROPDOWN_MAX_WIDTH - 34.0;
    assert!(
        row.width() > want - 6.0,
        "超长项行命中区宽 {} 应接近 Truncate 预算顶（文本 Truncate(422) \
         生效——省略号字形替换后 galley 实宽略小于预算 422，I-t2-1）",
        row.width()
    );
    assert!(
        row.width()
            <= want + BREADCRUMB_DROPDOWN_ITEM_PADDING.0 + BREADCRUMB_DROPDOWN_ITEM_PADDING.2 + 0.5,
        "超长项行命中区宽 {} ≤ 422 + 22 + 取整容差（presenter 总宽 = \
         max_text_w + 34 ≤ 456——预算封顶即上限封顶，I-t2-1）",
        row.width()
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #9 / BB-15——dark 8 + light 4，`snapshot_breadcrumb_
// bar_*` 函数与行为断言同文件承载；命名 breadcrumb-bar-{theme}-{state}；
// 夹具 = fixture_items() 五项路径词钉定集（全显载体窗宽 800 与 build_full
// 同源、溢出载体钉宽 200 child Ui 与 build_overflow 同构造）；全部构造直
// 拍 / hover·按下不释放单 run 前景瞬时档——40-acceptance「测试时序规范」
// （瞬时切换无动画态——BB-13）；多快照 RENDER_LOCK 串行家规；快照字体 =
// 内置字体链（夹具英文路径词——CJK 消费场景读图层知晓，替换形口径））
// ---------------------------------------------------------------------------

/// 多快照串行锁（家规——.cargo/config RUST_TEST_THREADS=1 全局串行之上的
/// 同文件显式锁，pivot/navigation_bar 先例同款）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 快照标准窗（全显/溢出/焦点/禁用系 120 高特写；下拉系 240 高——弹层
/// 完整入图：bar ≈22 + presenter 内容 3 行 ≈114 + padding stroke 6）
const SNAP_SIZE: Vec2 = Vec2::new(800.0, 120.0);
const SNAP_SIZE_DROPDOWN: Vec2 = Vec2::new(800.0, 240.0);

/// 快照专用 harness（40-acceptance「测试时序规范」直拍口径）：主题参数
/// 化（light 四张同构造参数化）；`pinned` = Some(200.0) 走溢出载体（钉
/// 宽 child Ui 与 build_pinned 同构造）；`disabled` = 整 bar `ui.disable()`
/// （与 build_disabled 同构造）；无状态袋（快照无断言读数需求）。快照
/// 驱动面走双基线管线（`snapshot_opts` 路由 + `context_setup`——
/// 10-mechanics §6：行为断言 harness 不换装、快照 harness 换装）。
fn build_snap(
    theme: Theme,
    pinned: Option<f32>,
    disabled: bool,
    size: Vec2,
) -> egui_kittest::Harness<'static, ()> {
    let items = fixture_items();
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(size)
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui(move |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                if disabled {
                    ui.disable();
                }
                match pinned {
                    None => {
                        breadcrumb_bar(ui, &items, None::<fn(usize)>);
                    }
                    Some(pinned_width) => {
                        let mut child = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(egui::Rect::from_min_size(
                                    ui.cursor().min,
                                    Vec2::new(pinned_width, 100.0),
                                ))
                                .layout(egui::Layout::top_down(egui::Align::Min)),
                        );
                        breadcrumb_bar(&mut child, &items, None::<fn(usize)>);
                    }
                }
            });
        })
}

/// hover 规程：hover_at 项中心 → run 一帧（前景档瞬时变——无动画通道单
/// run 直拍确定性，40-acceptance 时序规范）→ 合成光标不入图（pivot/
/// navigation_bar 先例）
fn snap_hover(h: &mut egui_kittest::Harness<'static, ()>, label: &str) {
    let pos = h.get_by_role_and_label(Role::Button, label).rect().center();
    h.hover_at(pos);
    h.run();
    h.set_render_cursor(false);
}

/// pressed 规程：hover_at → drag_at 按下不释放（无对应 drop_at）→ run
/// （前景档瞬时变——无动画通道单 run 直拍；按下不 release 无点击面）→
/// 合成光标不入图
fn snap_press(h: &mut egui_kittest::Harness<'static, ()>, label: &str) {
    let pos = h.get_by_role_and_label(Role::Button, label).rect().center();
    h.hover_at(pos);
    h.drag_at(pos);
    h.run();
    h.set_render_cursor(false);
}

/// #9 dark rest：构造直拍（全显 5 项——视觉验收点 1/7/8 载体：前景三档
/// rest 基准、chevron 恒主色、当前项静态感）
#[test]
fn snapshot_breadcrumb_bar_dark_rest() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, None, false, SNAP_SIZE);
    harness.run();
    harness.snapshot("breadcrumb-bar-dark-rest");
}

/// #9 dark hover：hover 第 2 项（前景变淡无底块——视觉验收点 1/2/3 载体
/// ：hover 档向背景收敛 + 同项 chevron 深浅不变）
#[test]
fn snapshot_breadcrumb_bar_dark_hover() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, None, false, SNAP_SIZE);
    harness.run();
    snap_hover(&mut harness, PROJECTS);
    harness.snapshot("breadcrumb-bar-dark-hover");
}

/// #9 dark pressed：按下不释放第 2 项（pressed 比 hover 更接近背景色——
/// 视觉验收点 1 载体：递减型第二档，勿按 Subtle 底块两型判方向）
#[test]
fn snapshot_breadcrumb_bar_dark_pressed() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, None, false, SNAP_SIZE);
    harness.run();
    snap_press(&mut harness, PROJECTS);
    harness.snapshot("breadcrumb-bar-dark-pressed");
}

/// #9 dark focus：第 1 项 `.focus()` 直连 → run 一帧（焦点锁 filter 次
/// 帧生效——行为断言同规程）→ 快照（焦点环贴文本列不含 chevron——视觉
/// 验收点 6 载体）
#[test]
fn snapshot_breadcrumb_bar_dark_focus() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, None, false, SNAP_SIZE);
    harness.run();
    harness.get_by_role_and_label(Role::Button, HOME).focus();
    harness.run();
    harness.snapshot("breadcrumb-bar-dark-focus");
}

/// #9 dark ellipsis：钉宽 200 窄容器溢出态直拍（ellipsis 最左 + 隐藏段
/// 不在场 + 替换形占位——视觉验收点 4 载体；隐藏集实测
/// [Home, Projects, egui-fluent2]，内置字体度量漂移时本张随 dropdown 系
/// 一并重生成核对）
#[test]
fn snapshot_breadcrumb_bar_dark_ellipsis() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, Some(200.0), false, SNAP_SIZE);
    harness.run();
    harness.snapshot("breadcrumb-bar-dark-ellipsis");
}

/// #9 dark dropdown：溢出夹具点击 ellipsis → run 收敛 → remove_cursor →
/// run（合成光标不入图、hover 清——combo_box `opened` 家规；开态 rest 行
/// ——视觉验收点 5 载体：逆序行首行 = egui-fluent2、行 rest 无底块、
/// presenter 8 圆角 + 1px 边框 + layer_bg 层级差 + 无阴影 + 沟 5 可辨）
#[test]
fn snapshot_breadcrumb_bar_dark_dropdown() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, Some(200.0), false, SNAP_SIZE_DROPDOWN);
    harness.run();
    harness.get_by_role_and_label(Role::Button, "More").click();
    harness.run();
    harness.remove_cursor();
    harness.run();
    harness.snapshot("breadcrumb-bar-dark-dropdown");
}

/// #9 dark dropdown-item-hover：开层后 hover 首行（Subtle 底块 hover 档
/// dark 提亮方向——视觉验收点 5/6 载体；首行 = 隐藏集末索引项
/// egui-fluent2【逆序——与行为断言行序锚同构，隐藏项 bar 面无节点，本
/// label 查询唯一命中下拉行】）
#[test]
fn snapshot_breadcrumb_bar_dark_dropdown_item_hover() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, Some(200.0), false, SNAP_SIZE_DROPDOWN);
    harness.run();
    harness.get_by_role_and_label(Role::Button, "More").click();
    harness.run();
    snap_hover(&mut harness, EGUI_FLUENT2);
    harness.snapshot("breadcrumb-bar-dark-dropdown-item-hover");
}

/// #9 dark disabled：整 bar `ui.disable()` 构造直拍（全 bar 前景弱化
/// text_muted、无焦点环——视觉验收点 9 载体）
#[test]
fn snapshot_breadcrumb_bar_dark_disabled() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, None, true, SNAP_SIZE);
    harness.run();
    harness.snapshot("breadcrumb-bar-dark-disabled");
}

/// #9 light rest：dark rest 同构造主题参数化（light 前景 rest 深灰黑
/// 基准——视觉验收点 8 载体：深浅对比）
#[test]
fn snapshot_breadcrumb_bar_light_rest() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Light, None, false, SNAP_SIZE);
    harness.run();
    harness.snapshot("breadcrumb-bar-light-rest");
}

/// #9 light hover：hover 第 2 项（light 逐档**变浅**方向——视觉验收点
/// 1/8 载体：与 dark 变暗同型反向，「接近背景」单向判读）
#[test]
fn snapshot_breadcrumb_bar_light_hover() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Light, None, false, SNAP_SIZE);
    harness.run();
    snap_hover(&mut harness, PROJECTS);
    harness.snapshot("breadcrumb-bar-light-hover");
}

/// #9 light pressed：按下不释放第 2 项（light pressed 浅灰——递减型第
/// 二档 light 方向，视觉验收点 1/8 载体）
#[test]
fn snapshot_breadcrumb_bar_light_pressed() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Light, None, false, SNAP_SIZE);
    harness.run();
    snap_press(&mut harness, PROJECTS);
    harness.snapshot("breadcrumb-bar-light-pressed");
}

/// #9 light dropdown：溢出夹具开层（remove_cursor 家规同 dark dropdown；
/// light 弹层 layer_bg 亮底 + 沟 5 + 边框——视觉验收点 5/8 载体；dark
/// dropdown 同构造主题参数化）
#[test]
fn snapshot_breadcrumb_bar_light_dropdown() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Light, Some(200.0), false, SNAP_SIZE_DROPDOWN);
    harness.run();
    harness.get_by_role_and_label(Role::Button, "More").click();
    harness.run();
    harness.remove_cursor();
    harness.run();
    harness.snapshot("breadcrumb-bar-light-dropdown");
}
