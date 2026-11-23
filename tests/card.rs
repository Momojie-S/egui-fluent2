//! card / simple_card 行为断言 + 规格断言 + 快照矩阵（迭代规格
//! .temp/changes/2026-11-19-p2-generic/10-cards-separator.md「卡片地基
//! 测试面」）。
//!
//! 断言面（层 1）：card_bg/card_border/card_hover/card_pressed 八值逐字
//! （归 tests/palette.rs token 表——组件无关的 token 面）；圆角
//! CORNER_CONTROL(4)（角像素露 panel 底 + 4px 内入卡底像素检验）；clickable
//! clicked()；clickable 态 Button 节点带名（CS-7 名通道——kittest 默认
//! check_accessibility 对无名 input 必 panic）；静态态无 Button 节点
//! （Role::Group 名照挂）；simple_card 无名 Group（有意分叉）。
//!
//! 快照面（层 2）：dark 4 张（card-rest / hover / pressed / simple）+
//! light 2 张（simple / card-rest——r1-m8：light card_bg=#FFFFFF=panel
//! 同值态白上白形态靠描边辨识，必须有基准）。
//!
//! 确定性来源：egui 内置字体 / allow_missing_glyphs / with_context_setup /
//! 钉死主题。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

/// 钉死卡名与卡内容文本（a11y 名通道与内容节点查询载体）
const CARD_NAME: &str = "示例卡片";
const CARD_BODY: &str = "卡片内容文本";

/// 钉死 helper（clickable + 主题参数化；卡内 contents = 单 label——纯容器
/// 不预设内边距，闭包自管布局）
fn build_card(theme: egui::Theme, clickable: bool) -> egui_kittest::Harness<'static, CardState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(300.0, 140.0))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut CardState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let body = egui_fluent2::card(ui, clickable, CARD_NAME, |ui| {
                        ui.label(CARD_BODY);
                    });
                    if body.clicked() {
                        state.card_clicked = true;
                    }
                });
            },
            CardState::default(),
        )
}

/// simple_card harness（纯静态容器——无名 Group）
fn build_simple(theme: egui::Theme) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(300.0, 140.0))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, _state: &mut ()| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::simple_card(ui, |ui| {
                        ui.label(CARD_BODY);
                    });
                });
            },
            (),
        )
}

/// 点击 flag 状态袋
#[derive(Default)]
struct CardState {
    card_clicked: bool,
}

// ---------------------------------------------------------------------------
// a11y 名通道断言（CS-7）
// ---------------------------------------------------------------------------

/// clickable 态本体 = Button 节点带名（settings_card header 作名先例直译
/// ——kittest check_accessibility 对无名 input 必 panic，名通道是硬前置）。
#[test]
fn clickable_button_has_name() {
    let mut harness = build_card(egui::Theme::Dark, true);
    harness.run();
    let node = harness.get_by_role_and_label(Role::Button, CARD_NAME);
    assert!(
        node.rect().height() > 0.0,
        "可点击态本体 Button 节点带名可查"
    );
    assert!(
        harness.query_by_label(CARD_BODY).is_some(),
        "contents 闭包内容节点在卡内"
    );
}

/// 静态态（clickable=false）：无 Button 节点、Group 节点名照挂（有名无害
/// ——card 静态形态=可点击卡的降级形态保名语义）。
#[test]
fn static_form_is_named_group_without_button() {
    let mut harness = build_card(egui::Theme::Dark, false);
    harness.run();
    assert!(
        harness.query_by_role(Role::Button).is_none(),
        "静态态无 Button 节点（双形态分流）"
    );
    let group = harness.get_by_role_and_label(Role::Group, CARD_NAME);
    assert!(
        group.rect().height() > 0.0,
        "静态态 Group 节点名照挂（与 settings_card 静态空名的有意分叉）"
    );
}

/// simple_card：无名 Group（纯静态容器非 input、无名不触发 kittest panic
/// ——settings_card 静态态无名先例；与 card 静态形态的有名/无名是有意分叉）。
#[test]
fn simple_card_is_unnamed_group() {
    let mut harness = build_simple(egui::Theme::Dark);
    harness.run();
    let group = harness.get_by_role(Role::Group);
    assert!(
        group
            .accesskit_node()
            .label()
            .as_deref()
            .unwrap_or("")
            .is_empty(),
        "simple_card Group 节点无名（纯装饰容器）"
    );
    assert!(
        harness.query_by_label(CARD_BODY).is_some(),
        "contents 闭包内容节点在卡内"
    );
}

// ---------------------------------------------------------------------------
// 行为断言：clicked() 信号
// ---------------------------------------------------------------------------

/// clickable 态：click 本体 → run → clicked() 翻 flag（静态态无点击信号
/// ——Sense::hover 不产 click）。
#[test]
fn clickable_fires_and_static_does_not() {
    let mut harness = build_card(egui::Theme::Dark, true);
    harness
        .get_by_role_and_label(Role::Button, CARD_NAME)
        .click();
    harness.run();
    assert!(
        harness.state().card_clicked,
        "可点击态本体 click → clicked()"
    );

    let mut static_harness = build_card(egui::Theme::Dark, false);
    static_harness.run();
    static_harness.get_by_role(Role::Group).click();
    static_harness.run();
    assert!(
        !static_harness.state().card_clicked,
        "静态态本体 click 不产生 clicked()"
    );
}

// ---------------------------------------------------------------------------
// 规格断言：圆角 CORNER_CONTROL(4)
// ---------------------------------------------------------------------------

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃——渲染经此锁全局串行
/// （tests/popup.rs 家规）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 圆角 4 像素检验（dark——card_bg #282A2D 亮于 panel_bg #1D1F22 可辨）：
/// 本体矩形左上角像素露 panel 底（圆角外）、角内 (2,2) 仍露底（圆角弧）、
/// (4,4) 起入卡底（圆角半径 4）。
#[test]
fn card_corner_radius_is_control_4() {
    let mut harness = build_card(egui::Theme::Dark, false);
    harness.run();
    let rect = harness.get_by_role_and_label(Role::Group, CARD_NAME).rect();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染静态卡帧");
    drop(_guard);
    let px = |x: f32, y: f32| -> [u8; 3] {
        let x = (x.round() as u32).min(img.width() - 1);
        let y = (y.round() as u32).min(img.height() - 1);
        let p = img.get_pixel(x, y);
        [p[0], p[1], p[2]]
    };
    let panel = egui_fluent2::palette(egui::Theme::Dark).panel_bg;
    let card = egui_fluent2::palette(egui::Theme::Dark).card_bg;
    // 圆角外两采样点露 panel 底（描边 1px 在弧缘——角点像素可能着描边色，
    // 故判「非卡底」而非逐通道等 panel）
    let corner = px(rect.left(), rect.top());
    let inner_arc = px(rect.left() + 2.0, rect.top() + 2.0);
    assert_ne!(
        corner,
        [card.r(), card.g(), card.b()],
        "角点不入卡底（圆角外）"
    );
    assert_ne!(
        inner_arc,
        [card.r(), card.g(), card.b()],
        "角内 2px 处仍不入卡底（圆角弧段）"
    );
    // (4,4) 起入卡底（圆角半径 = CORNER_CONTROL 4）
    let inside = px(rect.left() + 4.0, rect.top() + 4.0);
    assert_eq!(
        inside,
        [card.r(), card.g(), card.b()],
        "角内 4px 处入卡底（圆角半径 4）"
    );
    assert_ne!(
        [panel.r(), panel.g(), panel.b()],
        [card.r(), card.g(), card.b()],
        "前提：dark panel_bg 与 card_bg 可辨（断言有效性自检）"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（10-cards-separator.md 快照面）：dark 4 + light 2。
// 逐态规程：rest 直拍；hover = hover_at → run → set_render_cursor(false)；
// pressed = hover_at → drag_at 同点按下不释放（setting_card 家规）。
// ---------------------------------------------------------------------------

fn snap_card(
    mut harness: egui_kittest::Harness<'static, CardState>,
    name: &str,
    state: Option<CardGesture>,
) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    match state {
        None => {
            harness.run();
        }
        Some(CardGesture::Hover) => {
            let pos = card_center(&harness);
            harness.hover_at(pos);
            harness.run();
            harness.set_render_cursor(false);
        }
        Some(CardGesture::Pressed) => {
            let pos = card_center(&harness);
            harness.hover_at(pos);
            harness.drag_at(pos); // 按下不释放：无对应 drop_at
            harness.run();
            harness.set_render_cursor(false);
        }
    }
    harness.snapshot(name);
}

/// hover/pressed 手势档
enum CardGesture {
    Hover,
    Pressed,
}

/// 本体中心（卡内无其他交互件——整卡中心安全）
fn card_center(harness: &egui_kittest::Harness<'static, CardState>) -> egui::Pos2 {
    let rect = harness
        .get_by_role_and_label(Role::Button, CARD_NAME)
        .rect();
    rect.center()
}

/// dark 4 张
#[test]
fn snapshot_card_dark_rest() {
    snap_card(build_card(egui::Theme::Dark, true), "card-dark-rest", None);
}

#[test]
fn snapshot_card_dark_hover() {
    snap_card(
        build_card(egui::Theme::Dark, true),
        "card-dark-hover",
        Some(CardGesture::Hover),
    );
}

#[test]
fn snapshot_card_dark_pressed() {
    snap_card(
        build_card(egui::Theme::Dark, true),
        "card-dark-pressed",
        Some(CardGesture::Pressed),
    );
}

#[test]
fn snapshot_card_dark_simple() {
    let mut harness = build_simple(egui::Theme::Dark);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot("card-dark-simple");
}

/// light 2 张（r1-m8：白上白形态靠描边辨识——simple + card rest 各一）
#[test]
fn snapshot_card_light_simple() {
    let mut harness = build_simple(egui::Theme::Light);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot("card-light-simple");
}

#[test]
fn snapshot_card_light_rest() {
    snap_card(
        build_card(egui::Theme::Light, true),
        "card-light-rest",
        None,
    );
}
