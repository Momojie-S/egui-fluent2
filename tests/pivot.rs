//! pivot 行为断言 + 规格值断言（迭代规格 `.temp/changes/2026-11-22-pivot/`）。
//!
//! 断言面（40-acceptance 归属：#1 九常量 / #2 palette 消费面 + 同源交叉锁 /
//! #3 选中语义 / #4 键盘·标题区 / #5 键盘·内容区 / #8 布局锚 / #9 a11y）。
//! 下划线几何与可见性三分支（#7）= `pipe_rect` / `pipe_visible` 探针 +
//! src 模块内单元测试锁定（手绘元素无 a11y 节点——集成测试够不到
//! pub(crate)，segmented 方案甲同型）；快照矩阵与读图归 T3/S4。
//!
//! 键盘语义高危锚：本件 ←/→ = **直接换选 + 焦点随迁**（官方
//! OnHeaderKeyDown 直译）——与 segmented「移焦不换选」相反，两件
//! tests 各随正源互不复制（40-acceptance #14 对账项）。
//!
//! 测试时序规范：focus() 后先 run 一帧（焦点锁 set_focus_lock_filter
//! 次帧生效——tab_view/segmented 教训）；click() 只入队，run 后状态才翻；
//! 动画路径帧推进一律 step()/run_steps()（run() 在持续 repaint 下超
//! max_steps panic——segmented 同款）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::{Role, Toggled};
use egui::{Color32, Key, Modifiers, Theme, Vec2, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};

use egui_fluent2::{
    DARK, LIGHT, PIVOT_FADE_IN_SECS, PIVOT_FLY_IN_DISTANCE, PIVOT_FLY_IN_SECS,
    PIVOT_HEADER_FONT_SIZE, PIVOT_HEADER_HEIGHT, PIVOT_HEADER_PADDING_HORIZONTAL,
    PIVOT_ITEM_PADDING_HORIZONTAL, PIVOT_PIPE_BOTTOM_MARGIN, PIVOT_PIPE_HEIGHT, PivotItem, pivot,
};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（toggle_switch 同款
/// 家规）——像素断言 `render()` 也是渲染，引入处须同持本锁。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 夹具钉定（40-acceptance「测试夹具钉定」）：三项不等长标题（短/中/长，
/// 长度差可辨——自然宽判据前提）。
const PIV1: &str = "邮件";
const PIV2: &str = "日程";
const PIV3: &str = "会议记录";

/// 键盘/夹具三项全 enabled（行为断言载体——disabled 场景归专用集）
fn fixture_items() -> Vec<PivotItem> {
    vec![
        PivotItem::new(PIV1),
        PivotItem::new(PIV2),
        PivotItem::new(PIV3),
    ]
}

/// disabled 中项集（←/→ 步进跳过 disabled 断言载体——本库 enabled 扩展
/// 自定语义：跳过仅约束 ←/→ 步进，Home/End 直切不跳）
fn disabled_middle_items() -> Vec<PivotItem> {
    vec![
        PivotItem::new("甲"),
        PivotItem::new("乙").enabled(false),
        PivotItem::new("丙"),
    ]
}

/// disabled 末项集（Home/End 直切落 disabled 项、焦点不随迁——聚焦/选中
/// 分离态断言载体）
fn disabled_last_items() -> Vec<PivotItem> {
    vec![
        PivotItem::new("甲"),
        PivotItem::new("乙"),
        PivotItem::new("丙").enabled(false),
    ]
}

/// 状态袋（selected 调用方持——官方 SelectedIndex DP 直译；content 执行
/// 旗标与收值——空集断言载体；text_widths_24/_14 = 字体度量层独立直算宽
/// （24px 期望 + 14px 判别力对照）——项宽 == 24 + 文字宽判据载体，
/// 40-acceptance #8 + s2-r1 C-1 独立判别力补课；anchor/frame_time = FlyIn
/// 迁移锚同帧读数（T2——核实项 4「锚不可测则改状态袋捕获」预案落地）；
/// writeback = 调用方程序写回旗标（dir=−1 断言载体）；content_clicked =
/// 命中随动探针钮回调旗标）
#[derive(Default)]
struct PivotState {
    selected: usize,
    content_ran: bool,
    content_idx: Option<usize>,
    text_widths_24: Vec<f32>,
    text_widths_14: Vec<f32>,
    anchor: Option<(i8, f64)>,
    frame_time: f64,
    writeback: Option<usize>,
    content_clicked: bool,
}

/// FlyIn 锚 temp id salt（tests 侧复刻实现私有 salt——核实项 4 状态袋
/// 预案的耦合点：salt 改名时 get_temp 读不到 → 锚断言红，不静默失效）
const SEL_ANIM_SALT: &str = "fluent2_pivot_sel_anim";

/// 全参数化 helper（断言与后续快照共用夹具口径；`step_dt` = 每帧时间
/// 步进——动画锚断言的时间轴控制，非动画测试传 0.25 默认值）
fn build_full(
    theme: Theme,
    selected: usize,
    items: Vec<PivotItem>,
    step_dt: f32,
) -> egui_kittest::Harness<'static, PivotState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(480.0, 320.0))
        .with_theme(theme)
        .with_step_dt(step_dt)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut PivotState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    // 独立期望值直算（s2-r1 C-1 补课——同参自洽症结的
                    // 结构性免疫）：期望宽**不经过 WidgetText/into_galley
                    // 管道**，在字体度量层按 24px 直算（family =
                    // Proportional 依据——egui widget_text.rs
                    // into_text_and_format：fallback Body.resolve(style)
                    // = install_styles 档 FontId::proportional(14) 后
                    // `font_id.size = 24`，family 不变；RichText size
                    // override 只改 size）。字号误落 14px 时本值与节点
                    // rect 宽失配即红——「常量面=消费面」。
                    let measure = |px: f32, text: &str| {
                        ui.ctx().fonts_mut(|fonts| {
                            fonts
                                .layout_no_wrap(
                                    text.to_owned(),
                                    egui::FontId::new(px, egui::FontFamily::Proportional),
                                    egui::Color32::WHITE,
                                )
                                .size()
                                .x
                        })
                    };
                    state.text_widths_24 = items
                        .iter()
                        .map(|item| measure(24.0, item.header.text()))
                        .collect();
                    state.text_widths_14 = items
                        .iter()
                        .map(|item| measure(14.0, item.header.text()))
                        .collect();
                    let mut selected = state.selected;
                    // 调用方程序写回（dir=−1 断言载体——与点击/键盘同通道
                    // 起锚的官方 ProgrammaticInertial 直译）
                    if let Some(wb) = state.writeback {
                        selected = wb;
                    }
                    let mut content_ran = false;
                    let mut content_idx = None;
                    // id 预查（peek 不消费——与 pivot 内部基值一致：
                    // info_bar/tab_view 先例）
                    let id_base = ui.next_auto_id();
                    pivot(ui, &mut selected, &items, |ui, sel| {
                        content_ran = true;
                        content_idx = Some(sel);
                        ui.label("内容页文本");
                    });
                    // FlyIn 锚同帧读数（pivot 内部交互处理段已写入——
                    // 本读数即「点击/写回帧的锚状态」；salt 复刻耦合点见
                    // [`SEL_ANIM_SALT`]; 类型 (i8, f64) = (dir, start)）
                    state.anchor = ui
                        .ctx()
                        .memory(|mem| mem.data.get_temp::<(i8, f64)>(id_base.with(SEL_ANIM_SALT)));
                    state.frame_time = ui.ctx().input(|i| i.time);
                    state.selected = selected;
                    state.content_ran = content_ran;
                    state.content_idx = content_idx;
                });
            },
            PivotState {
                selected,
                ..Default::default()
            },
        )
}

fn build() -> egui_kittest::Harness<'static, PivotState> {
    build_full(Theme::Dark, 0, fixture_items(), 0.25)
}

fn build_with(items: Vec<PivotItem>) -> egui_kittest::Harness<'static, PivotState> {
    build_full(Theme::Dark, 0, items, 0.25)
}

fn build_selected(selected: usize) -> egui_kittest::Harness<'static, PivotState> {
    build_full(Theme::Dark, selected, fixture_items(), 0.25)
}

// ---------------------------------------------------------------------------
// 规格值断言（40-acceptance #1/#2；值前置代码块照 50-plan T1 块逐字）
// ---------------------------------------------------------------------------

/// #1 九常量值前置（50-plan T1 代码块逐字——40-acceptance #1 单一真源）。
#[test]
fn nine_constants_match_spec() {
    assert_eq!(PIVOT_HEADER_HEIGHT, 48.0);
    assert_eq!(PIVOT_HEADER_FONT_SIZE, 24.0);
    assert_eq!(PIVOT_HEADER_PADDING_HORIZONTAL, 12.0);
    assert_eq!(PIVOT_PIPE_HEIGHT, 2.0);
    assert_eq!(PIVOT_PIPE_BOTTOM_MARGIN, 2.0);
    assert_eq!(PIVOT_ITEM_PADDING_HORIZONTAL, 12.0);
    assert_eq!(PIVOT_FLY_IN_SECS, 0.767);
    assert_eq!(PIVOT_FADE_IN_SECS, 0.333);
    assert_eq!(PIVOT_FLY_IN_DISTANCE, 20.0);
}

/// #2 palette 两槽双值（消费面复述——T0 tests/palette.rs 已钉数值面，本处
/// 锁消费面取用）+ 同源独立槽交叉锁（`pivot_header_fg` 与 `hyperlink_hover`
/// 同值恰合——语义位独立申报锚，PV-7）。
#[test]
fn palette_two_slots_consumed() {
    assert_eq!(DARK.pivot_header_fg, Color32::from_rgb(0xA4, 0xA5, 0xA6));
    assert_eq!(LIGHT.pivot_header_fg, Color32::from_rgb(0x66, 0x66, 0x66));
    assert_eq!(
        DARK.pivot_header_fg_hover,
        Color32::from_rgb(0xD1, 0xD2, 0xD2)
    );
    assert_eq!(
        LIGHT.pivot_header_fg_hover,
        Color32::from_rgb(0x33, 0x33, 0x33)
    );
    // 同源独立槽交叉锁（同值恰合——语义位独立保留互不引用）
    assert_eq!(DARK.pivot_header_fg, DARK.hyperlink_hover);
    assert_eq!(LIGHT.pivot_header_fg, LIGHT.hyperlink_hover);
}

// ---------------------------------------------------------------------------
// 行为断言——选择语义（40-acceptance #3）
// ---------------------------------------------------------------------------

/// #3 初始 selected=0（第 0 项 toggled=True）→ 点击第二项 → selected==1 且
/// toggled 翻转；点已选 → 写同值不变。
#[test]
fn initial_selection_and_click() {
    let mut harness = build();
    harness.run();
    assert_eq!(harness.state().selected, 0, "初始 selected=0（官方初始态）");
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListItem, PIV1)
            .accesskit_node()
            .toggled(),
        Some(Toggled::True),
        "初始选中项 toggled=True"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListItem, PIV2)
            .accesskit_node()
            .toggled(),
        Some(Toggled::False),
        "未选中项 toggled=False"
    );

    harness.get_by_role_and_label(Role::ListItem, PIV2).click();
    harness.step();
    harness.step(); // a11y 树刷新帧（kittest 节点树滞后一帧——toggled 读数前提）
    assert_eq!(harness.state().selected, 1, "点击第二项 → selected==1");
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListItem, PIV2)
            .accesskit_node()
            .toggled(),
        Some(Toggled::True)
    );

    harness.get_by_role_and_label(Role::ListItem, PIV2).click();
    harness.step();
    assert_eq!(harness.state().selected, 1, "点已选写同值 → 不变");
}

/// #3 disabled 项点击 → 不换（`Sense::hover()` 不注册点击——nav_view 先例）。
#[test]
fn disabled_click_no_change() {
    let mut harness = build_with(disabled_middle_items());
    harness.step();
    harness.get_by_role_and_label(Role::ListItem, "乙").click();
    harness.step();
    assert_eq!(harness.state().selected, 0, "disabled 项点击不换");
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, "乙")
            .accesskit_node()
            .is_disabled(),
        "disabled 项 a11y enabled=false"
    );
}

/// #3 selected=99 越界 → run → clamp len-1（恒有选中不变量，tab_view 家族
/// 先例）；content 收 clamp 后的选中值。
#[test]
fn clamp_out_of_range() {
    let mut harness = build_selected(99);
    harness.step();
    assert_eq!(harness.state().selected, 2, "selected=99 → clamp len-1");
    assert_eq!(
        harness.state().content_idx,
        Some(2),
        "content 收 clamp 后选中值"
    );
}

/// #3 空项集 → 不渲染不动 `*selected`、content 不执行、零尺寸占位
/// （segmented 空集先例——tab_view 空集仍渲染条区，不同物）。
#[test]
fn empty_set_noop() {
    let mut harness = build_full(Theme::Dark, 99, vec![], 0.25);
    harness.run();
    assert_eq!(
        harness.state().selected,
        99,
        "空集不动 *selected（不钳不写 0）"
    );
    assert!(!harness.state().content_ran, "空集 content 不执行");
    assert_eq!(
        harness.query_all_by_role(Role::ListItem).count(),
        0,
        "空集无项节点"
    );
    assert_eq!(
        harness.query_all_by_role(Role::List).count(),
        0,
        "空集不渲染容器节点（零尺寸占位）"
    );
}

/// #3 选中落 disabled 项（selected=1 + 第二项 disabled → run）→ selected
/// 保持 1、选中事实由 selected 通道保持、渲染落 disabled 档（r1-R1-8 补档
/// ——Home/End 直切可产出的事实态）。
#[test]
fn selected_lands_on_disabled_keeps_fact() {
    let mut harness = build_full(Theme::Dark, 1, disabled_middle_items(), 0.25);
    harness.run();
    assert_eq!(harness.state().selected, 1, "选中落 disabled 项 → 保持 1");
    let node = harness
        .get_by_role_and_label(Role::ListItem, "乙")
        .accesskit_node();
    assert_eq!(
        node.toggled(),
        Some(Toggled::True),
        "选中事实由 selected（Toggled）通道保持"
    );
    assert!(
        node.is_disabled(),
        "渲染落 disabled 档（a11y enabled=false）"
    );
}

// ---------------------------------------------------------------------------
// 行为断言——键盘·标题区（40-acceptance #4；Pivot 官方语义——与 segmented
// 移焦不换选相反，勿互推）
// ---------------------------------------------------------------------------

/// #4 第一项 focus() → run 一帧（焦点锁次帧生效）→ ArrowRight →
/// selected==1 且焦点随迁第二项（**直接换选**——官方 OnHeaderKeyDown 直译；
/// 与 segmented 移焦语义相反锚）；ArrowLeft 反向。
#[test]
fn keyboard_arrow_selects_and_focus_follows() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, PIV1).focus();
    harness.run(); // 焦点落定（焦点锁 set_focus_lock_filter 次帧生效）
    harness.key_press(Key::ArrowRight);
    harness.step();
    assert_eq!(
        harness.state().selected,
        1,
        "ArrowRight 直接换选（Pivot 语义，非移焦）"
    );
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, PIV2)
            .is_focused(),
        "焦点随迁新选中项"
    );

    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert_eq!(harness.state().selected, 0, "ArrowLeft 反向换选");
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, PIV1)
            .is_focused(),
        "焦点随迁（反向同构）"
    );
}

/// #4 末项 ArrowRight → selected 不变（**不回绕**——静态标题口径）。
/// 构造 = selected=2（末项选中）+ 聚焦末项 → 按键 → 保持 2 且焦点不动
/// （Pivot 无 SelectionFollowsFocus——聚焦不改选中，选中只经 ←/→/点击/
/// Ctrl+Page/写回变更）。
#[test]
fn keyboard_no_wrap_at_end() {
    let mut harness = build_selected(2);
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, PIV3).focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.step();
    assert_eq!(
        harness.state().selected,
        2,
        "末项 ArrowRight → 不变（不回绕到端停）"
    );
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, PIV3)
            .is_focused(),
        "端停焦点不动"
    );
}

/// #4 Home → selected==0 / End → selected==len-1（官方 MoveToFirst/Last
/// 直译），焦点随迁。
#[test]
fn keyboard_home_end() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, PIV2).focus();
    harness.run();
    harness.key_press(Key::Home);
    harness.step();
    assert_eq!(harness.state().selected, 0, "Home 换选首项");
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, PIV1)
            .is_focused(),
        "焦点随迁首项"
    );
    harness.key_press(Key::End);
    harness.step();
    assert_eq!(harness.state().selected, 2, "End 换选末项");
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, PIV3)
            .is_focused(),
        "焦点随迁末项"
    );
}

/// #4 无聚焦项 → 方向键/Home/End 全部 no-op（官方「焦点在标题区时」前提
/// 直译——结构上无聚焦项即无入口）。
#[test]
fn keyboard_no_focus_noop() {
    let mut harness = build_selected(1);
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(harness.state().selected, 1, "无聚焦项 ArrowRight no-op");
    harness.key_press(Key::Home);
    harness.run();
    assert_eq!(harness.state().selected, 1, "无聚焦项 Home no-op");
    harness.key_press(Key::End);
    harness.run();
    assert_eq!(harness.state().selected, 1, "无聚焦项 End no-op");
}

/// #4 焦点在 enabled 项、相邻 disabled → ←/→ 步进跳过 disabled（本库
/// enabled 扩展自定语义申报——跳过仅约束 ←/→ 步进）；反向同构。
#[test]
fn keyboard_step_skips_disabled() {
    let mut harness = build_with(disabled_middle_items());
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, "甲").focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.step();
    assert_eq!(harness.state().selected, 2, "相邻 disabled 跳过 → 落第三项");
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, "丙")
            .is_focused(),
        "焦点随迁跳过后的 enabled 项"
    );
    harness.key_press(Key::ArrowLeft);
    harness.step();
    assert_eq!(harness.state().selected, 0, "反向步进同样跳过 disabled");
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, "甲")
            .is_focused()
    );
}

/// #4 Home/End 直切不跳 disabled：末项 disabled 时 End → selected 落
/// disabled 项、**焦点不随迁**（disabled 项不可聚焦——聚焦/选中分离态
/// 申报，r3-R3-5）；Home 回首项（enabled）焦点随迁。
#[test]
fn keyboard_home_end_lands_disabled_focus_stays() {
    let mut harness = build_with(disabled_last_items());
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, "甲").focus();
    harness.run();
    harness.key_press(Key::End);
    harness.step();
    assert_eq!(
        harness.state().selected,
        2,
        "End 直切不跳 disabled → selected 落末项（disabled）"
    );
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, "丙")
            .accesskit_node()
            .is_disabled(),
        "落点项 disabled 档"
    );
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, "甲")
            .is_focused(),
        "disabled 落点焦点不随迁（聚焦/选中分离态）"
    );
    harness.key_press(Key::Home);
    harness.step();
    assert_eq!(harness.state().selected, 0, "Home 回首项");
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, "甲")
            .is_focused(),
        "enabled 落点焦点随迁"
    );
}

// ---------------------------------------------------------------------------
// 行为断言——键盘·内容区（40-acceptance #5；Ctrl+Tab 不做——行为缺席不做
// 断言，以无绑定路径覆盖）
// ---------------------------------------------------------------------------

/// #5 指针悬停内容面板区（驱动点钉定——r3-R3-4：悬停点在内容面板、非标题
/// 条，防实现缩窄为「悬停标题条」溜过断言）+ Ctrl+PageDown → +1（钳位）；
/// Ctrl+PageUp → −1（钳位 0）；换选走同一写回通道。
#[test]
fn ctrl_page_down_up_with_container_hover() {
    let mut harness = build();
    harness.run();
    let list_rect = harness
        .query_all_by_role(Role::List)
        .next()
        .expect("标题条容器节点")
        .rect();
    // 内容面板区悬停点（条区底之下——面板占条区以下全部剩余高）
    harness.hover_at(pos2(list_rect.center().x, list_rect.bottom() + 100.0));
    harness.step();
    harness.key_press_modifiers(Modifiers::CTRL, Key::PageDown);
    harness.step();
    assert_eq!(harness.state().selected, 1, "Ctrl+PageDown → +1");
    harness.key_press_modifiers(Modifiers::CTRL, Key::PageDown);
    harness.step();
    assert_eq!(harness.state().selected, 2);
    harness.key_press_modifiers(Modifiers::CTRL, Key::PageDown);
    harness.step();
    assert_eq!(harness.state().selected, 2, "钳位 len-1（不回绕）");
    harness.key_press_modifiers(Modifiers::CTRL, Key::PageUp);
    harness.step();
    assert_eq!(harness.state().selected, 1, "Ctrl+PageUp → −1");
    harness.key_press_modifiers(Modifiers::CTRL, Key::PageUp);
    harness.step();
    assert_eq!(harness.state().selected, 0);
    harness.key_press_modifiers(Modifiers::CTRL, Key::PageUp);
    harness.step();
    assert_eq!(harness.state().selected, 0, "钳位 0（不回绕）");
}

/// #5 指针不在容器内（CentralPanel 内距 8 环——(2,2) 落容器外）且焦点不在
/// 标题项 → Ctrl+PageDown 不响应（触发条件 egui 化裁定锚）。
#[test]
fn ctrl_page_no_trigger_outside_container() {
    let mut harness = build_selected(1);
    harness.run();
    harness.hover_at(pos2(2.0, 2.0));
    harness.run();
    harness.key_press_modifiers(Modifiers::CTRL, Key::PageDown);
    harness.run();
    assert_eq!(
        harness.state().selected,
        1,
        "指针不在容器内且无标题焦点 → 不响应"
    );
}

// ---------------------------------------------------------------------------
// 布局锚（40-acceptance #8——载体 = a11y 节点 rect + 状态袋捕获 24px
// 自然宽；物理像素取整容差 1px——tab_view 宽度档同款口径）
// ---------------------------------------------------------------------------

/// #8 标题条 rect 高 == 48（定值行高）；项宽 == 12 + 文字宽 + 12（自然宽，
/// 载体 = a11y 节点 rect vs 字体度量层 24px 独立直算期望——s2-r1 C-1
/// 判别力补课）；项高 == 48（点击命中区）。
///
/// 判别力设计：期望宽与绘制通道**只共享字体集**（WidgetText/into_galley
/// 管道零共享）——字号误落 Body 14px 时节点 rect 宽与期望失配超容差必红；
/// 前置断言锁「24px > 14px」的字号差可辨前提（防独立锚退化）。
#[test]
fn layout_anchors_strip_height_and_natural_width() {
    let mut harness = build();
    harness.run();
    let list_rect = harness
        .query_all_by_role(Role::List)
        .next()
        .expect("标题条容器节点")
        .rect();
    assert_eq!(
        list_rect.height(),
        PIVOT_HEADER_HEIGHT,
        "标题条高 == 48（定值行高，与内容字高无关）"
    );
    for (i, label) in [PIV1, PIV2, PIV3].iter().enumerate() {
        let w24 = harness.state().text_widths_24[i];
        let w14 = harness.state().text_widths_14[i];
        assert!(
            w24 > w14,
            "字号差可辨前提（{label}）：24px 宽 {w24} 应大于 14px 宽 {w14}——独立锚判别力"
        );
        let rect = harness.get_by_role_and_label(Role::ListItem, label).rect();
        let expected = PIVOT_HEADER_PADDING_HORIZONTAL * 2.0 + w24;
        assert!(
            (rect.width() - expected).abs() <= 1.0,
            "项宽 == 12 + 文字宽(24px 独立直算) + 12（{label}）：节点 {rect:?} vs 期望 {expected}——失配即字号/几何退档"
        );
        assert_eq!(
            rect.height(),
            PIVOT_HEADER_HEIGHT,
            "项高 == 48（点击命中区 = 项全宽 × 48）"
        );
    }
}

// ---------------------------------------------------------------------------
// a11y（40-acceptance #9）
// ---------------------------------------------------------------------------

/// #9 容器 `Role::List` 在档（官方 UIA Selection 语义非 Tab 锚）、项
/// `Role::ListItem` + label 三枚、disabled enabled=false、内容面板不挂
/// TabPanel（官方 UIA 非 Tab 语义锚——PV-14）。
#[test]
fn a11y_roles() {
    let mut harness = build_with(disabled_middle_items());
    harness.run();
    assert_eq!(
        harness.query_all_by_role(Role::List).count(),
        1,
        "容器 Role::List"
    );
    assert_eq!(
        harness.query_all_by_role(Role::ListItem).count(),
        3,
        "标题项 Role::ListItem 三枚"
    );
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, "乙")
            .accesskit_node()
            .is_disabled(),
        "disabled 项 enabled=false"
    );
    assert!(
        !harness
            .get_by_role_and_label(Role::ListItem, "甲")
            .accesskit_node()
            .is_disabled(),
        "enabled 项非 disabled"
    );
    assert_eq!(
        harness.query_all_by_role(Role::TabPanel).count(),
        0,
        "内容面板不挂 TabPanel（官方 UIA 非 Tab 语义锚）"
    );
}

// ---------------------------------------------------------------------------
// 内容面板 + FlyIn 动画（40-acceptance #6；50-plan T2 值前置块 + M-2 三锚
// 落点——s2-r1 留档项）
//
// 锚观察通道 = 状态袋捕获（核实项 4 预案落地）：测试闭包在 pivot 调用前
// peek next_auto_id（与实现内部基值一致）+ salt 复刻派生锚 id，同帧读
// Memory temp `(i8, f64) = (dir, start_time)`。fly_offset/fly_alpha 数值面
// 归 src 模块内单测（纯函数端点——集成够不到 pub(crate)）；集成面断言锚
// 在场性/方向/时序，两者复合覆盖 #6 全部判定值。
// ---------------------------------------------------------------------------

/// #6 首帧直落：构造 selected=0 直拍 → 无锚（prev temp 缺失判定——无首帧
/// 闪烁，快照构造直拍兼容）。复合语义：无锚 = 绘制路径 offset 恒 0、alpha
/// 恒 1（纯函数 settled 端点已由模块单测锁定）。
#[test]
fn first_frame_direct_settle() {
    let mut harness = build();
    harness.run();
    assert!(
        harness.state().anchor.is_none(),
        "首帧直落——无迁移锚（直拍 settled）"
    );
    assert_eq!(harness.state().selected, 0);
}

/// #6 点击第二项 → 同帧锚在场 dir==+1（前进从右滑入——官方
/// PivotAnimationDirection）；同帧 t==0（起点 ±20 帧）；次帧锚推进 t>0。
#[test]
fn click_sets_anchor_forward() {
    let mut harness = build_full(Theme::Dark, 0, fixture_items(), 0.1);
    harness.step();
    harness.get_by_role_and_label(Role::ListItem, PIV2).click();
    harness.step();
    let (dir, start) = harness
        .state()
        .anchor
        .expect("点击换选帧锚在场（边沿触发）");
    assert_eq!(dir, 1, "前进方向 dir=+1");
    assert_eq!(
        harness.state().frame_time - start,
        0.0,
        "同帧 t=0（起点 ±20 帧——fly_offset(+1,0)==20 复合）"
    );
    harness.step();
    let (_, start2) = harness.state().anchor.expect("动画期锚在场");
    let elapsed = harness.state().frame_time - start2;
    assert!(
        elapsed > 0.0 && elapsed < 0.767,
        "次帧锚推进：elapsed={elapsed} ∈ (0, 767ms)"
    );
}

/// #6 调用方写回 2→0 → dir==−1（后退从左滑入；程序写回与点击同通道起锚
/// ——官方空闲态转 ProgrammaticInertial 直译）。
#[test]
fn writeback_sets_anchor_backward() {
    let mut harness = build_full(Theme::Dark, 0, fixture_items(), 0.1);
    harness.step();
    harness.get_by_role_and_label(Role::ListItem, PIV3).click();
    harness.step();
    let (_, start1) = harness.state().anchor.expect("点击第三项锚在场");
    assert_eq!(harness.state().anchor.unwrap().0, 1);
    harness.state_mut().writeback = Some(0);
    harness.step();
    let (dir, start2) = harness.state().anchor.expect("写回换选重设锚（边沿触发）");
    assert_eq!(dir, -1, "写回 2→0 → 后退 dir=−1");
    assert!(start2 > start1, "重设锚 = 清旧设新（start 更新）");
}

/// #6 动画中途再换选 → 锚重设（新方向起点——官方链式完成 FlyOut→FlyIn
/// 后转向的简化申报直译）。
#[test]
fn click_again_resets_anchor_mid_flight() {
    let mut harness = build_full(Theme::Dark, 0, fixture_items(), 0.1);
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, PIV2).click();
    harness.step();
    let (_, start1) = harness.state().anchor.expect("起锚");
    harness.step();
    harness.step();
    assert!(
        harness.state().anchor.is_some(),
        "动画期（0.2s < 767ms）锚在场"
    );
    harness.get_by_role_and_label(Role::ListItem, PIV1).click();
    harness.step();
    let (dir, start2) = harness.state().anchor.expect("中途换选重设锚");
    assert_eq!(dir, -1, "重设方向按新边沿（1→0 后退）");
    assert!(start2 > start1, "重设起点更新（从新方向 ±20 重新滑入）");
}

/// #6 run 至收敛 → 锚清除（settled 归位——offset==0、alpha==1 复合模块
/// 端点）。双档共用锚：清除以长档 767ms 到位为准。
#[test]
fn anchor_clears_after_settle() {
    let mut harness = build_full(Theme::Dark, 0, fixture_items(), 0.1);
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, PIV2).click();
    harness.step();
    assert!(harness.state().anchor.is_some());
    for _ in 0..8 {
        harness.step(); // 8×0.1 = 0.8s > 767ms
    }
    assert!(
        harness.state().anchor.is_none(),
        "settled 锚清除（长档到位为准）"
    );
    assert_eq!(harness.state().selected, 1, "选中保持");
}

/// #6 双档时长共用锚：淡入 333ms 先到 1.0 时滑入继续推进（锚不清——
/// segmented FADE/PILL 双档锁定先例）。推进到 elapsed=0.4 ∈ (0.333,
/// 0.767)：fade 档已过、锚仍在场。
#[test]
fn fade_completes_before_anchor_clears() {
    let mut harness = build_full(Theme::Dark, 0, fixture_items(), 0.1);
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, PIV2).click();
    harness.step();
    for _ in 0..4 {
        harness.step(); // 4×0.1 = 0.4s
    }
    let (dir, start) = harness
        .state()
        .anchor
        .expect("0.4s 处锚仍在场（fade 已过）");
    assert_eq!(dir, 1);
    let elapsed = harness.state().frame_time - start;
    assert!(
        elapsed > 0.333 && elapsed < 0.767,
        "elapsed={elapsed} ∈ (333ms, 767ms)：淡入档已完成而锚不清（滑入继续推进）"
    );
}

// ---------------------------------------------------------------------------
// 内容面板几何三锚（40-acceptance #8 + M-2 落点——s2-r1 留档项随 T2 红档
// 块执行）+ 命中随内容移动（核实项 1——兜底案 child Ui rect 平移的命中
// 随动验证；s3-r1 I-1R 勘正：主案独立层系成本裁定弃用，定性见
// src/widgets/pivot.rs 坑注条 10）。载体 = build_probe（全宽 Button 三锚
// 承载 + 20×20 探针钮 rect 偏移判定）。
// ---------------------------------------------------------------------------

/// T2 专用探针构造：内容 = 全宽 Button（M-2 三锚——左缘 == 条左 + 12、
/// 顶 == 条底、右缘 == 可用右 − 12 的 a11y rect 承载）+ 20×20 探针钮
/// （命中随动——兜底案下 rect 随内容平移，动画中点击偏移后中心判定）。
fn build_probe(step_dt: f32) -> egui_kittest::Harness<'static, PivotState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(480.0, 320.0))
        .with_theme(Theme::Dark)
        .with_step_dt(step_dt)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut PivotState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let items = fixture_items();
                    let mut selected = state.selected;
                    let mut content_idx = None;
                    let mut content_clicked = false;
                    let id_base = ui.next_auto_id();
                    pivot(ui, &mut selected, &items, |ui, sel| {
                        content_idx = Some(sel);
                        // 全宽钮（三锚承载——节点 rect == 内容面板 inner rect
                        // 水平全域 + 顶部）
                        ui.add_sized(
                            vec2(ui.available_width(), 24.0),
                            egui::Button::new("内容页占位钮"),
                        );
                        // 窄探针钮 20×20（allocate_exact_size + 手挂 Button
                        // role——rect 精确可控，避开 egui Button 最小交互尺寸
                        // 的居中溢出不可控几何）：兜底案下 rect 随内容平移，
                        // 命中随动语义的直接载体
                        let (_, probe) =
                            ui.allocate_exact_size(vec2(20.0, 20.0), egui::Sense::click());
                        probe.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::accesskit::Role::Button,
                                true,
                                "X".to_owned(),
                            )
                        });
                        if probe.clicked() {
                            content_clicked = true;
                        }
                    });
                    state.anchor = ui
                        .ctx()
                        .memory(|mem| mem.data.get_temp::<(i8, f64)>(id_base.with(SEL_ANIM_SALT)));
                    state.frame_time = ui.ctx().input(|i| i.time);
                    state.selected = selected;
                    state.content_idx = content_idx;
                    state.content_clicked = state.content_clicked || content_clicked;
                });
            },
            PivotState::default(),
        )
}

/// M-2 三锚（settled 首帧直拍）：内容面板左缘 == 标题条左缘 + 12.0、
/// 顶 == 标题条底（贴接无缝）、右缘 == 可用右缘 − 12.0。
#[test]
fn content_panel_layout_anchors() {
    let mut harness = build_probe(0.25);
    harness.run();
    let list = harness
        .query_all_by_role(Role::List)
        .next()
        .expect("标题条容器节点")
        .rect();
    let btn = harness
        .get_by_role_and_label(Role::Button, "内容页占位钮")
        .rect();
    assert!(
        (btn.left() - list.left() - PIVOT_ITEM_PADDING_HORIZONTAL).abs() <= 1.0,
        "内容面板左缘 == 标题条左缘 + 12：btn.left={} list.left={}",
        btn.left(),
        list.left()
    );
    assert!(
        (btn.top() - list.bottom()).abs() <= 1.0,
        "内容面板顶 == 标题条底（贴接无缝）：btn.top={} list.bottom={}",
        btn.top(),
        list.bottom()
    );
    assert!(
        (list.right() - btn.right() - PIVOT_ITEM_PADDING_HORIZONTAL).abs() <= 1.0,
        "内容面板右缘 == 可用右缘 − 12：btn.right={} list.right={}",
        btn.right(),
        list.right()
    );
}

/// 核实项 1（兜底案定案）命中随内容移动：child rect 平移通道下 a11y rect
/// 即偏移后布局 rect——三段合证「命中随内容移动」：①动画中探针钮 rect 水
/// 平偏移 ∈ (0, 20]（内容确实在动）；②动画中点击偏移后的钮中心 → 回调
/// （命中跟随移动后的内容——官方 RenderTransform 命中随动语义对位）；
/// ③settled rect 回原位 + 点击命中（防「钮根本不可点」假绿）。
#[test]
fn hit_test_follows_content_shift() {
    let mut harness = build_probe(0.02);
    harness.run();
    let settled_left = harness
        .get_by_role_and_label(Role::Button, "X")
        .rect()
        .left();
    harness.get_by_role_and_label(Role::ListItem, PIV2).click();
    harness.step(); // 起锚帧（t=0 → offset=+20）
    harness.step(); // +0.02s → t≈0.026 → offset ≈ 19（spline 前段陡）
    assert!(
        harness.state().anchor.is_some(),
        "动画在场前提（fail-fast——锚缺席时命中语义断言无效）"
    );
    let shifted = harness.get_by_role_and_label(Role::Button, "X").rect();
    let dx = shifted.left() - settled_left;
    assert!(
        dx > 0.0 && dx <= PIVOT_FLY_IN_DISTANCE,
        "动画中内容 rect 水平偏移 ∈ (0, 20]（兜底案平移——布局随动画移动）：dx={dx}"
    );
    harness.get_by_role_and_label(Role::Button, "X").click();
    harness.step();
    assert!(
        harness.state().content_clicked,
        "动画中点击偏移后钮中心 → 命中随内容移动（兜底案闭包跑在偏移 rect 上）"
    );
    for _ in 0..40 {
        harness.step(); // 0.8s > 767ms 收敛
    }
    assert!(harness.state().anchor.is_none(), "settled");
    let back = harness.get_by_role_and_label(Role::Button, "X").rect();
    assert!(
        (back.left() - settled_left).abs() <= 1.0,
        "settled rect 回原位（offset 归零）"
    );
    harness.state_mut().content_clicked = false; // M-1：清粘滞旗标——settled 断言独立判别（动画中误命中不借绿）
    harness.get_by_role_and_label(Role::Button, "X").click();
    harness.step();
    assert!(
        harness.state().content_clicked,
        "settled 点击命中（对照防假绿）"
    );
}

// ---------------------------------------------------------------------------
// 容器级 disabled 弱化穿透（s3-r1 I-2——乘法语义防回归；像素断言持
// RENDER_LOCK 家规）
// ---------------------------------------------------------------------------

/// I-2 专用构造：内容 = 纯色块（弱化像素对照载体——色值精确可断），
/// `container_disabled = true` 时 `ui.disable()` 包 pivot（容器级 disabled
/// ——父 painter multiply_opacity(disabled_alpha 0.5)，内容区 painter 经
/// 继承应落「0.5 × 淡入因子」）。
fn build_pixel_probe(container_disabled: bool) -> egui_kittest::Harness<'static, PivotState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(480.0, 320.0))
        .with_theme(Theme::Dark)
        .with_step_dt(0.25)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut PivotState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    if container_disabled {
                        ui.disable();
                    }
                    let items = fixture_items();
                    let mut selected = state.selected;
                    pivot(ui, &mut selected, &items, |ui, _sel| {
                        let (block_rect, _) =
                            ui.allocate_exact_size(vec2(40.0, 20.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            block_rect,
                            0.0,
                            Color32::from_rgb(0xFF, 0x11, 0x22),
                        );
                    });
                    state.selected = selected;
                });
            },
            PivotState::default(),
        )
}

/// I-2 容器级 disabled 弱化穿透内容区（乘法语义防回归）：内容区弱化因子
/// 须为「继承 disabled_alpha 0.5 × 淡入因子」（`multiply_opacity`）——
/// 赋值语义（`set_opacity`）会每帧覆盖继承因子，内容区不弱化而标题条
/// 弱化——同屏不一致。载体 = 内容区纯色块像素对照（disabled 态色值须
/// 严格暗于 enabled 基准）。
#[test]
fn container_disabled_fades_content() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);

    // enabled 基准帧
    let mut harness = build_pixel_probe(false);
    harness.run();
    let list_en = harness
        .query_all_by_role(Role::List)
        .next()
        .expect("标题条容器节点")
        .rect();
    let img_en = harness.render().expect("enabled 基准帧渲染");

    // 容器 disabled 帧
    let mut harness = build_pixel_probe(true);
    harness.run();
    assert!(
        ({
            let d = harness
                .query_all_by_role(Role::List)
                .next()
                .expect("标题条容器节点")
                .rect();
            d.left() - list_en.left()
        })
        .abs()
            <= 1.0,
        "disabled 态布局不漂移（采样点对位前提）"
    );
    let img_dis = harness.render().expect("disabled 帧渲染");

    // 色块中心采样（色块 = 内容面板顶流式首行：左 = 条左 + 12、顶 = 条底；
    // 中心点留 1px 物理取整容差余量——40×20 块内部安全）
    let (cx, cy) = (
        (list_en.left() + PIVOT_ITEM_PADDING_HORIZONTAL + 20.0) as u32,
        (list_en.bottom() + 10.0) as u32,
    );

    let a = img_en.get_pixel(cx, cy);
    let b = img_dis.get_pixel(cx, cy);
    assert_eq!(
        [a[0], a[1], a[2]],
        [0xFF, 0x11, 0x22],
        "enabled 基准：色块原色在档（采样点对位自检）"
    );
    assert!(
        b[0] < a[0],
        "容器 disabled 下内容区弱化穿透（乘法语义）：disabled R={} 须暗于 enabled R={}",
        b[0],
        a[0]
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #10——dark 10 + light 3，`snapshot_pivot_*` 函数
// 与行为断言同文件承载；命名 pivot-{theme}-{state}；夹具 = fixture_items()
// 钉定集 + 每段内容页短文本；动画态全部 settled 直拍——构造直拍/单 run
// 前景瞬时档，中态不拍——40-acceptance「测试时序规范」；多快照
// RENDER_LOCK 串行家规）
// ---------------------------------------------------------------------------

/// 快照内容页文本（每段内容页短文本——夹具钉定口径：侧距 12 判据前提、
/// content-pipe 特写载体）
const SNAP_PAGES: [&str; 3] = [
    "第一段内容页短文本",
    "第二段内容页短文本",
    "第三段内容页短文本",
];

/// 快照标准窗（与行为断言 build_full 同尺寸——夹具同源）
const SNAP_SIZE: Vec2 = Vec2::new(480.0, 320.0);

/// disabled 快照集（40-acceptance 时序规范钉定口径：「enabled=false
/// （第二项）」）
fn disabled_second_items() -> Vec<PivotItem> {
    vec![
        PivotItem::new(PIV1),
        PivotItem::new(PIV2).enabled(false),
        PivotItem::new(PIV3),
    ]
}

/// 快照专用 helper（40-acceptance「测试时序规范」直拍口径）：窗口尺寸
/// 参数化（content-pipe 特写 = 窄窗构造——同构造裁掉内容面板下方空白）；
/// 内容页按段短文本；无状态袋（快照无断言读数需求）。
fn build_snap(
    theme: Theme,
    selected: usize,
    items: Vec<PivotItem>,
    size: Vec2,
) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(size)
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui(move |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                let mut sel = selected;
                pivot(ui, &mut sel, &items, |ui, idx| {
                    ui.label(SNAP_PAGES[idx.min(SNAP_PAGES.len() - 1)]);
                });
            });
        })
}

/// hover 规程：hover_at 标题中心 → run 一帧（前景档瞬时变——单 run 直拍
/// 确定性前提，40-acceptance 时序规范）→ 合成光标不入图（segmented 先例）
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
/// （前景档瞬时变——无动画通道，单 run 直拍；按下不 release 不换选）→
/// 合成光标不入图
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

/// #10 dark rest-selected：构造 `selected=0` 直拍（首帧直落裁定——无动画
/// 无迁移；下划线判选中 + 未选中灰化 60% + 24px 大字载体，视觉验收点
/// 1/5/6/7 载体）
#[test]
fn snapshot_pivot_dark_rest_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, 0, fixture_items(), SNAP_SIZE);
    harness.run();
    harness.snapshot("pivot-dark-rest-selected");
}

/// #10 dark hover-unselected：hover 第二项（未选中变亮档 80% 无底块——
/// 视觉验收点 3 载体：hover-unselected 前景变亮、背景全透明直译）
#[test]
fn snapshot_pivot_dark_hover_unselected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, 0, fixture_items(), SNAP_SIZE);
    harness.run();
    snap_hover(&mut harness, PIV2);
    harness.snapshot("pivot-dark-hover-unselected");
}

/// #10 dark pressed-unselected：按下不释放第二项（pressed 与 hover 同档
/// ——官方同资源直译，视觉验收点 3 同源）
#[test]
fn snapshot_pivot_dark_pressed_unselected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, 0, fixture_items(), SNAP_SIZE);
    harness.run();
    snap_press(&mut harness, PIV2);
    harness.snapshot("pivot-dark-pressed-unselected");
}

/// #10 dark selected-hover：hover 已选项（前景变暗档——官方 selected hover
/// 同槽直译；**变暗是官方形态非 bug**，视觉验收点 2 载体）
#[test]
fn snapshot_pivot_dark_selected_hover() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, 0, fixture_items(), SNAP_SIZE);
    harness.run();
    snap_hover(&mut harness, PIV1);
    harness.snapshot("pivot-dark-selected-hover");
}

/// #10 dark selected-pressed：按下不释放已选项（变暗档同源直译）
#[test]
fn snapshot_pivot_dark_selected_pressed() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, 0, fixture_items(), SNAP_SIZE);
    harness.run();
    snap_press(&mut harness, PIV1);
    harness.snapshot("pivot-dark-selected-pressed");
}

/// #10 dark disabled：第二项 `enabled=false` + `selected=0` 直拍（整项
/// text_muted 灰化无 hover 响应——Disabled 态载体）
#[test]
fn snapshot_pivot_dark_disabled() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, 0, disabled_second_items(), SNAP_SIZE);
    harness.run();
    harness.snapshot("pivot-dark-disabled");
}

/// #10 dark disabled-selected：第二项 `enabled=false` + `selected=1` 直拍
/// （r1-R1-8 补档——选中落 disabled 项的 settled 形态：无下划线 + text_muted
/// ，选中事实由 a11y 通道保持，视觉 disabled 档）
#[test]
fn snapshot_pivot_dark_disabled_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, 1, disabled_second_items(), SNAP_SIZE);
    harness.run();
    harness.snapshot("pivot-dark-disabled-selected");
}

/// #10 dark focus：第一项 `.focus()` 直连 → run 一帧（焦点锁次帧生效——
/// 行为断言同规程）→ 快照（指针不入场，焦点环独占图）
#[test]
fn snapshot_pivot_dark_focus() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, 0, fixture_items(), SNAP_SIZE);
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, PIV1).focus();
    harness.run();
    harness.snapshot("pivot-dark-focus");
}

/// #10 dark second-selected：构造 `selected=1` 直拍（换选 settled 终态——
/// 下划线落第二项；动画态拍 settled 终态的裁定载体）
#[test]
fn snapshot_pivot_dark_second_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Dark, 1, fixture_items(), SNAP_SIZE);
    harness.run();
    harness.snapshot("pivot-dark-second-selected");
}

/// #10 dark content-pipe：构造 `selected=0` 直拍 + 内容页文本（与
/// rest-selected 同构造、**窄窗特写**——裁掉内容面板下方空白，内容面板
/// 12px 侧距在场判据载体，视觉验收点 4）
#[test]
fn snapshot_pivot_dark_content_pipe() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    // 特写窗 320×150：标题条三项自然宽 ≈264 + CentralPanel margin 32 留
    // 余；高 150 只留标题条 48 + 内容页首行——侧距特写无下方空白干扰
    let mut harness = build_snap(Theme::Dark, 0, fixture_items(), Vec2::new(320.0, 150.0));
    harness.run();
    harness.snapshot("pivot-dark-content-pipe");
}

/// #10 light rest-selected：dark rest-selected 同构造主题参数化（light
/// 灰化方向随主题翻转——视觉验收点 8 载体）
#[test]
fn snapshot_pivot_light_rest_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Light, 0, fixture_items(), SNAP_SIZE);
    harness.run();
    harness.snapshot("pivot-light-rest-selected");
}

/// #10 light hover-unselected：dark hover-unselected 同构造主题参数化
/// （light 变亮方向直译——AltBaseMediumHigh 深灰档）
#[test]
fn snapshot_pivot_light_hover_unselected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Light, 0, fixture_items(), SNAP_SIZE);
    harness.run();
    snap_hover(&mut harness, PIV2);
    harness.snapshot("pivot-light-hover-unselected");
}

/// #10 light selected-hover：dark selected-hover 同构造主题参数化（light
/// 变暗档 0x333333 直译）
#[test]
fn snapshot_pivot_light_selected_hover() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snap(Theme::Light, 0, fixture_items(), SNAP_SIZE);
    harness.run();
    snap_hover(&mut harness, PIV1);
    harness.snapshot("pivot-light-selected-hover");
}
