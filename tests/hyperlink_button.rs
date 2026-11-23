//! HyperlinkButton 断言 + 四态快照（迭代规格
//! `.temp/changes/2026-11-19-badge-hyperlink-password/20-hyperlink-password.md`
//! HyperlinkButton 节）。
//!
//! 断言面：HYPERLINK_PADDING (0,6)、`Role::Link` + label=文本、clicked()
//! 信号、键盘 Enter 激活、disabled 断交互、**下划线恒显**（HL-1 实测断言：
//! egui `RichText::underline` 是 epaint 文本布局位非字体位——内置字体链
//! 渲染实测在档。守回归判别载体 = 行内最大连续 accent 像素 run ≥15
//! （下划线行实测 28 连续；替换字形描边行总像素恰 20 但逐字断续、最大
//! 连续 ~5——总像素阈值与噪声持平不可判别，r1-I1 修正），删 `.underline()`
//! 即红已自证）。
//!
//! 确定性来源与 text_edit.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / RENDER_LOCK 管渲染段）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃——渲染段全局串行
/// （tests 家规）。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// state = clicked 旗标（resp.clicked() → true）。
fn link_harness(enabled: bool) -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .allow_missing_glyphs()
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, clicked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(enabled, |ui| {
                        let resp = egui_fluent2::hyperlink_button(ui, "打开文档");
                        if resp.clicked() {
                            *clicked = true;
                        }
                    });
                });
            },
            false,
        )
}

// ---------------------------------------------------------------------------
// 常量（值前置：20-hyperlink-password.md 几何节逐字）
// ---------------------------------------------------------------------------

#[test]
fn padding_constant_matches_spec() {
    assert_eq!(
        egui_fluent2::HYPERLINK_PADDING,
        egui::Vec2::new(0.0, 6.0),
        "官方 HyperlinkButtonPadding 0,6,0,7 上下差取小收敛 (0,6)"
    );
}

// ---------------------------------------------------------------------------
// a11y 与信号
// ---------------------------------------------------------------------------

#[test]
fn role_is_link_with_text_label() {
    let harness = link_harness(true);
    // 官方 AutomationControlType_Hyperlink 直译 + label=文本
    let node = harness.get_by_role_and_label(Role::Link, "打开文档");
    assert!(node.rect().width() > 0.0, "Link 节点有命中区");
}

#[test]
fn click_signals_clicked() {
    let mut harness = link_harness(true);
    harness.get_by_role(Role::Link).click();
    harness.run();
    harness.run();
    assert!(*harness.state(), "clicked() 归调用方（url 不进 API——HL-2）");
}

#[test]
fn enter_activates_focused_link() {
    let mut harness = link_harness(true);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness.key_press(egui::Key::Enter);
    harness.run();
    harness.run();
    assert!(*harness.state(), "键盘 Enter 激活（egui::Button 白得）");
}

#[test]
fn disabled_rejects_click() {
    let mut harness = link_harness(false);
    harness.get_by_role(Role::Link).click();
    harness.run();
    harness.run();
    assert!(!*harness.state(), "disabled 断交互");
}

// ---------------------------------------------------------------------------
// HL-1 下划线实测（epaint 布局位——内置字体链可渲染；不符则本测试红、
// 实现退手绘 1px 底线）
//
// 判别载体 = 行内最大连续 accent 像素 run（≥15）：下划线是单行全长连续
// run（实测 28 连续 = 文本宽），替换字形（"打开文档" 四个盒形）描边行的
// 噪声是逐字断续的短 run（每格 ~5px，总像素恰 20——总像素阈值与噪声持平
// 不可判别，r1-I1），连续 run 判定干净分离 28 / ~5。
// ---------------------------------------------------------------------------

#[test]
fn underline_renders_built_in_fonts() {
    let mut harness = link_harness(true);
    let rect;
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        harness.run();
        rect = harness.get_by_role(Role::Link).rect();
        let img = harness.render().unwrap();
        // 扫描按钮 rect 下半区（避开字形本体：字形集中在上半 ~20px），逐行
        // 统计 accent 色（dark #0078D4）像素的最大连续 run
        let accent = [0x00, 0x78, 0xD4];
        let mut max_run = 0usize;
        for y in (rect.center().y as u32 + 2)..(rect.bottom() as u32) {
            let mut run = 0usize;
            for x in rect.left() as u32..rect.right() as u32 {
                let px = img.get_pixel(x, y);
                if [px.0[0], px.0[1], px.0[2]] == accent {
                    run += 1;
                    max_run = max_run.max(run);
                } else {
                    run = 0;
                }
            }
        }
        assert!(
            max_run >= 15,
            "应有下划线（单行 ≥15 连续 accent 像素——下划线行实测 28 连续；\
             替换字形描边噪声最大连续 ~5）。实测 max_run={max_run}"
        );
    }
}

// ---------------------------------------------------------------------------
// 快照（dark 四态：rest / hover / pressed / disabled——disabled 独立色档）
// ---------------------------------------------------------------------------

fn snap_harness(theme: egui::Theme, disabled: bool) -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, _clicked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::hyperlink_button(ui, "打开文档");
                    });
                });
            },
            false,
        )
}

fn snap(mut harness: egui_kittest::Harness<'static, bool>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

fn snap_hover(mut harness: egui_kittest::Harness<'static, bool>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.get_by_role(Role::Link).hover();
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

fn snap_pressed(mut harness: egui_kittest::Harness<'static, bool>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let center = harness.get_by_role(Role::Link).rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

#[test]
fn snapshot_hyperlink_dark_rest() {
    snap(
        snap_harness(egui::Theme::Dark, false),
        "hyperlink-dark-rest",
    );
}

#[test]
fn snapshot_hyperlink_dark_hover() {
    snap_hover(
        snap_harness(egui::Theme::Dark, false),
        "hyperlink-dark-hover",
    );
}

#[test]
fn snapshot_hyperlink_dark_pressed() {
    snap_pressed(
        snap_harness(egui::Theme::Dark, false),
        "hyperlink-dark-pressed",
    );
}

#[test]
fn snapshot_hyperlink_dark_disabled() {
    snap(
        snap_harness(egui::Theme::Dark, true),
        "hyperlink-dark-disabled",
    );
}
