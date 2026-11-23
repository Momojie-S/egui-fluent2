//! typography 字阶九档断言 + 快照（迭代规格
//! .temp/changes/2026-11-19-p2-generic/20-type-ramp.md 测试面）。
//!
//! 断言面：五公开常量值逐字（Body Large 18 / Subtitle 20 / Title 28 /
//! Title Large 40 / Display 68）+ 破坏性面双断言（FONT_SIZE_SUBTITLE=20 且
//! FONT_SIZE_TITLE=28——防改名回归）；Caption 12 / Body 14 两现役引用名的
//! 值断言归 src/spec.rs 内部测试（`pub(crate)` 不出公开面）。九函数渲染
//! 行为（九档文本节点可查）+ 色透传（非 bold 与 bold 双通道传 colored
//! RichText 渲染——评审 I-1 随批断言）+ 快照九档并排一张（dark）。
//!
//! 确定性来源：egui 内置字体（同版本字节恒定，不装系统字体）/ CJK 无内置
//! 字形显式 `.allow_missing_glyphs()` 渲染替换形 / with_context_setup 装
//! Style / 钉死主题。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::Theme;
use egui_kittest::kittest::Queryable;

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃——渲染经此锁全局串行
/// （tests/popup.rs 家规；RUST_TEST_THREADS=1 下为冗余防线，家规保留）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 九档并排（Caption→Display 递进；唯一文本作节点查询载体）
const RAMP_TEXTS: [&str; 9] = [
    "Caption 档",
    "Body 档",
    "Body Strong 档",
    "Body Large 档",
    "Body Large Strong 档",
    "Subtitle 档",
    "Title 档",
    "Title Large 档",
    "Display 档",
];

/// 九档并排 harness（Display 68 行高 ≈86——窗高给足不出界）
fn build() -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(420.0, 620.0))
        .with_theme(Theme::Dark)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, _state: &mut ()| {
                egui::CentralPanel::default().show(ui, |ui| {
                    // 档间零间距（行距由字号自然承担——层级递进读图更直观）
                    ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                    egui_fluent2::label_caption(ui, RAMP_TEXTS[0]);
                    egui_fluent2::label_body(ui, RAMP_TEXTS[1]);
                    egui_fluent2::label_body_strong(ui, RAMP_TEXTS[2]);
                    egui_fluent2::label_body_large(ui, RAMP_TEXTS[3]);
                    egui_fluent2::label_body_large_strong(ui, RAMP_TEXTS[4]);
                    egui_fluent2::label_subtitle(ui, RAMP_TEXTS[5]);
                    egui_fluent2::label_title(ui, RAMP_TEXTS[6]);
                    egui_fluent2::label_title_large(ui, RAMP_TEXTS[7]);
                    egui_fluent2::label_display(ui, RAMP_TEXTS[8]);
                });
            },
            (),
        )
}

// ---------------------------------------------------------------------------
// 常量值断言（20-type-ramp 测试面「值前置——常量断言逐字照此」）
// ---------------------------------------------------------------------------

/// 五公开常量值逐字（12/14 归 spec.rs 内部测试——pub(crate) 不出公开面）。
#[test]
fn font_size_constants_match_official_ramp() {
    assert_eq!(egui_fluent2::FONT_SIZE_BODY_LARGE, 18.0);
    assert_eq!(egui_fluent2::FONT_SIZE_SUBTITLE, 20.0);
    assert_eq!(egui_fluent2::FONT_SIZE_TITLE, 28.0);
    assert_eq!(egui_fluent2::FONT_SIZE_TITLE_LARGE, 40.0);
    assert_eq!(egui_fluent2::FONT_SIZE_DISPLAY, 68.0);
}

/// 破坏性面（TR-2）双断言：FONT_SIZE_SUBTITLE=20（原 20 档归宿——历史误译
/// 正名）且 FONT_SIZE_TITLE=28（官方 Title 正名重立）。任一回退旧态立即见红。
#[test]
fn font_size_rename_regression_guard() {
    assert_eq!(
        egui_fluent2::FONT_SIZE_SUBTITLE,
        20.0,
        "Subtitle = 20（原 FONT_SIZE_TITLE 档值——改名回归防线）"
    );
    assert_eq!(
        egui_fluent2::FONT_SIZE_TITLE,
        28.0,
        "Title = 28（官方 Title 档正名——值回 20 即改名回归）"
    );
}

// ---------------------------------------------------------------------------
// 色透传断言（评审 I-1 随批：20-type-ramp「调用方 RichText::color 自定」
// 申报的行为钉定——传 colored RichText 渲染后字形像素 = 所设色，非
// text_primary 回退）
// ---------------------------------------------------------------------------

/// 色透传双通道：非 bold 档（caption——WidgetText::size 直路）与 bold 档
/// （body_strong——RichText 变体 family 注入路径）传 colored RichText 各渲
/// 染一行，行内最亮字形像素贴近所设 text_muted（dark `#5F6368`，r=95），
/// 显著远离 text_primary（dark `#E8EAED`，r=232）——丢色（重建裸 RichText）
/// 时字形回 text_primary，最亮 r≈232 立即见红。12px 小字形抗锯齿混合下
/// 最亮像素仍单向趋近字色，150 阈值二分两侧余量 >80。
#[test]
fn label_functions_forward_caller_color() {
    const MARKER_CAPTION: &str = "Caption colored";
    const MARKER_STRONG: &str = "Strong colored";
    let muted = egui_fluent2::palette(egui::Theme::Dark).text_muted;
    let primary = egui_fluent2::palette(egui::Theme::Dark).text_primary;

    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(300.0, 120.0))
        .with_theme(egui::Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, _state: &mut ()| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::label_caption(
                        ui,
                        egui::RichText::new(MARKER_CAPTION).color(muted),
                    );
                    egui_fluent2::label_body_strong(
                        ui,
                        egui::RichText::new(MARKER_STRONG).color(muted),
                    );
                });
            },
            (),
        );
    harness.run();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染色透传帧");
    drop(_guard);
    let brightest_r = |label: &str| -> u8 {
        let rect = harness.get_by_label(label).rect();
        let mut max_r = 0u8;
        for y in (rect.top().round() as u32).min(img.height() - 1)
            ..=((rect.bottom().round() as u32) - 1).min(img.height() - 1)
        {
            for x in (rect.left().round() as u32).min(img.width() - 1)
                ..=((rect.right().round() as u32) - 1).min(img.width() - 1)
            {
                max_r = max_r.max(img.get_pixel(x, y)[0]);
            }
        }
        max_r
    };
    for (label, channel) in [(MARKER_CAPTION, "非 bold"), (MARKER_STRONG, "bold")] {
        let r = brightest_r(label);
        assert!(
            (i16::from(r) - i16::from(muted.r())).abs() < 40,
            "{channel} 档色透传失效：行内最亮 r={r}，期望贴近 text_muted r={}\
             （text_primary r={}——出现该值即字形回退默认色，调用方 color 丢失）",
            muted.r(),
            primary.r()
        );
        assert!(
            i16::from(primary.r()) - i16::from(r) > 80,
            "{channel} 档最亮像素 r={r} 距 text_primary r={} 不足 80——判据失效自检",
            primary.r()
        );
    }
}

// ---------------------------------------------------------------------------
// 行为断言：九函数渲染 + 快照
// ---------------------------------------------------------------------------

/// 九档各产出可查文本节点（薄函数族 = egui Label + 字号直设——节点形态与
/// ui.label 同族）。
#[test]
fn nine_ramp_labels_render() {
    let mut harness = build();
    harness.run();
    for text in RAMP_TEXTS {
        assert!(
            harness.query_by_label(text).is_some(),
            "字阶函数产出节点可查：{text}"
        );
    }
}

/// 快照：九档并排一张（dark；粗体档与 Regular 同字号对照在图——读图层
/// 核对 ui-bold 映射的粗体形态）。
#[test]
fn snapshot_typography_dark_ramp() {
    let mut harness = build();
    harness.run();
    harness.snapshot("typography-dark-ramp");
}
