//! button 家族断言 35 条（现役 26 + primary icon 9；40-acceptance §一）与状态
//! 快照矩阵 43 张（现役 34：filled 8 + icon 8 + flat 6 + caption 8 + standard
//! 4；另 primary icon 9——40-acceptance §二 / 10-ui 权威矩阵），共 78 个 `#[test]`。
//!
//! 确定性来源与 snapshot.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死 pixels_per_point 与主题）。
//!
//! 值前置纪律（AGENTS.md §4.4 / 50-plan 值前置块）：断言中的规格值为
//! tokens.md / 组件页逐字复制，有意与实现常量解耦——值是决策，写法是劳动。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::FontId;
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——快照渲染经此锁全局串行；纯断言测试不
/// 渲染、不受影响。cargo 对不同 test 二进制本就顺序执行，锁只需管住本文件
/// 内并发。（check_box 先例原样随迁）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

// ---------------------------------------------------------------------------
// harness（行为断言）
// ---------------------------------------------------------------------------

/// filled（enabled 可调）：A1 尺寸 / A9 聚焦
fn filled_harness(enabled: bool) -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, enabled| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let p = egui_fluent2::palette(ui.ctx().theme());
                    egui_fluent2::filled_button(ui, "保存", p.accent, *enabled);
                });
            },
            enabled,
        )
}

/// disabled filled：state = 点击旗标（resp.clicked() → true；A2 断交互）
fn disabled_filled_harness() -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, clicked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let p = egui_fluent2::palette(ui.ctx().theme());
                    let resp = egui_fluent2::filled_button(ui, "保存", p.accent, false);
                    if resp.clicked() {
                        *clicked = true;
                    }
                });
            },
            false,
        )
}

/// icon：state = 点击旗标（A3 命中区 / A4 label / A8 Enter 激活）
fn icon_harness() -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, clicked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp =
                        egui_fluent2::icon_button(ui, egui_fluent2::icon::CLOSE, 13.0, "关闭");
                    if resp.clicked() {
                        *clicked = true;
                    }
                });
            },
            false,
        )
}

/// flat：state = 点击旗标（A5 轻量档差 / A8 Space 激活）
fn flat_harness() -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, clicked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = egui_fluent2::flat_text_button(ui, "取消");
                    if resp.clicked() {
                        *clicked = true;
                    }
                });
            },
            false,
        )
}

/// A12 宽度探针：state = 文本 galley 宽（同一字体字号实量，非 Label 撞查询）
fn width_probe_harness() -> egui_kittest::Harness<'static, f32> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 120.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, text_w| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.scope(|ui| {
                        // 容器 item_spacing 归零（A12 前置条件，40-acceptance）
                        ui.style_mut().spacing.item_spacing = egui::Vec2::ZERO;
                        // 按钮文字的字体 = Style Button 档（proportional 14，
                        // style.rs 字阶表）——galley 宽度实量
                        let galley = ui.painter().layout_no_wrap(
                            "保存".to_owned(),
                            FontId::proportional(14.0),
                            egui::Color32::WHITE,
                        );
                        *text_w = galley.size().x;
                        let p = egui_fluent2::palette(ui.ctx().theme());
                        egui_fluent2::filled_button(ui, "保存", p.accent, true);
                    });
                });
            },
            0.0,
        )
}

// ---------------------------------------------------------------------------
// 断言（A1–A5 / A8–A12；A6/A7/A13 归 stage2 caption）
// ---------------------------------------------------------------------------

/// A1：filled 响应高 = 32（本库钉值——官方无钉高，坑注）
#[test]
fn a1_filled_height_is_32() {
    let harness = filled_harness(true);
    let rect = harness.get_by_label("保存").rect();
    assert_eq!(rect.height(), 32.0, "filled 高 = BUTTON_HEIGHT 32");
}

/// A2：filled enabled=false 点击不触发
#[test]
fn a2_disabled_filled_click_does_not_trigger() {
    let mut harness = disabled_filled_harness();
    harness.get_by_label("保存").click();
    harness.run();
    assert!(!*harness.state(), "disabled filled 点击不得触发 clicked");
}

/// A3：icon 命中区 26×26 方形（scope 覆盖 interact_size.y 压过主题 28 下限）
#[test]
fn a3_icon_hit_area_is_26_square() {
    let harness = icon_harness();
    let rect = harness.get_by_label("关闭").rect();
    assert_eq!(rect.width(), 26.0, "icon 命中区宽 = ICON_BUTTON_SIZE");
    assert_eq!(rect.height(), 26.0, "icon 命中区高 = ICON_BUTTON_SIZE");
}

/// A4：icon a11y label = tip 文本（WidgetInfo::labeled 覆盖 egui 默认字形串）
#[test]
fn a4_icon_label_is_tip() {
    let harness = icon_harness();
    let node = harness.get_by_label("关闭");
    assert_eq!(
        node.accesskit_node().label().as_deref(),
        Some("关闭"),
        "tip 兼作 a11y label"
    );
}

/// A5：flat 无 32 下限（轻量档差——常态 28 = 主题 interact_size.y）
#[test]
fn a5_flat_has_no_32_floor() {
    let harness = flat_harness();
    let h = harness.get_by_label("取消").rect().height();
    assert!(h < 32.0, "flat 高 {h} 应低于 BUTTON_HEIGHT(32)——轻量档差");
}

/// A8a：filled 键盘 Space 激活
#[test]
fn a8a_filled_activates_via_space() {
    let mut harness = keyboard_filled_harness();
    harness.key_press(egui::Key::Tab);
    harness.key_press(egui::Key::Space);
    harness.run();
    assert!(*harness.state(), "Space 激活 filled");
}

/// A8b：icon 键盘 Enter 激活
#[test]
fn a8b_icon_activates_via_enter() {
    let mut harness = icon_harness();
    harness.key_press(egui::Key::Tab);
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(*harness.state(), "Enter 激活 icon");
}

/// A8c：flat 键盘 Space 激活
#[test]
fn a8c_flat_activates_via_space() {
    let mut harness = flat_harness();
    harness.key_press(egui::Key::Tab);
    harness.key_press(egui::Key::Space);
    harness.run();
    assert!(*harness.state(), "Space 激活 flat");
}

/// A9：聚焦态 has_focus 生效（Tab 后 Outside 环挂点在）
#[test]
fn a9_focus_via_tab() {
    let mut harness = filled_harness(true);
    harness.key_press(egui::Key::Tab);
    harness.run();
    assert!(
        harness.get_by_label("保存").is_focused(),
        "Tab 后 filled 应持焦点"
    );
}

/// A10：hover 淡入时长常量 = 0.083（与 toggle 精确值对齐）
#[test]
fn a10_hover_anim_secs_is_083() {
    assert_eq!(egui_fluent2::BUTTON_HOVER_ANIM_SECS, 0.083);
}

/// A11：filled disabled 底色 = 官方静态灰直填（迭代㉑换轨——原 0.45 mix
/// 公式断言退役）。
///
/// 值从 overview 色值权威表逐字复制（AGENTS §4.4 值前置）：dark #404244 =
/// (64, 66, 68)（官方 `#28FFFFFF` over panel_bg 按 mix_colors 截断语义
/// 收敛实色）、light #C8C8C8 = (200, 200, 200)（恰 200.0 两口径同值）。
/// 断言钉 palette 字段本体——filled disabled 实装直填
/// `p.accent_disabled_bg`（danger/自定义 fill 同享官方灰，决策 #5）。
#[test]
fn a11_filled_disabled_fill_is_official_gray() {
    assert_eq!(
        egui_fluent2::DARK.accent_disabled_bg,
        egui::Color32::from_rgb(0x40, 0x42, 0x44),
    );
    assert_eq!(
        egui_fluent2::LIGHT.accent_disabled_bg,
        egui::Color32::from_rgb(0xC8, 0xC8, 0xC8),
    );
}

/// filled hover/pressed 新公式断言（迭代㉑换轨官方 opacity 阶梯——值前置，
/// overview 色值权威表逐字）：公式 = `mix_colors(panel_bg, fill, t)`，t 是
/// fill 权重（官方 AccentFillColorSecondary/Tertiary 画刷 Opacity 0.9/0.8
/// 的 mix 等价式，底统一传 panel_bg——overview 决策 #2/#4）；全表按本库
/// mix_colors `f32 as u8` 截断口径实算，round 参考值不入断言。
#[test]
fn filled_hover_pressed_official_opacity_ladder() {
    // dark hover @0.9 = #026FC2（截断实算 (2,111,194)——比 rest 深，方向反转）
    assert_eq!(
        egui_fluent2::mix_colors(egui_fluent2::DARK.panel_bg, egui_fluent2::DARK.accent, 0.9),
        egui::Color32::from_rgb(2, 111, 194),
    );
    // dark pressed @0.8 = #0566B0（截断实算 (5,102,176)）
    assert_eq!(
        egui_fluent2::mix_colors(egui_fluent2::DARK.panel_bg, egui_fluent2::DARK.accent, 0.8),
        egui::Color32::from_rgb(5, 102, 176),
    );
    // light pressed @0.8 = #337FC6（截断实算 (51,127,198)）
    assert_eq!(
        egui_fluent2::mix_colors(
            egui_fluent2::LIGHT.panel_bg,
            egui_fluent2::LIGHT.accent,
            0.8
        ),
        egui::Color32::from_rgb(51, 127, 198),
    );
    // light hover @0.9 = #196FBF（截断实算 (25,111,191)）——与旧式
    // mix(accent, WHITE, 0.10) 截断同值（零漂口径前提，overview 权威表注：
    // 恒等以截断为前提，round 口径两式同为 #1A6FBF 不成立）
    let light_hover_new = egui_fluent2::mix_colors(
        egui_fluent2::LIGHT.panel_bg,
        egui_fluent2::LIGHT.accent,
        0.9,
    );
    assert_eq!(light_hover_new, egui::Color32::from_rgb(25, 111, 191));
    assert_eq!(
        light_hover_new,
        egui_fluent2::mix_colors(egui_fluent2::LIGHT.accent, egui::Color32::WHITE, 0.10),
        "light hover 换轨零漂：新式与旧式截断同值",
    );
}

/// A12：filled 宽 = 文本宽 + 2×11（容器 item_spacing 归零后量）
#[test]
fn a12_filled_width_is_text_plus_padding() {
    let mut harness = width_probe_harness();
    harness.run();
    let text_w = *harness.state();
    let rect = harness.get_by_label("保存").rect();
    assert_eq!(
        rect.width(),
        text_w + 22.0,
        "filled 宽 = 文本宽 + BUTTON_PADDING.x×2"
    );
}

/// A8a 复用：filled 键盘 harness（与 filled_harness 同构 + 点击旗标 state）
fn keyboard_filled_harness() -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, clicked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let p = egui_fluent2::palette(ui.ctx().theme());
                    let resp = egui_fluent2::filled_button(ui, "保存", p.accent, true);
                    if resp.clicked() {
                        *clicked = true;
                    }
                });
            },
            false,
        )
}

// ---------------------------------------------------------------------------
// caption 断言（A6 / A7 / A13，40-acceptance §一；stage2）
// ---------------------------------------------------------------------------

/// A6/A7 复用：caption harness（固定 rect = 官方 40×28 收敛值，单一交互
/// 控件）。查询通道一律 role；kittest 可访问性名检查关闭——caption 无
/// tip/name 参数（20-api 定稿保面 v0.1.0，语义命名归调用方标题栏语境），
/// label 通道为空，Button 角色检查必触发生成期 panic，非本迭代验收面
/// （slider 先例同口径）。非 close 传 hover_bg（is_close=true 时传入值
/// 应被库定 danger_press 顶替——A7 正是要证这一点）
fn caption_harness(glyph: char, is_close: bool) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let p = egui_fluent2::palette(ui.ctx().theme());
                    egui_fluent2::caption_button_at(
                        ui,
                        egui::Rect::from_min_size(egui::pos2(50.0, 20.0), egui::vec2(40.0, 28.0)),
                        glyph,
                        10.0,
                        p.hover_bg,
                        is_close,
                    );
                });
            },
            (),
        )
}

/// caption 命中区 rect（A6 期望值——官方 40×28 收敛值）
fn caption_rect() -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(50.0, 20.0), egui::vec2(40.0, 28.0))
}

/// A6：caption 命中区 = 传入 rect（逐值相等）
#[test]
fn a6_caption_hit_area_is_passed_rect() {
    let harness = caption_harness(egui_fluent2::icon::CAPTION_MIN, false);
    let node = harness.get_by_role(egui::accesskit::Role::Button);
    assert_eq!(node.rect(), caption_rect(), "命中区 = 传入 rect 逐值相等");
}

/// A7：close hover 红底生效——传入 hover_fill 被库定 danger_press 顶替，
/// hover 收敛后填充区采样 = #C42B1C。字形居中覆盖 rect 正中（替换形字形），
/// 填充采样取中心 ±10（40 宽 rect 内、字形带外）。渲染全程持 RENDER_LOCK。
#[test]
fn a7_close_hover_red_fill() {
    let mut harness = caption_harness(egui_fluent2::icon::CAPTION_CLOSE, true);
    let center = harness
        .get_by_role(egui::accesskit::Role::Button)
        .rect()
        .center();
    harness.hover_at(center);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run(); // with_step_dt 足步收敛 hover 淡入终态
    let img = harness.render().unwrap();
    let cx = center.x.round() as i64;
    let cy = center.y.round() as i64;
    for dx in [-10i64, 10] {
        let px = img.get_pixel((cx + dx) as u32, cy as u32);
        assert_eq!(
            [px[0], px[1], px[2]],
            [0xC4, 0x2B, 0x1C],
            "close hover 填充应 = danger_press #C42B1C（传入 hover_fill 被顶替）"
        );
    }
}

/// A13：caption pressed 档 = hover 基色向 BLACK 混 12%（家族公式，双式）。
/// 因子 0.12 = button.rs `CAPTION_PRESSED_MIX`（控件专有规格层真源——自
/// indicator.rs 三常量退役迁址重立，迭代㉑决策 #6；caption 归 OS 域无官方
/// 变体锚，公式保 mix 不变）。期望值 mix_colors 语义实算（rustc 划痕脚本，
/// 非手算）：
/// 非 close 从传入 hover_fill 起混——锚 demo dark 示例 #2F2F2F：
/// 47 − 47×0.12 = 41.36 → (41, 41, 41)；
/// close 从 danger_press #C42B1C 起混：196−23.52 / 43−5.16 / 28−3.36
/// → (172, 37, 24) = #AC2518。
#[test]
fn a13_caption_pressed_mix_formulas() {
    // 非 close：从传入 hover_fill 起混（锚 demo dark 示例 #2F2F2F）
    assert_eq!(
        egui_fluent2::mix_colors(
            egui::Color32::from_rgb(0x2F, 0x2F, 0x2F),
            egui::Color32::BLACK,
            0.12
        ),
        egui::Color32::from_rgb(41, 41, 41),
    );
    // close：从 danger_press 起混（#C42B1C）
    assert_eq!(
        egui_fluent2::mix_colors(egui_fluent2::DARK.danger_press, egui::Color32::BLACK, 0.12),
        egui::Color32::from_rgb(172, 37, 24),
    );
}

/// caption 不进键盘链（10-ui：手绘 `Sense::CLICK` 常量非 focusable——
/// `Sense::click()` 方法自带 FOCUSABLE 的坑不回归；Tab 后不得持焦点）
#[test]
fn caption_not_in_tab_order() {
    let mut harness = caption_harness(egui_fluent2::icon::CAPTION_MIN, false);
    harness.key_press(egui::Key::Tab);
    harness.run();
    assert!(
        !harness
            .get_by_role(egui::accesskit::Role::Button)
            .is_focused(),
        "caption 不进 tab 序"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance §二 / 10-ui 权威表）：filled 8 + icon 8 + flat 6
// + caption 8，共 30 张。
//
// - hover 淡入 0.083s 动画拍稳定终态：with_step_dt(1/60) + max_steps(16)
//   足步推进收敛（家规）
// - pressed：raw 事件注入指针按下不释放（hover_at + drag_at，不补 drop_at）
// - focus：Tab 聚焦唯一交互控件（指针不入场，避免叠 hover）
// - disabled：filled 走自身 enabled 参直落 add_enabled(false)；icon/flat
//   走 `add_enabled_ui(false)` 包裹（家族先例）；caption 无 disabled 档
// - set_render_cursor(false) 家规；内置字体链无图标字形，icon/caption
//   快照为替换形；caption 查询通道 role（无 name 参数——slider 先例，
//   可访问性名检查关闭）
// ---------------------------------------------------------------------------

fn filled_snap(theme: egui::Theme, disabled: bool) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let p = egui_fluent2::palette(ui.ctx().theme());
                    egui_fluent2::filled_button(ui, "保存", p.accent, !disabled);
                });
            },
            (),
        )
}

fn icon_snap(theme: egui::Theme, disabled: bool) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::icon_button(ui, egui_fluent2::icon::CLOSE, 13.0, "关闭");
                    });
                });
            },
            (),
        )
}

fn flat_snap(theme: egui::Theme, disabled: bool) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::flat_text_button(ui, "取消");
                    });
                });
            },
            (),
        )
}

fn snap(mut harness: egui_kittest::Harness<'static, ()>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

fn snap_hover(
    harness: egui_kittest::Harness<'static, ()>,
    label: &str,
) -> egui_kittest::Harness<'static, ()> {
    harness.get_by_label(label).hover();
    harness
}

fn snap_pressed(
    harness: egui_kittest::Harness<'static, ()>,
    label: &str,
) -> egui_kittest::Harness<'static, ()> {
    let center = harness.get_by_label(label).rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    harness
}

fn snap_focus(harness: egui_kittest::Harness<'static, ()>) -> egui_kittest::Harness<'static, ()> {
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness
}

// ---- filled dark 5 态 + light 3 态 ----

#[test]
fn snapshot_filled_dark_rest() {
    snap(
        filled_snap(egui::Theme::Dark, false),
        "button-filled-dark-rest",
    );
}

#[test]
fn snapshot_filled_dark_hover() {
    snap(
        snap_hover(filled_snap(egui::Theme::Dark, false), "保存"),
        "button-filled-dark-hover",
    );
}

#[test]
fn snapshot_filled_dark_pressed() {
    snap(
        snap_pressed(filled_snap(egui::Theme::Dark, false), "保存"),
        "button-filled-dark-pressed",
    );
}

#[test]
fn snapshot_filled_dark_disabled() {
    snap(
        filled_snap(egui::Theme::Dark, true),
        "button-filled-dark-disabled",
    );
}

#[test]
fn snapshot_filled_dark_focus() {
    snap(
        snap_focus(filled_snap(egui::Theme::Dark, false)),
        "button-filled-dark-focus",
    );
}

#[test]
fn snapshot_filled_light_rest() {
    snap(
        filled_snap(egui::Theme::Light, false),
        "button-filled-light-rest",
    );
}

#[test]
fn snapshot_filled_light_hover() {
    snap(
        snap_hover(filled_snap(egui::Theme::Light, false), "保存"),
        "button-filled-light-hover",
    );
}

#[test]
fn snapshot_filled_light_pressed() {
    snap(
        snap_pressed(filled_snap(egui::Theme::Light, false), "保存"),
        "button-filled-light-pressed",
    );
}

// ---- icon dark 5 态 + light 3 态 ----

#[test]
fn snapshot_icon_dark_rest() {
    snap(icon_snap(egui::Theme::Dark, false), "button-icon-dark-rest");
}

#[test]
fn snapshot_icon_dark_hover() {
    snap(
        snap_hover(icon_snap(egui::Theme::Dark, false), "关闭"),
        "button-icon-dark-hover",
    );
}

#[test]
fn snapshot_icon_dark_pressed() {
    snap(
        snap_pressed(icon_snap(egui::Theme::Dark, false), "关闭"),
        "button-icon-dark-pressed",
    );
}

#[test]
fn snapshot_icon_dark_disabled() {
    snap(
        icon_snap(egui::Theme::Dark, true),
        "button-icon-dark-disabled",
    );
}

#[test]
fn snapshot_icon_dark_focus() {
    snap(
        snap_focus(icon_snap(egui::Theme::Dark, false)),
        "button-icon-dark-focus",
    );
}

#[test]
fn snapshot_icon_light_rest() {
    snap(
        icon_snap(egui::Theme::Light, false),
        "button-icon-light-rest",
    );
}

#[test]
fn snapshot_icon_light_hover() {
    snap(
        snap_hover(icon_snap(egui::Theme::Light, false), "关闭"),
        "button-icon-light-hover",
    );
}

#[test]
fn snapshot_icon_light_disabled() {
    snap(
        icon_snap(egui::Theme::Light, true),
        "button-icon-light-disabled",
    );
}

// ---- flat dark 4 态 + light 2 态 ----

#[test]
fn snapshot_flat_dark_rest() {
    snap(flat_snap(egui::Theme::Dark, false), "button-flat-dark-rest");
}

#[test]
fn snapshot_flat_dark_hover() {
    snap(
        snap_hover(flat_snap(egui::Theme::Dark, false), "取消"),
        "button-flat-dark-hover",
    );
}

#[test]
fn snapshot_flat_dark_pressed() {
    snap(
        snap_pressed(flat_snap(egui::Theme::Dark, false), "取消"),
        "button-flat-dark-pressed",
    );
}

#[test]
fn snapshot_flat_dark_disabled() {
    snap(
        flat_snap(egui::Theme::Dark, true),
        "button-flat-dark-disabled",
    );
}

#[test]
fn snapshot_flat_light_rest() {
    snap(
        flat_snap(egui::Theme::Light, false),
        "button-flat-light-rest",
    );
}

#[test]
fn snapshot_flat_light_hover() {
    snap(
        snap_hover(flat_snap(egui::Theme::Light, false), "取消"),
        "button-flat-light-hover",
    );
}

// ---- caption dark 6 态 + light 2 态 ----

fn caption_snap(
    theme: egui::Theme,
    glyph: char,
    is_close: bool,
) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_accessibility_check(false) // caption 无 name 参数——slider 先例同口径
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let p = egui_fluent2::palette(ui.ctx().theme());
                    egui_fluent2::caption_button_at(
                        ui,
                        caption_rect(),
                        glyph,
                        10.0,
                        p.hover_bg,
                        is_close,
                    );
                });
            },
            (),
        )
}

fn snap_caption_hover(
    harness: egui_kittest::Harness<'static, ()>,
) -> egui_kittest::Harness<'static, ()> {
    harness.get_by_role(egui::accesskit::Role::Button).hover();
    harness
}

fn snap_caption_pressed(
    harness: egui_kittest::Harness<'static, ()>,
) -> egui_kittest::Harness<'static, ()> {
    let center = harness
        .get_by_role(egui::accesskit::Role::Button)
        .rect()
        .center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    harness
}

#[test]
fn snapshot_caption_dark_min_rest() {
    snap(
        caption_snap(egui::Theme::Dark, egui_fluent2::icon::CAPTION_MIN, false),
        "button-caption-dark-min-rest",
    );
}

#[test]
fn snapshot_caption_dark_min_hover() {
    snap(
        snap_caption_hover(caption_snap(
            egui::Theme::Dark,
            egui_fluent2::icon::CAPTION_MIN,
            false,
        )),
        "button-caption-dark-min-hover",
    );
}

#[test]
fn snapshot_caption_dark_min_pressed() {
    snap(
        snap_caption_pressed(caption_snap(
            egui::Theme::Dark,
            egui_fluent2::icon::CAPTION_MIN,
            false,
        )),
        "button-caption-dark-min-pressed",
    );
}

#[test]
fn snapshot_caption_dark_close_rest() {
    snap(
        caption_snap(egui::Theme::Dark, egui_fluent2::icon::CAPTION_CLOSE, true),
        "button-caption-dark-close-rest",
    );
}

#[test]
fn snapshot_caption_dark_close_hover() {
    snap(
        snap_caption_hover(caption_snap(
            egui::Theme::Dark,
            egui_fluent2::icon::CAPTION_CLOSE,
            true,
        )),
        "button-caption-dark-close-hover",
    );
}

#[test]
fn snapshot_caption_dark_close_pressed() {
    snap(
        snap_caption_pressed(caption_snap(
            egui::Theme::Dark,
            egui_fluent2::icon::CAPTION_CLOSE,
            true,
        )),
        "button-caption-dark-close-pressed",
    );
}

#[test]
fn snapshot_caption_light_min_hover() {
    snap(
        snap_caption_hover(caption_snap(
            egui::Theme::Light,
            egui_fluent2::icon::CAPTION_MIN,
            false,
        )),
        "button-caption-light-min-hover",
    );
}

#[test]
fn snapshot_caption_light_close_hover() {
    snap(
        snap_caption_hover(caption_snap(
            egui::Theme::Light,
            egui_fluent2::icon::CAPTION_CLOSE,
            true,
        )),
        "button-caption-light-close-hover",
    );
}

// ---------------------------------------------------------------------------
// standard_button（迭代㉖ PC-5 新立——官方标准钮档 DefaultButtonStyle 补齐；
// 同档同源先例 drop_down_button）。断言（值前置，10-preset-cards.md
// standard_button 节四态色档表逐字）：rest 底 control_fill_default +
// 字 text_primary / hover 底 control_fill_hover + 字 text_primary /
// pressed 底 control_fill_pressed + 字收敛 text_secondary（官方
// TextFillSecondary）/ disabled 底 control_fill_disabled（直填不进插值链）
// + 字 text_muted；描边 border_default；clicked()。
//
// 底色 = 像素采样（A7 先例通道——淡入收敛终态、中心列文字带外点）；
// 前景 = rect 内期望色存在性扫描（笔画核心纯色像素——dark text_primary
// #E8EAED 与 text_secondary #9AA0A6 区分 78 阶，抗锯齿不吞核心像素）；
// disabled 前景被框架 0.5 弱化不进像素断言——槽值本体断言（A11 先例）+
// 快照承担。
// ---------------------------------------------------------------------------

/// standard_button harness（淡入收敛配置家族口径）。
fn standard_snap_harness(theme: egui::Theme, disabled: bool) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    if disabled {
                        // disabled 快照走 add_enabled_ui（icon/flat 家族先例）
                        ui.add_enabled_ui(false, |ui| {
                            egui_fluent2::standard_button(ui, "标准");
                        });
                    } else {
                        egui_fluent2::standard_button(ui, "标准");
                    }
                });
            },
            (),
        )
}

/// 行为 harness：clicked() 旗标（disabled 变体不挂 flag——A2 先例口径）。
fn standard_click_harness() -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, clicked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = egui_fluent2::standard_button(ui, "标准");
                    if resp.clicked() {
                        *clicked = true;
                    }
                });
            },
            false,
        )
}

fn standard_disabled_click_harness() -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, clicked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        let resp = egui_fluent2::standard_button(ui, "标准");
                        if resp.clicked() {
                            *clicked = true;
                        }
                    });
                });
            },
            false,
        )
}

/// 宽度探针 harness（A12 同手法——Button 档字体实量文本宽）。
fn standard_width_probe_harness() -> egui_kittest::Harness<'static, f32> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 120.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, text_w| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.scope(|ui| {
                        ui.style_mut().spacing.item_spacing = egui::Vec2::ZERO;
                        let galley = ui.painter().layout_no_wrap(
                            "标准".to_owned(),
                            FontId::proportional(14.0),
                            egui::Color32::WHITE,
                        );
                        *text_w = galley.size().x;
                        egui_fluent2::standard_button(ui, "标准");
                    });
                });
            },
            0.0,
        )
}

/// 高 = BUTTON_HEIGHT 32（几何复用现役——零新几何常量）。
#[test]
fn sb_height_is_32() {
    let harness = standard_snap_harness(egui::Theme::Dark, false);
    let rect = harness.get_by_label("标准").rect();
    assert_eq!(rect.height(), 32.0, "standard 高 = BUTTON_HEIGHT 32");
}

/// 宽 = 文本宽 + BUTTON_PADDING 2×11（纯文本钮——与 drop_down_button 的
/// 差距就是 CHEVRON_GAP+CHEVRON_SIZE 两项；1px 描边内沿画不扩外沿）。
#[test]
fn sb_width_is_text_plus_padding() {
    let mut harness = standard_width_probe_harness();
    harness.run();
    let text_w = *harness.state();
    let rect = harness.get_by_label("标准").rect();
    assert_eq!(
        rect.width(),
        text_w + 22.0,
        "standard 宽 = 文本宽 + BUTTON_PADDING.x×2"
    );
}

/// clicked() 触发（Tab/Space/Enter 白得 egui::Button——行为断言走鼠标点击）。
#[test]
fn sb_click_fires() {
    let mut harness = standard_click_harness();
    harness.get_by_label("标准").click();
    harness.run();
    assert!(*harness.state(), "standard clicked() 应触发");
}

/// disabled 点击不触发（add_enabled_ui 家族口径）。
#[test]
fn sb_disabled_click_does_not_trigger() {
    let mut harness = standard_disabled_click_harness();
    harness.get_by_label("标准").click();
    harness.run();
    assert!(!harness.state(), "disabled standard 点击不得触发");
}

/// rect 内期望 RGB 存在性扫描（前景色断言通道）。
fn rect_contains_rgb(img: &image::RgbaImage, rect: egui::Rect, rgb: [u8; 3]) -> bool {
    let x0 = rect.min.x.round().max(0.0) as u32;
    let x1 = rect.max.x.round() as u32;
    let y0 = rect.min.y.round().max(0.0) as u32;
    let y1 = rect.max.y.round() as u32;
    for y in y0..=y1.min(img.height().saturating_sub(1)) {
        for x in x0..=x1.min(img.width().saturating_sub(1)) {
            let px = img.get_pixel(x, y);
            if [px[0], px[1], px[2]] == rgb {
                return true;
            }
        }
    }
    false
}

/// rest 态（收敛 factor 0）：底 = control_fill_default、字 = text_primary。
#[test]
fn sb_rest_fill_is_control_fill_default_text_primary() {
    let mut harness = standard_snap_harness(egui::Theme::Dark, false);
    let rect = harness.get_by_label("标准").rect();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    let img = harness.render().unwrap();
    // 底色采样：中心列、文字带外（顶缘内 3px——描边内沿 1px、圆角带外）
    let px = img.get_pixel(rect.center().x.round() as u32, (rect.min.y + 3.0) as u32);
    assert_eq!(
        [px[0], px[1], px[2]],
        [0x2A, 0x2C, 0x2F],
        "rest 底 = DARK.control_fill_default"
    );
    assert_eq!(
        egui_fluent2::DARK.control_fill_default,
        egui::Color32::from_rgb(0x2A, 0x2C, 0x2F),
        "槽值本体复核（值前置逐字——tests/palette.rs 已钉，此处防断言源漂移）"
    );
    // 前景存在性：text_primary #E8EAED 在、text_secondary #9AA0A6 不在
    assert!(
        rect_contains_rgb(&img, rect, [0xE8, 0xEA, 0xED]),
        "rest 字 = text_primary（存在性）"
    );
    assert!(
        !rect_contains_rgb(&img, rect, [0x9A, 0xA0, 0xA6]),
        "rest 字不应是 text_secondary"
    );
}

/// hover 态（淡入收敛 factor 1）：底 = control_fill_hover、字 = text_primary。
#[test]
fn sb_hover_fill_is_control_fill_hover_text_primary() {
    let mut harness = standard_snap_harness(egui::Theme::Dark, false);
    harness.get_by_label("标准").hover();
    let rect = harness.get_by_label("标准").rect();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run(); // with_step_dt 足步收敛 hover 淡入终态
    let img = harness.render().unwrap();
    let px = img.get_pixel(rect.center().x.round() as u32, (rect.min.y + 3.0) as u32);
    assert_eq!(
        [px[0], px[1], px[2]],
        [0x30, 0x31, 0x34],
        "hover 底 = DARK.control_fill_hover（淡入收敛终态）"
    );
    assert!(
        rect_contains_rgb(&img, rect, [0xE8, 0xEA, 0xED]),
        "hover 字 = text_primary（不退档）"
    );
}

/// pressed 态：底 = control_fill_pressed、字收敛 text_secondary（官方
/// TextFillSecondary——同档先例 drop_down_button 三元判定逐字）。
#[test]
fn sb_pressed_fill_is_control_fill_pressed_text_secondary() {
    let mut harness = standard_snap_harness(egui::Theme::Dark, false);
    let center = harness.get_by_label("标准").rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    let rect = harness.get_by_label("标准").rect();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    let img = harness.render().unwrap();
    let px = img.get_pixel(rect.center().x.round() as u32, (rect.min.y + 3.0) as u32);
    assert_eq!(
        [px[0], px[1], px[2]],
        [0x24, 0x26, 0x29],
        "pressed 底 = DARK.control_fill_pressed"
    );
    assert!(
        rect_contains_rgb(&img, rect, [0x9A, 0xA0, 0xA6]),
        "pressed 字收敛 text_secondary"
    );
    assert!(
        !rect_contains_rgb(&img, rect, [0xE8, 0xEA, 0xED]),
        "pressed 字不应残留 text_primary"
    );
}

/// disabled 档：底直填 control_fill_disabled 不进插值链（实装
/// `ui.add_enabled(false, frame.fill(p.control_fill_disabled))`——A11
/// filled 先例同款钉槽值本体）；字 text_muted（框架 disabled_alpha 弱化，
/// 快照承担视觉）。值前置：dark #27292C / light #FDFDFD（与 pressed 同值
/// 收敛——10-preset-cards 出处表）。
#[test]
fn sb_disabled_fill_is_control_fill_disabled() {
    assert_eq!(
        egui_fluent2::DARK.control_fill_disabled,
        egui::Color32::from_rgb(0x27, 0x29, 0x2C),
    );
    assert_eq!(
        egui_fluent2::LIGHT.control_fill_disabled,
        egui::Color32::from_rgb(0xFD, 0xFD, 0xFD),
    );
    assert_eq!(
        egui_fluent2::DARK.text_muted,
        egui::Color32::from_rgb(0x5F, 0x63, 0x68),
        "disabled 字槽 text_muted（实装引用名钉定——弱化合成归快照）"
    );
}

/// 描边 1px border_default（Default 档定义特征——DD-7 同档钉值手法）：
/// rest 态顶缘带扫描存在 border_default 像素（中心列 ±2px 带——描边带与
/// 像素网格有半像素级偏移，定点采样不稳；窗口内 border_default 唯一来源
/// 是按钮描边——panel_bg #1D1F22 / 底 #2A2C2F 均异色，存在性即等价）。
#[test]
fn sb_stroke_is_border_default() {
    let mut harness = standard_snap_harness(egui::Theme::Dark, false);
    let rect = harness.get_by_label("标准").rect();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    let img = harness.render().unwrap();
    // 顶缘中心列 ±2px 带扫描（圆角带外）
    let cx = rect.center().x.round() as i64;
    let mut found = false;
    for dy in -2i64..=2 {
        let y = (rect.min.y.round() as i64 + dy).max(0) as u32;
        let px = img.get_pixel(cx as u32, y);
        if [px[0], px[1], px[2]] == [0x2C, 0x2F, 0x33] {
            found = true;
        }
    }
    assert!(
        found,
        "rest 顶缘带应存在 border_default 描边像素（#2C2F33）"
    );
}

/// 快照矩阵：dark rest / hover / pressed / disabled 四张（button 家族快照
/// 惯例含 disabled 张——r3-M3-M1 补全四态；同档先例 drop_down_button
/// 5 张减 open 加 disabled 对齐）。
#[test]
fn snapshot_standard_dark_rest() {
    let mut harness = standard_snap_harness(egui::Theme::Dark, false);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("button-standard-dark-rest");
}

#[test]
fn snapshot_standard_dark_hover() {
    let mut harness = standard_snap_harness(egui::Theme::Dark, false);
    harness.get_by_label("标准").hover();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("button-standard-dark-hover");
}

#[test]
fn snapshot_standard_dark_pressed() {
    let mut harness = standard_snap_harness(egui::Theme::Dark, false);
    let center = harness.get_by_label("标准").rect().center();
    harness.hover_at(center);
    harness.drag_at(center);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("button-standard-dark-pressed");
}

#[test]
fn snapshot_standard_dark_disabled() {
    let mut harness = standard_snap_harness(egui::Theme::Dark, true);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("button-standard-dark-disabled");
}

// ---------------------------------------------------------------------------
// primary_icon_button（主色图标钮——行内最重要的那一个动作，点一下触发
// 一次；与 icon_button 同壳同签名，唯色档为 accent 实底）：断言 9 条
// （F 4 + K 5）+ 快照 9 张（40-acceptance §一 / §二）。
//
// 测试先行口径（断言先于实现落盘）：F1–F4 是主红项——本批新行为是
// accent 色档（四态底色），最小桩期红（红因 = 桩转调 icon_button、底色
// 读到标准档色，不等于 accent 系期望值）；K1–K5 是同壳先例锚——锚结构
// 正确性与行为继承（几何 / 无障碍名与一次性语义 / 键盘 / tooltip / 禁用
// 口径），经转调白得、最小桩期即绿，不充当新功能的红证据，常驻防回归。
// 九张快照在最小桩期红（红因 = 缺基线）——基线待实现转绿后生成（次序
// 是硬约束：桩态下生成会把标准色记成「正确」）。
//
// 采样口径（10-ui §9）：底色取双锚——锚 A（中心列、顶缘内 3px）与锚 B
// （左缘内 3px、中行），两锚都必须等于该格期望字面；钮心不可采样（内置
// 替换形是空心矩形，正中是空盒内腔）。rest / hover / pressed 是不透明
// 直填、精确相等；disabled 是框架 0.5 弱化后的合成值、逐通道容差 ±2。
// 每格另断「不等于标准 icon_button 同态底色字面」——判别锚。
//
// 夹具豁免面：零需求。本件 tip 必填、夹具 tip 非空，转调桩亦同——钮
// 有名，kittest 无名控件检查全部走缺省，不出现 with_accessibility_check
// (false)。驱动统一按角色（query_by_role(Role::Button)——夹具内只有
// 一个 Button）；K1 同框载体有两枚钮，rect 走 state 取，不走节点查询。
// ---------------------------------------------------------------------------

// ==== primary_icon_button 权威值逐字（tokens.md 颜色表 / accent 交互档节；10-ui §9.2）====

// 几何（组件页 icon 节 26×26）
const PI_HIT_SIZE: f32 = 26.0;

// accent 实底三态——不透明直填，精确相等（dark / light）
const PI_D_REST: [u8; 3] = [0x00, 0x78, 0xD4]; // accent #0078D4
const PI_D_HOVER: [u8; 3] = [0x02, 0x6F, 0xC2]; // mix 0.9 截断 #026FC2
const PI_D_PRESSED: [u8; 3] = [0x05, 0x66, 0xB0]; // mix 0.8 截断 #0566B0
const PI_L_REST: [u8; 3] = [0x00, 0x5F, 0xB8]; // accent #005FB8
const PI_L_HOVER: [u8; 3] = [0x19, 0x6F, 0xBF]; // mix 0.9 截断 #196FBF
const PI_L_PRESSED: [u8; 3] = [0x33, 0x7F, 0xC6]; // mix 0.8 截断 #337FC6

// disabled 档——框架弱化合成值，逐通道容差（accent_disabled_bg × 框架 0.5 弱化
// over panel_bg；推导与实测见 10-ui §3）
const PI_D_DISABLED: [u8; 3] = [0x2E, 0x30, 0x33]; // #404244 over #1D1F22 → #2E3033
const PI_L_DISABLED: [u8; 3] = [0xE3, 0xE3, 0xE3]; // #C8C8C8 over #FFFFFF → #E3E3E3
const PI_DISABLED_TOL: u8 = 2;

// 判别锚——标准 icon_button 同态底色（转调桩的采样值：桩期必红的原因）
const STD_D_REST: [u8; 3] = [0x1D, 0x1F, 0x22]; // panel_bg（rest 全透明）
const STD_D_HOVER: [u8; 3] = [0x26, 0x28, 0x2C]; // hover_bg
const STD_D_PRESSED: [u8; 3] = [0x2C, 0x2F, 0x33]; // pressed_bg
const STD_L_REST: [u8; 3] = [0xFF, 0xFF, 0xFF];
const STD_L_HOVER: [u8; 3] = [0xEC, 0xEE, 0xF0];
const STD_L_PRESSED: [u8; 3] = [0xE2, 0xE4, 0xE8];

// 夹具内容对（与 demo 同款）
const PI_GLYPH: char = egui_fluent2::icon::CHECKMARK;
const PI_FONT_SIZE: f32 = 13.0;
const PI_TIP: &str = "确认";

/// 像素载体（载体 P）：窗 280×80 + common 快照驱动面（像素断言的字体源
/// 路由随快照走——兜底模式内置字体链）+ 淡入收敛配置家族口径。state =
/// 钮 rect（闭包直写，不走节点查询）；`disabled` 外层断交互包裹。
fn pi_px_harness(theme: egui::Theme, disabled: bool) -> egui_kittest::Harness<'static, egui::Rect> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, rect| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        let resp =
                            egui_fluent2::primary_icon_button(ui, PI_GLYPH, PI_FONT_SIZE, PI_TIP);
                        *rect = resp.rect;
                    });
                });
            },
            egui::Rect::NOTHING,
        )
}

/// 收敛渲染拍：渲染全程持 RENDER_LOCK + 关合成光标，`run()` 足步收敛
/// 淡入终态；返回（渲染图，state 里的钮 rect）。
fn pi_render(
    harness: &mut egui_kittest::Harness<'static, egui::Rect>,
) -> (image::RgbaImage, egui::Rect) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    (harness.render().unwrap(), *harness.state())
}

/// 双锚采样（10-ui §9.1）：锚 A = 中心列、顶缘内 3px（现役 sb_* 同点）；
/// 锚 B = 左缘内 3px、中行。两点都在字形墨迹带与圆角带之外。返回
/// （锚 A，锚 B）的 RGB。
fn pi_sample(img: &image::RgbaImage, rect: egui::Rect) -> ([u8; 3], [u8; 3]) {
    let a = img.get_pixel(rect.center().x.round() as u32, (rect.min.y + 3.0) as u32);
    let b = img.get_pixel((rect.min.x + 3.0) as u32, rect.center().y.round() as u32);
    ([a[0], a[1], a[2]], [b[0], b[1], b[2]])
}

/// 像素探针：RGB 三通道各自与期望差 ≤ `tol`（tests/check_box.rs
/// `assert_px` 同法）——disabled 是框架弱化合成值，要过图形后端的混合
/// 舍入，不给精确相等。
#[track_caller]
fn assert_px_tol(actual: [u8; 3], expect: [u8; 3], tol: u8) {
    if (0..3).any(|i| actual[i].abs_diff(expect[i]) > tol) {
        panic!(
            "像素读到 #{:02X}{:02X}{:02X}，期望 #{:02X}{:02X}{:02X}（逐通道容差 {tol}）",
            actual[0], actual[1], actual[2], expect[0], expect[1], expect[2]
        );
    }
}

/// 四锚读数留痕——红档逐条红因的对照面（失败输出与 --nocapture 下可见）。
fn pi_trace(state: &str, dark: ([u8; 3], [u8; 3]), light: ([u8; 3], [u8; 3])) {
    eprintln!(
        "[pi {state}] dark A={:02X?} B={:02X?} / light A={:02X?} B={:02X?}",
        dark.0, dark.1, light.0, light.1
    );
}

/// rest：直拍。
fn pi_rest_px(theme: egui::Theme) -> ([u8; 3], [u8; 3]) {
    let mut harness = pi_px_harness(theme, false);
    let (img, rect) = pi_render(&mut harness);
    pi_sample(&img, rect)
}

/// hover：按角色 hover 后收敛渲染拍。
fn pi_hover_px(theme: egui::Theme) -> ([u8; 3], [u8; 3]) {
    let mut harness = pi_px_harness(theme, false);
    harness
        .query_by_role(egui::accesskit::Role::Button)
        .unwrap()
        .hover();
    let (img, rect) = pi_render(&mut harness);
    pi_sample(&img, rect)
}

/// pressed：按下不释放（hover_at + drag_at，无对应 drop_at——现役
/// snap_pressed 同手法）后收敛渲染拍；驱动点取角色节点 rect 的中心。
fn pi_pressed_px(theme: egui::Theme) -> ([u8; 3], [u8; 3]) {
    let mut harness = pi_px_harness(theme, false);
    let center = harness
        .query_by_role(egui::accesskit::Role::Button)
        .unwrap()
        .rect()
        .center();
    harness.hover_at(center);
    harness.drag_at(center);
    let (img, rect) = pi_render(&mut harness);
    pi_sample(&img, rect)
}

/// disabled：add_enabled_ui(false) 包裹，直拍。
fn pi_disabled_px(theme: egui::Theme) -> ([u8; 3], [u8; 3]) {
    let mut harness = pi_px_harness(theme, true);
    let (img, rect) = pi_render(&mut harness);
    pi_sample(&img, rect)
}

// ---- F 组：四态底色像素（主红项——载体 P，每条 dark + light）----

/// F1（主红项）：rest 底 == accent（dark #0078D4 / light #005FB8），锚 A、
/// 锚 B 精确相等；且 != panel_bg（#1D1F22 / #FFFFFF——标准图标钮 rest 全
/// 透明）。抓：rest 底不是 accent 实底（整函数转调回 icon_button / rest
/// 底色错档 / 淡入链错用透明度致 rest 全透明）。
#[test]
fn pi_rest_fill_is_accent() {
    let dark = pi_rest_px(egui::Theme::Dark);
    let light = pi_rest_px(egui::Theme::Light);
    let (d_a, d_b) = dark;
    let (l_a, l_b) = light;
    pi_trace("rest", dark, light);
    // F1 rest（直拍）
    assert_eq!(d_a, PI_D_REST);
    assert_eq!(d_b, PI_D_REST);
    assert_ne!(d_a, STD_D_REST);
    assert_eq!(l_a, PI_L_REST);
    assert_eq!(l_b, PI_L_REST);
    assert_ne!(l_a, STD_L_REST);
}

/// F2（主红项）：hover 底 == mix 0.9 截断（dark #026FC2 / light #196FBF，
/// 淡入收敛终态），锚 A、锚 B 精确相等；且 != hover_bg（#26282C /
/// #ECEEF0）。抓：hover 档丢、opacity 阶梯系数错或互换。
#[test]
fn pi_hover_fill_is_accent_opacity_0_9() {
    let dark = pi_hover_px(egui::Theme::Dark);
    let light = pi_hover_px(egui::Theme::Light);
    let (d_a, d_b) = dark;
    let (l_a, l_b) = light;
    pi_trace("hover", dark, light);
    // F2 hover（淡入收敛终态）
    assert_eq!(d_a, PI_D_HOVER);
    assert_eq!(d_b, PI_D_HOVER);
    assert_ne!(d_a, STD_D_HOVER);
    assert_eq!(l_a, PI_L_HOVER);
    assert_eq!(l_b, PI_L_HOVER);
    assert_ne!(l_a, STD_L_HOVER);
}

/// F3（主红项）：pressed 底 == mix 0.8 截断（dark #0566B0 / light #337FC6，
/// 按下不放收敛终态），锚 A、锚 B 精确相等；且 != pressed_bg（#2C2F33 /
/// #E2E4E8）。抓：pressed 档丢、opacity 阶梯系数错或互换。
#[test]
fn pi_pressed_fill_is_accent_opacity_0_8() {
    let dark = pi_pressed_px(egui::Theme::Dark);
    let light = pi_pressed_px(egui::Theme::Light);
    let (d_a, d_b) = dark;
    let (l_a, l_b) = light;
    pi_trace("pressed", dark, light);
    // F3 pressed（按下不放收敛终态）
    assert_eq!(d_a, PI_D_PRESSED);
    assert_eq!(d_b, PI_D_PRESSED);
    assert_ne!(d_a, STD_D_PRESSED);
    assert_eq!(l_a, PI_L_PRESSED);
    assert_eq!(l_b, PI_L_PRESSED);
    assert_ne!(l_a, STD_L_PRESSED);
}

/// F4（主红项）：disabled 底 == 框架弱化合成值（dark #2E3033 / light
/// #E3E3E3——accent_disabled_bg 过框架 0.5 弱化盖在 panel_bg 上），锚 A、
/// 锚 B 逐通道容差 ±2；且 != panel_bg。容差远小于判别间距（合成值与
/// 面板底差 17 阶 dark / 28 阶 light）。抓：disabled 走了 enabled 链、
/// 禁用直填色错、框架弱化机制或系数变化（哨兵——红即留档报主控，不放
/// 宽容差）。
#[test]
fn pi_disabled_fill_is_faded_official_gray() {
    let dark = pi_disabled_px(egui::Theme::Dark);
    let light = pi_disabled_px(egui::Theme::Light);
    let (d_a, d_b) = dark;
    let (l_a, l_b) = light;
    pi_trace("disabled", dark, light);
    // F4 disabled（合成值带 ±2 + 判别锚）
    assert_px_tol(d_a, PI_D_DISABLED, PI_DISABLED_TOL);
    assert_px_tol(d_b, PI_D_DISABLED, PI_DISABLED_TOL);
    assert_ne!(d_a, STD_D_REST);
    assert_px_tol(l_a, PI_L_DISABLED, PI_DISABLED_TOL);
    assert_px_tol(l_b, PI_L_DISABLED, PI_DISABLED_TOL);
    assert_ne!(l_a, STD_L_REST);
}

// ---- K 组：同壳先例锚（最小桩期即绿——载体 B）----

/// 行为载体（载体 B）：窗 280×80 + install_styles——现役 `icon_harness`
/// 同构。state = 点击计数（resp.clicked() 时 +1）。无名控件检查走缺省
/// （钮 label = tip，有名）。
fn pi_click_harness() -> egui_kittest::Harness<'static, u32> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, clicks| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp =
                        egui_fluent2::primary_icon_button(ui, PI_GLYPH, PI_FONT_SIZE, PI_TIP);
                    if resp.clicked() {
                        *clicks += 1;
                    }
                });
            },
            0,
        )
}

/// 行为载体·禁用变体（K5）：add_enabled_ui(false) 包裹，state = 点击计数。
fn pi_disabled_click_harness() -> egui_kittest::Harness<'static, u32> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, clicks| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        let resp =
                            egui_fluent2::primary_icon_button(ui, PI_GLYPH, PI_FONT_SIZE, PI_TIP);
                        if resp.clicked() {
                            *clicks += 1;
                        }
                    });
                });
            },
            0,
        )
}

/// 同框载体（K1）：`ui.horizontal` 内同 glyph 同字号的 icon_button（对照）
/// 与 primary_icon_button 并排；state = 两钮 rect（对照钮，主色钮）——
/// 两枚 Button 同框，按角色查会遇多匹配 panic，rect 由闭包写进 state。
fn pi_same_shell_harness() -> egui_kittest::Harness<'static, (egui::Rect, egui::Rect)> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, (std_rect, rect)| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        *std_rect =
                            egui_fluent2::icon_button(ui, PI_GLYPH, PI_FONT_SIZE, "对照").rect;
                        let resp =
                            egui_fluent2::primary_icon_button(ui, PI_GLYPH, PI_FONT_SIZE, PI_TIP);
                        *rect = resp.rect;
                    });
                });
            },
            (egui::Rect::NOTHING, egui::Rect::NOTHING),
        )
}

/// K1（同壳锚）：rect 宽高 == 26.0 / 26.0，且与同框 icon_button（同 glyph
/// 同字号）的 rect 宽高逐值相等——26 写字面（不引用实现常量，否则几何
/// 变异会被断言跟随而逃逸）。最小桩期即绿：转调桩几何即终版；常驻防
/// 命中区退回 26×28（主题下限）与两件布局漂移。
#[test]
fn pi_hit_area_is_26_square_same_shell() {
    let mut harness = pi_same_shell_harness();
    harness.run();
    let (std_rect, rect) = *harness.state();
    assert_eq!(rect.width(), PI_HIT_SIZE);
    assert_eq!(rect.height(), PI_HIT_SIZE);
    assert_eq!(rect.size(), std_rect.size());
}

/// K2（结构锚）：role == Button、label == tip（tip 必填义务的落地——
/// 无障碍名 = tip）、toggled() == None（一次性动作无 Toggled 通道——与
/// 纯图标双态钮的分野）。最小桩期即绿：经转调白得；常驻防 label 非 tip
/// 与误并双态内核。
#[test]
fn pi_role_label_and_one_shot_channel() {
    let mut harness = pi_click_harness();
    harness.run();
    let node = harness
        .query_by_role(egui::accesskit::Role::Button)
        .unwrap()
        .accesskit_node();
    assert_eq!(node.role(), egui::accesskit::Role::Button);
    assert_eq!(node.label().as_deref(), Some(PI_TIP));
    assert_eq!(node.toggled(), None);
}

/// K3（行为继承锚）：Tab 后钮持焦点（Outside 焦点环的绘制挂点在）；
/// 随后 Space 激活一次（计数 1）；另一 harness Tab + Enter 激活一次
/// （计数 1）。最小桩期即绿：键盘链经现役壳白得（button_atom 的
/// Sense::click() 自带 FOCUSABLE）。
#[test]
fn pi_keyboard_space_and_enter_activate() {
    let mut harness = pi_click_harness();
    harness.key_press(egui::Key::Tab);
    harness.run();
    let focused = harness
        .query_by_role(egui::accesskit::Role::Button)
        .unwrap()
        .is_focused();
    harness.key_press(egui::Key::Space);
    harness.run();
    let clicks = harness.state();
    assert!(focused);
    assert_eq!(*clicks, 1);
    // 另一 harness：Tab + Enter
    let mut harness = pi_click_harness();
    harness.key_press(egui::Key::Tab);
    harness.key_press(egui::Key::Enter);
    harness.run();
    let clicks = harness.state();
    assert_eq!(*clicks, 1);
}

/// K4（行为继承锚）：hover 后 run() ×4（tooltip 延迟链收敛——
/// toggle_button `a_pure_glyph_toggle_hover_shows_tooltip` 先例口径）→
/// Role::Tooltip 节点在，且带 tip 名的节点恰 2 个（钮 + 弹层标签——弹层
/// 文字 = tip）。最小桩期即绿：tooltip 通道经转调白得。
#[test]
fn pi_hover_shows_tooltip() {
    let mut harness = pi_click_harness();
    harness.run();
    harness
        .query_by_role(egui::accesskit::Role::Button)
        .unwrap()
        .hover();
    for _ in 0..4 {
        harness.run();
    }
    assert!(
        harness
            .query_by_role(egui::accesskit::Role::Tooltip)
            .is_some()
    );
    assert_eq!(harness.query_all_by_label(PI_TIP).count(), 2);
}

/// K5（行为继承锚）：add_enabled_ui(false) 包裹下节点报禁用（启用与否
/// 走外层——函数无 enabled 参），点击后计数 0（禁用断交互）。最小桩期
/// 即绿：禁用语义经 ui.add_enabled 白得。
#[test]
fn pi_disabled_click_does_not_trigger() {
    let mut harness = pi_disabled_click_harness();
    harness
        .query_by_role(egui::accesskit::Role::Button)
        .unwrap()
        .click();
    harness.run();
    let disabled = harness
        .query_by_role(egui::accesskit::Role::Button)
        .unwrap()
        .accesskit_node()
        .is_disabled();
    let clicks = harness.state();
    assert!(disabled);
    assert_eq!(*clicks, 0);
}

// ---------------------------------------------------------------------------
// primary icon 快照 9 张：dark 5 态（rest / hover / pressed / disabled /
// focus）+ light 4 态（rest / hover / pressed / disabled）。函数名统一含
// snapshot_primary_icon——更新模式按名字过滤的依据（现役 60 个测试名零
// 命中）。驱动同现役快照矩阵节：hover / pressed 按角色新写（现役
// snap_hover / snap_pressed 按标签寻址，不改）；focus 复用 snap_focus
// （只按键、与标签无关）；落盘走现役 snap。
// ---------------------------------------------------------------------------

/// 快照载体：`icon_snap` 镜像——窗 280×80 + 主题 + common 快照驱动面 +
/// 淡入收敛配置；`disabled` 外层断交互包裹。
fn pi_snap(theme: egui::Theme, disabled: bool) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::primary_icon_button(ui, PI_GLYPH, PI_FONT_SIZE, PI_TIP);
                    });
                });
            },
            (),
        )
}

/// hover 驱动（按角色）。
fn pi_snap_hover(
    harness: egui_kittest::Harness<'static, ()>,
) -> egui_kittest::Harness<'static, ()> {
    harness
        .query_by_role(egui::accesskit::Role::Button)
        .unwrap()
        .hover();
    harness
}

/// pressed 驱动（按角色，按下不释放）。
fn pi_snap_pressed(
    harness: egui_kittest::Harness<'static, ()>,
) -> egui_kittest::Harness<'static, ()> {
    let center = harness
        .query_by_role(egui::accesskit::Role::Button)
        .unwrap()
        .rect()
        .center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    harness
}

// ---- dark 5 态 ----

#[test]
fn snapshot_primary_icon_dark_rest() {
    snap(
        pi_snap(egui::Theme::Dark, false),
        "button-primary-icon-dark-rest",
    );
}

#[test]
fn snapshot_primary_icon_dark_hover() {
    snap(
        pi_snap_hover(pi_snap(egui::Theme::Dark, false)),
        "button-primary-icon-dark-hover",
    );
}

#[test]
fn snapshot_primary_icon_dark_pressed() {
    snap(
        pi_snap_pressed(pi_snap(egui::Theme::Dark, false)),
        "button-primary-icon-dark-pressed",
    );
}

#[test]
fn snapshot_primary_icon_dark_disabled() {
    snap(
        pi_snap(egui::Theme::Dark, true),
        "button-primary-icon-dark-disabled",
    );
}

#[test]
fn snapshot_primary_icon_dark_focus() {
    snap(
        snap_focus(pi_snap(egui::Theme::Dark, false)),
        "button-primary-icon-dark-focus",
    );
}

// ---- light 4 态 ----

#[test]
fn snapshot_primary_icon_light_rest() {
    snap(
        pi_snap(egui::Theme::Light, false),
        "button-primary-icon-light-rest",
    );
}

#[test]
fn snapshot_primary_icon_light_hover() {
    snap(
        pi_snap_hover(pi_snap(egui::Theme::Light, false)),
        "button-primary-icon-light-hover",
    );
}

#[test]
fn snapshot_primary_icon_light_pressed() {
    snap(
        pi_snap_pressed(pi_snap(egui::Theme::Light, false)),
        "button-primary-icon-light-pressed",
    );
}

#[test]
fn snapshot_primary_icon_light_disabled() {
    snap(
        pi_snap(egui::Theme::Light, true),
        "button-primary-icon-light-disabled",
    );
}
