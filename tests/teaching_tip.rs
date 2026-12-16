//! teaching_tip 断言 + 快照（迭代㉜——50-plan T1~T3 共用驱动面）。
//!
//! 测试时序规范（popup.rs 家规）：开层 = state 置位 → `run()` 收敛（sizing
//! pass + 淡入）→ 断言/快照；关闭类断言统一双帧推进 `run(); run()`——关闭
//! 当帧 show 先渲染后判关，a11y 树仍含层内容。
//!
//! 快照字体：内置字体链——✕ E711 落替换形（allow_missing_glyphs），读图层
//! 知晓（r1 M-4）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui_kittest::kittest::{NodeT, Queryable};

use egui_fluent2::{
    BUBBLE_MAX_HEIGHT, BUBBLE_MAX_WIDTH, BUBBLE_MIN_WIDTH, BUTTON_ROW_GAP, CLOSE_BUTTON_SIZE,
    CLOSE_GLYPH_SIZE, CONTENT_MARGIN, ICON_RIGHT_MARGIN, SHORT_SIDE_BAND, TAIL_BODY_LONG_SIDE,
    TAIL_BODY_SHORT_SIDE, TAIL_MARGIN, TAIL_OCCLUSION, TAIL_VISIBLE_LONG_SIDE,
    TAIL_VISIBLE_SHORT_SIDE, TITLE_RIGHT_MARGIN, TOP_HIGHLIGHT_DARK, TOP_HIGHLIGHT_HEIGHT,
    TOP_HIGHLIGHT_LIGHT, TailVisibility, TeachingTip, TipPlacement, UNTARGETED_WINDOW_MARGIN,
};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（popup.rs 家规）——
/// 像素采样断言经此锁全局串行；纯断言测试不渲染、不受影响。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 测试本地状态袋（popup.rs PopupState 同构；Rect 初值 NOTHING = 未测量，
/// 手写 impl Default——egui Rect 无 Default，勿 derive）。
struct TipState {
    open: bool,
    anchor_rect: egui::Rect,
    tip_rect: egui::Rect,
    close_clicked: bool,
    action_clicked: bool,
}

impl Default for TipState {
    fn default() -> Self {
        Self {
            open: false,
            anchor_rect: egui::Rect::NOTHING,
            tip_rect: egui::Rect::NOTHING,
            close_clicked: false,
            action_clicked: false,
        }
    }
}

/// 锚钮水平居中（egui RectAlign::TOP 翻屏会水平 clamp 破坏「尾尖 X == 目标
/// 中心 X」断言——锚中线=窗中线 320 时气泡 304~320 不出屏）。
fn build(theme: egui::Theme) -> egui_kittest::Harness<'static, TipState> {
    build_titled(theme, "标题")
}

/// build 的标题参数化变体（✕ 右缘贴边断言的短标题/多行标题双场景——
/// I-1 + r2-M-1）。
fn build_titled(
    theme: egui::Theme,
    title: &'static str,
) -> egui_kittest::Harness<'static, TipState> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(640.0, 400.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut TipState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                        ui.add_space(100.0);
                        let anchor = ui.button("锚件");
                        state.anchor_rect = anchor.rect;
                        if anchor.clicked() {
                            state.open = !state.open;
                        }
                        let tip = TeachingTip::new(title).show(ui, Some(&anchor), &mut state.open);
                        state.tip_rect = tip.response.rect;
                        state.close_clicked |= tip.close_clicked;
                        state.action_clicked |= tip.action_clicked;
                    });
                });
            },
            TipState::default(),
        )
}

/// 开层收敛规程：state 置位（kittest lib.rs:666 在位；无指针注入无 hover/
/// 光标污染）→ run()（sizing pass）→ run()（可见帧）。
fn opened(theme: egui::Theme) -> egui_kittest::Harness<'static, TipState> {
    let mut harness = build(theme);
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    harness
}

/// T2 定位/择位 harness：窗 size、锚钮水平居中（顶距 `target_y`）、
/// placement / tail_visibility 配置、`untargeted`=非目标模式（anchor None）。
fn build_positioned(
    theme: egui::Theme,
    window: egui::Vec2,
    target_y: f32,
    placement: TipPlacement,
    tail: TailVisibility,
    untargeted: bool,
) -> egui_kittest::Harness<'static, TipState> {
    egui_kittest::Harness::builder()
        .with_size(window)
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut TipState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                        ui.add_space(target_y);
                        let tip = if untargeted {
                            TeachingTip::new("标题")
                                .placement(placement)
                                .tail_visibility(tail)
                                .show(ui, None, &mut state.open)
                        } else {
                            let anchor = ui.button("锚件");
                            state.anchor_rect = anchor.rect;
                            if anchor.clicked() {
                                state.open = !state.open;
                            }
                            TeachingTip::new("标题")
                                .placement(placement)
                                .tail_visibility(tail)
                                .show(ui, Some(&anchor), &mut state.open)
                        };
                        state.tip_rect = tip.response.rect;
                        state.close_clicked |= tip.close_clicked;
                        state.action_clicked |= tip.action_clicked;
                    });
                });
            },
            TipState::default(),
        )
}

/// T2 开层收敛规程（build_positioned 配套）：窗 800×640、target 顶距 300
/// ——Target 各档气泡（304 宽 / 标题档高）全部不出屏（择位/落位断言前提：
/// egui Position 锚出屏 clamp 行为不进断言面，场景构造保证窗内成立）。
fn positioned_opened(placement: TipPlacement) -> egui_kittest::Harness<'static, TipState> {
    let mut harness = build_positioned(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        300.0,
        placement,
        TailVisibility::Auto,
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    harness
}

/// 像素采样（逻辑像素 == 图像像素，kittest ppp=1；button.rs close hover
/// 采样先例同款）——render 全程持锁串行。泛型状态袋（snap_tip 同款——
/// TipState / Tip3State 两袋共用）。
fn pixel_at<S>(harness: &mut egui_kittest::Harness<'static, S>, x: f32, y: f32) -> [u8; 3] {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().unwrap();
    let px = img.get_pixel(x.round() as u32, y.round() as u32);
    [px[0], px[1], px[2]]
}

// ---------------------------------------------------------------------------
// 常量组（值前置——50-plan T1 红档断言块逐字）
// ---------------------------------------------------------------------------

#[test]
fn constants_match_spec() {
    // 断言面 11 值（10 测试面「304/320/504/8/10/12/40/16/28/1/2」）
    assert_eq!(BUBBLE_MIN_WIDTH, 304.0);
    assert_eq!(BUBBLE_MAX_WIDTH, 320.0);
    assert_eq!(BUBBLE_MAX_HEIGHT, 504.0);
    assert_eq!(TAIL_VISIBLE_SHORT_SIDE, 8.0);
    assert_eq!(TAIL_MARGIN, 10.0);
    assert_eq!(CONTENT_MARGIN, 12.0);
    assert_eq!(CLOSE_BUTTON_SIZE, 40.0);
    assert_eq!(CLOSE_GLYPH_SIZE, 16.0);
    assert_eq!(TITLE_RIGHT_MARGIN, 28.0);
    assert_eq!(TOP_HIGHLIGHT_HEIGHT, 1.0);
    assert_eq!(TAIL_OCCLUSION, 2.0);
    // 断言面外常量（§0.3 全数覆盖口径——同样 pub + re-export）
    assert_eq!(TAIL_BODY_LONG_SIDE, 20.0);
    assert_eq!(TAIL_BODY_SHORT_SIDE, 10.0);
    assert_eq!(TAIL_VISIBLE_LONG_SIDE, 16.0);
    assert_eq!(SHORT_SIDE_BAND, 8.0);
    assert_eq!(ICON_RIGHT_MARGIN, 12.0);
    assert_eq!(BUTTON_ROW_GAP, 8.0);
    assert_eq!(UNTARGETED_WINDOW_MARGIN, 24.0);
    // palette 槽双值（teaching_tip 消费面复述——T0 已钉，本处锁消费面）
    assert_eq!(
        egui_fluent2::DARK.teaching_tip_bg,
        egui::Color32::from_rgb(0x28, 0x28, 0x28),
        "DARK.teaching_tip_bg 应为 #282828"
    );
    assert_eq!(
        egui_fluent2::LIGHT.teaching_tip_bg,
        egui::Color32::from_rgb(0xF9, 0xF9, 0xF9),
        "LIGHT.teaching_tip_bg 应为 #F9F9F9"
    );
    // 高光色（ARGB 记法：dark #0DFFFFFF / light #99FFFFFF——α 0x0D/0x99 白）
    assert_eq!(
        TOP_HIGHLIGHT_DARK,
        egui::Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x0D),
        "TOP_HIGHLIGHT_DARK 应为 #0DFFFFFF"
    );
    assert_eq!(
        TOP_HIGHLIGHT_LIGHT,
        egui::Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x99),
        "TOP_HIGHLIGHT_LIGHT 应为 #99FFFFFF"
    );
}

// ---------------------------------------------------------------------------
// Top 档定位 oracle（T1 默认档直落位——尾尖断言与 rect 口径无关：
// 目标 rect 是独立实测值，非气泡 rect 派生）
// ---------------------------------------------------------------------------

#[test]
fn top_placement_oracle() {
    let harness = opened(egui::Theme::Dark);
    let s = harness.state();
    assert!(s.open, "置位后应开");
    assert!(s.tip_rect != egui::Rect::NOTHING, "气泡应已渲染");
    let (anchor, tip) = (s.anchor_rect, s.tip_rect);
    // 气泡 rect 底缘 == 目标顶缘 Y − 8
    assert!(
        (tip.bottom() - (anchor.top() - TAIL_VISIBLE_SHORT_SIDE)).abs() < 0.5,
        "气泡底缘 {} 应 == 目标顶缘 {} − 8",
        tip.bottom(),
        anchor.top()
    );
    // 气泡水平居中于目标（尾尖 X == 目标中心 X 的载体）
    assert!(
        (tip.center().x - anchor.center().x).abs() < 0.5,
        "气泡中心 X {} 应 == 目标中心 X {}",
        tip.center().x,
        anchor.center().x
    );
    // 尾尖 == 目标顶缘中点（尾尖 = 气泡底缘中点下方 8；顶缘中点 =
    // (目标中心 X, 目标顶缘 Y)——egui Rect 无 top_center 方法，手工表达）
    let tail_tip = egui::pos2(tip.center().x, tip.bottom() + TAIL_VISIBLE_SHORT_SIDE);
    let want = egui::pos2(anchor.center().x, anchor.top());
    assert!(
        (tail_tip.x - want.x).abs() < 0.5 && (tail_tip.y - want.y).abs() < 0.5,
        "尾尖 ({}, {}) 应 == 目标顶缘中点 ({}, {})",
        tail_tip.x,
        tail_tip.y,
        want.x,
        want.y
    );
}

// ---------------------------------------------------------------------------
// ✕ 关闭路径（点击 → close_clicked + open 写回 false；Response 契约 r2 M-16）
// ---------------------------------------------------------------------------

#[test]
fn close_button_click_signals() {
    let mut harness = opened(egui::Theme::Dark);
    harness.get_by_label("关闭").click();
    harness.run();
    harness.run();
    let s = harness.state();
    assert!(s.close_clicked, "✕ 点击应置 close_clicked");
    assert!(!s.open, "✕ 点击应写回 open=false");
    assert!(!s.action_clicked, "✕ 路径不应置 action_clicked");
}

// ---------------------------------------------------------------------------
// I-1 + r3 修复守卫：头部 ✕ 贴可见气泡右上角（AlternateCloseButtonStyle
// HorizontalAlignment=Right / VerticalAlignment=Top 直译）——水平落点不随
// 标题长度浮动（修前实测：右距 230px 随标题内容伸缩）、垂直命中区顶恒钉
// 气泡顶（顶差 0，行高无关——r3 定案，修前 1~4 行实测 12/12/16/24）；
// 标题文本顶恒 = 气泡顶 + ContentMargin 12（官方字形-标题顶对齐）。判定
// = a11y 包围盒（kittest NodeRef::bounding_box，ppp=1 与逻辑像素同尺）
// vs 气泡 rect。
// ---------------------------------------------------------------------------

/// ✕ 几何三断言 + 标题文本锚位：右缘贴气泡右缘（右距 0）、命中区顶 ==
/// 气泡顶（顶差 0，行高无关）、命中区 40×40（CLOSE_BUTTON_SIZE）、标题
/// 文本顶 == 气泡顶 + 12（官方字形-标题顶对齐——r3 oracle 勘正）。
/// `title_label` = 场景标题全文（a11y label 查询键）。
fn assert_close_flushes_bubble_top_right(
    harness: &mut egui_kittest::Harness<'static, TipState>,
    title_label: &str,
) {
    let tip = harness.state().tip_rect;
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    let close_bb = harness
        .query_by_label("关闭")
        .expect("头部 ✕ 应在（非 light dismiss 档）")
        .accesskit_node()
        .bounding_box()
        .expect("✕ 应有 a11y 包围盒");
    let right_gap = f64::from(tip.right()) - close_bb.x1;
    assert!(
        right_gap.abs() < 0.5,
        "✕ 右缘应贴气泡右缘（HorizontalAlignment=Right 直译）：右距 {right_gap}px"
    );
    let top_gap = close_bb.y0 - f64::from(tip.top());
    assert!(
        top_gap.abs() < 0.5,
        "✕ 命中区顶应 == 气泡顶（顶差 0——VerticalAlignment=Top 行高无关恒钉，\
         r3 定案）：{top_gap}"
    );
    let (w, h) = (close_bb.x1 - close_bb.x0, close_bb.y1 - close_bb.y0);
    assert!(
        (w - f64::from(CLOSE_BUTTON_SIZE)).abs() < 0.5
            && (h - f64::from(CLOSE_BUTTON_SIZE)).abs() < 0.5,
        "✕ 命中区应 {CLOSE_BUTTON_SIZE}×{CLOSE_BUTTON_SIZE}：{w}×{h}"
    );
    // 标题文本顶差 12（ContentMargin padding 区顶——r3 oracle 勘正：修前
    // 1 行态文本顶 24 ≠ 官方 12）
    let title_bb = harness
        .query_by_label(title_label)
        .expect("标题文本应在（a11y label = 标题全文）")
        .accesskit_node()
        .bounding_box()
        .expect("标题应有 a11y 包围盒");
    let title_top_gap = title_bb.y0 - f64::from(tip.top());
    assert!(
        (title_top_gap - f64::from(CONTENT_MARGIN)).abs() < 0.5,
        "标题文本顶应 = 气泡顶 + ContentMargin 12（官方字形-标题顶对齐）：{title_top_gap}"
    );
}

/// 短标题场景：✕ 右缘贴边（修前右距 230px / r2 探针 238px——I-1 机制的
/// **主判别者**）+ 顶差 0 / 标题顶 12 oracle。
#[test]
fn close_button_flushes_bubble_top_right() {
    let mut harness = opened(egui::Theme::Dark);
    harness.run();
    assert_close_flushes_bubble_top_right(&mut harness, "标题");
}

/// 多行标题场景（r2-M-1 判别力修复）：显式换行、两短行——最宽行
/// （5 字符 ≈ 50px）**远小于**标题列宽 252。判别力实证（临时还原修前
/// 形态探针，用后还原）：✕ 尾随最宽行 → 右距实测 **217px** 必红——贪心
/// 换行长文本最宽行恰近满列、对修复**无判别力**（r2 探针实证移除
/// set_min_width 该形态仍绿），故本条不用长换行文本而构造「最宽行 ≪
/// 列宽」反例。主判别者仍为短标题场景（修前右距 230px / r2 探针 238px）。
#[test]
fn close_button_stays_flush_with_multiline_title() {
    let multiline_title = "两行标题一\n两行标题二";
    let mut harness = build_titled(egui::Theme::Dark, multiline_title);
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    assert_close_flushes_bubble_top_right(&mut harness, multiline_title);
}

/// 3 行标题行高无关守卫（r3 新增）：标题块高（3 行 ≈ 48px）超 ✕ 命中区
/// 40 时命中区顶**仍恒钉气泡顶**（顶差 0）——修前实测 ✕ 顶 16（漂移量
/// = max(0, (标题块高 − 40) / 2)，随行高无界增长，4 行档 24）；修后 ✕
/// 绝对锚定非 Hero 区顶右、行高无关。右距 0 / 40×40 / 标题顶 12 同验。
#[test]
fn close_button_top_anchored_with_three_line_title() {
    let tall_title = "三行标题第一行\n三行标题第二行\n三行标题第三行";
    let mut harness = build_titled(egui::Theme::Dark, tall_title);
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    assert_close_flushes_bubble_top_right(&mut harness, tall_title);
}

// ---------------------------------------------------------------------------
// Esc 关闭（载体机制申报偏离——TT-6 / r2 I-13 定案；契约钉值随载体交付）
// ---------------------------------------------------------------------------

#[test]
fn escape_closes_open() {
    let mut harness = opened(egui::Theme::Dark);
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(
        !harness.state().open,
        "Esc 应写回 open=false（egui Popup should_close 无条件含 Escape——载体机制）"
    );
    assert!(
        !harness.state().close_clicked,
        "Esc 路径 close_clicked 应保持 false（关闭路径契约——10 开合与关闭节：\
         Esc / 点外 / 强制关三路径 open 写 false 且 close_clicked=false）"
    );
}

// ---------------------------------------------------------------------------
// T2 定位 oracle 矩阵（14 档抽验——尾尖断言与 rect 口径无关：目标 rect
// 是独立实测值。窗 800×640 / target 顶距 300，各档气泡不出屏）
// ---------------------------------------------------------------------------

/// Bottom 档：尾尖==目标底缘中点、气泡 rect 顶缘==目标底缘 Y + 8。
#[test]
fn targeted_bottom_oracle() {
    let harness = positioned_opened(TipPlacement::Bottom);
    let s = harness.state();
    let (target, tip) = (s.anchor_rect, s.tip_rect);
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.top() - (target.bottom() + TAIL_VISIBLE_SHORT_SIDE)).abs() < 0.5,
        "气泡顶缘 {} 应 == 目标底缘 {} + 8",
        tip.top(),
        target.bottom()
    );
    let tail_tip = egui::pos2(tip.center().x, tip.top() - TAIL_VISIBLE_SHORT_SIDE);
    let want = egui::pos2(target.center().x, target.bottom());
    assert!(
        (tail_tip.x - want.x).abs() < 0.5 && (tail_tip.y - want.y).abs() < 0.5,
        "尾尖 ({}, {}) 应 == 目标底缘中点 ({}, {})",
        tail_tip.x,
        tail_tip.y,
        want.x,
        want.y
    );
}

/// Left 档：尾尖==目标左缘中点、气泡 rect 右缘==目标左缘 X − 8。
#[test]
fn targeted_left_oracle() {
    let harness = positioned_opened(TipPlacement::Left);
    let s = harness.state();
    let (target, tip) = (s.anchor_rect, s.tip_rect);
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.right() - (target.left() - TAIL_VISIBLE_SHORT_SIDE)).abs() < 0.5,
        "气泡右缘 {} 应 == 目标左缘 {} − 8",
        tip.right(),
        target.left()
    );
    let tail_tip = egui::pos2(tip.right() + TAIL_VISIBLE_SHORT_SIDE, tip.center().y);
    let want = egui::pos2(target.left(), target.center().y);
    assert!(
        (tail_tip.x - want.x).abs() < 0.5 && (tail_tip.y - want.y).abs() < 0.5,
        "尾尖 ({}, {}) 应 == 目标左缘中点 ({}, {})",
        tail_tip.x,
        tail_tip.y,
        want.x,
        want.y
    );
}

/// Right 档：尾尖==目标右缘中点、气泡 rect 左缘==目标右缘 X + 8。
#[test]
fn targeted_right_oracle() {
    let harness = positioned_opened(TipPlacement::Right);
    let s = harness.state();
    let (target, tip) = (s.anchor_rect, s.tip_rect);
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.left() - (target.right() + TAIL_VISIBLE_SHORT_SIDE)).abs() < 0.5,
        "气泡左缘 {} 应 == 目标右缘 {} + 8",
        tip.left(),
        target.right()
    );
    let tail_tip = egui::pos2(tip.left() - TAIL_VISIBLE_SHORT_SIDE, tip.center().y);
    let want = egui::pos2(target.right(), target.center().y);
    assert!(
        (tail_tip.x - want.x).abs() < 0.5 && (tail_tip.y - want.y).abs() < 0.5,
        "尾尖 ({}, {}) 应 == 目标右缘中点 ({}, {})",
        tail_tip.x,
        tail_tip.y,
        want.x,
        want.y
    );
}

/// TopRight 副词对齐：尾尖 X==目标中心 X、气泡 rect 左缘==目标中心 X − 20
/// （官方 TopRight 公式 (2tx+w)/2 − MinimumTipEdgeToTailCenter 28 的可见
/// 口径平移 −28+8）。
#[test]
fn targeted_top_right_oracle() {
    let harness = positioned_opened(TipPlacement::TopRight);
    let s = harness.state();
    let (target, tip) = (s.anchor_rect, s.tip_rect);
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.left() - (target.center().x - 20.0)).abs() < 0.5,
        "气泡左缘 {} 应 == 目标中心 X {} − 20（副词对齐）",
        tip.left(),
        target.center().x
    );
    // 尾恒指目标中心：尾尖 X == 目标中心 X（副词档尾不在气泡中心——
    // 在目标中心轴上）、Y == 目标顶缘（Top 系，气泡底缘外 8）
    let tail_tip = egui::pos2(target.center().x, tip.bottom() + TAIL_VISIBLE_SHORT_SIDE);
    let want = egui::pos2(target.center().x, target.top());
    assert!(
        (tail_tip.x - want.x).abs() < 0.5 && (tail_tip.y - want.y).abs() < 0.5,
        "尾尖 ({}, {}) 应 == 目标顶缘中点 ({}, {})",
        tail_tip.x,
        tail_tip.y,
        want.x,
        want.y
    );
}

/// 目标 Center：尾尖==目标中心点 X/Y 两轴、气泡 rect 底缘==目标中心 Y − 8
/// （r2 I-14 oracle 勘正口径）。
#[test]
fn targeted_center_oracle() {
    let harness = positioned_opened(TipPlacement::Center);
    let s = harness.state();
    let (target, tip) = (s.anchor_rect, s.tip_rect);
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.bottom() - (target.center().y - TAIL_VISIBLE_SHORT_SIDE)).abs() < 0.5,
        "气泡底缘 {} 应 == 目标中心 Y {} − 8",
        tip.bottom(),
        target.center().y
    );
    // 尾尖 = 气泡底缘中点下方 8 == 目标中心点两轴
    let tail_tip = egui::pos2(tip.center().x, tip.bottom() + TAIL_VISIBLE_SHORT_SIDE);
    assert!(
        (tail_tip.x - target.center().x).abs() < 0.5
            && (tail_tip.y - target.center().y).abs() < 0.5,
        "尾尖 ({}, {}) 应 == 目标中心点 ({}, {})",
        tail_tip.x,
        tail_tip.y,
        target.center().x,
        target.center().y
    );
}

// ---------------------------------------------------------------------------
// T2 择位矩阵（回退 + 强制关时序——外层当量阈值口径 r3 I-15）
// ---------------------------------------------------------------------------

/// 首选档空间不足→回退档出现（M-24：可用性对固定首选档同样生效）：
/// 窗 800×300、target 顶距 12（Top 空间 ≈ 40 < 择位 tipHeight = 可见高+24）
/// → Top 排 → 回退序第二 Bottom 出现（气泡顶缘 == 目标底缘 + 8）。
#[test]
fn fallback_when_preferred_insufficient() {
    let mut harness = build_positioned(
        egui::Theme::Dark,
        egui::vec2(800.0, 300.0),
        12.0,
        TipPlacement::Top,
        TailVisibility::Auto,
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let s = harness.state();
    assert!(s.open, "Top 放不下应回退而非强制关（Bottom 可用）");
    let (target, tip) = (s.anchor_rect, s.tip_rect);
    assert!(tip != egui::Rect::NOTHING, "回退档气泡应已渲染");
    assert!(
        (tip.top() - (target.bottom() + TAIL_VISIBLE_SHORT_SIDE)).abs() < 0.5,
        "回退档应为 Bottom 几何：气泡顶缘 {} 应 == 目标底缘 {} + 8",
        tip.top(),
        target.bottom()
    );
}

/// 放不下强制关 + 时序前提（r1 M-9）：贴边场景（窗 360×150、target 偏上
/// ——上下空间 < 择位 tipHeight（含 Center 判据：tipHeight > 上方空间 +
/// 目标半高）、左右 < 择位 tipWidth，十三档全排）首帧尺寸未定不判不写
/// false，尺寸定后帧才判。
#[test]
fn force_close_when_nowhere_fits_two_frame_timing() {
    let mut harness = build_positioned(
        egui::Theme::Dark,
        egui::vec2(360.0, 150.0),
        52.0, // target 高 28 → target.y ≈ 60..88、中心 y = 74
        TipPlacement::Auto,
        TailVisibility::Auto,
        false,
    );
    harness.state_mut().open = true;
    harness.step(); // 首帧（尺寸未定——两帧自锁桩无存档）
    assert!(
        harness.state().open,
        "首帧尺寸未定不判强制关：open 应保持 true（r1 M-9 时序前提）"
    );
    harness.step(); // 尺寸定后帧：择位全 false → open 写回 false
    assert!(
        !harness.state().open,
        "择位全排（tipDoesNotFit）应写回 open=false（官方 cpp L467-470 直译）"
    );
}

// ---------------------------------------------------------------------------
// T2 非目标模式（anchor None——Auto≡Bottom + 固定方位七档公式 TT-12；
// 可见气泡口径净空 = 裕量 24 + 短边带 8 = 32）
// ---------------------------------------------------------------------------

/// 非目标 Auto=窗底居中：气泡底缘 == 窗底 − 32、横向居中。
#[test]
fn untargeted_auto_bottom_center() {
    let mut harness = build_positioned(
        egui::Theme::Dark,
        egui::vec2(640.0, 400.0),
        0.0,
        TipPlacement::Auto,
        TailVisibility::Auto,
        true,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let tip = harness.state().tip_rect;
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.bottom() - (400.0 - 32.0)).abs() < 0.5,
        "气泡底缘 {} 应 == 窗底 400 − 32（裕量 24 + 短边带 8）",
        tip.bottom()
    );
    assert!(
        (tip.center().x - 320.0).abs() < 0.5,
        "气泡应横向居中（中心 {}）",
        tip.center().x
    );
}

/// 非目标固定档抽验两档（r2 M-17）：Top（气泡顶缘=窗顶+32、横向居中）；
/// BottomLeft（左缘=窗左+32、底缘=窗底−32）。
#[test]
fn untargeted_top_and_bottom_left() {
    // Top 档
    let mut harness = build_positioned(
        egui::Theme::Dark,
        egui::vec2(640.0, 400.0),
        0.0,
        TipPlacement::Top,
        TailVisibility::Auto,
        true,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let tip = harness.state().tip_rect;
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.top() - 32.0).abs() < 0.5,
        "气泡顶缘 {} 应 == 窗顶 + 32",
        tip.top()
    );
    assert!(
        (tip.center().x - 320.0).abs() < 0.5,
        "Top 档应横向居中（中心 {}）",
        tip.center().x
    );

    // BottomLeft 档
    let mut harness = build_positioned(
        egui::Theme::Dark,
        egui::vec2(640.0, 400.0),
        0.0,
        TipPlacement::BottomLeft,
        TailVisibility::Auto,
        true,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let tip = harness.state().tip_rect;
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.left() - 32.0).abs() < 0.5,
        "气泡左缘 {} 应 == 窗左 + 32",
        tip.left()
    );
    assert!(
        (tip.bottom() - (400.0 - 32.0)).abs() < 0.5,
        "气泡底缘 {} 应 == 窗底 − 32",
        tip.bottom()
    );
}

/// 非目标 Center：窗正中（双轴居中）、无尾（与目标 Center 分立——r1 I-7
/// 拆分）。像素断言：气泡顶缘中点上方（尾位）为窗底色非气泡底色。
#[test]
fn untargeted_center_no_tail() {
    let mut harness = build_positioned(
        egui::Theme::Dark,
        egui::vec2(640.0, 400.0),
        0.0,
        TipPlacement::Center,
        TailVisibility::Auto,
        true,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let tip = harness.state().tip_rect;
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.center().x - 320.0).abs() < 0.5 && (tip.center().y - 200.0).abs() < 0.5,
        "气泡应双轴居中（中心 ({}, {})）",
        tip.center().x,
        tip.center().y
    );
    // 无尾：顶缘中点上方 4px = 面板底色（CentralPanel fill = panel_bg——
    // 实测参照；气泡底色 #282828 会更亮）
    let panel_bg = {
        let p = egui_fluent2::palette(egui::Theme::Dark);
        [p.panel_bg.r(), p.panel_bg.g(), p.panel_bg.b()]
    };
    let px = pixel_at(&mut harness, tip.center().x, tip.top() - 4.0);
    assert_eq!(
        px, panel_bg,
        "非目标 Center 档（TailVisibility Auto）顶缘上方应为面板底色（无尾）"
    );
}

/// 非目标 + Visible 尾可见（尾朝上、顶缘居中——r4 M-25：非目标生效择位
/// 恒 Bottom ⇒ 尾恒朝上，与 placement 档无关——取 Center 档最刁钻场景）。
/// 像素断言：尾尖点为气泡底色、尾尖外（再上 4px）为窗底色。
#[test]
fn untargeted_visible_tail_up() {
    let mut harness = build_positioned(
        egui::Theme::Dark,
        egui::vec2(640.0, 400.0),
        0.0,
        TipPlacement::Center,
        TailVisibility::Visible,
        true,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let tip = harness.state().tip_rect;
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    let (bubble_bg, panel_bg) = {
        let p = egui_fluent2::palette(egui::Theme::Dark);
        (
            [
                p.teaching_tip_bg.r(),
                p.teaching_tip_bg.g(),
                p.teaching_tip_bg.b(),
            ],
            [p.panel_bg.r(), p.panel_bg.g(), p.panel_bg.b()],
        )
    };
    // 尾中部（顶缘中点上方 4——距尖 4px、距斜边 4px，抗锯齿安全区）=
    // 气泡底色（尾可见、朝上）
    let tip_px = pixel_at(&mut harness, tip.center().x, tip.top() - 4.0);
    assert_eq!(
        tip_px, bubble_bg,
        "非目标 Visible 档尾中部应为气泡底色（尾可见、朝上）"
    );
    // 尾外（顶缘中点上方 12，可见尾短边 8 之外）= 面板底色（不超高）
    let out_px = pixel_at(&mut harness, tip.center().x, tip.top() - 12.0);
    assert_eq!(
        out_px, panel_bg,
        "尾尖外应为面板底色（可见尾短边 8——不超高）"
    );
}

/// Target + Collapsed 尾隐藏（r3 M-23）：placement=Bottom + tail_visibility
/// =Collapsed——尾多边形节点不存在（尾位为窗底色）、尾侧描边闭合=开边
/// 合拢（尾段缘线为描边色——开边时该段被尾填充遮盖无线）。
#[test]
fn target_collapsed_tail_hidden() {
    let mut harness = build_positioned(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        300.0,
        TipPlacement::Bottom,
        TailVisibility::Collapsed,
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let s = harness.state();
    let (target, tip) = (s.anchor_rect, s.tip_rect);
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.top() - (target.bottom() + TAIL_VISIBLE_SHORT_SIDE)).abs() < 0.5,
        "Collapsed 档落位不变（无尾锚定保留）：气泡顶缘 {} 应 == 目标底缘 + 8",
        tip.top()
    );
    let border = {
        let p = egui_fluent2::palette(egui::Theme::Dark);
        [
            p.border_default.r(),
            p.border_default.g(),
            p.border_default.b(),
        ]
    };
    let panel_bg = {
        let p = egui_fluent2::palette(egui::Theme::Dark);
        [p.panel_bg.r(), p.panel_bg.g(), p.panel_bg.b()]
    };
    // 尾位（顶缘中点上方 4——目标底缘之下的 8px 间隙带内）= 面板底色
    //（无尾多边形伸出）
    let tail_px = pixel_at(&mut harness, tip.center().x, tip.top() - 4.0);
    assert_eq!(
        tail_px, panel_bg,
        "Collapsed 档尾位应为面板底色（尾多边形节点不存在）"
    );
    // 尾侧描边闭合：尾段缘线（顶缘中点、Inside 描边 1px 内）显著亮于面板
    // 底（1px 线跨像素有抗锯齿混色——不钉纯色，亮度差断言；开边时该段
    // 被尾填充遮盖无线、此处应无线）
    let luma = |px: [u8; 3]| 0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32;
    let edge_px = pixel_at(&mut harness, tip.center().x, tip.top());
    assert!(
        luma(edge_px) > luma(panel_bg) + 8.0,
        "Collapsed 档尾侧缘线应为描边亮档（开边合拢）：采 {:?} vs 面板底 {:?} / 描边 {:?}",
        edge_px,
        panel_bg,
        border
    );
}

// ---------------------------------------------------------------------------
// T3 组成槽（Hero SizedTexture / action 钮 / light dismiss / 文本槽族）
// ---------------------------------------------------------------------------

use egui::ColorImage;
use egui_fluent2::HeroContentPlacement;

/// 测试纹理（纯色 accent ColorImage 现场构造，测试各持一份——不做静态
/// 共享：OnceLock 槽位在并行测试下会被首个到场的尺寸占坑，其余尺寸
/// 误用同图（实测 64×32 场景拿到 400×300 图，择位随之漂）；load_texture
/// 每帧同 id 幂等）
fn hero_texture(width: u32, height: u32) -> ColorImage {
    ColorImage::new(
        [width as usize, height as usize],
        vec![egui::Color32::from_rgb(0x00, 0x78, 0xD4); (width * height) as usize],
    )
}

/// T3 组成槽状态袋（TipState 扩展面——hero 渲染断言经像素行扫描，state
/// 仅承载开合与信号）
struct Tip3State {
    open: bool,
    anchor_rect: egui::Rect,
    tip_rect: egui::Rect,
    close_clicked: bool,
    action_clicked: bool,
}

impl Default for Tip3State {
    fn default() -> Self {
        Self {
            open: false,
            anchor_rect: egui::Rect::NOTHING,
            tip_rect: egui::Rect::NOTHING,
            close_clicked: false,
            action_clicked: false,
        }
    }
}

/// T3 组成槽 harness（全槽配置面）：文本槽三件 + action + hero（可选）+
/// light dismiss + 点外钮（light dismiss 断言载体）。
#[allow(clippy::too_many_arguments)]
fn build_full(
    theme: egui::Theme,
    window: egui::Vec2,
    target_y: f32,
    placement: TipPlacement,
    content: Option<&'static str>,
    subtitle: Option<&'static str>,
    icon: Option<char>,
    hero: Option<(u32, u32, HeroContentPlacement)>,
    action: Option<&'static str>,
    light_dismiss: bool,
) -> egui_kittest::Harness<'static, Tip3State> {
    // hero 纹理保活箱（下帧替换时才释放上一帧的）：TextureHandle 在 UI
    // 闭包尾即弃的话，同帧 delta = set+free 成对——渲染器刚上传就注销
    //（egui_wgpu 对缺失纹理静默跳过 mesh），hero 像素断言必空。标准
    // egui 纹理生命周期契约 = 调用方保活，测试侧照办。
    let hero_keep = std::sync::Mutex::new(None::<egui::TextureHandle>);
    egui_kittest::Harness::builder()
        .with_size(window)
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut Tip3State| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                        ui.add_space(target_y);
                        let anchor = ui.button("锚件");
                        let outside = ui.button("点外钮");
                        state.anchor_rect = anchor.rect;
                        if anchor.clicked() {
                            state.open = !state.open;
                        }
                        let _ = outside.clicked();
                        let mut tip = TeachingTip::new("标题").placement(placement);
                        if let Some(c) = content {
                            tip = tip.content(c);
                        }
                        if let Some(s) = subtitle {
                            tip = tip.subtitle(s);
                        }
                        if let Some(g) = icon {
                            tip = tip.icon(egui_fluent2::icon_text(g, 16.0));
                        }
                        if let Some((w, h, hp)) = hero {
                            let handle = ui.ctx().load_texture(
                                "test_hero",
                                hero_texture(w, h),
                                egui::TextureOptions::default(),
                            );
                            // 保活（见 hero_keep 注）
                            *hero_keep.lock().unwrap() = Some(handle.clone());
                            tip = tip
                                .hero(egui::load::SizedTexture::from_handle(&handle))
                                .hero_placement(hp);
                        }
                        if let Some(a) = action {
                            tip = tip.action(a);
                        }
                        if light_dismiss {
                            tip = tip.light_dismiss(true);
                        }
                        let r = tip.show(ui, Some(&anchor), &mut state.open);
                        state.tip_rect = r.response.rect;
                        state.close_clicked |= r.close_clicked;
                        state.action_clicked |= r.action_clicked;
                    });
                });
            },
            Tip3State::default(),
        )
}

/// content/subtitle/icon 三槽渲染契约（独立节点存在——语义级断言；视觉归
/// T6 快照与读图层）。
#[test]
fn content_subtitle_icon_slots_render() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        100.0,
        TipPlacement::Top,
        Some("正文内容"),
        Some("副标题"),
        Some(egui_fluent2::icon::PAGE),
        None,
        None,
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("正文内容").is_some(),
        "content 槽应渲染为独立节点"
    );
    assert!(
        harness.query_by_label("副标题").is_some(),
        "subtitle 槽应渲染为独立节点"
    );
    assert!(harness.query_by_label("标题").is_some(), "标题应在（对照）");
}

/// action 点击 → action_clicked==true 且 open 不变（官方语义 action 后留存）。
#[test]
fn action_click_signals_and_stays_open() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        100.0,
        TipPlacement::Top,
        Some("正文内容"),
        None,
        None,
        None,
        Some("知道了"),
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    harness.get_by_label("知道了").click();
    harness.run();
    harness.run();
    let s = harness.state();
    assert!(s.action_clicked, "action 点击应置 action_clicked");
    assert!(s.open, "action 点击后气泡应留存（open 不变——官方语义）");
    assert!(!s.close_clicked, "action 路径不应置 close_clicked");
}

/// light dismiss 档：头部 ✕ 自动移除（节点消失——官方直译）+ 点外关
///（open 写回 false；载体 CloseOnClickOutside）。
#[test]
fn light_dismiss_removes_close_button_and_closes_on_outside_click() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        100.0,
        TipPlacement::Top,
        Some("正文内容"),
        None,
        None,
        None,
        None,
        true,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("关闭").is_none(),
        "light dismiss 档头部 ✕ 应自动移除（官方 Note 直译）"
    );
    harness.get_by_label("点外钮").click();
    harness.run();
    harness.run();
    assert!(!harness.state().open, "点外应关层（light dismiss）");
    assert!(
        !harness.state().close_clicked,
        "点外路径 close_clicked 应保持 false（关闭路径契约）"
    );
}

/// Hero full-bleed 贴宽：hero 图像宽度贴**气泡全宽**（官方 HeroContentBorder
/// 挂 ContentRootGrid Row 0/2 直译——full-bleed，M-1 裁定；气泡实测宽 304，
/// base_w 贴宽基准地板两帧恒定；400×100 纹理 fit-width resize 保纵横比 →
/// 304×76）。target_y 220 抬高目标（气泡高 140、择位高 164 ≤ 目标上方净空
/// 236——Top 档不被空间条件排掉）。像素行扫描计纹理色跨度（纯色 accent
/// 纹理，行扫描可靠）。
#[test]
fn hero_fits_content_width() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        220.0,
        TipPlacement::Top,
        None,
        None,
        None,
        Some((400, 100, HeroContentPlacement::Top)),
        None,
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let tip = harness.state().tip_rect;
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    let content_w = tip.width();
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().unwrap();
        // 气泡区全域行扫描（多行取并集——hero 的 y 起点含载体 frame 边距
        // 叠加，钉行数脆；accent 只来自 hero 纹理，并集跨度即其 x 向宽度）
        let y0 = tip.top().round() as u32;
        let y1 = (tip.top() + 200.0).round() as u32;
        let accent = [0x00, 0x78, 0xD4];
        let mut min_x = u32::MAX;
        let mut max_x = 0;
        for y in y0..y1.min(img.height()) {
            for x in 0..img.width() {
                let px = img.get_pixel(x, y);
                if [px[0], px[1], px[2]] == accent {
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                }
            }
        }
        assert!(
            min_x != u32::MAX,
            "气泡区应扫到 hero 纹理色（Top 档在标题上方）"
        );
        let span = (max_x - min_x + 1) as f32;
        // 容差 3：hero 几何宽 = 气泡全宽 304（贴底测试的 hero_h 钉值交叉
        // 佐证），exact-color 跨度在左右羽化边各损 1~2px 抗锯齿混色
        //（实测 302）——±3 容差容纳羽化、排除真实内缩（修前 280 差 24 必红）
        assert!(
            (span - content_w).abs() < 3.0,
            "hero 渲染宽 {span} 应贴气泡全宽 {content_w}（full-bleed fit-width 保纵横比）"
        );
    }
}

/// Hero 三组官方条件·①（kittest 行为面）：hero 区高 > 非 Hero 区高 − 20
/// → 排 Left/Right——大 hero（400×300，full-bleed 贴宽后 304×228）+
/// placement=Left 请求 → 回退 Top 几何（气泡底缘 == 目标顶缘 − 8）。窗
/// 800×800、target_y 340 抬高目标（气泡高 292、择位高 316 ≤ 上方净空
/// ≈356——Top 档不被空间条件排掉，回退序 Left 系 [Left, Right, Top, …]
/// 落 Top）。
#[test]
fn hero_large_bans_left_right() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 800.0),
        340.0,
        TipPlacement::Left,
        None,
        None,
        None,
        Some((400, 300, HeroContentPlacement::Auto)),
        None,
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let s = harness.state();
    let (target, tip) = (s.anchor_rect, s.tip_rect);
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.bottom() - (target.top() - TAIL_VISIBLE_SHORT_SIDE)).abs() < 0.5,
        "大 hero 应排 Left/Right（高度条件）、回退 Top：气泡底缘 {} 应 == 目标顶缘 {} − 8",
        tip.bottom(),
        target.top()
    );
}

/// Hero 三组官方条件·①反例：hero 区高恰 ≤ 非 Hero 区高 − 20 时 Left 仍
/// 可选——低纵横比 hero（400×40；full-bleed 贴宽后 304×30.4，仍低于高度
/// 阈值 64 − 20 = 44——反例意图保持：高度未超阈值、Left 系不被条件①排）
/// + placement=Left → Left 几何（气泡右缘 == 目标左缘 − 8）。
#[test]
fn hero_small_keeps_left() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        100.0,
        TipPlacement::Left,
        None,
        None,
        None,
        Some((400, 40, HeroContentPlacement::Auto)),
        None,
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let s = harness.state();
    let (target, tip) = (s.anchor_rect, s.tip_rect);
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.right() - (target.left() - TAIL_VISIBLE_SHORT_SIDE)).abs() < 0.5,
        "小 hero（低于高度阈值）Left 应仍可选：气泡右缘 {} 应 == 目标左缘 {} − 8",
        tip.right(),
        target.left()
    );
}

/// Hero 三组官方条件·②：HeroContentPlacement=Bottom → 排顶系六档——
/// placement=Top 请求 → 回退 Bottom 几何（气泡顶缘 == 目标底缘 + 8）。
#[test]
fn hero_placement_bottom_bans_top_family() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        100.0,
        TipPlacement::Top,
        None,
        None,
        None,
        Some((400, 100, HeroContentPlacement::Bottom)),
        None,
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let s = harness.state();
    let (target, tip) = (s.anchor_rect, s.tip_rect);
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.top() - (target.bottom() + TAIL_VISIBLE_SHORT_SIDE)).abs() < 0.5,
        "hero=Bottom 应排顶系六档、回退 Bottom：气泡顶缘 {} 应 == 目标底缘 {} + 8",
        tip.top(),
        target.bottom()
    );
}

/// Hero 三组官方条件·③：HeroContentPlacement=Top → 排底系五档——
/// placement=Bottom 请求 → 回退 Top 几何（气泡底缘 == 目标顶缘 − 8）。
/// target_y 170 抬高目标（full-bleed 贴宽后气泡高 140、择位高 164 ≤
/// 上方净空 186——Top 档不被空间条件排掉）。
#[test]
fn hero_placement_top_bans_bottom_family() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        170.0,
        TipPlacement::Bottom,
        None,
        None,
        None,
        Some((400, 100, HeroContentPlacement::Top)),
        None,
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let s = harness.state();
    let (target, tip) = (s.anchor_rect, s.tip_rect);
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    assert!(
        (tip.bottom() - (target.top() - TAIL_VISIBLE_SHORT_SIDE)).abs() < 0.5,
        "hero=Top 应排底系五档、回退 Top：气泡底缘 {} 应 == 目标顶缘 {} − 8",
        tip.bottom(),
        target.top()
    );
}

/// I-3 槽序守卫：Hero Bottom 槽渲染在**按钮行之下**（官方
/// HeroContentBorder.(Grid.Row)=2 直译，xaml L110-111——修前 hero-bottom
/// 段误置于 action 块之前）+ full-bleed 贴底守卫（M-1 裁定：hero 通栏
/// 末行贴气泡底缘）。判定 = hero 纹理色首行像素 y（纯色 accent 纹理；
/// standard_button 填充走 control_fill 中性色档不与 accent 相混）vs
/// 按钮 a11y 底缘与气泡底缘：行序严格在下、与按钮行距 12（ButtonPanelMargin
/// 同款上距）、首行 = 气泡底缘 − hero 高（400×100 纹理贴气泡实测宽
/// 保纵横比 → 高 = 宽 × 100/400）。
#[test]
fn hero_bottom_renders_below_action_row() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        100.0,
        TipPlacement::Top,
        None,
        None,
        None,
        Some((400, 100, HeroContentPlacement::Bottom)),
        Some("知道了"),
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let tip = harness.state().tip_rect;
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    let action_bb = harness
        .get_by_label("知道了")
        .accesskit_node()
        .bounding_box()
        .expect("action 钮应有 a11y 包围盒");
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().unwrap();
        // 气泡区全域扫描 accent 纹理色（并集首行 = hero 顶行）
        let accent = [0x00, 0x78, 0xD4];
        let (y0, y1) = (tip.top().round() as u32, tip.bottom().round() as u32);
        let mut hero_min_y = u32::MAX;
        for y in y0..y1.min(img.height()) {
            for x in 0..img.width() {
                let px = img.get_pixel(x, y);
                if [px[0], px[1], px[2]] == accent {
                    hero_min_y = hero_min_y.min(y);
                    break;
                }
            }
        }
        assert!(
            hero_min_y != u32::MAX,
            "气泡区应扫到 hero 纹理色（Bottom 档在按钮行之下）"
        );
        let hero_min_y = f64::from(hero_min_y);
        assert!(
            hero_min_y > action_bb.y1,
            "hero 首行 {} 应在按钮行底缘 {} 之下（Row 2 槽序）",
            hero_min_y,
            action_bb.y1
        );
        let gap = hero_min_y - action_bb.y1;
        assert!(
            (gap - 12.0).abs() < 1.0,
            "hero 首行与按钮行底缘距应 ≈ 12（ButtonPanelMargin 同款上距）：{gap}"
        );
        // full-bleed 贴底（M-1）：hero 首行 = 气泡底缘 − hero 高
        //（400×100 纹理贴气泡全宽保纵横比）
        let hero_h = tip.width() * 100.0 / 400.0;
        assert!(
            (hero_min_y - (f64::from(tip.bottom()) - f64::from(hero_h))).abs() < 1.0,
            "hero 首行 {} 应贴气泡底缘 full-bleed（= 底缘 {} − hero 高 {hero_h}）：\
             差 {}",
            hero_min_y,
            tip.bottom(),
            hero_min_y - (f64::from(tip.bottom()) - f64::from(hero_h))
        );
    }
}

/// I-2 槽色守卫：light dismiss 档尾多边形填充 == 气泡底色（官方 LightDismiss
/// 视觉态 TailPolygon.Fill = TeachingTipTransientBackground 直译，xaml L21
/// ——尾随气泡换 transient 底；修前尾恒 teaching_tip_bg、同帧两色）。
/// 像素采样：气泡内净空点与尾中部同为 layer_bg。窗 800×640、target_y 100
/// ——Top 档气泡（高 ~90、择位高 ~114）不被空间条件排掉、尾朝下指目标。
#[test]
fn light_dismiss_tail_fill_matches_bubble() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        100.0,
        TipPlacement::Top,
        Some("正文内容"),
        None,
        None,
        None,
        None,
        true,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let tip = harness.state().tip_rect;
    assert!(tip != egui::Rect::NOTHING, "气泡应已渲染");
    let layer_bg = {
        let p = egui_fluent2::palette(egui::Theme::Dark);
        [p.layer_bg.r(), p.layer_bg.g(), p.layer_bg.b()]
    };
    // 气泡内净空采样：标题行右段（x = 中心 + 100 在气泡内、无文本）
    let bubble_px = pixel_at(&mut harness, tip.center().x + 100.0, tip.top() + 30.0);
    assert_eq!(bubble_px, layer_bg, "light dismiss 档气泡底应 = layer_bg");
    // 尾中部采样：Top 档尾朝下、尖 = 气泡底缘外 8；底缘下 4 处多边形
    // 半宽 4——中心点为多边形内部（untargeted_visible_tail_up 同构几何）
    let tail_px = pixel_at(&mut harness, tip.center().x, tip.bottom() + 4.0);
    assert_eq!(
        tail_px, layer_bg,
        "light dismiss 档尾填充应与气泡同底色（TailPolygon.Fill 同源直译）"
    );
}

// ---------------------------------------------------------------------------
// T6 组件快照（§4.2 层 2——渲染基准回归。清单 = 10 分文档测试面快照行
// 逐项：Target 四方位 + 副词档 TopRight + 非目标窗底 + 非目标 Visible +
// Hero Top + light dismiss + light 主题抽 2 + action 钮行 = 12 张。
// 开层用断言面同款 harness——已 run() 收敛（sizing + 淡入毕），
// snapshot 取当前帧。快照字体：内置字体链——✕ E711 / CJK 落替换形）
// ---------------------------------------------------------------------------

/// 快照归档（渲染持锁串行——RENDER_LOCK 家规；泛型兼容 TipState /
/// Tip3State 两状态袋）。
fn snap_tip<S>(mut harness: egui_kittest::Harness<'static, S>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.snapshot(name);
}

/// Target 四方位·Top（dark，默认档——opened 同场景）。
#[test]
fn snapshot_teaching_tip_dark_top() {
    snap_tip(opened(egui::Theme::Dark), "teaching-tip-dark-top");
}

/// Target 四方位·Bottom（dark）。
#[test]
fn snapshot_teaching_tip_dark_bottom() {
    snap_tip(
        positioned_opened(TipPlacement::Bottom),
        "teaching-tip-dark-bottom",
    );
}

/// Target 四方位·Left（dark）。
#[test]
fn snapshot_teaching_tip_dark_left() {
    snap_tip(
        positioned_opened(TipPlacement::Left),
        "teaching-tip-dark-left",
    );
}

/// Target 四方位·Right（dark）。
#[test]
fn snapshot_teaching_tip_dark_right() {
    snap_tip(
        positioned_opened(TipPlacement::Right),
        "teaching-tip-dark-right",
    );
}

/// 副词档·TopRight（dark——尾尖 X==目标中心 X、气泡左缘==目标中心 − 20
/// 的副词对齐形态）。
#[test]
fn snapshot_teaching_tip_dark_top_right() {
    snap_tip(
        positioned_opened(TipPlacement::TopRight),
        "teaching-tip-dark-top-right",
    );
}

/// 非目标窗底（dark——Auto≡Bottom、气泡底缘==窗底 − 32、无尾）。
#[test]
fn snapshot_teaching_tip_dark_untargeted_bottom() {
    let mut harness = build_positioned(
        egui::Theme::Dark,
        egui::vec2(640.0, 400.0),
        0.0,
        TipPlacement::Auto,
        TailVisibility::Auto,
        true,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    snap_tip(harness, "teaching-tip-dark-untargeted-bottom");
}

/// 非目标 Visible（dark——尾朝上、顶缘居中，r4 M-25 生效择位恒 Bottom）。
#[test]
fn snapshot_teaching_tip_dark_untargeted_visible() {
    let mut harness = build_positioned(
        egui::Theme::Dark,
        egui::vec2(640.0, 400.0),
        0.0,
        TipPlacement::Center,
        TailVisibility::Visible,
        true,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    snap_tip(harness, "teaching-tip-dark-untargeted-visible");
}

/// Hero Top（dark——hero 图像 fit-width 在标题列之上）。
#[test]
fn snapshot_teaching_tip_dark_hero_top() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        220.0,
        TipPlacement::Top,
        None,
        None,
        None,
        Some((400, 100, HeroContentPlacement::Top)),
        None,
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    snap_tip(harness, "teaching-tip-dark-hero-top");
}

/// light dismiss 档（dark——头部 ✕ 移除、CloseOnClickOutside 载体、
/// layer_bg 代用底色）。
#[test]
fn snapshot_teaching_tip_dark_light_dismiss() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        100.0,
        TipPlacement::Top,
        Some("正文内容"),
        None,
        None,
        None,
        None,
        true,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    snap_tip(harness, "teaching-tip-dark-light-dismiss");
}

/// light 主题抽 2 之 1：Target Top（浅色底 / 高光色 / 描边全换档）。
#[test]
fn snapshot_teaching_tip_light_top() {
    snap_tip(opened(egui::Theme::Light), "teaching-tip-light-top");
}

/// light 主题抽 2 之 2：非目标窗底（浅色气泡 + 尾侧开边过渡线）。
#[test]
fn snapshot_teaching_tip_light_untargeted_bottom() {
    let mut harness = build_positioned(
        egui::Theme::Light,
        egui::vec2(640.0, 400.0),
        0.0,
        TipPlacement::Auto,
        TailVisibility::Auto,
        true,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    snap_tip(harness, "teaching-tip-light-untargeted-bottom");
}

/// action 钮行（dark——standard_button 直译档与正文距 12）。
#[test]
fn snapshot_teaching_tip_dark_action() {
    let mut harness = build_full(
        egui::Theme::Dark,
        egui::vec2(800.0, 640.0),
        100.0,
        TipPlacement::Top,
        Some("正文内容"),
        None,
        None,
        None,
        Some("知道了"),
        false,
    );
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    snap_tip(harness, "teaching-tip-dark-action");
}
