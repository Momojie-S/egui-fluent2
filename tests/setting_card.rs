//! setting_card 行为断言 + 规格值断言 + 快照矩阵（迭代规格
//! .temp/changes/2026-11-17-setting-card/）。
//!
//! 断言九条（40-acceptance #1/#2/#3/#4/#5/#6/#7/#8/#9）+ 规格值断言（十二
//! 常量值前置代码块照 50-plan 逐字）+ 快照矩阵 11 张（dark×9 + light×2，
//! #10）。
//!
//! 确定性来源与 info_bar.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死主题）；宽窗 520 保证横排成立（available ≈488
//! ≥ WRAP_THRESHOLD 476，r1-M11 口径）；420 ≈388 稳翻换向、260 ≈228 稳折
//! 图标（阈值边界 1px 分歧已避开）。测试时序规范：无弹层——click() 只入队，
//! run 后状态才翻（click → run → 断言）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

/// 钉死文案（宽窗预算充裕、420 换向构造下文本列不折行的口径文案）
const HEADER: &str = "示例设置";
const DESC: &str = "此设置的说明文本";
const CONTENT_LABEL: &str = "动作";

/// 静态卡 combo 选项值（本地类型——combo_box 泛型要求 PartialEq + Clone）
#[derive(PartialEq, Clone)]
enum ComboOpt {
    Red,
    Green,
    Blue,
}

/// 钉死 helper 状态袋（卡片点击 flag + Content 闭包 flag + 静态卡 combo
/// 选中值——闭包字段不相交借用，info-bar r1 探针实证可编译）
#[derive(Default)]
struct CardState {
    card_clicked: bool,
    content_clicked: bool,
    combo_choice: Option<ComboOpt>,
}

/// Content 槽构造（快照矩阵逐张构造参数钉死——50-plan 快照清单）
#[derive(Clone, Copy)]
enum ContentKind {
    /// 无 Content（可点击态右缘箭头形态）
    None,
    /// 闭包内 `ui.button("动作")`（flag 翻转载体）
    Button,
    /// 闭包内现役 combo_box（card-rest 张——弹层拍不到，只拍关闭态本体）
    Combo,
}

/// Content 闭包槽类型（type_complexity 豁免——Option<Box<dyn FnOnce>> 直书
/// 即触发 clippy::type_complexity；生命周期参数化——闭包只活在 harness 调用
/// 内，捕获 state 的局部存活期即可，不要求 'static）
type ContentFn<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// 钉死 helper 主体（desc 与宽度两维 + clickable + Content 构造全参数化；
/// 卡片本体 clicked() 由测试闭包内消费返回的 Response 翻转 state.card_clicked）
fn build_card(
    theme: egui::Theme,
    width: f32,
    clickable: bool,
    desc: bool,
    content: ContentKind,
) -> egui_kittest::Harness<'static, CardState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(width, 300.0))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut CardState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let mut content_fn: Option<ContentFn<'_>> = match content {
                        ContentKind::None => None,
                        ContentKind::Button => Some(Box::new(|ui: &mut egui::Ui| {
                            if ui.button(CONTENT_LABEL).clicked() {
                                state.content_clicked = true;
                            }
                        })),
                        ContentKind::Combo => Some(Box::new(|ui: &mut egui::Ui| {
                            egui_fluent2::combo_box(
                                ui,
                                &mut state.combo_choice,
                                "选择一个颜色",
                                [
                                    (ComboOpt::Red, "红色"),
                                    (ComboOpt::Green, "绿色"),
                                    (ComboOpt::Blue, "蓝色"),
                                ],
                            );
                        })),
                    };
                    let body = egui_fluent2::settings_card(
                        ui,
                        clickable,
                        HEADER,
                        if desc { Some(DESC) } else { None::<&str> },
                        Some(egui_fluent2::icon::SETTINGS),
                        content_fn.take(),
                    );
                    if body.clicked() {
                        state.card_clicked = true;
                    }
                });
            },
            CardState::default(),
        )
}

/// 可点击 + 图标 + desc + 按钮 Content，宽 520（主 helper）
fn build() -> egui_kittest::Harness<'static, CardState> {
    build_card(egui::Theme::Dark, 520.0, true, true, ContentKind::Button)
}

/// 静态构造 helper（clickable=false 同槽配置，r1-C1：#5/#6/#7/#8 段节点
/// 断言载体只存在于静态态；desc 与宽度两维参数化，r3-M8）
fn build_static_with(desc: bool, width: f32) -> egui_kittest::Harness<'static, CardState> {
    build_card(egui::Theme::Dark, width, false, desc, ContentKind::Button)
}

// ---------------------------------------------------------------------------
// 规格值断言（40-acceptance #1/#2；值前置代码块照 50-plan == 40 同源逐字）
// ---------------------------------------------------------------------------

/// #2 icons 码位：CHEVRON_RIGHT_MED = E974（真新增——红先；E76C 是
/// ChevronRight 小箭头、E970 是 ChevronRightSmall，勿按记忆误引）。
#[test]
fn chevron_right_med_codepoint_matches_spec() {
    assert_eq!(egui_fluent2::icon::CHEVRON_RIGHT_MED, '\u{E974}');
}

/// 十二常量值前置（50-plan 代码块逐字；Margin 断言整值 PartialEq）。
#[test]
fn twelve_constants_match_spec() {
    assert_eq!(egui_fluent2::SETTINGS_CARD_MIN_WIDTH, 148.0);
    assert_eq!(egui_fluent2::SETTINGS_CARD_MIN_HEIGHT, 68.0);
    assert_eq!(egui_fluent2::SETTINGS_CARD_PADDING, egui::Margin::same(16));
    assert_eq!(egui_fluent2::SETTINGS_CARD_HEADER_ICON_MAX_SIZE, 20.0);
    assert_eq!(
        egui_fluent2::SETTINGS_CARD_HEADER_ICON_MARGIN,
        egui::Margin {
            left: 2,
            right: 20,
            top: 0,
            bottom: 0
        }
    );
    assert_eq!(egui_fluent2::SETTINGS_CARD_ACTION_ICON_MAX_SIZE, 13.0);
    assert_eq!(
        egui_fluent2::SETTINGS_CARD_ACTION_ICON_MARGIN,
        egui::Margin {
            left: 14,
            right: 0,
            top: 0,
            bottom: 0
        }
    );
    assert_eq!(egui_fluent2::SETTINGS_CARD_CONTENT_MIN_WIDTH, 120.0);
    assert_eq!(egui_fluent2::SETTINGS_CARD_TEXT_RIGHT_GAP, 24.0);
    assert_eq!(egui_fluent2::SETTINGS_CARD_WRAP_SPACING, 8.0);
    // 换向阈值（决策 10 值前置）
    assert_eq!(egui_fluent2::SETTINGS_CARD_WRAP_THRESHOLD, 476.0);
    assert_eq!(egui_fluent2::SETTINGS_CARD_WRAP_NO_ICON_THRESHOLD, 286.0);
}

// ---------------------------------------------------------------------------
// 行为断言（40-acceptance #3/#4/#5/#6/#7/#8/#9 + #1 恒高）
// ---------------------------------------------------------------------------

/// #3 可点击行为：click 本体（节点中心 = 本体左半文本列区，避开 Content
/// 闭包区）→ run → card_clicked 翻转。顺序 = click → run → 断言。
#[test]
fn clickable_fires() {
    let mut harness = build();
    harness.get_by_role_and_label(Role::Button, HEADER).click();
    harness.run();
    assert!(
        harness.state().card_clicked,
        "可点击态本体 click → clicked() 翻状态袋 flag"
    );
    assert!(
        !harness.state().content_clicked,
        "本体点击不波及 Content 闭包内 flag"
    );
}

/// #3 静态态：clickable=false 构造 → click 本体 → flag 不翻（静态态
/// clicked() 恒 false——官方 DisableButtonInteraction 直译）。
#[test]
fn static_never_fires() {
    let mut harness = build_static_with(true, 520.0);
    harness.run();
    harness.get_by_role(Role::Group).click();
    harness.run();
    assert!(
        !harness.state().card_clicked,
        "静态态本体 click 不产生 clicked()（无 hover/pressed 档、无提交）"
    );
    assert!(
        !harness.state().content_clicked,
        "静态态 Content 区不受波及"
    );
}

/// #4 键盘提交：`get_by_role_and_label(Role::Button, header).focus()` 直连
/// → key Enter → flag 翻（Enter/Space 白得机制载体）；静态态同查询查不到
/// Button（分流断言并入）。
#[test]
fn keyboard_submits() {
    let mut harness = build();
    harness.get_by_role_and_label(Role::Button, HEADER).focus();
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(
        harness.state().card_clicked,
        "Enter 提交焦点本体（聚焦 Sense::click 控件合成点击，家族机制）"
    );
    let mut static_harness = build_static_with(true, 520.0);
    static_harness.run();
    assert!(
        static_harness
            .query_by_role_and_label(Role::Button, HEADER)
            .is_none(),
        "静态态无 Button 角色节点（可点击性分流）"
    );
}

/// #9 动作区命中隔离：点击 Content 闭包内「动作」钮 → 闭包内 flag 翻转且
/// 卡片本体 flag 不翻（egui 命中层级隔离——本体注册序在闭包控件前）。
#[test]
fn content_hit_isolation() {
    let mut harness = build();
    harness.get_by_label(CONTENT_LABEL).click();
    harness.run();
    assert!(
        harness.state().content_clicked,
        "Content 闭包内控件点击生效"
    );
    assert!(
        !harness.state().card_clicked,
        "Content 内控件点击不触发卡片本体 clicked()（命中隔离，验收 #9）"
    );
}

/// #5 a11y 分流：可点击态本体 Role=Button + label=Header（命中唯一）+
/// description 段节点在档（Role::Label）；静态态本体 Role=Group 单匹配 +
/// 无名（label 查 Header 命中的是段级节点而非 Button/Group 本体）+
/// header/description 段节点 label 在场（Role=Label）。
#[test]
fn a11y_split() {
    // 可点击态
    let mut harness = build();
    harness.run();
    let body = harness.get_by_role_and_label(Role::Button, HEADER);
    assert_eq!(
        body.accesskit_node().role(),
        Role::Button,
        "可点击态本体 Role = Button + label = Header（官方 GetNameCore 直译）"
    );
    let desc = harness.get_by_role_and_label(Role::Label, DESC);
    assert_eq!(
        desc.accesskit_node().role(),
        Role::Label,
        "可点击态 description 段节点在档（Role::Label——官方 presenter 不标 Raw 直译）"
    );

    // 静态态
    let mut static_harness = build_static_with(true, 520.0);
    static_harness.run();
    let group = static_harness.get_by_role(Role::Group); // 命中唯一（多匹配即 panic）
    assert_eq!(
        group.accesskit_node().role(),
        Role::Group,
        "静态态本体 Role = Group 单匹配（段节点用 Label 保此通道，r1-M8）"
    );
    assert_eq!(
        group.rect().height(),
        68.0,
        "静态态本体即 Group 节点（恒高核对）"
    );
    assert!(
        static_harness
            .query_by_role_and_label(Role::Button, HEADER)
            .is_none(),
        "静态态无名本体不占 Button 通道"
    );
    let header_seg = static_harness.get_by_role_and_label(Role::Label, HEADER);
    assert_eq!(
        header_seg.accesskit_node().role(),
        Role::Label,
        "静态态 header 段节点 label 在场（Role=Label）"
    );
    let desc_seg = static_harness.get_by_role_and_label(Role::Label, DESC);
    assert_eq!(
        desc_seg.accesskit_node().role(),
        Role::Label,
        "静态态 description 段节点 label 在场（Role=Label）"
    );
}

/// #6 双行文本（构造钉死静态态——可点击态无 header 段节点）：desc=Some 时
/// 静态态 header/description 两段节点 rect.top 不等（desc.top > header.top）；
/// desc=None 时只有 header 段节点（description label 查不到）。
#[test]
fn two_line_layout() {
    let mut harness = build_static_with(true, 520.0);
    harness.run();
    let header_top = harness
        .get_by_role_and_label(Role::Label, HEADER)
        .rect()
        .top();
    let desc_top = harness
        .get_by_role_and_label(Role::Label, DESC)
        .rect()
        .top();
    assert!(
        desc_top > header_top,
        "双行文本列：description 行在 header 行之下（两段节点 top 不等）"
    );
    let mut single = build_static_with(false, 520.0);
    single.run();
    assert!(
        single.query_by_label(DESC).is_none(),
        "desc=None 时只有 header 段节点（官方 Description 空 Collapsed 直译）"
    );
    assert!(
        single
            .query_by_role_and_label(Role::Label, HEADER)
            .is_some(),
        "单行文本列 header 段节点在场"
    );
}

/// #7 换向（构造钉死静态态）：窄窗 420（available ≈388 < 476）Content 控件
/// 节点 rect.top > header 段节点 rect.bottom（落行 2）；宽窗 520
/// （available ≈488 ≥ 476）Content 节点与 header 段节点纵向重叠（同一行）。
#[test]
fn narrow_wraps_content() {
    let mut narrow = build_static_with(true, 420.0);
    narrow.run();
    let header = narrow.get_by_role_and_label(Role::Label, HEADER).rect();
    let content = narrow.get_by_label(CONTENT_LABEL).rect();
    assert!(
        content.top() > header.bottom(),
        "换向：Content 落行 2（行 2 top 在行 1 文本之下，行距 8）"
    );

    let mut wide = build_static_with(true, 520.0);
    wide.run();
    let header = wide.get_by_role_and_label(Role::Label, HEADER).rect();
    let content = wide.get_by_label(CONTENT_LABEL).rect();
    assert!(
        content.top() < header.bottom() && content.bottom() > header.top(),
        "宽窗横排：Content 与文本列纵向重叠（同一行，右对齐锚定）"
    );
}

/// #8 折图标（构造钉死静态态）：ultra-narrow 260（available ≈228 < 286）
/// header 段节点 rect.left < 宽窗同静态构造 rect.left（图标区折叠文本列
/// 左移；图标无 a11y 节点，段节点 left 是唯一断言通道）。
#[test]
fn ultra_narrow_hides_icon() {
    let mut ultra = build_static_with(true, 260.0);
    ultra.run();
    let ultra_left = ultra
        .get_by_role_and_label(Role::Label, HEADER)
        .rect()
        .left();
    let mut wide = build_static_with(true, 520.0);
    wide.run();
    let wide_left = wide
        .get_by_role_and_label(Role::Label, HEADER)
        .rect()
        .left();
    assert!(
        ultra_left < wide_left,
        "折图标：文本列左缘回收至 padding（ultra-narrow 段节点 left 更小）"
    );
}

/// #1 规格值：可点击态本体 rect 高 == 68.0（宽窗恒等）；静态态同（载体 =
/// get_by_role(Role::Group) 单匹配）。值前置代码块照 40-acceptance。
#[test]
fn min_height_constant() {
    let mut harness = build();
    harness.run();
    let body_rect = harness.get_by_role_and_label(Role::Button, HEADER).rect();
    assert_eq!(
        body_rect.height(),
        68.0,
        "设置卡高 = SETTINGS_CARD_MIN_HEIGHT"
    );
    assert!(
        body_rect.width() >= 148.0,
        "设置卡宽 = 整行撑满（≥ SETTINGS_CARD_MIN_WIDTH 兜底）"
    );
    let mut static_harness = build_static_with(true, 520.0);
    static_harness.run();
    let group_rect = static_harness.get_by_role(Role::Group).rect();
    assert_eq!(
        group_rect.height(),
        68.0,
        "静态态本体高 = SETTINGS_CARD_MIN_HEIGHT"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #10）：11 张 = dark×9（card-rest / card-clickable-
// rest / card-clickable-hover / card-clickable-pressed / card-clickable-
// focused / card-no-desc / card-no-content-clickable / card-narrow-wrap /
// card-ultra-narrow）+ light×2（card-rest / card-clickable-rest），
// 名 `setting-card-{theme}-{state}`。
//
// 逐张构造参数钉死（50-plan 快照清单）：card-rest = clickable=false +
// icon=SETTINGS + desc=Some + content=Combo（弹层拍不到，只拍关闭态本体）；
// card-clickable-rest = clickable=true + icon + desc + content=Button；
// clickable-hover/pressed/focused = 同 card-clickable-rest 仅指针/焦点态异
// （hover_at 本体左半中心避 Content 区，r2-M5）；card-no-desc =
// clickable=false + icon + desc=None + content=Button；card-no-content-
// clickable = clickable=true + icon + desc + content=None（ActionIcon E974
// 形态）；card-narrow-wrap = 宽 420 + card-clickable-rest 构造；
// card-ultra-narrow = 宽 260 + 同构造；light 两张 = card-rest /
// card-clickable-rest 构造参数化。
//
// 逐态规程：rest 直拍；hover = hover_at → run → set_render_cursor(false)
//（指针 hover 必须在、合成光标不入图——info-bar 家规）；pressed = hover_at
// → 按下不释放（drag_at 同点）；focused = focus() 直连（指针不入场）；
// 多快照 RENDER_LOCK 串行家规。
// ---------------------------------------------------------------------------

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（RDP 会话对并发 GPU
/// 实例敏感）——快照渲染经此锁全局串行（tests/combo_box.rs 家规）；断言
/// 测试不渲染、不受影响
static RENDER_LOCK: Mutex<()> = Mutex::new(());

fn snap(mut harness: egui_kittest::Harness<'static, CardState>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行；run() 会跑到
    // 动画收敛（hover 淡入 ANIM_FADE_SECS 0.083s 收敛于终态色档——快照确定）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

/// 本体左半中心坐标（hover/pressed 规程用——避开 Content 闭包区，r2-M5）
fn body_left_half_center(harness: &egui_kittest::Harness<'static, CardState>) -> egui::Pos2 {
    let rect = harness.get_by_role_and_label(Role::Button, HEADER).rect();
    egui::pos2(rect.left() + rect.width() * 0.25, rect.center().y)
}

/// clickable-hover 态规程：hover 本体左半中心 → run → set_render_cursor(false)
///（指针 hover 必须在——拍 hover 底色档本身；合成光标不入图）
fn clickable_hovered() -> egui_kittest::Harness<'static, CardState> {
    let mut harness = build();
    let pos = body_left_half_center(&harness);
    harness.hover_at(pos);
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// clickable-pressed 态规程（menu_item_pressed 家规）：hover_at 本体左半中心
/// → drag_at 同点按下不释放——本体 pressed 静态换色档（run 后动画收敛）
fn clickable_pressed() -> egui_kittest::Harness<'static, CardState> {
    let mut harness = build();
    let pos = body_left_half_center(&harness);
    harness.hover_at(pos);
    harness.drag_at(pos); // 按下不释放：无对应 drop_at
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// clickable-focused 态规程（check_box focused 家规）：focus() 直连
///（键盘焦点在本体、指针不入场——焦点环独占图）
fn clickable_focused() -> egui_kittest::Harness<'static, CardState> {
    let harness = build();
    harness.get_by_role_and_label(Role::Button, HEADER).focus();
    harness
}

// ---- dark 9 张 ----

/// card-rest：静态四槽全配（Content = 关闭态 combo_box）
#[test]
fn snapshot_setting_card_dark_card_rest() {
    snap(
        build_card(egui::Theme::Dark, 520.0, false, true, ContentKind::Combo),
        "setting-card-dark-card-rest",
    );
}

/// card-clickable-rest：可点击四槽全配（Content = 按钮）构造期直拍
#[test]
fn snapshot_setting_card_dark_card_clickable_rest() {
    snap(build(), "setting-card-dark-card-clickable-rest");
}

/// card-clickable-hover：主 helper + 本体 hover 档（83ms 淡入收敛终态）
#[test]
fn snapshot_setting_card_dark_card_clickable_hover() {
    snap(
        clickable_hovered(),
        "setting-card-dark-card-clickable-hover",
    );
}

/// card-clickable-pressed：主 helper + 本体按下不释放（pressed 底 + 前景
/// 退档在图）
#[test]
fn snapshot_setting_card_dark_card_clickable_pressed() {
    snap(
        clickable_pressed(),
        "setting-card-dark-card-clickable-pressed",
    );
}

/// card-clickable-focused：主 helper + focus() 直连（焦点环在图）
#[test]
fn snapshot_setting_card_dark_card_clickable_focused() {
    snap(
        clickable_focused(),
        "setting-card-dark-card-clickable-focused",
    );
}

/// card-no-desc：静态单行文本列（icon + header + 按钮 Content）
#[test]
fn snapshot_setting_card_dark_card_no_desc() {
    snap(
        build_card(egui::Theme::Dark, 520.0, false, false, ContentKind::Button),
        "setting-card-dark-card-no-desc",
    );
}

/// card-no-content-clickable：可点击无 Content（右缘箭头 E974 形态）
#[test]
fn snapshot_setting_card_dark_card_no_content_clickable() {
    snap(
        build_card(egui::Theme::Dark, 520.0, true, true, ContentKind::None),
        "setting-card-dark-card-no-content-clickable",
    );
}

/// card-narrow-wrap：宽 420（available ≈388 < 476）换向——Content 落行 2
#[test]
fn snapshot_setting_card_dark_card_narrow_wrap() {
    snap(
        build_card(egui::Theme::Dark, 420.0, true, true, ContentKind::Button),
        "setting-card-dark-card-narrow-wrap",
    );
}

/// card-ultra-narrow：宽 260（available ≈228 < 286）再折图标
#[test]
fn snapshot_setting_card_dark_card_ultra_narrow() {
    snap(
        build_card(egui::Theme::Dark, 260.0, true, true, ContentKind::Button),
        "setting-card-dark-card-ultra-narrow",
    );
}

// ---- light 2 张 ----

#[test]
fn snapshot_setting_card_light_card_rest() {
    snap(
        build_card(egui::Theme::Light, 520.0, false, true, ContentKind::Combo),
        "setting-card-light-card-rest",
    );
}

#[test]
fn snapshot_setting_card_light_card_clickable_rest() {
    snap(
        build_card(egui::Theme::Light, 520.0, true, true, ContentKind::Button),
        "setting-card-light-card-clickable-rest",
    );
}
