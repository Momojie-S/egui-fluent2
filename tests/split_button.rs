//! SplitButton 断言与快照（迭代㉒——规格权威
//! .temp/changes/2026-11-19-splitbutton-autosuggest/10-splitbutton.md，值前置
//! 照分文档测试面：几何 35/35/1、padding (11,6)、圆角两半拆分 (4,0,0,4)/(0,4,4,0)、
//! Default 档八值逐字（SB-12——㉓ DD-1 定稿槽位）、命中区独立、键盘 Space/
//! Alt+Down、open 滞后一帧（SB-10）、disabled 零信号）。
//!
//! 确定性来源与 drop_down_button.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / RENDER_LOCK 快照串行）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::FontId;
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备全局串行（.cargo/config.toml RUST_TEST_THREADS=1 已兜底，
/// 本锁保底快照段——drop_down_button.rs 家规）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

// ---------------------------------------------------------------------------
// 常量断言（层 1——值前置，10-splitbutton 测试面「几何断言」「色档断言」组）
// ---------------------------------------------------------------------------

/// 控件专有八常量逐字（几何表：35/35/1、padding (11,6)、chevron 12 +
/// 右距 12、圆角两半拆分——官方 SplitButtonPrimaryButtonSize /
/// SecondaryButtonSize / SplitButtonPadding "11,6,11,7" 上下差收敛 /
/// AnimatedIcon 12×12 + SecondaryButton Padding "0,0,12,0" 右距
/// （impl-r1 C4 补录） / PrimaryButtonBorder CornerRadius "4,0,0,4" +
/// SecondaryButtonBorder "0,4,4,0" 字面量硬编码=实效值，勘误 6）
#[test]
fn split_button_constants_match_spec() {
    assert_eq!(
        egui_fluent2::SPLIT_BUTTON_PRIMARY_MIN_WIDTH,
        35.0,
        "主半最小宽 = 官方 SplitButtonPrimaryButtonSize 35"
    );
    assert_eq!(
        egui_fluent2::SPLIT_BUTTON_SECONDARY_WIDTH,
        35.0,
        "次半宽 = 官方 SplitButtonSecondaryButtonSize 35 固定"
    );
    assert_eq!(
        egui_fluent2::SPLIT_BUTTON_DIVIDER_WIDTH,
        1.0,
        "分隔线 = 官方模板 Grid 列 1 宽 1"
    );
    assert_eq!(
        egui_fluent2::SPLIT_BUTTON_PADDING,
        egui::Vec2::new(11.0, 6.0),
        "padding = 官方 SplitButtonPadding 11,6,11,7 上下差收敛 (11,6)（BUTTON_PADDING 先例同法）"
    );
    assert_eq!(
        egui_fluent2::SPLIT_BUTTON_CHEVRON_SIZE,
        12.0,
        "chevron = 官方 AnimatedIcon 12×12 槽（fallback FontSize 8 字体档不取）"
    );
    assert_eq!(
        egui_fluent2::SECONDARY_CHEVRON_RIGHT_MARGIN,
        12.0,
        "chevron 右距 = 官方 SecondaryButton Padding \"0,0,12,0\" 右距（impl-r1 C4 补录）"
    );
    assert_eq!(
        egui_fluent2::SPLIT_BUTTON_CORNER_PRIMARY,
        egui::CornerRadius {
            nw: 4,
            ne: 0,
            se: 0,
            sw: 4
        },
        "主半圆角 = 官方 PrimaryButtonBorder CornerRadius \"4,0,0,4\"（左上/左下 4）"
    );
    assert_eq!(
        egui_fluent2::SPLIT_BUTTON_CORNER_SECONDARY,
        egui::CornerRadius {
            nw: 0,
            ne: 4,
            se: 4,
            sw: 0
        },
        "次半圆角 = 官方 SecondaryButtonBorder CornerRadius \"0,4,4,0\"（右上/右下 4）"
    );
}

/// Default 档八值逐字（SB-12——底色统一消费㉓ 立的 Default 档 Palette 四槽；
/// 官方 ControlFill Default/Secondary/Tertiary/Disabled 实算直填；值断言
/// 归 ㉓ tests/drop_down_button.rs 同源逐字——本件为第二消费方钉同值防漂）
#[test]
fn control_fill_slots_match_spec() {
    // dark：rest #2A2C2F / hover #303134 / pressed #242629 / disabled #27292C
    assert_eq!(
        egui_fluent2::DARK.control_fill_default,
        egui::Color32::from_rgb(0x2A, 0x2C, 0x2F),
        "DARK.control_fill_default = SplitButton rest 底（SB-12，与 DropDownButton 同资源同落位）"
    );
    assert_eq!(
        egui_fluent2::DARK.control_fill_hover,
        egui::Color32::from_rgb(0x30, 0x31, 0x34),
        "DARK.control_fill_hover = SplitButton hover 底（SB-12）"
    );
    assert_eq!(
        egui_fluent2::DARK.control_fill_pressed,
        egui::Color32::from_rgb(0x24, 0x26, 0x29),
        "DARK.control_fill_pressed = SplitButton pressed/flyoutOpen 底（SB-12；官方 Pressed 系全档）"
    );
    assert_eq!(
        egui_fluent2::DARK.control_fill_disabled,
        egui::Color32::from_rgb(0x27, 0x29, 0x2C),
        "DARK.control_fill_disabled = SplitButton disabled 底（SB-12——脱离 combo input_bg 口径）"
    );
    // light：#FFFFFF / #FCFCFC / #FDFDFD / #FDFDFD
    assert_eq!(
        egui_fluent2::LIGHT.control_fill_default,
        egui::Color32::from_rgb(0xFF, 0xFF, 0xFF),
        "LIGHT.control_fill_default = light rest 直算（over 白底不变白——SB-12 快照 light rest 恰零漂的底数）"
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

/// 基础 harness：SplitButton 本体 + 调用方编排（次半 clicked/open_requested
/// 置 open + flyout 锚 primary——SB-10 契约的标准编排样板）。
#[derive(Default)]
struct SbState {
    open: bool,
    primary_clicked: bool,
    secondary_clicked: bool,
    open_requested: bool,
    /// 每帧从 SplitButtonResponse.open 采样（SB-10 滞后一帧断言载体）
    open_now: bool,
}

fn build() -> egui_kittest::Harness<'static, SbState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 240.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state: &mut SbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let r = egui_fluent2::split_button(ui, "执行");
                    if r.primary.clicked() {
                        state.primary_clicked = true;
                    }
                    if r.secondary.clicked() {
                        state.secondary_clicked = true;
                        state.open = true;
                    }
                    if r.open_requested {
                        state.open_requested = true;
                    }
                    state.open_now = r.open;
                    if state.open {
                        // 弹层编排契约（SB-10）：flyout() 锚 primary Response
                        let _ = egui_fluent2::flyout(ui, &r.primary, &mut state.open, |ui| {
                            ui.label("层内容");
                        });
                    }
                });
            },
            SbState::default(),
        )
}

/// disabled harness：add_enabled_ui(false) 家族口径 + 双半 clicked 旗标
fn disabled_harness() -> egui_kittest::Harness<'static, SbState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 240.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state: &mut SbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        let r = egui_fluent2::split_button(ui, "执行");
                        if r.primary.clicked() {
                            state.primary_clicked = true;
                        }
                        if r.secondary.clicked() {
                            state.secondary_clicked = true;
                        }
                    });
                });
            },
            SbState::default(),
        )
}

/// 宽/高探针 harness：state = (文本 galley 宽, 文本行高)（drop_down_button.rs
/// 同手法——同一 Body 档字体实量；pad (11,6)、高 = 6×2 + 行高）
fn size_probe_harness() -> egui_kittest::Harness<'static, (f32, f32)> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 160.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let galley = ui.painter().layout_no_wrap(
                        "执行".to_owned(),
                        FontId::proportional(14.0),
                        egui::Color32::WHITE,
                    );
                    state.0 = galley.size().x;
                    state.1 = galley.size().y;
                    let _ = egui_fluent2::split_button(ui, "执行");
                });
            },
            (0.0, 0.0),
        )
}

// ---------------------------------------------------------------------------
// 几何 / 行为断言（10-splitbutton 测试面「几何断言」「命中区」「键盘」「开合
// 检测」「禁用」「a11y」组）
// ---------------------------------------------------------------------------

/// 几何：主半宽 = max(35, 11×2 + 文本宽)、次半宽 35、分隔 1px、
/// 高 = 6×2 + 文本行高（总高随内容不钉死）
#[test]
fn split_button_geometry_matches_spec() {
    let mut harness = size_probe_harness();
    harness.run();
    let (text_w, text_h) = *harness.state();
    let primary_rect = harness.get_by_label("执行").rect();
    let secondary_rect = harness.get_by_label("更多").rect();
    assert_eq!(
        primary_rect.width(),
        (11.0 * 2.0 + text_w).max(35.0),
        "主半宽 = max(SPLIT_BUTTON_PRIMARY_MIN_WIDTH 35, SPLIT_BUTTON_PADDING.x 11×2 + 文本宽)"
    );
    assert_eq!(
        secondary_rect.width(),
        35.0,
        "次半宽 = SPLIT_BUTTON_SECONDARY_WIDTH 35 固定"
    );
    assert_eq!(
        primary_rect.height(),
        6.0 * 2.0 + text_h,
        "总高 = SPLIT_BUTTON_PADDING.y 6×2 + 文本行高（随内容不钉死）"
    );
    assert_eq!(
        secondary_rect.height(),
        primary_rect.height(),
        "次半与主半同高"
    );
    assert!(
        (secondary_rect.left() - primary_rect.right() - 1.0).abs() <= 0.5,
        "分隔列 = SPLIT_BUTTON_DIVIDER_WIDTH 1（次半左缘 − 主半右缘）"
    );
}

/// 命中区独立：点主半只发主半信号、点次半只发次半信号（且次半开层）。
#[test]
fn primary_and_secondary_hit_zones_are_independent() {
    // 主半点击
    let mut harness = build();
    harness.get_by_label("执行").click();
    harness.run();
    harness.run(); // 双帧：点击当帧多渲染一帧（combo 家规）
    assert!(
        harness.state().primary_clicked,
        "主半 clicked = Click 信号（SB-6）"
    );
    assert!(
        !harness.state().secondary_clicked,
        "主半点击不得触发次半信号"
    );
    // 次半点击（独立 harness）
    let mut harness = build();
    harness.get_by_label("更多").click();
    harness.run();
    harness.run();
    assert!(
        harness.state().secondary_clicked,
        "次半 clicked = 开层信号（指针源）"
    );
    assert!(!harness.state().primary_clicked, "次半点击不得触发主半信号");
    assert!(harness.state().open, "调用方 open 置位（编排契约样板）");
    assert!(
        harness.query_by_label("层内容").is_some(),
        "flyout 应已开（锚 primary）"
    );
}

/// 键盘 Space（本体有焦点）= 主半激活信号（egui 聚焦 Sense::click 合成点击
/// 白得——官方 Space/Enter → OnClickPrimary 直译；键盘全钮化视觉不做，SB-4）。
#[test]
fn keyboard_space_activates_primary() {
    let mut harness = build();
    harness.get_by_label("执行").focus();
    harness.run();
    harness.key_press(egui::Key::Space);
    harness.run();
    assert!(
        harness.state().primary_clicked,
        "Space 应激活主半（Click 等价）"
    );
    assert!(!harness.state().secondary_clicked, "Space 不得误触次半信号");
}

/// Alt+Down（本体有焦点）→ open_requested = true 且 secondary 无信号
/// （信号面分离——SB-11 定稿：键盘来源与指针源并行独立、互不混流）。
#[test]
fn alt_down_requests_open_without_secondary_signal() {
    let mut harness = build();
    harness.get_by_label("执行").focus();
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
    harness.run();
    assert!(
        harness.state().open_requested,
        "Alt+Down 帧 open_requested = true（SB-11 独立字段）"
    );
    assert!(
        !harness.state().secondary_clicked,
        "键盘开层不得混流为次半指针信号（SB-11 弃「虚拟点击」案）"
    );
}

/// 开合检测（SB-10）：flyout 锚 primary 编排开层 → 推进一帧 r.open = true；
/// 关层再推进一帧 → false（滞后一帧口径——弹层 show 在本体之后的同帧）。
#[test]
fn open_field_tracks_flyout_with_one_frame_lag() {
    let mut harness = build();
    harness.get_by_label("更多").click(); // 次半点击 → 调用方 open = true
    harness.run();
    harness.run(); // 开层帧 + 弹层 sizing pass
    assert!(harness.query_by_label("层内容").is_some(), "flyout 已开");
    assert!(
        harness.state().open_now,
        "推进一帧后 r.open = true（read_response 自判）"
    );
    assert!(
        harness.get_by_label("执行").rect().width() > 0.0,
        "flyoutOpen 态本体仍在场（视觉档随 open 换档）"
    );
    // 关层（调用方持态置 false）→ 双帧后 r.open 回 false
    harness.state_mut().open = false;
    harness.run();
    harness.run();
    assert!(harness.query_by_label("层内容").is_none(), "flyout 已关");
    assert!(!harness.state().open_now, "关层推进一帧后 r.open = false");
}

/// disabled 态两半信号均无（add_enabled_ui(false) 家族口径）。
#[test]
fn disabled_clicks_do_not_trigger() {
    let mut harness = disabled_harness();
    harness.get_by_label("执行").click();
    harness.run();
    harness.get_by_label("更多").click();
    harness.run();
    assert!(!harness.state().primary_clicked, "disabled 主半点击无信号");
    assert!(
        !harness.state().secondary_clicked,
        "disabled 次半点击无信号"
    );
}

/// a11y：主半 role Button + 文本 label；次半 label =「更多」（r2-M1 定案
/// ——官方本地化 SR_SplitButtonSecondaryButtonName 的中文同法承载）。
#[test]
fn a11y_labels_are_plain_text() {
    let harness = build();
    use egui::accesskit::Role;
    let primary_node = harness.get_by_label("执行");
    assert_eq!(
        primary_node.accesskit_node().label().as_deref(),
        Some("执行"),
        "主半 label = 文本"
    );
    assert_eq!(
        primary_node.accesskit_node().role(),
        Role::Button,
        "主半 role 收敛 Button（r2-M1——accesskit 无 SplitButton 变体）"
    );
    let secondary_node = harness.get_by_label("更多");
    assert_eq!(
        secondary_node.accesskit_node().label().as_deref(),
        Some("更多"),
        "次半 label =「更多」（r2-M1 定案）"
    );
    assert_eq!(
        secondary_node.accesskit_node().role(),
        Role::Button,
        "次半 role Button"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（10-splitbutton 测试面：rest / primary hover / secondary hover /
// primary pressed / flyoutOpen / disabled 六张 dark，SB-12 后全部新基线）
// ---------------------------------------------------------------------------

fn snap_harness(
    theme: egui::Theme,
    disabled: bool,
    open: bool,
) -> egui_kittest::Harness<'static, SbState> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut SbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let r = if disabled {
                        ui.add_enabled_ui(false, |ui| egui_fluent2::split_button(ui, "执行"))
                            .inner
                    } else {
                        egui_fluent2::split_button(ui, "执行")
                    };
                    state.open = open;
                    if state.open {
                        let _ = egui_fluent2::flyout(ui, &r.primary, &mut state.open, |ui| {
                            ui.label("层内容");
                            ui.label("第二行内容");
                        });
                    }
                });
            },
            SbState::default(),
        )
}

fn snap(mut harness: egui_kittest::Harness<'static, SbState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

/// rest 态（整钮 control_fill_default 底 + 主文 text_primary + chevron
/// text_secondary + 1px border_default）
#[test]
fn snapshot_split_button_dark_rest() {
    snap(
        snap_harness(egui::Theme::Dark, false, false),
        "split-button-dark-rest",
    );
}

/// primary hover（主半 control_fill_hover、次半回落 rest 档——官方
/// SecondaryBackgroundGrid 回落直译）
#[test]
fn snapshot_split_button_dark_primary_hover() {
    let harness = snap_harness(egui::Theme::Dark, false, false);
    let center = harness.get_by_label("执行").rect().center();
    harness.hover_at(center);
    snap(harness, "split-button-dark-primary-hover");
}

/// secondary hover（次半 control_fill_hover、主半回落 rest 档——官方
/// PrimaryBackgroundGrid 回落直译）
#[test]
fn snapshot_split_button_dark_secondary_hover() {
    let harness = snap_harness(egui::Theme::Dark, false, false);
    let center = harness.get_by_label("更多").rect().center();
    harness.hover_at(center);
    snap(harness, "split-button-dark-secondary-hover");
}

/// primary pressed（主半 control_fill_pressed + 主文退 text_secondary；
/// 次半回落 rest 档）
#[test]
fn snapshot_split_button_dark_primary_pressed() {
    let harness = snap_harness(egui::Theme::Dark, false, false);
    let center = harness.get_by_label("执行").rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    snap(harness, "split-button-dark-primary-pressed");
}

/// flyoutOpen（两半同 control_fill_pressed——官方 FlyoutOpen Setter 全
/// Pressed 系直译，r1-I1；弹层贴底 gap 0）
#[test]
fn snapshot_split_button_dark_flyout_open() {
    snap(
        snap_harness(egui::Theme::Dark, false, true),
        "split-button-dark-flyout-open",
    );
}

/// disabled（整钮 control_fill_disabled + 框架 disabled 弱化 + 主文
/// text_muted——SB-12 脱离 combo input_bg 口径）
#[test]
fn snapshot_split_button_dark_disabled() {
    snap(
        snap_harness(egui::Theme::Dark, true, false),
        "split-button-dark-disabled",
    );
}
