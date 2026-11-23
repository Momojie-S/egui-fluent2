//! state_tool_tip 断言（迭代㉜——50-plan T4；规格权威 20-state-tool-tip.md）。
//!
//! 测试时序规范（tests/progress.rs L219-223 钉 time 管线先例）：动画件禁
//! `run()`（settle 永不退出）——一律 `input_mut().time = Some(t)` →
//! `step()` 单帧。状态机相位断言 M-32 钉 t₀=0（首帧 pin t=0 构造
//! `StateTipState::new(0.0)`，断言时刻全取整值——减法残差规避，r5）。
//!
//! state 持有权 = 调用方（API 契约）：harness 状态袋持 `StateTipState`，
//! 首帧构造（取钉住的 ctx.time 为 t₀），测试在步进间隙直接改相位
//!（set_done）——与生产方用法同构。
//!
//! 快照字体：内置字体链——✕ E711 / 对勾 E73E 落替换形（allow_missing_glyphs），
//! 读图层知晓（r1 M-4）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui_kittest::kittest::Queryable;

use egui_fluent2::{
    CHECKMARK_POS, CHECKMARK_SIZE, CLOSE_RIGHT_MARGIN, CLOSE_SIZE, CONTENT_POS, DONE_DWELL_SECS,
    FADE_OUT_SECS, SPINNER_CENTER, SPINNER_CYCLE_SECS, SPINNER_SIZE, SPINNER_STEP_DEG,
    SPINNER_STEP_SECS, STATE_TIP_CONTENT_MIN_WIDTH, STATE_TIP_HEIGHT, STATE_TIP_WIDTH_EXTRA,
    StateTipState, TITLE_POS, state_tool_tip,
};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（popup.rs 家规）——
/// 像素采样断言经此锁全局串行；纯断言测试不渲染、不受影响。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// spinner 弧线参照色（accent，dark 直值——20 分文档像素面锚色）。
const ACCENT: [u8; 3] = [0x00, 0x78, 0xD4];

/// 常量钉值（§0.3 state_tool_tip 段——值逐字自 20 分文档；红=编译失败）。
#[test]
fn constants_pin_spec_values() {
    // 尺寸公式 max(标题宽, max(内容宽, 200)) + 56 × 51
    assert_eq!(STATE_TIP_HEIGHT, 51.0);
    assert_eq!(STATE_TIP_CONTENT_MIN_WIDTH, 200.0);
    assert_eq!(STATE_TIP_WIDTH_EXTRA, 56.0);
    // 状态机节奏
    assert_eq!(SPINNER_STEP_SECS, 0.05);
    assert_eq!(SPINNER_STEP_DEG, 20.0);
    assert_eq!(SPINNER_CYCLE_SECS, 0.9);
    assert_eq!(DONE_DWELL_SECS, 1.0);
    assert_eq!(FADE_OUT_SECS, 0.2);
    // 布局
    assert_eq!(SPINNER_SIZE, 16.0);
    assert_eq!(SPINNER_CENTER, (19.0, 18.0));
    assert_eq!(CHECKMARK_SIZE, 16.0);
    assert_eq!(CHECKMARK_POS, (11.0, 10.0));
    assert_eq!(CLOSE_SIZE, 12.0);
    assert_eq!(CLOSE_RIGHT_MARGIN, 12.0);
    assert_eq!(TITLE_POS, (32.0, 9.0));
    assert_eq!(CONTENT_POS, (12.0, 27.0));
}

/// 单实例状态袋：state（调用方持）+ 体 rect + 内容自然宽（尺寸公式对账源）。
struct TipBag {
    tip: Option<StateTipState>,
    body_rect: egui::Rect,
    content_w: f32,
}

impl TipBag {
    fn new() -> Self {
        Self {
            tip: None,
            body_rect: egui::Rect::NOTHING,
            content_w: 0.0,
        }
    }
}

/// 双实例状态袋（多实例测试）：两份 state 各自独立 + 两体 rect。
struct TwoBag {
    tips: Vec<StateTipState>,
    rects: Vec<egui::Rect>,
}

impl TwoBag {
    fn new() -> Self {
        Self {
            tips: Vec::new(),
            rects: Vec::new(),
        }
    }
}

/// 钉 time 单帧（管线先例——禁 run()）：input.take() 消费型，每次 step 前
/// 都要重钉。
fn pin(harness: &mut egui_kittest::Harness<'static, TipBag>, t: f64) {
    harness.input_mut().time = Some(t);
}

fn pin2(harness: &mut egui_kittest::Harness<'static, TwoBag>, t: f64) {
    harness.input_mut().time = Some(t);
}

/// 单实例 harness：Area 落 (100,100)，state 袋持、首帧构造（t₀ = 钉值）。
fn build(
    theme: egui::Theme,
    title: &'static str,
    content: &'static str,
    measure: bool,
) -> egui_kittest::Harness<'static, TipBag> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, bag: &mut TipBag| {
                let now = ui.input(|i| i.time);
                let r = state_tool_tip(
                    ui,
                    egui::pos2(100.0, 100.0),
                    bag.tip.get_or_insert_with(|| StateTipState::new(now)),
                    title,
                    content,
                );
                bag.body_rect = r.rect;
                if measure {
                    // 同参 galley 实测内容自然宽（12px 单行 Extend——尺寸
                    // 公式对账源）
                    let gal = egui::WidgetText::from(content).size(12.0).into_galley(
                        ui,
                        Some(egui::TextWrapMode::Extend),
                        f32::INFINITY,
                        egui::TextStyle::Body,
                    );
                    bag.content_w = gal.size().x;
                }
            },
            TipBag::new(),
        )
}

/// 尺寸公式·地板生效：短文案 → 气泡 256×51（200 地板 + 56）。
#[test]
fn size_short_text_uses_floor() {
    let mut harness = build(egui::Theme::Dark, "保存中", "请稍候", false);
    pin(&mut harness, 0.0);
    harness.step();
    let rect = harness.state().body_rect;
    assert_eq!(
        rect.width(),
        STATE_TIP_CONTENT_MIN_WIDTH + STATE_TIP_WIDTH_EXTRA,
        "短文案宽应 == 内容地板 200 + 56 = 256"
    );
    assert_eq!(rect.height(), STATE_TIP_HEIGHT, "气泡高应 == 51");
    assert_eq!(
        rect.min,
        egui::pos2(100.0, 100.0),
        "Area fixed_pos 应直挂屏幕坐标"
    );
}

/// 尺寸公式·内容驱动：长文案 → 宽 == 内容自然宽 + 56（地板不生效）。
/// 文案用 ASCII（内置字体链无 CJK——替换形宽度不可预测，galley 实测对账
/// 不受影响：widget 与对账源同字体同参）。
#[test]
fn size_long_text_content_driven() {
    let content = "this is a fairly long status message text used to verify the width follows content naturally";
    let mut harness = build(egui::Theme::Dark, "上传", content, true);
    pin(&mut harness, 0.0);
    harness.step();
    let bag = harness.state();
    let rect = bag.body_rect;
    assert!(
        bag.content_w > STATE_TIP_CONTENT_MIN_WIDTH,
        "场景前提：内容自然宽 {} 应超 200 地板",
        bag.content_w
    );
    assert_eq!(
        rect.width(),
        bag.content_w + STATE_TIP_WIDTH_EXTRA,
        "长文案宽应 == 内容自然宽 + 56"
    );
    assert_eq!(rect.height(), STATE_TIP_HEIGHT, "气泡高应 == 51");
}

/// rect 区域内是否存在指定 RGB 色（越界裁剪、含端点）。
fn has_color_in_rect(img: &image::RgbaImage, rect: egui::Rect, rgb: [u8; 3]) -> bool {
    let (x0, y0) = (rect.min.x.max(0.0) as u32, rect.min.y.max(0.0) as u32);
    let x1 = (rect.max.x.ceil() as u32).min(img.width().saturating_sub(1));
    let y1 = (rect.max.y.ceil() as u32).min(img.height().saturating_sub(1));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let px = img.get_pixel(x, y);
            if [px[0], px[1], px[2]] == rgb {
                return true;
            }
        }
    }
    false
}

/// 加载态 spinner 可见（accent 弧）→ set_done 后 spinner 消失（对勾接位
/// ——「set_done 前无对勾」的像素面：加载态 accent 满位、对勾态 accent
/// 清零）。驻留期气泡仍在、未终态。
#[test]
fn spinner_visible_then_gone_after_set_done() {
    let mut harness = build(egui::Theme::Dark, "保存中", "请稍候", false);
    // t=0.17（拍间时刻——floor 3.4=3，避拍边界，M-32 同款纪律外延）
    pin(&mut harness, 0.17);
    harness.step();
    let rect = harness.state().body_rect;
    assert!(rect != egui::Rect::NOTHING, "气泡应已渲染");
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().unwrap();
        assert!(
            has_color_in_rect(&img, rect, ACCENT),
            "加载态应有 spinner 弧像素（accent）"
        );
    }
    // set_done（qfw setState(True) 直译）→ 对勾驻留 1s：spinner 清零、
    // 气泡仍在、未终态
    harness.state_mut().tip.as_mut().unwrap().set_done(0.17);
    pin(&mut harness, 0.5);
    harness.step();
    assert!(
        !harness.state().tip.as_ref().unwrap().finished(),
        "驻留期未终态"
    );
    assert!(
        !harness.state().tip.as_ref().unwrap().closed(),
        "驻留期未手动关"
    );
    assert!(
        harness.query_by_label("关闭").is_some(),
        "驻留期气泡应仍在（✕ 在）"
    );
    {
        let rect = harness.state().body_rect;
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().unwrap();
        assert!(
            !has_color_in_rect(&img, rect, ACCENT),
            "对勾态应无 spinner 弧像素（accent 清零）"
        );
    }
}

/// set_done → 对勾驻留 1s → 200ms 淡出 → 自毁：finished()==true 且
/// closed()==false（终态判别矩阵·淡出路径）。M-32 钉 t₀=0：首帧 pin
/// t=0.0 构造。
#[test]
fn done_dwell_then_fade_then_finished() {
    let mut harness = build(egui::Theme::Dark, "保存中", "请稍候", false);
    pin(&mut harness, 0.0);
    harness.step();
    harness.state_mut().tip.as_mut().unwrap().set_done(0.0);
    // 驻留内（0.99 < 1.0）
    pin(&mut harness, 0.99);
    harness.step();
    assert!(
        harness.query_by_label("关闭").is_some(),
        "驻留末（0.99s）气泡应仍在"
    );
    assert!(
        !harness.state().tip.as_ref().unwrap().finished(),
        "驻留内未终态"
    );
    // 淡出中（1.05 ∈ [1.0, 1.2)，alpha 0.75）：气泡仍在（✕ 在）、未终态
    pin(&mut harness, 1.05);
    harness.step();
    assert!(
        harness.query_by_label("关闭").is_some(),
        "淡出中帧气泡应仍在（✕ 在）"
    );
    assert!(
        !harness.state().tip.as_ref().unwrap().finished(),
        "淡出中未终态"
    );
    // 淡出毕（1.2 后）：自毁——✕ 移除、finished()==true、closed()==false
    pin(&mut harness, 1.25);
    harness.step();
    assert!(
        harness.query_by_label("关闭").is_none(),
        "淡出毕应自毁（✕ 移除）"
    );
    let tip = harness.state().tip.as_ref().unwrap();
    assert!(tip.finished(), "淡出自毁路径 finished 应为 true");
    assert!(!tip.closed(), "淡出自毁路径 closed 应保持 false");
}

/// 手动关：✕ 点击 → 无淡出直隐（qfw L141-144 直译）→ closed()==true 且
/// finished()==true（终态判别矩阵·手动关路径）。点击后双帧推进——关闭
/// 当帧 show 先渲染后判关，a11y 树仍含层内容（popup.rs 家规）。
#[test]
fn manual_close_direct_hide() {
    let mut harness = build(egui::Theme::Dark, "保存中", "请稍候", false);
    pin(&mut harness, 0.1);
    harness.step();
    harness.get_by_label("关闭").click();
    pin(&mut harness, 0.1);
    harness.step();
    pin(&mut harness, 0.1);
    harness.step();
    assert!(
        harness.query_by_label("关闭").is_none(),
        "手动关应直隐（✕ 移除——无淡出）"
    );
    let tip = harness.state().tip.as_ref().unwrap();
    assert!(tip.closed(), "手动关路径 closed 应为 true");
    assert!(tip.finished(), "手动关路径 finished 应为 true");
}

/// 多实例：两份 state 同屏 Id 不相撞（两体独立渲染、各自可独立交互）。
#[test]
fn multi_instance_independent() {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .with_theme(egui::Theme::Dark)
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, bag: &mut TwoBag| {
                let now = ui.input(|i| i.time);
                if bag.tips.is_empty() {
                    bag.tips = vec![StateTipState::new(now), StateTipState::new(now)];
                }
                let r1 = state_tool_tip(
                    ui,
                    egui::pos2(100.0, 100.0),
                    &mut bag.tips[0],
                    "任务一",
                    "处理中",
                );
                let r2 = state_tool_tip(
                    ui,
                    egui::pos2(400.0, 100.0),
                    &mut bag.tips[1],
                    "任务二",
                    "处理中",
                );
                bag.rects = vec![r1.rect, r2.rect];
            },
            TwoBag::new(),
        );
    pin2(&mut harness, 0.0);
    harness.step();
    let rects = harness.state().rects.clone();
    assert!(rects[0] != egui::Rect::NOTHING && rects[1] != egui::Rect::NOTHING);
    assert_ne!(rects[0], rects[1], "两体应各自独立渲染（rect 不重合）");
    assert_eq!(rects[0].min, egui::pos2(100.0, 100.0), "实例一应落 pos 1");
    assert_eq!(rects[1].min, egui::pos2(400.0, 100.0), "实例二应落 pos 2");
    // 两 ✕ 并存（同名标签——get_by_label 会因重复 panic，query_all 面序 =
    // 创建序）；点击后双帧推进（关闭当帧 a11y 树仍含层内容——popup.rs 家规）
    let closes: Vec<_> = harness.query_all_by_label("关闭").collect();
    assert_eq!(closes.len(), 2, "两实例应各有 ✕（Id 不相撞的证据面）");
    closes[0].click();
    pin2(&mut harness, 0.0);
    harness.step();
    pin2(&mut harness, 0.0);
    harness.step();
    assert!(
        harness.state().tips[0].closed() && !harness.state().tips[1].closed(),
        "点 ✕ 1 应只关实例一"
    );
    // 实例二的 ✕ 仍在且唯一可点
    let remaining: Vec<_> = harness.query_all_by_label("关闭").collect();
    assert_eq!(remaining.len(), 1, "应只剩实例二的 ✕");
    remaining[0].click();
    pin2(&mut harness, 0.0);
    harness.step();
    pin2(&mut harness, 0.0);
    harness.step();
    assert!(
        harness.state().tips[1].closed() && harness.state().tips[1].finished(),
        "实例二独立关闭（各自可独立交互）"
    );
}

// ---------------------------------------------------------------------------
// T6 组件快照（§4.2 层 2——渲染基准回归。清单 = 20 分文档测试面快照行
// 逐项：加载态（钉 time）/ 完成对勾态 / 淡出中帧 + light 抽 2 = 5 张。
// 钉 time 管线（禁 run()）；加载态帧取拍间时刻 t=0.17（floor 3.4=3 →
// 角 60°——避 floor 拍边界，M-32 同款纪律外延）。快照字体：内置字体链
// ——✕ E711 / 对勾 E73E / CJK 落替换形）
// ---------------------------------------------------------------------------

/// 快照归档（渲染持锁串行——RENDER_LOCK 家规；step 已渲染当前帧，
/// snapshot 取之）。
fn snap_state(mut harness: egui_kittest::Harness<'static, TipBag>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.snapshot(name);
}

/// 加载态（dark）：spinner 步进弧在 t=0.17 → 角 60°。
#[test]
fn snapshot_state_tool_tip_dark_loading() {
    let mut harness = build(egui::Theme::Dark, "保存中", "请稍候", false);
    pin(&mut harness, 0.17);
    harness.step();
    snap_state(harness, "state-tool-tip-dark-loading");
}

/// 完成对勾态（dark）：set_done 后驻留中帧 t=0.5（对勾 16px、spinner
/// 清零）。
#[test]
fn snapshot_state_tool_tip_dark_done() {
    let mut harness = build(egui::Theme::Dark, "保存中", "请稍候", false);
    pin(&mut harness, 0.0);
    harness.step();
    harness.state_mut().tip.as_mut().unwrap().set_done(0.0);
    pin(&mut harness, 0.5);
    harness.step();
    snap_state(harness, "state-tool-tip-dark-done");
}

/// 淡出中帧（dark）：t=1.05 ∈ 淡出窗 [1.0, 1.2)、alpha 0.75。
#[test]
fn snapshot_state_tool_tip_dark_fading() {
    let mut harness = build(egui::Theme::Dark, "保存中", "请稍候", false);
    pin(&mut harness, 0.0);
    harness.step();
    harness.state_mut().tip.as_mut().unwrap().set_done(0.0);
    pin(&mut harness, 1.05);
    harness.step();
    snap_state(harness, "state-tool-tip-dark-fading");
}

/// 加载态（light 抽 1）：浅色底 spinner 弧。
#[test]
fn snapshot_state_tool_tip_light_loading() {
    let mut harness = build(egui::Theme::Light, "保存中", "请稍候", false);
    pin(&mut harness, 0.17);
    harness.step();
    snap_state(harness, "state-tool-tip-light-loading");
}

/// 完成对勾态（light 抽 2）。
#[test]
fn snapshot_state_tool_tip_light_done() {
    let mut harness = build(egui::Theme::Light, "保存中", "请稍候", false);
    pin(&mut harness, 0.0);
    harness.step();
    harness.state_mut().tip.as_mut().unwrap().set_done(0.0);
    pin(&mut harness, 0.5);
    harness.step();
    snap_state(harness, "state-tool-tip-light-done");
}
