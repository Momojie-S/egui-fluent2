//! segmented 行为断言 + 规格值断言 + 快照矩阵（迭代规格
//! `.temp/changes/2026-11-21-segmented-widget/`）。
//!
//! 断言面（40-acceptance T1-T3 归属：#1 十九常量 / #2 palette 消费面锁 /
//! #3 选择行为 / #4 键盘 / #6 项宽两模式 / #8 语义面（None 写回下帧生效）/
//! #9 a11y / #10 slide 档）。
//!
//! pill/hover 块几何探针（#5/#7）与 slide settled 面（#10）= 模块内绘制
//! 辅助函数 + src 模块内单元测试（50-plan 核实项 1 定案——手绘元素无
//! a11y 节点，集成测试够不到 pub(crate)；值前置断言住
//! `src/widgets/segmented.rs` 单元测试）。
//!
//! 快照矩阵 16 张（#11——dark 13 + light 3，`snapshot_seg_*` 函数与本
//! 文件断言同文件承载——50-plan §0.4）。确定性来源与 tab_view.rs 相同
//! （内置字体 / allow_missing_glyphs / with_context_setup / 钉死主题；
//! 替换形口径——内置字体链无 CJK 与图标字形，读图层知晓）。
//!
//! 测试时序规范：click() 只入队，run 后状态才翻；focus() 后先 run 一帧
//! （焦点锁 set_focus_lock_filter 次帧生效——tab_view 教训）。快照构造
//! 时序（40-acceptance r2-R2-5/R2-6/R2-7）：rest/none/second/disabled/
//! button 直拍；hover 单 run 直拍（块色瞬时申报——R2-7 确定性前提）；
//! pressed/selected-hover 按下/悬停后 run 至收敛——kittest 默认
//! step_dt 0.25s 覆盖全部动画时长（167/187ms），锚帧后单 step 即
//! settled；slide = 换选后 run + step 收敛直拍。多快照 RENDER_LOCK 串行
//! 家规（wgpu 头less 设备并行创建驱动级崩溃——setting_expander/tab_view
//! 同款）。WidgetInfo selected 断言通道 = `accesskit_node().toggled()`
//! （egui 落 Toggled 非 Selected——框架 gap，tab_view 同口径）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui::{Color32, Key, Margin, Theme, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};

use egui_fluent2::{
    ACCENT_HOVER_OPACITY, ACCENT_PRESSED_OPACITY, DARK, LIGHT, Segmented, SegmentedItem,
    SegmentedStyle, mix_colors,
};

/// 夹具钉定（40-acceptance r2-R2-5）：三项不等长标签（短/中/长，长度差
/// 可辨——I1 恒等宽锚的必要前提）+ 至少一项带图标（替换形判据前提）。
const SEG1: &str = "日";
const SEG2: &str = "周视图";
const SEG3: &str = "月视图长标签";

/// 键盘/夹具三项全 enabled（行为断言载体——disabled 跳过归专用集）
fn fixture_items() -> Vec<SegmentedItem> {
    vec![
        SegmentedItem::new(SEG1).icon(egui_fluent2::icon::PAGE),
        SegmentedItem::new(SEG2),
        SegmentedItem::new(SEG3),
    ]
}

/// disabled 中项集（←/→ 跳过 disabled 断言载体——r2-R2-3）
fn disabled_middle_items() -> Vec<SegmentedItem> {
    vec![
        SegmentedItem::new("甲"),
        SegmentedItem::new("乙").enabled(false),
        SegmentedItem::new("丙"),
    ]
}

/// helper 状态袋（selected 调用方持——官方 SelectedIndex DP 直译；
/// deselect = 调用方写回 None 的路径旗标——#8 瞬隐语义面载体；
/// shrink = 项集收缩旗标——I-s4-1 防越界断言载体，仅专用构造消费）
#[derive(Default)]
struct SegState {
    selected: Option<usize>,
    deselect: bool,
    shrink: bool,
}

/// 全参数化 helper（T3 起滑动指示入参——40-acceptance 断言与快照共用
/// 夹具口径）
#[allow(clippy::too_many_arguments)]
fn build_full(
    theme: Theme,
    selected: Option<usize>,
    items: Vec<SegmentedItem>,
    style: SegmentedStyle,
    equal_width: bool,
    slide_indicator: bool,
) -> egui_kittest::Harness<'static, SegState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(480.0, 320.0))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut SegState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let mut selected = if state.deselect { None } else { state.selected };
                    Segmented::new(items.clone())
                        .style(style)
                        .equal_width(equal_width)
                        .slide_indicator(slide_indicator)
                        .show(ui, &mut selected);
                    state.selected = selected;
                });
            },
            SegState {
                selected,
                deselect: false,
                shrink: false,
            },
        )
}

fn build_with(
    theme: Theme,
    selected: Option<usize>,
    items: Vec<SegmentedItem>,
) -> egui_kittest::Harness<'static, SegState> {
    build_full(
        theme,
        selected,
        items,
        SegmentedStyle::Default,
        false,
        false,
    )
}

fn build() -> egui_kittest::Harness<'static, SegState> {
    build_with(Theme::Dark, None, fixture_items())
}

fn build_selected(selected: Option<usize>) -> egui_kittest::Harness<'static, SegState> {
    build_with(Theme::Dark, selected, fixture_items())
}

/// Default 档 `.equal_width(true)`（Stretch 直译断言载体）
fn build_eq() -> egui_kittest::Harness<'static, SegState> {
    build_full(
        Theme::Dark,
        None,
        fixture_items(),
        SegmentedStyle::Default,
        true,
        false,
    )
}

/// Button 档（filled accent 按钮组断言载体——ragged 自然宽）
fn build_button() -> egui_kittest::Harness<'static, SegState> {
    build_full(
        Theme::Dark,
        None,
        fixture_items(),
        SegmentedStyle::Button,
        false,
        false,
    )
}

/// slide 档动态项集构造（I-s4-1 防越界断言载体——闭包按帧读 shrink 旗标
/// 换夹具：三项 ↔ 一项，模拟调用方跨帧收缩项集）
fn build_slide_shrink() -> egui_kittest::Harness<'static, SegState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(480.0, 320.0))
        .with_theme(Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut SegState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let items = if state.shrink {
                        vec![SegmentedItem::new("独项")]
                    } else {
                        fixture_items()
                    };
                    let mut selected = state.selected;
                    Segmented::new(items)
                        .slide_indicator(true)
                        .show(ui, &mut selected);
                    state.selected = selected;
                });
            },
            SegState {
                selected: Some(2),
                ..Default::default()
            },
        )
}

// ---------------------------------------------------------------------------
// 规格值断言（40-acceptance #1/#2；值前置代码块照 50-plan T1 块逐字）
// ---------------------------------------------------------------------------

/// #1 十九常量值前置（50-plan T1 代码块逐字——40-acceptance #1 单一真源）。
#[test]
fn nineteen_constants_match_spec() {
    use egui_fluent2::{
        SEGMENTED_BUTTON_ITEM_SPACING, SEGMENTED_DISABLED_OPACITY, SEGMENTED_HOVER_MARGIN_EDGE,
        SEGMENTED_HOVER_MARGIN_INNER, SEGMENTED_HOVER_MARGIN_V, SEGMENTED_ITEM_CONTENT_MARGIN,
        SEGMENTED_ITEM_ICON_MARGIN, SEGMENTED_ITEM_ICON_SIZE, SEGMENTED_ITEM_PADDING,
        SEGMENTED_ITEM_SPACING, SEGMENTED_PILL_CORNER, SEGMENTED_PILL_HEIGHT,
        SEGMENTED_PILL_SCALE_ANIM_SECS, SEGMENTED_PILL_WIDTH_PRESSED, SEGMENTED_PILL_WIDTH_REST,
        SEGMENTED_PILL_WIDTH_SELECTED, SEGMENTED_PRESSED_SCALE, SEGMENTED_SLIDE_ANIM_SECS,
        SEGMENTED_SLIDE_BLOCK_CORNER,
    };
    assert_eq!(SEGMENTED_ITEM_SPACING, 1.0);
    assert_eq!(SEGMENTED_BUTTON_ITEM_SPACING, 2.0);
    assert_eq!(SEGMENTED_ITEM_PADDING, 11.0);
    assert_eq!(
        SEGMENTED_ITEM_CONTENT_MARGIN,
        Margin {
            left: 0,
            right: 0,
            top: 5,
            bottom: 6
        }
    );
    assert_eq!(SEGMENTED_ITEM_ICON_MARGIN, Margin::symmetric(0, 7));
    assert_eq!(SEGMENTED_ITEM_ICON_SIZE, 16.0);
    assert_eq!(SEGMENTED_HOVER_MARGIN_EDGE, 3.0);
    assert_eq!(SEGMENTED_HOVER_MARGIN_INNER, 1.0);
    assert_eq!(SEGMENTED_HOVER_MARGIN_V, 3.0);
    assert_eq!(SEGMENTED_PILL_WIDTH_REST, 4.0);
    assert_eq!(SEGMENTED_PILL_WIDTH_SELECTED, 16.0);
    assert_eq!(SEGMENTED_PILL_WIDTH_PRESSED, 8.0);
    assert_eq!(SEGMENTED_PILL_HEIGHT, 3.0);
    assert_eq!(SEGMENTED_PILL_CORNER, 1.5);
    assert_eq!(SEGMENTED_PRESSED_SCALE, 0.96);
    assert_eq!(SEGMENTED_PILL_SCALE_ANIM_SECS, 0.167);
    assert_eq!(SEGMENTED_DISABLED_OPACITY, 0.55);
    assert_eq!(SEGMENTED_SLIDE_ANIM_SECS, 0.187);
    assert_eq!(SEGMENTED_SLIDE_BLOCK_CORNER, 5.0);
}

/// #2 palette 四槽双值（消费面复述——T0 tests/palette.rs 已钉数值面，本处
/// 锁消费面取用与同值关系）+ pill accent 交互档消费面锁（现役公式直取——
/// ACCENT_HOVER/PRESSED_OPACITY 单源）。
///
/// dark hover/selected 同值关系显式锁 = s1-r1 评审 Minor 注记落实（勘误 4
/// ——官方 ControlFillDefault 与 SubtleSecondary dark 底值同为白 α15）。
#[test]
fn palette_four_slots_consumed() {
    assert_eq!(DARK.segmented_bg, Color32::from_rgb(0x1A, 0x1C, 0x1F));
    assert_eq!(LIGHT.segmented_bg, Color32::from_rgb(0xF9, 0xF9, 0xF9));
    assert_eq!(
        DARK.segmented_item_hover_bg, DARK.segmented_item_selected_bg,
        "dark 同值恰合——勘误 4（s1-r1 评审注记：消费面显式锁同值关系）"
    );
    assert_eq!(
        LIGHT.segmented_item_selected_bg,
        Color32::from_rgb(0xFD, 0xFD, 0xFD)
    );
    // pill accent 交互档消费面锁（现役公式直取——单源 ACCENT_*_OPACITY）
    assert_eq!(
        mix_colors(DARK.panel_bg, DARK.accent, ACCENT_HOVER_OPACITY),
        Color32::from_rgb(0x02, 0x6F, 0xC2)
    );
    assert_eq!(
        mix_colors(LIGHT.panel_bg, LIGHT.accent, ACCENT_HOVER_OPACITY),
        Color32::from_rgb(0x19, 0x6F, 0xBF)
    );
    assert_eq!(
        mix_colors(DARK.panel_bg, DARK.accent, ACCENT_PRESSED_OPACITY),
        Color32::from_rgb(0x05, 0x66, 0xB0)
    );
    assert_eq!(
        mix_colors(LIGHT.panel_bg, LIGHT.accent, ACCENT_PRESSED_OPACITY),
        Color32::from_rgb(0x33, 0x7F, 0xC6)
    );
}

// ---------------------------------------------------------------------------
// 行为断言——选择语义（40-acceptance #3）
// ---------------------------------------------------------------------------

/// #3 点击第二项 → *selected == Some(1)；点已选项 → 不变（官方 Single 不
/// 取消）；初始 None → run → 全项 rest（toggled 全 False）、*selected 仍
/// None（官方初始态直译——C1 锚）。
#[test]
fn select_by_click_and_single_no_cancel() {
    let mut harness = build();
    harness.run();
    assert_eq!(harness.state().selected, None, "初始 None（官方初始态）");
    for seg in [SEG1, SEG2, SEG3] {
        assert_eq!(
            harness
                .get_by_role_and_label(Role::ListItem, seg)
                .accesskit_node()
                .toggled(),
            Some(egui::accesskit::Toggled::False),
            "初始 None → 全项 rest（{seg} toggled=False）"
        );
    }

    harness.get_by_role_and_label(Role::ListItem, SEG2).click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(1),
        "点击第二项 → Some(1)（下标 0 起）"
    );

    // 点已选：Some(0) 构造 → 点第一项 → 仍 Some(0)（Single 不取消）
    let mut harness = build_selected(Some(0));
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, SEG1).click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(0),
        "点已选项写同值不取消（官方 ListViewBase Single 语义）"
    );
}

/// #3 越界 clamp：Some(99) → run → 状态袋读回 Some(len-1)（保「Some⇒有效」
/// ——egui 化裁定申报，TabView 家族先例；非官方直译）。
#[test]
fn clamp_out_of_range() {
    let mut harness = build_selected(Some(99));
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(2),
        "Some(99) 每帧 clamp 到 len-1=2"
    );
}

/// #3 空项集：不 panic、`*selected` 不动（Some(5) 保持）、无 ListItem 节点
/// 渲染（SG-10 不渲染不写）。
#[test]
fn empty_items_inert() {
    let mut harness = build_with(Theme::Dark, Some(5), Vec::new());
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(5),
        "空集不动 *selected（调用方状态保留）"
    );
    assert_eq!(
        harness.query_all_by_role(Role::ListItem).count(),
        0,
        "空集无 ListItem 节点（不渲染）"
    );
    assert_eq!(
        harness.query_all_by_role(Role::List).count(),
        0,
        "空集连容器节点也不渲染（SG-10）"
    );
}

// ---------------------------------------------------------------------------
// 行为断言——键盘（40-acceptance #4）
// ---------------------------------------------------------------------------

/// #4 无聚焦项时方向键 no-op（官方 MoveFocus null 直译——M4）：焦点不动、
/// selected 不变。
#[test]
fn keyboard_no_focus_noop() {
    let mut harness = build();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(
        harness
            .query_all_by_role(Role::ListItem)
            .filter(|n| n.is_focused())
            .count(),
        0,
        "无聚焦项 ArrowRight → 无项获焦（no-op）"
    );
    assert_eq!(harness.state().selected, None, "方向键不写选中");
}

/// #4 第二项 focus() → run 一帧（filter 次帧生效）→ ArrowRight → 第三项
/// focused 且 *selected 不变（SingleSelectionFollowsFocus=False 直译）。
#[test]
fn keyboard_arrow_moves_focus_without_select() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, SEG2).focus();
    harness.run(); // 聚焦落定（焦点锁次帧生效——tab_view 教训）
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, SEG3)
            .is_focused(),
        "ArrowRight 移焦到右邻"
    );
    assert_eq!(
        harness.state().selected,
        None,
        "移焦不改选中（SingleSelectionFollowsFocus=False）"
    );
}

/// #4 Space 确认选中焦点项（egui 合成点击白得）：焦点在第三项 → Space →
/// *selected == Some(2)。
#[test]
fn keyboard_space_selects_focused() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, SEG2).focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(2),
        "Space 确认焦点项选中（合成点击白得）"
    );
}

/// #4 不回绕（官方 Math.Clamp 到端停直译）：末项 ArrowRight 焦点不动；
/// 首项 ArrowLeft 焦点不动。
#[test]
fn keyboard_no_wrap_at_ends() {
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, SEG3).focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, SEG3)
            .is_focused(),
        "末项 ArrowRight 到端停（不回绕）"
    );

    harness.get_by_role_and_label(Role::ListItem, SEG1).focus();
    harness.run();
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, SEG1)
            .is_focused(),
        "首项 ArrowLeft 到端停（不回绕）"
    );
}

/// #4 方向键跳过 disabled 找下一 enabled 项（egui 化裁定申报——r2-R2-3；
/// 官方只试相邻不跳越，本库沿 egui 焦点链跳过）。
#[test]
fn keyboard_skips_disabled() {
    let mut harness = build_with(Theme::Dark, None, disabled_middle_items());
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, "甲").focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, "丙")
            .is_focused(),
        "ArrowRight 跳过 disabled 中项聚焦丙"
    );
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, "甲")
            .is_focused(),
        "ArrowLeft 反向同构跳过 disabled"
    );
}

// ---------------------------------------------------------------------------
// 行为断言——布局 / 动效语义面 / a11y（40-acceptance #6 前半 / #8 / #9）
// ---------------------------------------------------------------------------

/// #6 前半（Default 档默认路径——T1 范围）：不等长标签下各项 rect 宽相等
/// （恒等宽块——官方 EqualPanel 非 Stretch 直译 I1）且容器宽 ≈ max×n +
/// 间隙×(n−1)（载体 = a11y 节点 rect——物理像素取整，1px/2px 容差，
/// tab_view 先例口径）。
#[test]
fn default_mode_equal_width() {
    let mut harness = build();
    harness.run();
    let w1 = harness
        .get_by_role_and_label(Role::ListItem, SEG1)
        .rect()
        .width();
    let w2 = harness
        .get_by_role_and_label(Role::ListItem, SEG2)
        .rect()
        .width();
    let w3 = harness
        .get_by_role_and_label(Role::ListItem, SEG3)
        .rect()
        .width();
    assert!((w1 - w2).abs() <= 1.0, "恒等宽：{SEG1}/{SEG2} {w1} vs {w2}");
    assert!((w2 - w3).abs() <= 1.0, "恒等宽：{SEG2}/{SEG3} {w2} vs {w3}");
    let container_w = harness.get_by_role(Role::List).rect().width();
    let want = w1 * 3.0 + 2.0; // 间隙 1 × (3−1)
    assert!(
        (container_w - want).abs() <= 2.0,
        "容器宽 == max×n + gap×(n−1)：{container_w} vs {want}"
    );
}

/// #8 语义面：调用方写回 None → 下帧全项 rest（toggled 全 False——pill
/// 瞬隐的 a11y 观测面；pill 消失视觉归 T4 none-selected 快照读图）。
#[test]
fn none_writeback_takes_effect_next_frame() {
    let mut harness = build_selected(Some(1));
    harness.run();
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListItem, SEG2)
            .accesskit_node()
            .toggled(),
        Some(egui::accesskit::Toggled::True),
        "构造 Some(1) → 第二项选中"
    );
    harness.state_mut().deselect = true;
    harness.run();
    assert_eq!(harness.state().selected, None, "写回 None 下帧生效");
    for seg in [SEG1, SEG2, SEG3] {
        assert_eq!(
            harness
                .get_by_role_and_label(Role::ListItem, seg)
                .accesskit_node()
                .toggled(),
            Some(egui::accesskit::Toggled::False),
            "None 写回 → {seg} 回 rest（pill 瞬隐语义面）"
        );
    }
}

/// #9 a11y：容器 Role::List、项 Role::ListItem + label、选中项 selected
/// 通道（Toggled——框架 gap 口径）、disabled 项 enabled=false 四点在档。
#[test]
fn a11y_roles() {
    let mut harness = build_with(
        Theme::Dark,
        Some(0),
        vec![
            SegmentedItem::new(SEG1).icon(egui_fluent2::icon::PAGE),
            SegmentedItem::new(SEG2).enabled(false),
            SegmentedItem::new(SEG3),
        ],
    );
    harness.run();
    // 容器 Role::List 在档
    harness.get_by_role(Role::List);
    // 项 ListItem + label + toggled 通道（selected 落 Toggled——框架 gap）
    let first = harness.get_by_role_and_label(Role::ListItem, SEG1);
    assert_eq!(
        first.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True),
        "选中项 selected 通道（Toggled）"
    );
    assert!(
        !first.accesskit_node().is_disabled(),
        "enabled 项 enabled=true 透传"
    );
    assert!(
        harness
            .get_by_role_and_label(Role::ListItem, SEG2)
            .accesskit_node()
            .is_disabled(),
        "disabled 项 enabled=false 透传（is_disabled 通道——tab_view 同口径）"
    );
}

// ---------------------------------------------------------------------------
// 行为断言——T2：项宽两模式 + Button 档（40-acceptance #6 后半 / #7 前半）
// ---------------------------------------------------------------------------

/// #6 后半（Default 档 `.equal_width(true)`——官方 EqualPanel Stretch 直译）：
/// 容器 rect 宽 == available_width（kittest 窗 480 − 16×2 = 448；16/边 =
/// **两层复合**——kittest harness 包装 Frame `outer_margin(8)`（egui_
/// kittest 0.38 app_kind.rs L71）+ egui `Frame::central_panel`
/// `inner_margin(8)`（egui 0.38 frame.rs L190；CentralPanel 单层默认 8/边
/// ——s3-r1 N-s3-1 归因勘正）。两 margin 均为各库 0.38 硬编码，跨机器
/// 零漂；跨 egui/kittest 版本升级时红属环境哨兵性质，实现取
/// `ui.available_width()` 与断言同源同值）；各项 rect 宽相等（均分压缩
/// 形态——可用宽不足照分，核实项 4）。
#[test]
fn equal_width_mode_stretches_to_available() {
    let mut harness = build_eq();
    harness.run();
    let container_w = harness.get_by_role(Role::List).rect().width();
    assert!(
        (container_w - 448.0).abs() <= 1.0,
        "equal_width(true) 容器占满可用宽：{container_w} vs 448（480 − 16×2）"
    );
    let w1 = harness
        .get_by_role_and_label(Role::ListItem, SEG1)
        .rect()
        .width();
    let w2 = harness
        .get_by_role_and_label(Role::ListItem, SEG2)
        .rect()
        .width();
    let w3 = harness
        .get_by_role_and_label(Role::ListItem, SEG3)
        .rect()
        .width();
    assert!((w1 - w2).abs() <= 1.0, "Stretch 均分等宽：{w1} vs {w2}");
    assert!((w2 - w3).abs() <= 1.0, "Stretch 均分等宽：{w2} vs {w3}");
    // 项宽 = (容器宽 − 间隙×(n−1)) / n 相对式（1px 容差——物理取整）
    let want = (container_w - 2.0) / 3.0;
    assert!(
        (w1 - want).abs() <= 1.5,
        "项宽 == 可用宽均分：{w1} vs (容器宽 − 2)/3 = {want}"
    );
    // Default 档两种模式切换互斥：默认档（max 均分）容器宽远小于 Stretch
    // 档（同夹具 T1 断言 default_mode_equal_width 实证）——此处不再重测
}

/// #7 前半（Button 档——官方 ButtonSegmentedStyle）：项高 == 38.0（uniform
/// padding 11 四边——I3 锚，行高 16 环境钉算式 11+16+11；图标按 cell 16
/// 口径——Viewbox 16 直译）；各项各自然宽（ragged——官方 StackPanel 直译，
/// 短标签项宽 < 长标签项宽）；selected 写回路径复用同驱动（点击 →
/// Some(i)）；色档视觉归 T4 快照与读图层。
#[test]
fn button_mode_item_height_ragged_writeback() {
    let mut harness = build_button();
    harness.run();
    let h = harness
        .get_by_role_and_label(Role::ListItem, SEG1)
        .rect()
        .height();
    assert_eq!(
        h, 38.0,
        "Button 档项高 = 11 + 16 + 11（uniform padding 11 四边——I3 锚）"
    );
    // ragged：自然宽参差（StackPanel 直译——与 Default 档恒等宽相反）
    let w_short = harness
        .get_by_role_and_label(Role::ListItem, SEG1)
        .rect()
        .width();
    let w_long = harness
        .get_by_role_and_label(Role::ListItem, SEG3)
        .rect()
        .width();
    assert!(
        w_long > w_short,
        "Button 档各自然宽（ragged）：长标签 {w_long} > 短标签 {w_short}"
    );
    // 项间间隙 2（Button 档 ButtonItemSpacing——容器宽相对式旁证）
    let container_w = harness.get_by_role(Role::List).rect().width();
    let want = w_short
        + w_long
        + harness
            .get_by_role_and_label(Role::ListItem, SEG2)
            .rect()
            .width()
        + 2.0 * 2.0;
    assert!(
        (container_w - want).abs() <= 2.0,
        "Button 容器宽 == 项宽和 + 间隙 2×(n−1)：{container_w} vs {want}"
    );
    // selected 写回路径复用同驱动（点击 → Some(i)——Single 语义同款）
    harness.get_by_role_and_label(Role::ListItem, SEG2).click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(1),
        "Button 档点击写回 Some(1)（同驱动）"
    );
}

/// Button 档参数组合语义：`equal_width(true)` 在本档不生效（20-api doc
/// 申报——恒各自然宽），几何与缺省档完全一致（M5 同型组合语义钉死——
/// slide 组合归 T3 断言面）。
#[test]
fn button_mode_ignores_equal_width() {
    let mut base = build_button(); // N-s3-3：冗余 rebind 合并
    base.run();
    let mut combined = build_full(
        Theme::Dark,
        None,
        fixture_items(),
        SegmentedStyle::Button,
        true,
        false,
    );
    combined.run();
    let base_w = base.get_by_role(Role::List).rect().width();
    let combined_w = combined.get_by_role(Role::List).rect().width();
    assert!(
        (base_w - combined_w).abs() <= 1.0,
        "Button 档 equal_width 不生效：容器宽 {combined_w} == 缺省 {base_w}"
    );
    let base_h = base
        .get_by_role_and_label(Role::ListItem, SEG1)
        .rect()
        .height();
    let combined_h = combined
        .get_by_role_and_label(Role::ListItem, SEG1)
        .rect()
        .height();
    assert_eq!(base_h, combined_h, "项高不受 equal_width 影响");
}

// ---------------------------------------------------------------------------
// 行为断言——T3：slide opt-in 档（40-acceptance #10；非官方形态 qfw 直译）
// ---------------------------------------------------------------------------

/// #10 slide 档行为（opt-in——`.slide_indicator(true)` 仅 Default 档生效）：
/// ①构造 `Some(0)` 直拍 → 首次直落 settled（无旧位可滑——selected 读回 +
/// toggled 立即可读 + 多帧稳定）；②点击第二项 → run 至收敛 → `*selected ==
/// Some(1)`（写回同驱）、slide(true)/slide(false) a11y settled 面一致（④
/// 缺省零回归显式对读——T1 断言面全构造于缺省路径，全绿即结构性证）；
/// ③Button×slide 组合几何一致（M5——参数忽略，show_button early-ignore）。
/// pill/底块 settled 位（中心 == 项中心、底块框选中项）归探针单测
/// `slide_block_rect` + T4 快照读图（手绘元素无 a11y 节点——集成观测面
/// 结构性限制，与 T1 pill/hover 同理）。
#[test]
fn slide_mode_settled_and_combinations() {
    // ①② Default+slide：首次直落 + 换选写回 + 多帧收敛烟雾
    let mut harness = build_full(
        Theme::Dark,
        Some(0),
        fixture_items(),
        SegmentedStyle::Default,
        false,
        true,
    );
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(0),
        "构造 Some(0) 直拍 → 首次直落 settled（#10①）"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListItem, SEG1)
            .accesskit_node()
            .toggled(),
        Some(egui::accesskit::Toggled::True),
        "直落 settled a11y 面立即可读"
    );
    harness.get_by_role_and_label(Role::ListItem, SEG2).click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(1),
        "点击第二项写回 Some(1)（#10②写回同驱）"
    );
    for _ in 0..8 {
        harness.run(); // 平移 187ms 收敛推进烟雾（>187ms 多帧，无 panic 即稳）
    }
    assert_eq!(
        harness.state().selected,
        Some(1),
        "run 至收敛 settled 稳定（平移中间帧不断言——调参分级归快照/读图）"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListItem, SEG2)
            .accesskit_node()
            .toggled(),
        Some(egui::accesskit::Toggled::True),
        "settled toggled 面"
    );

    // ④ 缺省对读：slide(false) 构造同场景 a11y settled 面一致（零回归
    // 显式证——T1 断言面 = 缺省路径结构性证）
    let mut plain = build_selected(Some(0));
    plain.run();
    plain.get_by_role_and_label(Role::ListItem, SEG2).click();
    plain.run();
    assert_eq!(
        plain.state().selected,
        harness.state().selected,
        "slide(false) 缺省同场景写回一致（#10④）"
    );

    // ③ Button×slide 组合：几何与缺省 Button 完全一致（M5——无 pill 无
    // 滑动对象，参数忽略）
    let mut combined = build_full(
        Theme::Dark,
        None,
        fixture_items(),
        SegmentedStyle::Button,
        false,
        true,
    );
    combined.run();
    let mut base = build_button();
    base.run();
    let combined_w = combined.get_by_role(Role::List).rect().width();
    let base_w = base.get_by_role(Role::List).rect().width();
    assert!(
        (base_w - combined_w).abs() <= 1.0,
        "Button×slide 组合容器宽一致（#10③参数忽略）：{combined_w} vs {base_w}"
    );
    assert_eq!(
        combined
            .get_by_role_and_label(Role::ListItem, SEG1)
            .rect()
            .height(),
        base.get_by_role_and_label(Role::ListItem, SEG1)
            .rect()
            .height(),
        "Button×slide 组合项高一致（#10③）"
    );
    combined.get_by_role_and_label(Role::ListItem, SEG2).click();
    combined.run();
    assert_eq!(
        combined.state().selected,
        Some(1),
        "Button×slide 组合写回同驱（行为与 Button 缺省完全一致——#10③）"
    );
}

/// I-s4-1 防越界（s4-r1 修复纪律——先写失败测试复现 panic 再修）：slide
/// 档选中项指向被缩掉区间——三项 `Some(2)` 落定（prev = Some(2)）→ 调用
/// 方收缩至一项（clamp 后 cur = Some(0)、prev 陈旧 Some(2)）→ 滑动锚维护
/// 以陈旧 old 索引本帧 item_rects → 现实现 `item_rects[old]` 越界 panic；
/// 修复后 get 回退直落（旧项已不存在时其中心无据——不设锚走无锚直落
/// 通道，与首滑直落同语义）。
#[test]
fn slide_mode_stale_prev_shrink_no_panic() {
    let mut harness = build_slide_shrink();
    harness.run(); // 三项 Some(2) 直拍落定（帧末 prev = Some(2)）
    assert_eq!(
        harness.state().selected,
        Some(2),
        "收缩前 selected == Some(2)"
    );
    harness.state_mut().shrink = true;
    harness.run(); // 项集收缩帧：clamp cur = Some(0)、prev 陈旧 Some(2)
    assert_eq!(
        harness.state().selected,
        Some(0),
        "收缩后 clamp 到 len-1（Some⇒有效不变量）"
    );
    harness.run(); // 收缩后再 run 稳定（直落无 panic 无错位）
    assert_eq!(
        harness.state().selected,
        Some(0),
        "直落 settled 稳定（get 回退通道与首滑直落同语义）"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #11——dark 13 + light 3；命名 seg-{theme}-{state}
// ；夹具 = fixture_items() 钉定集；多快照 RENDER_LOCK 串行家规）
// ---------------------------------------------------------------------------

/// 快照渲染全局串行锁（wgpu 头less 设备并行创建驱动级崩溃——RDP 会话对
/// 并发 GPU 实例敏感；setting_expander/tab_view 家规）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// hover 规程：hover_at 项中心 → run 一帧（块色瞬时——R2-7 单 run 直拍
/// 确定性）→ 合成光标不入图
fn seg_hover(harness: &mut egui_kittest::Harness<'static, SegState>, label: &str) {
    let pos = harness
        .get_by_role_and_label(Role::ListItem, label)
        .rect()
        .center();
    harness.hover_at(pos);
    harness.run();
    harness.set_render_cursor(false);
}

/// pressed 规程：hover_at → drag_at 按下不释放（无对应 drop_at）→ run
/// （按下帧 t=0）→ step 推进收敛（默认 step_dt 0.25s > 0.167 全部动画
/// 时长——r2-R2-6 终态拍）→ 合成光标不入图
fn seg_press(harness: &mut egui_kittest::Harness<'static, SegState>, label: &str) {
    let pos = harness
        .get_by_role_and_label(Role::ListItem, label)
        .rect()
        .center();
    harness.hover_at(pos);
    harness.drag_at(pos);
    harness.run();
    harness.step();
    harness.set_render_cursor(false);
}

/// #11 dark rest-selected：构造 `Some(0)` 直拍（首帧边沿触发——pill 直落
/// 终态，视觉验收点 1/7/8 载体）
#[test]
fn snapshot_seg_dark_rest_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_selected(Some(0));
    harness.run();
    harness.snapshot("seg-dark-rest-selected");
}

/// #11 dark none-selected：构造 `None` 直拍（官方初始态——全项 rest，
/// 视觉验收点 2 载体；r2-R2-5 钉定防 rest 惯性误传）
#[test]
fn snapshot_seg_dark_none_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build();
    harness.run();
    harness.snapshot("seg-dark-none-selected");
}

/// #11 dark hover-first：`None` 钉定 + hover 首项（三档 margin 左 3 形态
/// ——视觉验收点 6 载体）
#[test]
fn snapshot_seg_dark_hover_first() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build();
    harness.run();
    seg_hover(&mut harness, SEG1);
    harness.snapshot("seg-dark-hover-first");
}

/// #11 dark hover-middle：hover 中项（两侧 1px 形态 + light 对照源）
#[test]
fn snapshot_seg_dark_hover_middle() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build();
    harness.run();
    seg_hover(&mut harness, SEG2);
    harness.snapshot("seg-dark-hover-middle");
}

/// #11 dark hover-last：hover 末项（右 3 形态）
#[test]
fn snapshot_seg_dark_hover_last() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build();
    harness.run();
    seg_hover(&mut harness, SEG3);
    harness.snapshot("seg-dark-hover-last");
}

/// #11 dark pressed：`None` 钉定 + 按下不释放 run 至收敛（hover 块 0.96
/// 收缩终态——视觉验收点 9 载体；r2-R2-6）
#[test]
fn snapshot_seg_dark_pressed() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build();
    harness.run();
    seg_press(&mut harness, SEG2);
    harness.snapshot("seg-dark-pressed");
}

/// #11 dark selected-second：构造 `Some(1)` 直拍（换选后 settled——底块
/// 框第二项 + pill 16×3；dark 关键事实载体：hover 底与 selected 底同值
/// `#27292C` 区分靠描边+pill）
#[test]
fn snapshot_seg_dark_selected_second() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_selected(Some(1));
    harness.run();
    harness.snapshot("seg-dark-selected-second");
}

/// #11 dark selected-hover：选中态 hover → run（selected+hover 无底块变
/// 化——pill 色变 accent hover 档即时档位；vendor 直证无复合态，防
/// 「hover 必有底块」误判载体——视觉验收点 4）
#[test]
fn snapshot_seg_dark_selected_hover() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_selected(Some(1));
    harness.run();
    seg_hover(&mut harness, SEG2);
    harness.snapshot("seg-dark-selected-hover");
}

/// #11 dark pressed-selected：选中态按下不释放 run 至收敛（pill 16→8 收
/// 缩 + accent pressed 档终态——SG-6 全档载体）
#[test]
fn snapshot_seg_dark_pressed_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_selected(Some(1));
    harness.run();
    seg_press(&mut harness, SEG2);
    harness.snapshot("seg-dark-pressed-selected");
}

/// #11 dark disabled：中项 `enabled(false)` 直拍（整项弱化 + 选中项对照
/// ——disabled 呈现载体；夹具保不等长标签 + 图标项钉定口径）
#[test]
fn snapshot_seg_dark_disabled() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_full(
        Theme::Dark,
        Some(0),
        vec![
            SegmentedItem::new(SEG1).icon(egui_fluent2::icon::PAGE),
            SegmentedItem::new(SEG2).enabled(false),
            SegmentedItem::new(SEG3),
        ],
        SegmentedStyle::Default,
        false,
        false,
    );
    harness.run();
    harness.snapshot("seg-dark-disabled");
}

/// #11 dark focus：`.focus()` 直连 → run 一帧（指针不入场，焦点环独占图
/// ——家族焦点环 Outside 贴 rect 载体）
#[test]
fn snapshot_seg_dark_focus() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build();
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, SEG2).focus();
    harness.run(); // 聚焦落定（焦点锁次帧生效）
    harness.snapshot("seg-dark-focus");
}

/// #11 dark button-selected：Button 档构造 `Some(0)` 直拍（filled accent
/// 底块即选中指示、uniform padding 11 项高 ≈38——视觉验收点 10 载体）
#[test]
fn snapshot_seg_dark_button_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_full(
        Theme::Dark,
        Some(0),
        fixture_items(),
        SegmentedStyle::Button,
        false,
        false,
    );
    harness.run();
    harness.snapshot("seg-dark-button-selected");
}

/// #11 dark slide：`.slide_indicator(true)` + 构造 `Some(0)` 直拍落定 →
/// 点击换选 → run + step 收敛直拍（settled = 底块框第二项、pill 与底块
/// 同位——视觉验收点 11 载体；平移中间帧不断言不拍——调参分级）
#[test]
fn snapshot_seg_dark_slide() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_full(
        Theme::Dark,
        Some(0),
        fixture_items(),
        SegmentedStyle::Default,
        false,
        true,
    );
    harness.run();
    harness.get_by_role_and_label(Role::ListItem, SEG2).click();
    harness.run();
    harness.step(); // 平移收敛推进（默认 step_dt 0.25s > 187ms）
    // 光标不入图（与 hover/press 张同口径——click() 合成光标不进基准）
    harness.set_render_cursor(false);
    harness.snapshot("seg-dark-slide");
}

/// #11 light rest-selected：浅色主题参数化直拍（light selected 底
/// `#FDFDFD` 与容器底 `#F9F9F9` 差异可辨——视觉验收点 5 载体）
#[test]
fn snapshot_seg_light_rest_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_full(
        Theme::Light,
        Some(0),
        fixture_items(),
        SegmentedStyle::Default,
        false,
        false,
    );
    harness.run();
    harness.snapshot("seg-light-rest-selected");
}

/// #11 light hover-middle：浅色 hover（`#F0F0F0`）
#[test]
fn snapshot_seg_light_hover_middle() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_full(
        Theme::Light,
        None,
        fixture_items(),
        SegmentedStyle::Default,
        false,
        false,
    );
    harness.run();
    seg_hover(&mut harness, SEG2);
    harness.snapshot("seg-light-hover-middle");
}

/// #11 light pressed：浅色按下收敛终态（`#F3F3F3` 比 hover `#F0F0F0` 浅
/// 为官方 α 阶梯方向——视觉验收点 5 载体，勿按误值修）
#[test]
fn snapshot_seg_light_pressed() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_full(
        Theme::Light,
        None,
        fixture_items(),
        SegmentedStyle::Default,
        false,
        false,
    );
    harness.run();
    seg_press(&mut harness, SEG2);
    harness.snapshot("seg-light-pressed");
}
