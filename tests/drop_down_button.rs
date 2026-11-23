//! DropDownButton 断言与快照（迭代㉓——button 家族第四档 DefaultButtonStyle
//! 首个消费位；规格权威 .temp/changes/2026-11-19-dropdown-editmenu/
//! 10-dropdown-button.md，值前置照分文档测试面：Default 档八值逐字、总高 32、
//! 宽式 = 文本 + BUTTON_PADDING 2×11 + CHEVRON_GAP 8 + CHEVRON_SIZE 12
//! 字号 galley 宽（描边画内沿不扩外沿——无描边项）。
//!
//! 确定性来源与 button.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / RENDER_LOCK 快照串行 / with_step_dt 淡入收敛）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::FontId;
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备全局串行（.cargo/config.toml RUST_TEST_THREADS=1 已兜底，
/// 本锁保底快照段——button.rs 家规）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

// ---------------------------------------------------------------------------
// 常量断言（层 1——值前置，10-dropdown-button 测试面「常量断言」组）
// ---------------------------------------------------------------------------

/// CHEVRON_DOWN_SMALL = E96E（官方 ChevronDownSmall 码位直译——icons.rs pub
/// const 直取；与 E70D（CHEVRON_DOWN，ComboBox 箭头另一字形）的防混用钉）
#[test]
fn chevron_down_small_glyph_is_e96e() {
    assert_eq!(
        egui_fluent2::icon::CHEVRON_DOWN_SMALL,
        '\u{E96E}',
        "CHEVRON_DOWN_SMALL = 官方 ChevronDownSmall E96E"
    );
}

/// Default 档八值逐字（DD-1 定稿——palette pub 直取；官方 ControlFill 系
/// 半透明刷 over panel_bg 线性实算收敛实色，research A.1.4 两遍验算值）。
#[test]
fn default_style_fill_colors_match_spec() {
    // dark：rest #2A2C2F / hover #303134 / pressed #242629 / disabled #27292C
    assert_eq!(
        egui_fluent2::DARK.control_fill_default,
        egui::Color32::from_rgb(0x2A, 0x2C, 0x2F),
        "DARK.control_fill_default = 官方 ControlFillColorDefaultBrush 收敛实色"
    );
    assert_eq!(
        egui_fluent2::DARK.control_fill_hover,
        egui::Color32::from_rgb(0x30, 0x31, 0x34),
        "DARK.control_fill_hover = 官方 ControlFillColorSecondaryBrush 同法实算"
    );
    assert_eq!(
        egui_fluent2::DARK.control_fill_pressed,
        egui::Color32::from_rgb(0x24, 0x26, 0x29),
        "DARK.control_fill_pressed = 官方 ControlFillColorTertiaryBrush 同法实算"
    );
    assert_eq!(
        egui_fluent2::DARK.control_fill_disabled,
        egui::Color32::from_rgb(0x27, 0x29, 0x2C),
        "DARK.control_fill_disabled = 官方 ControlFillColorDisabledBrush 同法实算"
    );
    // light：#FFFFFF / #FCFCFC / #FDFDFD / #FDFDFD（白上白——形态由 1px 描边
    // 承担；三态差异 ≤2 阶是官方半透明刷在白底的固有限度，坑注①）
    assert_eq!(
        egui_fluent2::LIGHT.control_fill_default,
        egui::Color32::from_rgb(0xFF, 0xFF, 0xFF),
        "LIGHT.control_fill_default = 官方 light rest 直算（over 白底不变白）"
    );
    assert_eq!(
        egui_fluent2::LIGHT.control_fill_hover,
        egui::Color32::from_rgb(0xFC, 0xFC, 0xFC),
        "LIGHT.control_fill_hover = 官方 #80F9F9F9 over #FFFFFF"
    );
    assert_eq!(
        egui_fluent2::LIGHT.control_fill_pressed,
        egui::Color32::from_rgb(0xFD, 0xFD, 0xFD),
        "LIGHT.control_fill_pressed = 官方 #4DF9F9F9 over #FFFFFF"
    );
    assert_eq!(
        egui_fluent2::LIGHT.control_fill_disabled,
        egui::Color32::from_rgb(0xFD, 0xFD, 0xFD),
        "LIGHT.control_fill_disabled = 官方 #4DF9F9F9 over #FFFFFF（与 pressed 同值收敛）"
    );
}

// ---------------------------------------------------------------------------
// harness（几何 / 行为断言）
// ---------------------------------------------------------------------------

/// 基础 harness：DDB 本体 + 调用方编排（clicked() toggle + menu_flyout 两项）。
#[derive(Default)]
struct DdbState {
    open: bool,
    clicked: bool,
}

fn build() -> egui_kittest::Harness<'static, DdbState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 200.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state: &mut DdbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = egui_fluent2::drop_down_button(ui, "选项");
                    if resp.clicked() {
                        state.clicked = true;
                        state.open = !state.open;
                    }
                    if state.open {
                        let _ = egui_fluent2::menu_flyout(ui, &resp, &mut state.open, |ui| {
                            egui_fluent2::menu_item(ui, "菜单项甲");
                            egui_fluent2::menu_item(ui, "菜单项乙");
                        });
                    }
                });
            },
            DdbState::default(),
        )
}

/// disabled harness：add_enabled_ui(false) 家族口径 + clicked 旗标
fn disabled_harness() -> egui_kittest::Harness<'static, DdbState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 200.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state: &mut DdbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        let resp = egui_fluent2::drop_down_button(ui, "选项");
                        if resp.clicked() {
                            state.clicked = true;
                        }
                    });
                });
            },
            DdbState::default(),
        )
}

/// 宽度探针 harness：state = (文本 galley 宽, chevron 字形 galley 宽)
///（button.rs A12 同手法——同一 Button 档字体实量，非 Label 撞查询；
/// chevron 在内置字体链下是替换形，槽宽以 12px 字号 galley 实宽锚定）
fn width_probe_harness() -> egui_kittest::Harness<'static, (f32, f32)> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 120.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let galley = ui.painter().layout_no_wrap(
                        "选项".to_owned(),
                        FontId::proportional(14.0),
                        egui::Color32::WHITE,
                    );
                    state.0 = galley.size().x;
                    let chev_gal = ui.painter().layout_no_wrap(
                        egui_fluent2::icon::CHEVRON_DOWN_SMALL.to_string(),
                        FontId::proportional(12.0),
                        egui::Color32::WHITE,
                    );
                    state.1 = chev_gal.size().x;
                    let _ = egui_fluent2::drop_down_button(ui, "选项");
                });
            },
            (0.0, 0.0),
        )
}

// ---------------------------------------------------------------------------
// 几何 / 行为断言（10-dropdown-button 测试面「几何断言」「行为」「disabled」组）
// ---------------------------------------------------------------------------

/// 总高 32（DD-8：min_size (0, BUTTON_HEIGHT 32) 钉值——官方自然高的度量
/// 修正；min_size 主导外沿、1px 描边不撑破钉高）
#[test]
fn ddb_height_is_32() {
    let harness = build();
    let rect = harness.get_by_label("选项").rect();
    assert_eq!(
        rect.height(),
        32.0,
        "DDB 高 = BUTTON_HEIGHT 32 钉值（DD-8）"
    );
}

/// 宽 = 文本宽 + BUTTON_PADDING 2×11 + CHEVRON_GAP 8.0 + chevron 字形宽
/// （CHEVRON_SIZE/GAP 控件旁常量无 pub 通道——字面量直写 + 常量名进断言
/// 消息，tests/button.rs:140 先例；1px 主题描边画在内沿、**不扩外沿**——
/// button.rs A12「文本+22」同口径实测，无描边项；chevron 槽以 12.0 字号
/// galley 实宽锚定——内置字体替换形下 = 替换形宽，官方 Segoe 下 = 字形
/// advance 12）
#[test]
fn ddb_width_is_text_plus_padding_gap_chevron() {
    let mut harness = width_probe_harness();
    harness.run();
    let (text_w, chev_w) = *harness.state();
    let rect = harness.get_by_label("选项").rect();
    assert_eq!(
        rect.width(),
        text_w + 11.0 * 2.0 + 8.0 + chev_w,
        "DDB 宽 = 文本 + BUTTON_PADDING(11)×2 + CHEVRON_GAP 8.0 + CHEVRON_SIZE 12.0 字号 galley 宽（描边内沿画不扩外沿）"
    );
}

/// 点击 → 调用方 open 置位 → menu_flyout 开（双帧推进——弹层 sizing pass +
/// 两帧自锁）；点菜单项 → 层关（CloseOnClick）。
#[test]
fn click_opens_menu_flyout_then_item_closes() {
    let mut harness = build();
    harness.get_by_label("选项").click();
    harness.run();
    harness.run();
    assert!(harness.state().clicked, "clicked() 语义照传（DD-3）");
    assert!(harness.state().open, "调用方 open 置位");
    assert!(
        harness.query_by_label("菜单项甲").is_some(),
        "menu_flyout 应已开（调用方编排）"
    );
    harness.get_by_label("菜单项甲").click();
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("菜单项甲").is_none(),
        "点菜单项后层关（CloseOnClick）"
    );
    assert!(!harness.state().open);
}

/// disabled 态 clicked() 无信号（add_enabled_ui(false) 家族口径）。
#[test]
fn disabled_click_does_not_trigger() {
    let mut harness = disabled_harness();
    harness.get_by_label("选项").click();
    harness.run();
    assert!(!harness.state().clicked, "disabled 点击不得触发 clicked");
}

/// a11y label = 纯文本（DD-6：widget_info 以纯文本 label 覆盖——egui 默认
/// label 是文本+图标拼串，E96E 码位不进读屏；icon_button tip 兼 label 先例
/// 同构）。
#[test]
fn a11y_label_is_plain_text() {
    let harness = build();
    let node = harness.get_by_label("选项");
    assert_eq!(
        node.accesskit_node().label().as_deref(),
        Some("选项"),
        "DD-6：label 纯文本覆盖——chevron 码位字符不得进读屏"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（10-dropdown-button 测试面：rest / hover / pressed / open /
// disabled 五张，dark 默认主题）
// ---------------------------------------------------------------------------

fn snap_harness(
    theme: egui::Theme,
    disabled: bool,
    open: bool,
) -> egui_kittest::Harness<'static, DdbState> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 200.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, state: &mut DdbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = if disabled {
                        // disabled 快照走 add_enabled_ui（icon/flat 家族先例）
                        ui.add_enabled_ui(false, |ui| egui_fluent2::drop_down_button(ui, "选项"))
                            .inner
                    } else {
                        egui_fluent2::drop_down_button(ui, "选项")
                    };
                    state.open = open;
                    if state.open {
                        let _ = egui_fluent2::menu_flyout(ui, &resp, &mut state.open, |ui| {
                            egui_fluent2::menu_item(ui, "菜单项甲");
                            egui_fluent2::menu_item(ui, "菜单项乙");
                        });
                    }
                });
            },
            DdbState::default(),
        )
}

fn snap(mut harness: egui_kittest::Harness<'static, DdbState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

/// rest 态（Default 档 #2A2C2F 底 + 1px border_default 描边 + chevron
/// text_secondary）
#[test]
fn snapshot_drop_down_button_rest() {
    snap(
        snap_harness(egui::Theme::Dark, false, false),
        "drop-down-button-dark-rest",
    );
}

/// hover 态（#303134 底淡入收敛 + chevron text_muted 收敛）
#[test]
fn snapshot_drop_down_button_hover() {
    let harness = snap_harness(egui::Theme::Dark, false, false);
    harness.get_by_label("选项").hover();
    snap(harness, "drop-down-button-dark-hover");
}

/// pressed 态（#242629 底 + 文字 text_secondary 收敛）
#[test]
fn snapshot_drop_down_button_pressed() {
    let harness = snap_harness(egui::Theme::Dark, false, false);
    let center = harness.get_by_label("选项").rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    snap(harness, "drop-down-button-dark-pressed");
}

/// open 态（菜单开——按钮外观不变：无 flyoutOpen 态，DD-4/勘误 4；弹层贴底）
#[test]
fn snapshot_drop_down_button_open() {
    snap(
        snap_harness(egui::Theme::Dark, false, true),
        "drop-down-button-dark-open",
    );
}

/// disabled 态（#27292C 底 + 框架 disabled_alpha 弱化 + chevron 随主文字
/// text_muted）
#[test]
fn snapshot_drop_down_button_disabled() {
    snap(
        snap_harness(egui::Theme::Dark, true, false),
        "drop-down-button-dark-disabled",
    );
}
