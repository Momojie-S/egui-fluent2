//! InfoBadge 族断言 + 形态快照（迭代规格
//! `.temp/changes/2026-11-19-badge-hyperlink-password/10-info-badge.md`）。
//!
//! 断言面（10-info-badge.md 测试表）：八值几何常量 + ICON_PADDING、icon
//! 徽标整体两档（attention/informational 20×16、success/critical 20×10）、
//! BadgeLevel 五档色逐字（中心像素采样）、value=-1 落圆点 / value<-1
//! panic、info_badge_at 六方位骑缝 rect 数学（经 Response.rect）。
//!
//! 确定性来源与 text_edit.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / RENDER_LOCK 管渲染段）。快照中 EA38/F13F 属内置
//! 字体链外字形——恒替换形，判位置/形态/命中区不判字形。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::{Margin, Rect, Vec2, vec2};

use egui_fluent2::{BadgeLevel, BadgePosition, BadgeSpec};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃——渲染段全局串行
/// （tests 家规，text_edit.rs 同款注释）。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

// ---------------------------------------------------------------------------
// 常量与图标码位（值前置：几何表逐字——AGENTS.md §4.4）
// ---------------------------------------------------------------------------

#[test]
fn geometry_constants_match_spec() {
    assert_eq!(egui_fluent2::BADGE_MIN, 4.0, "MIN = 宽高下限 4");
    assert_eq!(egui_fluent2::BADGE_MAX_HEIGHT, 16.0, "MAX_HEIGHT = 16");
    assert_eq!(egui_fluent2::BADGE_VALUE_FONT, 11.0, "字号 = 11");
    assert_eq!(
        egui_fluent2::BADGE_VALUE_MARGIN,
        Margin {
            left: 4,
            top: 0,
            right: 4,
            bottom: 2
        },
        "文本区 margin 4,0,4,2"
    );
    assert_eq!(
        egui_fluent2::BADGE_ICON_MARGIN,
        Margin {
            left: 4,
            top: 0,
            right: 4,
            bottom: 2
        },
        "icon 区 margin 4,0,4,2（FontIcon 态直译）"
    );
    assert_eq!(
        egui_fluent2::BADGE_ICON_PADDING,
        Margin {
            left: 0,
            top: 4,
            right: 0,
            bottom: 2
        },
        "ICON_PADDING (0,4,0,2) 只进 attention/informational 图标态"
    );
    assert_eq!(egui_fluent2::BADGE_ICON_WIDTH, 12.0, "icon 绘制宽 12");
    assert_eq!(egui_fluent2::BADGE_ICON_HEIGHT, 8.0, "icon 绘制高 8");
    assert_eq!(egui_fluent2::BADGE_DOT, 4.0, "Dot 边长 4");
}

#[test]
fn badge_icon_codes_match_official() {
    assert_eq!(egui_fluent2::icon::ATTENTION, '\u{EA38}', "EA38 官方直译");
    assert_eq!(
        egui_fluent2::icon::INFORMATIONAL_ICON,
        '\u{F13F}',
        "F13F 官方直译"
    );
    // Success/Caution/Critical 复用现役 CHECKMARK/WARNING/CLOSE（官方同码）
    assert_eq!(egui_fluent2::icon::CHECKMARK, '\u{E73E}');
    assert_eq!(egui_fluent2::icon::WARNING, '\u{E7BA}');
    assert_eq!(egui_fluent2::icon::CLOSE, '\u{E711}');
}

// ---------------------------------------------------------------------------
// 形态几何（Response.rect 断言）
// ---------------------------------------------------------------------------

/// 单徽标 harness：state = 各形态徽标 rect（闭包序收集）。
fn badge_harness(
    draw: impl Fn(&mut egui::Ui) -> Vec<Rect> + 'static,
) -> egui_kittest::Harness<'static, Vec<Rect>> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 240.0))
        .allow_missing_glyphs()
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, rects: &mut Vec<Rect>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    *rects = draw(ui);
                });
            },
            Vec::new(),
        )
}

#[test]
fn dot_is_4x4_circle() {
    let harness =
        badge_harness(|ui| vec![egui_fluent2::info_badge_dot(ui, BadgeLevel::Attention).rect]);
    let rects = harness.state();
    assert_eq!(rects.len(), 1, "闭包序收集一处徽标 rect");
    assert_eq!(rects[0].size(), vec2(4.0, 4.0), "圆点 = DOT 4×4");
}

#[test]
fn value_minus_one_falls_back_to_dot() {
    let harness =
        badge_harness(|ui| vec![egui_fluent2::info_badge_value(ui, -1, BadgeLevel::Success).rect]);
    let rects = harness.state();
    assert_eq!(
        rects[0].size(),
        vec2(4.0, 4.0),
        "value=-1 合法，落圆点态（官方直译）"
    );
}

#[test]
#[should_panic(expected = "value")]
fn value_below_minus_one_panics() {
    let harness = badge_harness(|ui| {
        vec![egui_fluent2::info_badge_value(ui, -2, BadgeLevel::Attention).rect]
    });
    let _ = harness.state(); // debug_assert 在渲染闭包内触发
}

#[test]
fn value_badge_stays_within_min_max_height() {
    let harness = badge_harness(|ui| {
        vec![
            egui_fluent2::info_badge_value(ui, 5, BadgeLevel::Informational).rect,
            egui_fluent2::info_badge_value(ui, 42, BadgeLevel::Attention).rect,
        ]
    });
    let rects = harness.state();
    for rect in rects {
        assert!(
            rect.height() >= egui_fluent2::BADGE_MIN
                && rect.height() <= egui_fluent2::BADGE_MAX_HEIGHT,
            "value 徽标高在 MIN..=MAX_HEIGHT（实测 {}）",
            rect.height()
        );
        assert!(
            rect.width() >= rect.height(),
            "胶囊：宽 ≥ 高（宽<高拉正方形，官方 MeasureOverride）"
        );
    }
    assert!(
        rects[1].width() > rects[0].width(),
        "两位数自然宽（无裁断——调用方窄容器自裁，坑注口径）"
    );
}

#[test]
fn icon_badge_two_size_tiers() {
    let harness = badge_harness(|ui| {
        vec![
            // attention/informational 带ICON_PADDING → 20×16
            egui_fluent2::info_badge_icon(ui, egui_fluent2::icon::ATTENTION, BadgeLevel::Attention)
                .rect,
            egui_fluent2::info_badge_icon(
                ui,
                egui_fluent2::icon::INFORMATIONAL_ICON,
                BadgeLevel::Informational,
            )
            .rect,
            // success/caution/critical 无 Padding 覆写 → 20×10
            egui_fluent2::info_badge_icon(ui, egui_fluent2::icon::CHECKMARK, BadgeLevel::Success)
                .rect,
            egui_fluent2::info_badge_icon(ui, egui_fluent2::icon::CLOSE, BadgeLevel::Critical).rect,
        ]
    });
    let rects = harness.state();
    assert_eq!(
        rects[0].size(),
        vec2(20.0, 16.0),
        "attention 图标徽标整体 20×16（宽 12+4+4；高 glyph 8+margin 0/2+Padding 4/2）"
    );
    assert_eq!(
        rects[1].size(),
        vec2(20.0, 16.0),
        "informational 同档 20×16"
    );
    assert_eq!(
        rects[2].size(),
        vec2(20.0, 10.0),
        "success 图标徽标整体 20×10（无 Padding 覆写）"
    );
    assert_eq!(rects[3].size(), vec2(20.0, 10.0), "critical 同档 20×10");
}

#[test]
fn badge_spec_variants_construct() {
    // BadgeSpec 三变体构造面（贴附载荷）+ Value 变体同 value<-1 契约（IB-7）
    let _dot = BadgeSpec::Dot(BadgeLevel::Critical);
    let _value = BadgeSpec::Value(3, BadgeLevel::Success);
    let _icon = BadgeSpec::Icon(egui_fluent2::icon::WARNING, BadgeLevel::Caution);
    let harness = badge_harness(|ui| {
        vec![
            egui_fluent2::info_badge_at(
                ui,
                Rect::from_min_size(egui::pos2(50.0, 50.0), vec2(100.0, 40.0)),
                BadgePosition::TopRight,
                BadgeSpec::Value(-1, BadgeLevel::Attention),
            )
            .rect,
        ]
    });
    let rects = harness.state();
    assert_eq!(
        rects[0].size(),
        vec2(4.0, 4.0),
        "BadgeSpec::Value(-1) 同契约落圆点"
    );
}

// ---------------------------------------------------------------------------
// 六方位骑缝 rect 数学（落点 = 目标角/边中点 − 徽标半宽高）
// ---------------------------------------------------------------------------

#[test]
fn attach_six_positions_center_on_anchor() {
    let target = Rect::from_min_size(egui::pos2(60.0, 80.0), vec2(120.0, 48.0));
    let harness = badge_harness(move |ui| {
        BadgePosition::ALL
            .map(|pos| {
                egui_fluent2::info_badge_at(ui, target, pos, BadgeSpec::Dot(BadgeLevel::Attention))
                    .rect
            })
            .to_vec()
    });
    let rects = harness.state();
    assert_eq!(rects.len(), 6, "六方位枚举全覆盖");
    let anchors = [
        pos2(180.0, 80.0),  // TopRight：目标右上角
        pos2(180.0, 128.0), // BottomRight：右下角
        pos2(180.0, 104.0), // Right：右缘中点
        pos2(60.0, 80.0),   // TopLeft：左上角
        pos2(60.0, 128.0),  // BottomLeft：左下角
        pos2(60.0, 104.0),  // Left：左缘中点
    ];
    for (rect, anchor) in rects.iter().zip(anchors) {
        assert_eq!(rect.size(), Vec2::splat(4.0), "贴附载荷 = Dot 4×4");
        assert_eq!(rect.center(), anchor, "骑缝居中：徽标中心 = 目标角/边中点");
    }
}

// ---------------------------------------------------------------------------
// 五档底色逐字（中心像素采样——BadgeLevel 五档色引用名断言）
// ---------------------------------------------------------------------------

#[test]
fn five_levels_use_expected_backgrounds() {
    let mut harness = badge_harness(|ui| {
        ui.horizontal(|ui| {
            BadgeLevel::ALL
                .map(|level| egui_fluent2::info_badge_dot(ui, level).rect)
                .to_vec()
        })
        .inner
    });
    let rects = harness.state().clone();
    let expected = [
        egui::Color32::from_rgb(0x00, 0x78, 0xD4), // Attention = accent（dark）
        egui::Color32::from_rgb(0x9D, 0x9D, 0x9D), // Informational = informational
        egui::Color32::from_rgb(0x6C, 0xCB, 0x5F), // Success = success
        egui::Color32::from_rgb(0xFC, 0xE1, 0x00), // Caution = warning
        egui::Color32::from_rgb(0xFF, 0x99, 0xA4), // Critical = danger
    ];
    {
        // 渲染段持锁（家规）
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().unwrap();
        for (rect, want) in rects.iter().zip(expected) {
            let center = rect.center();
            let px = img.get_pixel(center.x as u32, center.y as u32);
            assert_eq!(
                [px.0[0], px.0[1], px.0[2]],
                [want.r(), want.g(), want.b()],
                "五档底色逐字（dark 主题中心采样）"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 快照（三形态×档抽样 + 贴附实例一张；EA38/F13F 替换形——判形态/位置不判字形）
// ---------------------------------------------------------------------------

fn snap(mut harness: egui_kittest::Harness<'static, Vec<Rect>>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

/// 三形态行 + 贴附实例（右上骑缝一只 egui 按钮）。
fn badge_row_harness(theme: egui::Theme) -> egui_kittest::Harness<'static, Vec<Rect>> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 160.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, _rects: &mut Vec<Rect>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        egui_fluent2::info_badge_dot(ui, BadgeLevel::Attention);
                        egui_fluent2::info_badge_value(ui, 3, BadgeLevel::Attention);
                        egui_fluent2::info_badge_value(ui, 12, BadgeLevel::Informational);
                        egui_fluent2::info_badge_icon(
                            ui,
                            egui_fluent2::icon::ATTENTION,
                            BadgeLevel::Attention,
                        );
                        egui_fluent2::info_badge_icon(
                            ui,
                            egui_fluent2::icon::CLOSE,
                            BadgeLevel::Critical,
                        );
                    });
                    ui.add_space(8.0);
                    // 贴附实例：dot 骑缝在按钮右上角（同容器直画——IB-1）
                    let btn = ui.button("通知");
                    egui_fluent2::info_badge_at(
                        ui,
                        btn.rect,
                        BadgePosition::TopRight,
                        BadgeSpec::Dot(BadgeLevel::Attention),
                    );
                });
            },
            Vec::new(),
        )
}

#[test]
fn snapshot_badge_forms_dark() {
    snap(
        badge_row_harness(egui::Theme::Dark),
        "info-badge-dark-forms-attach",
    );
}

#[test]
fn snapshot_badge_forms_light() {
    snap(
        badge_row_harness(egui::Theme::Light),
        "info-badge-light-forms-attach",
    );
}

/// 六方位锚点坐标简写（测试面局部）。
fn pos2(x: f32, y: f32) -> egui::Pos2 {
    egui::pos2(x, y)
}
