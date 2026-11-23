//! separator 行为断言 + menu_separator 同轨断言（迭代规格
//! .temp/changes/2026-11-19-p2-generic/10-cards-separator.md「Separator
//! 测试面」）。
//!
//! 断言面：线高 1、横线总占高 3（纵向前后间隙各 1——menu_separator 口径
//! 同型）、竖线总占宽恒 3 与 height 无关（r2-N2 勘误钉死——height=5 档
//! 防按「总占宽 = height+2」实现，height=1 档对照）、横/竖/menu 三节点
//! `Role::Splitter`（SE-4 同轨——accesskit 0.25.2 无 Separator 变体）、
//! menu_separator 渲染色 == `palette(theme).divider` 槽值（r1-m6 可转写
//! 化；divider 六值逐字归 tests/palette.rs token 表）。
//!
//! 确定性来源：egui 内置字体 / allow_missing_glyphs / with_context_setup /
//! 钉死主题；几何断言前 `item_spacing` 置零（间距归控件自身规格承担）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

/// 横线 harness：label 上 → separator → label 下（item_spacing 0——间隙
/// 全归控件规格），返回 harness 供节点断言
fn build_horizontal() -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        // kittest 可访问性名检查对无名 input 类角色必 panic（Splitter 判 input
        // 比设计预期严——分隔线无名语义是设计声明；slider 先例同型豁免：
        // tests/snapshot.rs smoke 注）
        .with_accessibility_check(false)
        .with_size(egui::vec2(300.0, 120.0))
        .with_theme(egui::Theme::Dark)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, _state: &mut ()| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                    ui.label("前");
                    egui_fluent2::separator(ui);
                    ui.label("后");
                });
            },
            (),
        )
}

/// 竖线 harness：horizontal 行 label 左 → separator_vertical(height) →
/// label 右（item_spacing 0；height 参数化——总占宽恒 3 断言双档载体）
fn build_vertical(height: f32) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        // kittest 可访问性名检查对无名 input 类角色必 panic（Splitter 判 input
        // 比设计预期严——分隔线无名语义是设计声明；slider 先例同型豁免：
        // tests/snapshot.rs smoke 注）
        .with_accessibility_check(false)
        .with_size(egui::vec2(300.0, 60.0))
        .with_theme(egui::Theme::Dark)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, _state: &mut ()| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                        ui.label("左");
                        egui_fluent2::separator_vertical(ui, height);
                        ui.label("右");
                    });
                });
            },
            (),
        )
}

/// menu 分隔线 harness（rich 菜单含 menu_separator——开层后节点在 a11y 树）
fn build_menu() -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        // kittest 可访问性名检查对无名 input 类角色必 panic（Splitter 判 input
        // 比设计预期严——分隔线无名语义是设计声明；slider 先例同型豁免：
        // tests/snapshot.rs smoke 注）
        .with_accessibility_check(false)
        .with_size(egui::vec2(320.0, 200.0))
        .with_theme(egui::Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, open: &mut bool| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let anchor = ui.button("菜单锚件");
                    if anchor.clicked() {
                        *open = !*open;
                    }
                    let _ = egui_fluent2::menu_flyout(ui, &anchor, open, |ui| {
                        egui_fluent2::menu_item(ui, "动作甲");
                        egui_fluent2::menu_separator(ui);
                        egui_fluent2::menu_item(ui, "动作乙");
                    });
                });
            },
            false,
        )
}

// ---------------------------------------------------------------------------
// 几何断言
// ---------------------------------------------------------------------------

/// 线高 1 + 横线总占高 3：separator 本体 rect 高 = 1；item_spacing=0 下
/// 前 label.bottom → 后 label.top 距离 = 3（线 1 + 纵向间隙各 1）。
#[test]
fn horizontal_geometry_matches_spec() {
    let mut harness = build_horizontal();
    harness.run();
    let sep = harness.get_by_role(Role::Splitter);
    assert_eq!(sep.rect().height(), 1.0, "横线本体高 = SEPARATOR 线高 1px");
    let before = harness.get_by_label("前").rect();
    let after = harness.get_by_label("后").rect();
    assert_eq!(
        after.top() - before.bottom(),
        3.0,
        "横线总占高 = 线 1 + 纵向前后间隙各 1（menu_separator 口径同型）"
    );
}

/// 竖线总占宽恒 3 与 height 无关（r2-N2 勘误钉死）：height=5 档与 height=1
/// 档——本体 rect 宽均 = 1、前 label.right → 后 label.left 距离均 = 3
/// （线宽 1 + 横向前后间隙各 1，间隙在交叉方向固定——不得按参数生长占宽）。
#[test]
fn vertical_total_width_constant_regardless_of_height() {
    for height in [1.0, 5.0] {
        let mut harness = build_vertical(height);
        harness.run();
        let sep = harness.get_by_role(Role::Splitter);
        assert_eq!(
            sep.rect().width(),
            1.0,
            "竖线本体宽 = 1px（height={height} 档）"
        );
        let before = harness.get_by_label("左").rect();
        let after = harness.get_by_label("右").rect();
        assert_eq!(
            after.left() - before.right(),
            3.0,
            "竖线总占宽 = 线 1 + 横向前后间隙各 1，与 height 无关（height={height} 档）"
        );
    }
}

// ---------------------------------------------------------------------------
// a11y 断言（SE-2/SE-4 同轨）
// ---------------------------------------------------------------------------

/// 横/竖/menu 三分隔线节点同挂 `Role::Splitter`（accesskit 0.25.2 无
/// Separator 变体——Splitter 是实名；SE-4：同视觉元素同 a11y 语义无分叉）。
#[test]
fn separators_expose_splitter_role() {
    let mut h = build_horizontal();
    h.run();
    assert!(h.query_by_role(Role::Splitter).is_some(), "横线节点在");

    let mut v = build_vertical(5.0);
    v.run();
    assert!(v.query_by_role(Role::Splitter).is_some(), "竖线节点在");

    let mut menu = build_menu();
    menu.get_by_label("菜单锚件").click();
    menu.run();
    assert!(
        menu.query_by_role(Role::Splitter).is_some(),
        "menu_separator 同轨 Splitter 节点在（SE-4）"
    );
}

// ---------------------------------------------------------------------------
// 色源断言（r1-m6 可转写化：menu_separator 渲染色 == divider 槽值）
// ---------------------------------------------------------------------------

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃——快照渲染经此锁全局
/// 串行（tests/popup.rs 家规；断言测试不渲染、不受影响）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// menu_separator 渲染色 == `palette(theme).divider` 槽值（SE-1 换轨后的
/// 逐像素钉定）：分隔线本体 rect 中心采样，RGB 与 DARK.divider 逐通道相等。
#[test]
fn menu_separator_paints_divider_slot() {
    let mut harness = build_menu();
    harness.get_by_label("菜单锚件").click();
    harness.run();
    let rect = harness.get_by_role(Role::Splitter).rect();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染菜单分隔线帧");
    drop(_guard);
    // 采样点取线本体首行（高 1px——center 取整会偏到间隙行采到 panel 底）；
    // 索引 clamp 防越界（半透明刷收敛实色无抗锯齿混入——整行同色）
    let x = (rect.center().x.round() as u32).min(img.width() - 1);
    let y = (rect.top().round() as u32).min(img.height() - 1);
    let px = img.get_pixel(x, y);
    let divider = egui_fluent2::palette(egui::Theme::Dark).divider;
    assert_eq!(
        [px[0], px[1], px[2]],
        [divider.r(), divider.g(), divider.b()],
        "menu_separator 渲染色 == palette(theme).divider（SE-1 换轨逐像素钉定）"
    );
}

/// 快照：横/竖各一张（双主题抽 dark）。
#[test]
fn snapshot_separator_horizontal() {
    let mut harness = build_horizontal();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot("separator-dark-horizontal");
}

#[test]
fn snapshot_separator_vertical() {
    let mut harness = build_vertical(24.0);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot("separator-dark-vertical");
}
