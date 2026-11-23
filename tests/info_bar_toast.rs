//! info_bar_toast 行为断言 + 规格值断言 + 快照矩阵（迭代㉘
//! `.temp/changes/2026-11-20-infobar-toast/`）。
//!
//! 断言十五条（分文档测试面逐条 + M-r3-3 wrap 补条 + M-2 Bottom 系堆叠
//! 方向补条）：六值枚举与规格常量、两段式时序契约（最迟下帧）、duration
//! 计时与常驻档（含 NaN/负零防御）、手动关闭与 Closing 相期防御、堆叠
//! 纵排间距（Top 系自上向下 + Bottom 系自下向上）、多例同 title 双节点
//! 共存（树遍历通道——get_by_label 同名双匹配 panic 不可用）、六方位边距
//! 抽验、长文本折行高度进堆叠、宽度上限。
//!
//! 确定性来源与 info_bar.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死主题）；窗 640×400。测试时序：回调内 drain
//! 入队 + layer 渲染，钉 time 单帧推进（content_dialog 先例手法）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

use egui_fluent2::{InfoBarSeverity, ToastPosition};

/// 钉死文案（堆叠/共存/折行断言的定位载体）
const TITLE_A: &str = "已保存";
const TITLE_B: &str = "正在同步";
const MESSAGE: &str = "文件已写入磁盘。";
/// 长 message（超出 wrap 宽必折多行——M-r3-3 断言载体）
const MESSAGE_LONG: &str = "配置文件写入失败：目标磁盘空间不足，请清理后重试；\
    若问题持续，请检查磁盘连接状态或联系管理员获取更多帮助与支持。";

/// 首帧待入队清单（回调 drain 语义——每条只入队一次）
#[derive(Clone)]
struct Pending {
    severity: InfoBarSeverity,
    title: &'static str,
    message: &'static str,
    duration: f32,
    position: ToastPosition,
}

#[derive(Default)]
struct ToastState {
    /// 回调开头 drain 全部入队（layer 在入队**前**调用——「最迟下帧」
    /// 契约的载体序；当帧即见的非违约面走 [`build_layer_last`]）
    enqueue: Vec<Pending>,
}

fn pending(
    severity: InfoBarSeverity,
    title: &'static str,
    message: &'static str,
    duration: f32,
    position: ToastPosition,
) -> Pending {
    Pending {
        severity,
        title,
        message,
        duration,
        position,
    }
}

/// 常规 harness：layer 先跑、入队后跑（时序契约断言面）。
fn build(state: ToastState) -> egui_kittest::Harness<'static, ToastState> {
    build_inner(state, false, egui::Theme::Dark)
}

/// layer 后置变体：入队先跑、layer 后跑（同帧即见的非违约面 + 快照用）。
fn build_layer_last(state: ToastState) -> egui_kittest::Harness<'static, ToastState> {
    build_inner(state, true, egui::Theme::Dark)
}

fn build_inner(
    state: ToastState,
    layer_last: bool,
    theme: egui::Theme,
) -> egui_kittest::Harness<'static, ToastState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(640.0, 400.0))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut ToastState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let ctx = ui.ctx().clone();
                    let mut enqueue = |_ui: &mut egui::Ui| {
                        for e in state.enqueue.drain(..) {
                            egui_fluent2::info_bar_toast(
                                &ctx, e.severity, e.title, e.message, e.duration, e.position,
                            );
                        }
                    };
                    if layer_last {
                        enqueue(ui);
                        egui_fluent2::info_bar_toast_layer(ui);
                    } else {
                        egui_fluent2::info_bar_toast_layer(ui);
                        enqueue(ui);
                    }
                });
            },
            state,
        )
}

/// 钉 time 推帧（退场/计时断言的确定性载体——content_dialog 先例手法）。
fn push_frames(harness: &mut egui_kittest::Harness<'static, ToastState>, base: f64, n: usize) {
    for i in 0..n {
        harness.input_mut().time = Some(base + i as f64 * (1.0 / 60.0));
        harness.step();
    }
}

/// 树遍历收集 label 精确匹配的节点 rect（多例同 title 的唯一可用通道——
/// get_by_label 同名双匹配无条件 panic，r2-M 核对在档）
fn rects_by_label(
    harness: &egui_kittest::Harness<'static, ToastState>,
    label: &str,
) -> Vec<egui::Rect> {
    harness
        .root()
        .children_recursive()
        .filter(|n| n.accesskit_node().label().as_deref() == Some(label))
        .map(|n| n.rect())
        .collect()
}

/// 锚定偏移浮点计量的亚像素容差断言
fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.5
}

// ---------------------------------------------------------------------------
// 规格值断言（值前置——50-plan 断言代码块）
// ---------------------------------------------------------------------------

/// 常量六枚（qfw InfoBarManager :332-333 直译 margin 24 / spacing 16；
/// TOAST_MAX_WIDTH 对照 TOOLTIP_MAX_WIDTH=320 先例定值；动效 Direct
/// Entrance 167ms + Bare Minimum 83ms Opacity + 滑移 16px qfw :484-486
/// 直译——TB-7 预授权实现期定案值）；ToastPosition 六值存在 + derive 面
/// （Debug/Clone/Copy/PartialEq/Eq/Hash——分桶键需 Hash）编译面核对。
#[test]
fn constants_and_position_variants_match_canon() {
    assert_eq!(egui_fluent2::TOAST_MARGIN, 24.0);
    assert_eq!(egui_fluent2::TOAST_SPACING, 16.0);
    assert_eq!(egui_fluent2::TOAST_MAX_WIDTH, 320.0);
    assert_eq!(egui_fluent2::TOAST_ENTER_SECS, 0.167);
    assert_eq!(egui_fluent2::TOAST_FADE_SECS, 0.083);
    assert_eq!(egui_fluent2::TOAST_SLIDE_DISTANCE, 16.0);
    // 六值存在（全臂穷举——漏值编译红）+ derive 面可用
    let all = [
        ToastPosition::Top,
        ToastPosition::Bottom,
        ToastPosition::TopLeft,
        ToastPosition::TopRight,
        ToastPosition::BottomLeft,
        ToastPosition::BottomRight,
    ];
    for p in all {
        let _ = format!("{p:?}");
        let mut set = std::collections::HashSet::new();
        set.insert(p);
        assert!(set.contains(&p), "Hash/PartialEq/Eq 可用（分桶键要求）");
        let _clone: ToastPosition = p;
    }
}

// ---------------------------------------------------------------------------
// 两段式时序契约（TB-14：入队后最迟下帧——同帧 layer 已跑过则次帧）
// ---------------------------------------------------------------------------

/// 最迟下帧：layer 先跑（本 step 首个 pass 队列空）→ 入队 → 随后必可见
/// （label == title）。观测边界：kittest step 含 sizing+渲染多 pass，
/// 「首个 pass 不显示」不可单步观测——契约取「入队后下一次 step 周期内
/// 必然显示」为断言面（弱于设计的 pass 级表述，如实申报）；当帧即见的
/// 非违约面由 [`enqueued_same_frame_shows_immediately`] 覆盖。
#[test]
fn enqueued_shows_at_latest_next_frame() {
    let mut harness = build(ToastState {
        enqueue: vec![pending(
            InfoBarSeverity::Success,
            TITLE_A,
            MESSAGE,
            3.0,
            ToastPosition::TopRight,
        )],
    });
    harness.input_mut().time = Some(0.0);
    harness.step();
    assert!(
        harness.query_by_label(TITLE_A).is_some(),
        "layer 先于入队：入队后最迟下帧显示（Area 级单节点 label == title）"
    );
}

/// 当帧即见（入队先于 layer——契约的非违约面：比「最迟下帧」更早不算违约）。
#[test]
fn enqueued_same_frame_shows_immediately() {
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![pending(
            InfoBarSeverity::Informational,
            TITLE_A,
            MESSAGE,
            3.0,
            ToastPosition::TopRight,
        )],
    });
    harness.input_mut().time = Some(0.0);
    harness.step();
    assert!(
        harness.query_by_label(TITLE_A).is_some(),
        "入队先于 layer → 当帧渲染可见"
    );
}

// ---------------------------------------------------------------------------
// duration 计时（TB-6：秒制；<= 0 常驻——qfw <0 直译 + 本库 <=0 统一口径；
// NaN 全比较 false → 永不入 Closing = 常驻可手动关——r3 M-r3-2 申报面）
// ---------------------------------------------------------------------------

/// duration = 0.5：t=0.3 活跃在档 → t=0.5 到期入 Closing → 退场淡出期
/// （83ms）走完移除（节点消失）。
#[test]
fn duration_expires_via_closing_then_removed() {
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![pending(
            InfoBarSeverity::Informational,
            TITLE_A,
            MESSAGE,
            0.5,
            ToastPosition::TopRight,
        )],
    });
    harness.input_mut().time = Some(0.0);
    harness.step();
    push_frames(&mut harness, 0.3, 1);
    assert!(
        harness.query_by_label(TITLE_A).is_some(),
        "t=0.3 < duration 0.5 → 活跃在档"
    );
    // 0.5 到期 + 0.083 退场：推到 0.75 保证走完移除
    push_frames(&mut harness, 0.62, 10);
    assert!(
        harness.query_by_label(TITLE_A).is_none(),
        "t >= duration 经退场期后移除（节点消失）"
    );
}

/// duration = 0 常驻（`<= 0` 统一口径——超长 time 仍在档）。
#[test]
fn duration_zero_is_persistent() {
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![pending(
            InfoBarSeverity::Warning,
            TITLE_A,
            MESSAGE,
            0.0,
            ToastPosition::TopRight,
        )],
    });
    harness.input_mut().time = Some(0.0);
    harness.step();
    push_frames(&mut harness, 1000.0, 2);
    assert!(
        harness.query_by_label(TITLE_A).is_some(),
        "duration <= 0 → 常驻（qfw <0 直译 + 本库 <=0 统一口径）"
    );
}

/// NaN / 负零归常驻（TB-6 防御面——负零 `-0.0 <= 0.0` 归常驻；NaN 全比较
/// false → 永不入 Closing = 常驻且可手动关）。
#[test]
fn duration_nan_and_negative_zero_are_persistent() {
    for duration in [f32::NAN, -0.0] {
        let mut harness = build_layer_last(ToastState {
            enqueue: vec![pending(
                InfoBarSeverity::Informational,
                TITLE_A,
                MESSAGE,
                duration,
                ToastPosition::TopRight,
            )],
        });
        harness.input_mut().time = Some(0.0);
        harness.step();
        push_frames(&mut harness, 999.0, 3);
        assert!(
            harness.query_by_label(TITLE_A).is_some(),
            "duration = {duration} → 常驻可手动关（NaN/负零防御）"
        );
    }
}

// ---------------------------------------------------------------------------
// 手动关闭 + Closing 相期防御（TB-15：活跃态才接受关闭——单向迁移）
// ---------------------------------------------------------------------------

/// 手动关闭：点关闭钮 → 入 Closing（淡出期仍在）→ 推帧走完移除。
/// 单例场景 get_by_label("关闭") 可用（r2-M 核对：多例下才双匹配）。
#[test]
fn manual_close_enters_closing_then_removed() {
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![pending(
            InfoBarSeverity::Success,
            TITLE_A,
            MESSAGE,
            0.0, // 常驻——唯一退出通道 = 手动关（TB-8 关闭钮语义）
            ToastPosition::TopRight,
        )],
    });
    harness.input_mut().time = Some(0.0);
    harness.step();
    harness.get_by_label("关闭").click();
    harness.input_mut().time = Some(1.0 / 60.0);
    harness.step();
    assert!(
        harness.query_by_label(TITLE_A).is_some(),
        "点击关闭 → Closing 淡出期节点仍在（延迟移除）"
    );
    push_frames(&mut harness, 0.2, 10);
    assert!(
        harness.query_by_label(TITLE_A).is_none(),
        "退场淡出走完后移除"
    );
}

/// Closing 相期防御：退场中重复点关闭钮 → 不 panic、状态单向（最终照常
/// 移除，不卡死在 Closing）。
#[test]
fn closing_phase_ignores_repeat_close() {
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![pending(
            InfoBarSeverity::Success,
            TITLE_A,
            MESSAGE,
            0.0,
            ToastPosition::TopRight,
        )],
    });
    harness.input_mut().time = Some(0.0);
    harness.step();
    harness.get_by_label("关闭").click();
    // Closing 中重复关（相期防御：活跃态才接受——重复请求被忽略不重置
    // anim_start）
    harness.get_by_label("关闭").click();
    harness.input_mut().time = Some(1.0 / 60.0);
    harness.step();
    assert!(
        harness.query_by_label(TITLE_A).is_some(),
        "重复关闭不 panic、节点仍在退场期"
    );
    push_frames(&mut harness, 0.2, 10);
    assert!(
        harness.query_by_label(TITLE_A).is_none(),
        "Closing 单向迁移：退场照常走完移除（不因重复关卡死/重置）"
    );
}

// ---------------------------------------------------------------------------
// 定位与堆叠（TB-4/TB-5：边距 24 / 间距 16；TOP 系自上向下、先入先排靠角）
// ---------------------------------------------------------------------------

/// 堆叠两枚同角：纵排间距 = TOAST_SPACING（第二枚 top − 首枚 bottom），
/// 先入先排靠边角（首枚贴 margin 24）。
#[test]
fn stacked_two_same_corner_vertical() {
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![
            pending(
                InfoBarSeverity::Success,
                TITLE_A,
                MESSAGE,
                3.0,
                ToastPosition::TopRight,
            ),
            pending(
                InfoBarSeverity::Warning,
                TITLE_B,
                MESSAGE,
                3.0,
                ToastPosition::TopRight,
            ),
        ],
    });
    harness.input_mut().time = Some(1.0); // 稳态帧（入场动画完成）
    harness.step();
    let first = harness.get_by_label(TITLE_A).rect();
    let second = harness.get_by_label(TITLE_B).rect();
    assert!(
        approx(first.top(), 24.0),
        "首枚贴边角（TOAST_MARGIN 24）：top {}",
        first.top()
    );
    assert!(
        approx(second.top() - first.bottom(), 16.0),
        "第二枚 offset = 首枚完成高 + TOAST_SPACING：Δ {}",
        second.top() - first.bottom()
    );
    assert!(
        approx(first.right(), 616.0) && approx(second.right(), 616.0),
        "两枚同右缘对齐（TopRight anchor）"
    );
}

/// Bottom 系堆叠方向（stack_sign = −1，自下向上）：BottomRight 锚两枚
/// toast 纵排——首枚贴底角（bottom 距窗底 = TOAST_MARGIN），第二枚位于
/// 首枚**上方**、间距 TOAST_SPACING（与 TOP 系自上向下方向相反——M-2
/// 补条，六方位中唯一未经行为断言的堆叠面）。红→绿证据：反向断言
/// （Top 系方向 second.top − first.bottom）首跑红 Δ=−152（负值 = 第二枚
/// 在上方，行为在、断言方向笔误——假红修正方向后转绿）。
#[test]
fn stacked_bottom_grows_upward() {
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![
            pending(
                InfoBarSeverity::Success,
                TITLE_A,
                MESSAGE,
                3.0,
                ToastPosition::BottomRight,
            ),
            pending(
                InfoBarSeverity::Warning,
                TITLE_B,
                MESSAGE,
                3.0,
                ToastPosition::BottomRight,
            ),
        ],
    });
    harness.input_mut().time = Some(1.0); // 稳态帧（入场动画完成）
    harness.step();
    let first = harness.get_by_label(TITLE_A).rect();
    let second = harness.get_by_label(TITLE_B).rect();
    assert!(
        approx(400.0 - first.bottom(), 24.0),
        "首枚贴边角（BottomRight 档 bottom 距窗底 = TOAST_MARGIN）：{}",
        400.0 - first.bottom()
    );
    assert!(
        second.bottom() < first.top(),
        "Bottom 系自下向上：第二枚位于首枚上方（second.bottom {} < first.top {}）",
        second.bottom(),
        first.top()
    );
    assert!(
        approx(first.top() - second.bottom(), 16.0),
        "第二枚 offset = 首枚完成高 + TOAST_SPACING（向上累加）：Δ {}",
        first.top() - second.bottom()
    );
    assert!(
        approx(first.right(), 616.0) && approx(second.right(), 616.0),
        "两枚同右缘对齐（BottomRight anchor）"
    );
}

/// 多例同 title 双节点共存（id 不撞——树遍历计数；get_by_label 同名
/// panic 不可用，r2-M 通道核对）。
#[test]
fn same_title_two_instances_coexist() {
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![
            pending(
                InfoBarSeverity::Success,
                TITLE_A,
                MESSAGE,
                3.0,
                ToastPosition::TopRight,
            ),
            pending(
                InfoBarSeverity::Warning,
                TITLE_A,
                MESSAGE,
                3.0,
                ToastPosition::TopRight,
            ),
        ],
    });
    harness.input_mut().time = Some(1.0);
    harness.step();
    let rects = rects_by_label(&harness, TITLE_A);
    assert_eq!(
        rects.len(),
        2,
        "同 title 两枚共存（Area id 按 seq 派生零撞号——树遍历计数）"
    );
}

/// 六方位定位抽验（Top / Bottom / TopRight 三档 rect 对 viewport 边距 24）。
#[test]
fn position_offsets_match_margin() {
    // Top：top = 24；水平居中
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![pending(
            InfoBarSeverity::Informational,
            TITLE_A,
            MESSAGE,
            3.0,
            ToastPosition::Top,
        )],
    });
    harness.input_mut().time = Some(1.0);
    harness.step();
    let r = harness.get_by_label(TITLE_A).rect();
    assert!(approx(r.top(), 24.0), "Top 档 rect.top = TOAST_MARGIN");
    assert!(
        approx(r.center().x, 320.0),
        "Top 档水平居中（viewport 中心 320）"
    );

    // Bottom：bottom = 400 − 24
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![pending(
            InfoBarSeverity::Informational,
            TITLE_A,
            MESSAGE,
            3.0,
            ToastPosition::Bottom,
        )],
    });
    harness.input_mut().time = Some(1.0);
    harness.step();
    let r = harness.get_by_label(TITLE_A).rect();
    assert!(
        approx(400.0 - r.bottom(), 24.0),
        "Bottom 档 rect.bottom 距窗底 = TOAST_MARGIN"
    );

    // TopRight：right = 640 − 24
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![pending(
            InfoBarSeverity::Informational,
            TITLE_A,
            MESSAGE,
            3.0,
            ToastPosition::TopRight,
        )],
    });
    harness.input_mut().time = Some(1.0);
    harness.step();
    let r = harness.get_by_label(TITLE_A).rect();
    assert!(
        approx(640.0 - r.right(), 24.0),
        "TopRight 档 rect.right 距窗右 = TOAST_MARGIN"
    );
}

/// 宽度上限：toast 宽 = min(viewport 可用 − 2×MARGIN, TOAST_MAX_WIDTH)
/// ——640 窗 min(592, 320) = 320。
#[test]
fn width_capped_at_max() {
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![pending(
            InfoBarSeverity::Informational,
            TITLE_A,
            MESSAGE,
            3.0,
            ToastPosition::TopRight,
        )],
    });
    harness.input_mut().time = Some(1.0);
    harness.step();
    let r = harness.get_by_label(TITLE_A).rect();
    assert!(
        approx(r.width(), 320.0),
        "toast 宽 = TOAST_MAX_WIDTH（320 < 640−48 可用宽时取上限）：{}",
        r.width()
    );
}

// ---------------------------------------------------------------------------
// a11y（TB-11：Area 级单节点 Role::Dialog label=title；关闭钮 Role::Button）
// ---------------------------------------------------------------------------

#[test]
fn role_dialog_and_close_button() {
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![pending(
            InfoBarSeverity::Error,
            TITLE_A,
            MESSAGE,
            0.0,
            ToastPosition::TopRight,
        )],
    });
    harness.input_mut().time = Some(1.0);
    harness.step();
    let body = harness.get_by_label(TITLE_A);
    assert_eq!(
        body.accesskit_node().role(),
        Role::Dialog,
        "本体 Role = Dialog（info_bar 家族一致）"
    );
    let close = harness.get_by_label("关闭");
    assert_eq!(
        close.accesskit_node().role(),
        Role::Button,
        "关闭钮 Role = Button（固定 label「关闭」）"
    );
}

// ---------------------------------------------------------------------------
// 文本折行（r2-I-r2-2 wrap 裁定 + M-r3-3 补条：多行高度进堆叠）
// ---------------------------------------------------------------------------

/// 长 message（超单行宽）toast 高 > 短 message 单行高（wrap 折行生效）；
/// 且折行高度进堆叠——第二枚 top 仍与首枚 bottom 保持 SPACING 16。
#[test]
fn long_message_wraps_and_pushes_stack() {
    // 基准：短 message 单行
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![pending(
            InfoBarSeverity::Informational,
            TITLE_A,
            MESSAGE,
            3.0,
            ToastPosition::TopRight,
        )],
    });
    harness.input_mut().time = Some(1.0);
    harness.step();
    let short_h = harness.get_by_label(TITLE_A).rect().height();

    // 长 message + 堆叠第二枚：折行高度被第二枚 offset 累加承接
    let mut harness = build_layer_last(ToastState {
        enqueue: vec![
            pending(
                InfoBarSeverity::Informational,
                TITLE_A,
                MESSAGE_LONG,
                3.0,
                ToastPosition::TopRight,
            ),
            pending(
                InfoBarSeverity::Warning,
                TITLE_B,
                MESSAGE,
                3.0,
                ToastPosition::TopRight,
            ),
        ],
    });
    harness.input_mut().time = Some(1.0);
    harness.step();
    let long_rect = harness.get_by_label(TITLE_A).rect();
    let second_rect = harness.get_by_label(TITLE_B).rect();
    assert!(
        long_rect.height() > short_h,
        "长 message 折多行：toast 高 {} > 单行高 {}",
        long_rect.height(),
        short_h
    );
    assert!(
        approx(second_rect.top() - long_rect.bottom(), 16.0),
        "多行高度进堆叠：第二枚 offset 累加承接（Δ = {}）",
        second_rect.top() - long_rect.bottom()
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（分文档测试面：四档 dark + Bottom 档 + light 抽 2 + 堆叠 +
// 常驻；名 `toast-{theme}-{state}`；稳态帧钉 time=1.0——动画完成态）
// ---------------------------------------------------------------------------

/// wgpu headless 设备并行创建会触发驱动级崩溃——快照渲染全局串行
/// （tests/info_bar.rs 家规）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

fn snap(mut harness: egui_kittest::Harness<'static, ToastState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.input_mut().time = Some(1.0); // 稳态帧（动画完成态）
    harness.step();
    harness.snapshot(name);
}

fn snapshot_state(severity: InfoBarSeverity) -> ToastState {
    ToastState {
        enqueue: vec![pending(
            severity,
            TITLE_A,
            MESSAGE,
            3.0,
            ToastPosition::TopRight,
        )],
    }
}

/// 四档基础张（dark）：severity 显式落字，TopRight 档稳态帧。
#[test]
fn snapshot_toast_dark_informational() {
    snap(
        build_layer_last(snapshot_state(InfoBarSeverity::Informational)),
        "toast-dark-informational",
    );
}

#[test]
fn snapshot_toast_dark_success() {
    snap(
        build_layer_last(snapshot_state(InfoBarSeverity::Success)),
        "toast-dark-success",
    );
}

#[test]
fn snapshot_toast_dark_warning() {
    snap(
        build_layer_last(snapshot_state(InfoBarSeverity::Warning)),
        "toast-dark-warning",
    );
}

#[test]
fn snapshot_toast_dark_error() {
    snap(
        build_layer_last(snapshot_state(InfoBarSeverity::Error)),
        "toast-dark-error",
    );
}

/// Bottom 档一张（overall-r1 M-O-1 补张——Bottom 系的画面落点，此前
/// 快照矩阵全 Top/TopRight 侧）：贴窗底（bottom 距窗底 = TOAST_MARGIN）
/// 水平居中，普通时长档稳态帧。
#[test]
fn snapshot_toast_dark_bottom() {
    snap(
        build_layer_last(ToastState {
            enqueue: vec![pending(
                InfoBarSeverity::Informational,
                TITLE_A,
                MESSAGE,
                3.0,
                ToastPosition::Bottom,
            )],
        }),
        "toast-dark-bottom",
    );
}

/// light 主题变体 builder（theme 参数化——info_bar build_with_theme 家族先例）。
fn build_light(state: ToastState) -> egui_kittest::Harness<'static, ToastState> {
    build_inner(state, true, egui::Theme::Light)
}

/// light 抽 2 张（info_bar 家族惯例 dark×N + light×2——四档色深浅各异须有
/// light 回归锚）
#[test]
fn snapshot_toast_light_informational() {
    snap(
        build_light(snapshot_state(InfoBarSeverity::Informational)),
        "toast-light-informational",
    );
}

#[test]
fn snapshot_toast_light_error() {
    snap(
        build_light(snapshot_state(InfoBarSeverity::Error)),
        "toast-light-error",
    );
}

/// 堆叠两例一张：Success + Warning（长 message）同角纵排（TopRight）。
#[test]
fn snapshot_toast_dark_stacked() {
    snap(
        build_layer_last(ToastState {
            enqueue: vec![
                pending(
                    InfoBarSeverity::Success,
                    TITLE_A,
                    MESSAGE,
                    3.0,
                    ToastPosition::TopRight,
                ),
                pending(
                    InfoBarSeverity::Warning,
                    TITLE_B,
                    MESSAGE_LONG,
                    3.0,
                    ToastPosition::TopRight,
                ),
            ],
        }),
        "toast-dark-stacked",
    );
}

/// 常驻档一张（duration 0——带关闭钮常驻形态）。
#[test]
fn snapshot_toast_dark_persistent() {
    snap(
        build_layer_last(ToastState {
            enqueue: vec![pending(
                InfoBarSeverity::Error,
                TITLE_A,
                MESSAGE,
                0.0,
                ToastPosition::TopRight,
            )],
        }),
        "toast-dark-persistent",
    );
}
