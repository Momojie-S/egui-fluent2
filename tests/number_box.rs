//! number_box 行为断言（迭代⑰ stage1：40-acceptance A1/A3–A12，11 条）。
//!
//! 断言值前置（50-plan 值前置块逐字）：框高 32（text_edit 同源字面值）、
//! clamp 上端 100、空串提交 None、步进 5+↑=6 / PageUp+10=16、wrap
//! 100+↑=0。行为驱动（kittest 键序/失焦序列）按 4.4 现写。
//!
//! 查询通道：number_box 覆写内层 TextEdit 的 WidgetInfo（a11y 定稿
//! SpinButton role）——框节点 role = `Role::SpinButton`，value 通道 =
//! 缓冲文本、placeholder 通道 = hint；「清除」是自设 labeled 节点，
//! label 通道可用（text_edit 先例同法）。
//!
//! 确定性来源与 text_edit.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死主题）。stage1 / stage2 的断言测试不渲染、
//! 不走 RENDER_LOCK；迭代㊶ Compact 节起有读像素的断言（A5-A7 / G1 与
//! T4 行为域色档采样），经 `render_locked` 走 RENDER_LOCK（见下注）；
//! 快照自 T6 集中生成（50-plan T3 条款勘正顺延）。T7 起 Compact 断言夹具
//! 主题参数化（`CompactCfg::theme`，缺省 dark）；light 断言复跑与 M1 批补
//! 快照见文件尾 stage6 节。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——渲染（快照与像素断言）经此锁全局串行；
/// stage1 / stage2 的纯节点 / 状态断言测试不渲染、不受影响。cargo 对不同
/// test 二进制本就顺序执行，锁只需管住本文件内并发。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

const HINT: &str = "占位文本";

/// 默认 helper：快捷函数 + 默认 range/步长。
fn build(state: Option<f64>) -> egui_kittest::Harness<'static, Option<f64>> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 96.0))
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            // egui 0.38 无 Context::style_mut，双主题同改走 all_styles_mut
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            |ui, value: &mut Option<f64>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::number_box(ui, value, HINT);
                });
            },
            state,
        )
}

/// range/wrap 变体 helper：A5/A9 用（NumberBox builder 面驱动）。
/// range 以 (min, max) 传入——RangeInclusive 非 Copy，FnMut 闭包按调用克隆。
fn build_ranged(
    state: Option<f64>,
    min: f64,
    max: f64,
    wrap: bool,
) -> egui_kittest::Harness<'static, Option<f64>> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 96.0))
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, value: &mut Option<f64>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::NumberBox::new()
                        .range(min..=max)
                        .wrap(wrap)
                        .show(ui, value, HINT);
                });
            },
            state,
        )
}

/// 框外点击失焦（text_edit 同款帧序：hover → press → release → 两帧收敛）。
fn blur_outside(harness: &mut egui_kittest::Harness<'static, Option<f64>>) {
    let outside = egui::pos2(160.0, 88.0); // 320×96 窗口底部空白（框外）
    harness.hover_at(outside);
    harness.drag_at(outside); // press
    harness.drop_at(outside); // release → 点击语义 → 失焦
    harness.run();
    harness.run();
}

/// 聚焦并等全选收敛（GotFocus SelectAll 写入下帧生效——click → run 补帧）。
fn focus_settled(harness: &mut egui_kittest::Harness<'static, Option<f64>>) {
    harness.get_by_role(Role::SpinButton).click();
    harness.run();
    harness.run();
}

#[test]
fn a1_frame_height_is_32() {
    // A1（TEXT_BOX_HEIGHT 复用 text_edit = 32.0——pub(crate) 对 tests
    // 不可见，断言字面值）
    let harness = build(Some(42.0));
    let rect = harness.get_by_role(Role::SpinButton).rect();
    assert_eq!(rect.height(), 32.0, "框高 = 32（text_edit 同源收敛档）");
}

#[test]
fn a3_some_shows_formatted_text() {
    let mut harness = build(Some(42.0));
    harness.run();
    assert_eq!(
        harness.get_by_role(Role::SpinButton).value().as_deref(),
        Some("42"),
        "Some → 缓冲为格式化文本（value 通道）"
    );
}

#[test]
fn a3_none_shows_empty_and_hint() {
    let harness = build(None);
    let node = harness.get_by_role(Role::SpinButton);
    assert_eq!(
        node.value().as_deref(),
        Some(""),
        "None → 缓冲空（value 通道）"
    );
    assert_eq!(
        node.accesskit_node().data().placeholder(),
        Some(HINT),
        "None → hint 走 placeholder 通道"
    );
}

#[test]
fn a4_illegal_input_reverts_on_blur() {
    let mut harness = build(Some(5.0));
    focus_settled(&mut harness);
    harness.get_by_role(Role::SpinButton).type_text("abc");
    harness.run();
    blur_outside(&mut harness);
    assert_eq!(
        *harness.state(),
        Some(5.0),
        "解析失败不写 value（InvalidInputOverwritten 口径）"
    );
    assert_eq!(
        harness.get_by_role(Role::SpinButton).value().as_deref(),
        Some("5"),
        "缓冲回退为当前 value 格式化文本"
    );
}

#[test]
fn a5_out_of_range_clamps_on_blur() {
    // A5/A6（range 行为语义——期望值即端点）
    let mut harness = build_ranged(Some(0.0), 0.0, 100.0, false);
    focus_settled(&mut harness);
    harness.get_by_role(Role::SpinButton).type_text("150");
    harness.run();
    blur_outside(&mut harness);
    assert_eq!(*harness.state(), Some(100.0)); // clamp 上端
}

#[test]
fn a6_empty_submit_gives_none() {
    let mut harness = build(Some(5.0));
    focus_settled(&mut harness); // GotFocus 全选在场
    harness.key_press(egui::Key::Backspace); // 删尽全选 → 缓冲空
    harness.run();
    blur_outside(&mut harness);
    assert_eq!(*harness.state(), None); // 空串提交
}

#[test]
fn a7_none_stepping_is_noop() {
    let mut harness = build(None);
    focus_settled(&mut harness);
    harness.key_press(egui::Key::ArrowUp);
    harness.run();
    harness.run();
    assert_eq!(*harness.state(), None, "None 态步进无操作（官方 NaN 直译）");
}

#[test]
fn a8_arrow_and_page_stepping() {
    // A8（默认步长 small 1.0 / large 10.0——官方 idl 默认直译）
    let mut harness = build(Some(5.0));
    focus_settled(&mut harness);
    harness.key_press(egui::Key::ArrowUp);
    harness.run();
    harness.run();
    assert_eq!(*harness.state(), Some(6.0)); // 5 + ↑
    harness.key_press(egui::Key::PageUp);
    harness.run();
    harness.run();
    assert_eq!(*harness.state(), Some(16.0)); // 6 + PageUp（large 10）
}

#[test]
fn a9_wrap_jumps_to_min() {
    // A9（wrap 环绕跳端点——range 0..=100、value=100、按 ↑）
    let mut harness = build_ranged(Some(100.0), 0.0, 100.0, true);
    focus_settled(&mut harness);
    harness.key_press(egui::Key::ArrowUp);
    harness.run();
    harness.run();
    assert_eq!(*harness.state(), Some(0.0)); // wrap: max→min
}

#[test]
fn a9_no_wrap_clamps_at_max() {
    let mut harness = build_ranged(Some(100.0), 0.0, 100.0, false);
    focus_settled(&mut harness);
    harness.key_press(egui::Key::ArrowUp);
    harness.run();
    harness.run();
    assert_eq!(
        *harness.state(),
        Some(100.0),
        "默认恒 clamp：上端再 +step 夹回 max"
    );
}

#[test]
fn a10_stepping_commits_pending_buffer_first() {
    let mut harness = build(Some(5.0));
    focus_settled(&mut harness); // 全选在场
    harness.get_by_role(Role::SpinButton).type_text("7"); // 替换全选 → 缓冲 "7"，未失焦
    harness.run();
    harness.key_press(egui::Key::ArrowUp); // 不失焦直接步进
    harness.run();
    harness.run();
    assert_eq!(
        *harness.state(),
        Some(8.0),
        "步进前置提交：基于缓冲 7 步进 → 8"
    );
}

#[test]
fn a11_escape_reverts_buffer_without_commit() {
    let mut harness = build(Some(5.0));
    focus_settled(&mut harness);
    harness.get_by_role(Role::SpinButton).type_text("9"); // 缓冲 "9"（未提交）
    harness.run();
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert_eq!(
        *harness.state(),
        Some(5.0),
        "Esc 丢焦帧豁免提交：value 不变"
    );
    assert_eq!(
        harness.get_by_role(Role::SpinButton).value().as_deref(),
        Some("5"),
        "缓冲回退为当前 value 格式化文本"
    );
}

#[test]
fn a12_clear_button_click_gives_none_and_keeps_focus() {
    let mut harness = build(Some(42.0));
    focus_settled(&mut harness);
    assert!(
        harness.query_by_label("清除").is_some(),
        "前置：聚焦+Some 时清除钮可见（防空转假绿）"
    );
    harness.get_by_label("清除").click(); // 案 B：按钮区点击命中框本体，分流清空
    harness.run();
    harness.run();
    assert_eq!(*harness.state(), None, "点击清除 → value = None");
    assert!(
        harness.get_by_role(Role::SpinButton).is_focused(),
        "焦点留在框内（案 B 同款）"
    );
    assert!(
        harness.query_by_label("清除").is_none(),
        "None 后清除钮消失"
    );
}

#[test]
fn a12_clear_visibility_is_value_based() {
    // value-based 正证：缓冲已空（全选删除未失焦）而 value 仍 Some 时
    // 清除钮仍在场——防误抄 text_edit 缓冲非空判定的静默偏离
    let mut harness = build(Some(42.0));
    focus_settled(&mut harness); // GotFocus 全选在场
    assert!(
        harness.query_by_label("清除").is_some(),
        "前置：聚焦+Some 时清除钮可见"
    );
    harness.key_press(egui::Key::Backspace); // 删尽缓冲，不失焦
    harness.run();
    harness.run();
    assert_eq!(
        harness.get_by_role(Role::SpinButton).value().as_deref(),
        Some(""),
        "前置：缓冲已空"
    );
    assert!(
        harness.query_by_label("清除").is_some(),
        "缓冲空但 value 仍 Some → 清除钮仍在场（value-based 判定）"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance §二：Hidden 9 张 = dark 6 + light 3，权威表见
// 10-ui 快照矩阵节）。
//
// - 家规四项：RENDER_LOCK Mutex 串行、set_render_cursor(false)（kittest
//   默认往帧面合成白色软指针——combo_box 家规）、内置字体 allow_missing_
//   glyphs（清除钮 E894 字形为替换形，判位置不判字形）、a11y 名检查按通道
//   先例（SpinButton 带 placeholder 通道自然过检查）
// - 官方零动画基线：全状态档瞬时切换（家族唯一零动画件），无步进收敛等待
//   ——不设 with_step_dt
// - rest/hover/disabled 取 value Some(42)（数显 "42"）；focus = Tab 聚焦
//   （指针不入场，避免叠 hover；GotFocus 全选高亮随帧呈现——官方 SelectAll
//   直译）；None 态 = 空值 hint 档；清除钮可见 = Tab 聚焦次帧（案 B 授焦
//   路径时点表：Tab 授焦按钮次帧出现——text_edit 坑注同源）
// ---------------------------------------------------------------------------

fn build_snap(
    theme: egui::Theme,
    state: Option<f64>,
    disabled: bool,
) -> egui_kittest::Harness<'static, Option<f64>> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            // egui 0.38 无 Context::style_mut，双主题同改走 all_styles_mut
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, value: &mut Option<f64>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::number_box(ui, value, HINT);
                    });
                });
            },
            state,
        )
}

fn snap(mut harness: egui_kittest::Harness<'static, Option<f64>>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

fn hovered(theme: egui::Theme) -> egui_kittest::Harness<'static, Option<f64>> {
    let harness = build_snap(theme, Some(42.0), false);
    harness.get_by_role(Role::SpinButton).hover();
    harness
}

// ---- dark 6 态 ----

#[test]
fn snapshot_dark_rest() {
    snap(
        build_snap(egui::Theme::Dark, Some(42.0), false),
        "number-box-dark-rest",
    );
}

#[test]
fn snapshot_dark_hover() {
    snap(hovered(egui::Theme::Dark), "number-box-dark-hover");
}

#[test]
fn snapshot_dark_focus() {
    let harness = build_snap(egui::Theme::Dark, Some(42.0), false);
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件（GotFocus 全选随帧呈现）
    snap(harness, "number-box-dark-focus");
}

#[test]
fn snapshot_dark_disabled() {
    snap(
        build_snap(egui::Theme::Dark, Some(42.0), true),
        "number-box-dark-disabled",
    );
}

#[test]
fn snapshot_dark_none_empty() {
    snap(
        build_snap(egui::Theme::Dark, None, false),
        "number-box-dark-none-empty",
    );
}

#[test]
fn snapshot_dark_clear_visible() {
    let mut harness = build_snap(egui::Theme::Dark, Some(42.0), false);
    harness.key_press(egui::Key::Tab); // Tab 授焦 → 清除钮次帧出现（案 B 时点表）
    harness.run();
    snap(harness, "number-box-dark-clear-visible");
}

// ---- light 3 态 ----

#[test]
fn snapshot_light_rest() {
    snap(
        build_snap(egui::Theme::Light, Some(42.0), false),
        "number-box-light-rest",
    );
}

#[test]
fn snapshot_light_hover() {
    snap(hovered(egui::Theme::Light), "number-box-light-hover");
}

#[test]
fn snapshot_light_disabled() {
    snap(
        build_snap(egui::Theme::Light, Some(42.0), true),
        "number-box-light-disabled",
    );
}

// ---------------------------------------------------------------------------
// stage2：A2/A13/A14（Inline 专有——命中区/让位实测、builder 面、长按重复）。
// ---------------------------------------------------------------------------

use egui_fluent2::NumberBoxSpinButtonPlacement;

/// Inline builder harness（with_step_dt 钉时间轴——A14 长按重复计时载体；
/// 60fps 步长与真实帧率同量级）。
fn build_inline(state: Option<f64>) -> egui_kittest::Harness<'static, Option<f64>> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 96.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            |ui, value: &mut Option<f64>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::NumberBox::new()
                        .spin_button_placement(NumberBoxSpinButtonPlacement::Inline)
                        .show(ui, value, HINT);
                });
            },
            state,
        )
}

#[test]
fn a2_inline_hit_cells_32_and_span_68() {
    let harness = build_inline(Some(42.0));
    let up = harness.get_by_label("增大");
    let down = harness.get_by_label("减小");
    // A2 第 1 项：双钮命中区宽 32（SPIN_BUTTON_MIN_WIDTH re-export 可见）
    assert_eq!(
        up.rect().width(),
        egui_fluent2::SPIN_BUTTON_MIN_WIDTH,
        "上钮命中格宽 32"
    );
    assert_eq!(
        down.rect().width(),
        egui_fluent2::SPIN_BUTTON_MIN_WIDTH,
        "下钮命中格宽 32"
    );
    // A2 第 2 项：上钮左缘→下钮右缘 == 68（= 32+4+32 命中格跨度——让位
    // 72 = 68 + 下钮右缘外边距 4，外边距带非 widget rect 测不到，两数并注）
    let span = down.rect().right() - up.rect().left();
    assert_eq!(span, 68.0, "钮列命中格跨度 68");
}

#[test]
fn a2_clear_sits_left_of_up_button() {
    // A2 第 3 项（stage2-r1 裁定 ②）：清除钮滑入双钮左侧专位——左缘 ==
    // 上钮左缘 − 30（右缘紧贴上钮左缘；让位 102 = 30+72 连续带）；双钮
    // 框右缘锚定恒定不动（官方 SpinButtonsColumn 列保留语义——清除出现
    // 与否位置不变，无横移抖动）。单帧断言（聚焦 → 清除可见即可量）
    let mut harness = build_inline(Some(42.0));
    harness.get_by_role(Role::SpinButton).click(); // 聚焦+Some → 清除可见
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("清除").is_some(),
        "前置：聚焦+Some 清除可见（防空转假绿）"
    );
    let up_left = harness.get_by_label("增大").rect().left();
    let clear = harness.get_by_label("清除").rect();
    assert_eq!(
        clear.left(),
        up_left - 30.0,
        "清除钮左缘 == 上钮左缘 − 30（左位专位）"
    );
    assert_eq!(clear.right(), up_left, "清除钮右缘紧贴上钮左缘");
}

#[test]
fn a13_builder_fields_drive_behavior() {
    // A13：range/small/large/wrap/placement 逐字段置值驱动（行为核与
    // A5/A8/A9 同法——键盘/失焦序列换钮击序列）
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 96.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            |ui, value: &mut Option<f64>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::NumberBox::new()
                        .range(0.0..=10.0)
                        .small_change(2.0)
                        .large_change(5.0)
                        .wrap(true)
                        .spin_button_placement(NumberBoxSpinButtonPlacement::Inline)
                        .show(ui, value, HINT);
                });
            },
            Some(0.0),
        );
    harness.get_by_label("增大").click();
    harness.run();
    harness.run();
    assert_eq!(*harness.state(), Some(2.0), "small_change 2 生效");
    harness.get_by_label("增大").click();
    harness.run();
    harness.run();
    assert_eq!(*harness.state(), Some(4.0));
    harness.get_by_role(Role::SpinButton).click(); // 聚焦（GotFocus 全选在场）
    harness.run();
    harness.key_press(egui::Key::PageUp);
    harness.run();
    harness.run();
    assert_eq!(*harness.state(), Some(9.0), "large_change 5 生效（4+5）");
    harness.key_press(egui::Key::ArrowUp);
    harness.run();
    harness.run();
    assert_eq!(
        *harness.state(),
        Some(0.0),
        "wrap true 生效：9+2=11>10 环绕跳 min"
    );
}

#[test]
fn a14_spin_button_hold_repeats() {
    // A14：按住上钮跨重复间隔 → 步进 ≥2 次（SPIN_REPEAT_DELAY 0.4 /
    // SPIN_REPEAT_RATE 0.06；with_step_dt 钉时间轴——40 帧 ≈ 0.67s，
    // 跨 0.4 首延迟后按 0.06 间隔可重复 ≥3 次，断言 ≥2 留帧界漂移余量；
    // 按住时长超 click 阈值，释放不触发单击步进）
    let mut harness = build_inline(Some(0.0));
    let up_center = harness.get_by_label("增大").rect().center();
    harness.hover_at(up_center);
    harness.drag_at(up_center); // press → 按住
    for _ in 0..40 {
        harness.step(); // 每帧 +1/60s（predicted_dt 累加 ctx.time）
    }
    harness.drop_at(up_center); // release
    harness.run();
    let value = *harness.state();
    assert!(
        value.is_some_and(|v| v >= 2.0),
        "长按重复步进 ≥2 次（实况 {value:?}）"
    );
}

// ---------------------------------------------------------------------------
// stage2 快照矩阵（Inline 9 张 = dark 5 + light 4；合计 18 张齐，权威表见
// 10-ui 快照矩阵节）。家规四项同 Hidden 段；零动画基线同。
// - rest/focus/disabled 取 value Some(42)；up-pressed/down-pressed = 指针
//   按下不释放（hover_at + drag_at，raw 事件注入——button 家族 pressed 档
//   同规程）；up-hover/down-hover = 指针入场；focus = Tab 聚焦（指针不入场）
// ---------------------------------------------------------------------------

fn build_inline_snap(
    theme: egui::Theme,
    state: Option<f64>,
    disabled: bool,
) -> egui_kittest::Harness<'static, Option<f64>> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, value: &mut Option<f64>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::NumberBox::new()
                            .spin_button_placement(NumberBoxSpinButtonPlacement::Inline)
                            .show(ui, value, HINT);
                    });
                });
            },
            state,
        )
}

fn spin_cell_center(
    harness: &egui_kittest::Harness<'static, Option<f64>>,
    label: &str,
) -> egui::Pos2 {
    harness.get_by_label(label).rect().center()
}

// ---- dark 5 态 ----

#[test]
fn snapshot_inline_dark_rest() {
    let mut harness = build_inline_snap(egui::Theme::Dark, Some(42.0), false);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("number-box-inline-dark-rest");
}

#[test]
fn snapshot_inline_dark_up_pressed() {
    let mut harness = build_inline_snap(egui::Theme::Dark, Some(42.0), false);
    let center = spin_cell_center(&harness, "增大");
    harness.hover_at(center);
    harness.drag_at(center); // press 不释放 → pressed 档
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("number-box-inline-dark-up-pressed");
}

#[test]
fn snapshot_inline_dark_down_pressed() {
    let mut harness = build_inline_snap(egui::Theme::Dark, Some(42.0), false);
    let center = spin_cell_center(&harness, "减小");
    harness.hover_at(center);
    harness.drag_at(center);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("number-box-inline-dark-down-pressed");
}

#[test]
fn snapshot_inline_dark_focus() {
    let mut harness = build_inline_snap(egui::Theme::Dark, Some(42.0), false);
    harness.key_press(egui::Key::Tab); // 聚焦文本框（双钮不进 Tab 序）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("number-box-inline-dark-focus");
}

#[test]
fn snapshot_inline_dark_disabled() {
    let mut harness = build_inline_snap(egui::Theme::Dark, Some(42.0), true);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("number-box-inline-dark-disabled");
}

// ---- light 4 态 ----

#[test]
fn snapshot_inline_light_rest() {
    let mut harness = build_inline_snap(egui::Theme::Light, Some(42.0), false);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("number-box-inline-light-rest");
}

#[test]
fn snapshot_inline_light_up_hover() {
    let mut harness = build_inline_snap(egui::Theme::Light, Some(42.0), false);
    let center = spin_cell_center(&harness, "增大");
    harness.hover_at(center);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("number-box-inline-light-up-hover");
}

#[test]
fn snapshot_inline_light_down_hover() {
    let mut harness = build_inline_snap(egui::Theme::Light, Some(42.0), false);
    let center = spin_cell_center(&harness, "减小");
    harness.hover_at(center);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("number-box-inline-light-down-hover");
}

#[test]
fn snapshot_inline_light_disabled() {
    let mut harness = build_inline_snap(egui::Theme::Light, Some(42.0), true);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot("number-box-inline-light-disabled");
}

// ---------------------------------------------------------------------------
// stage3（迭代㊶ T1）：Compact 档——静态呈现域断言先行（红档）。
//
// 面构成（40-acceptance §五 T1 行「25 条」的集成 / 模块内登记二分）：
// - **集成 24 条**（本节）：A1-A9（9）+ B1-B2（2）+ C1（1）+ D1-D6（6）+
//   F1 / F6 / F7（3）+ G1 / G3 / G4（3）；
// - **模块内登记 1 条**（B3——端点可用性纯函数 `spin_button_availability`
//   住 src/widgets/number_box.rs 的 #[cfg(test)]，集成层物理不可达，随 T2
//   模块骨架落位直锁；七锚见本节「值前置」注）。
//
// 红形态（红随封装补——pips / scroll 同构：T1 写入卡 T2 全绿阶段门）：
// - **编译缺失级**：B1（8 枚常量不存在）/ B2（码位常量不存在）——断言
//   本身引用缺失符号；枚举值 `Compact` 不存在使本节夹具编译不过，本节
//   24 条同目标连带；
// - **集成载体缺失级**：A / C1 / D / F / G——Compact 面 T2 才存在，T2 落地
//   后逐条转绿（D1-D4 的 Inline 半边红因 = 端点禁用未实现，随 T2 可用性
//   函数 + Inline 接线转绿）；
// - **存量回归锚**（同目标连带红、不依赖 Compact 面——T2 落枚举值即绿）：
//   A1 框外沿 / A2 未聚焦无节点 / A9 两档不串味 / D5、D6 的 Inline 半边 /
//   G1「禁用不可聚焦 + 无弹层钮节点」两分句。
//
// T1 预检（.temp 下一次性桩工程——`t1-stubcheck-*.log`，非 T2 实现）：
// 最小桩（`Compact` 存在、行为同 Hidden）24 条 = 5 过（存量回归锚）+ 19
// 功能缺失红；静态壳桩（按 10-ui §3-§5 复刻让位 / 指示符 / 清除钮矩形 /
// 随焦点开合的弹层壳，无端点判定）= 22 过 + D1 / D2 端点缺失红（A5 右列
// 采样点笔误随批勘正 322 → 321 后转绿——见 A5 doc）。
// 版本说明（t1-r1 M1 移交，T4 期补）：桩日志头注对应的是 956d4133 版测试
// 文件，终版 5f6cf2ba；终版在最小桩上的运行记录见两份 invalid-* 日志
// （其失败位置与桩日志逐条相同）。
//
// 未写面申报：T4 行为域 27 条（C2-C12 / K1-K6 / E1-E5 / F2-F5 / G2——行为
// 缺失级红在 T4 跑，阶段一绿不被打破）；快照 11 张（T1 时点的分阶段计划
// 已作废——实况：T3 交付零快照，10 张 S1-S10 在 T6 集中生成、批补 1 张
// 在 T7；见 stage5 / stage6 节头）。
//
// 值前置（50-plan §3 块逐字——值是决策，数字面量照抄）：B 组断言与 A3 /
// A8 / G3 几何具值落各测试体；B3 七锚（模块内单测消费）登记于此：
//
//   spin_button_availability(value, min, max, wrap, enabled) -> (up, down)
//     (Some(5.0),  0.0, 10.0, false, true)  → (true,  true)
//     (Some(10.0), 0.0, 10.0, false, true)  → (false, true)
//     (Some(0.0),  0.0, 10.0, false, true)  → (true,  false)
//     (Some(10.0), 0.0, 10.0, true,  true)  → (true,  true)
//     (Some(11.0), 0.0, 10.0, false, true)  → (false, true)   // 超界同到端点
//     (None,       0.0, 10.0, false, true)  → (false, false)
//     (Some(5.0),  0.0, 10.0, false, false) → (false, false)  // 框禁用
//
// 色值锚（src/palette.rs DARK 现役——像素断言比对源，非新值）：layer_bg
// #212223 / input_bg #131416；断言读 `egui_fluent2::DARK.*` 槽名。
//
// 夹具守则（40 §0）：
// - **独立载体**：Compact 全走本节新增夹具（窗 368×192 + add_space(56)）
//   ——现役 320×96 helper 与 18 张存量基线零触碰；框 rect = (16,72)-
//   (296,104)，弹层四周距窗缘 45 / 57 / 43（容得下上伸 27 / 下伸 31 /
//   右伸 29）；
// - **载体 A-E**（`CompactCfg` 字段组合）：A 标准载体 / B 窗边约束锚
//   （320×96 无留白）/ C Tab 链（框下方 add_space(40) + 原生 TextEdit——
//   `tab_target_hint`）/ D 切档（状态袋 `placement` 字段闭包每帧读，测试
//   中途改）/ E tooltip 抑制锚（`tooltip_anchor`——框下方 add_space(24) +
//   本库 tooltip 锚钮，tooltip_delay 置 0）。载体 C / D 的消费者是 T4 的
//   C8 / F3 / C12，本节无测试进入；
// - **帧步钉死**：with_step_dt(1/60) + with_max_steps(16)；
// - **聚焦驱动**：Tab——`key_press(Key::Tab)` 后 `run()` 两次（获焦当帧
//   是弹层测量帧：内容不可见、弹层钮不建无障碍节点；几何断言与点击一律
//   从获焦后第 2 帧起——`focus_by_tab`）；
// - **kittest 帧语义**：事件辅助函数（`hover_at` / `drag_at` / `drop_at` /
//   `key_press` / `Node::click`…）只入队不跑帧，`step()` 每个排队事件跑
//   一帧、无事件跑一帧；要落在测量帧的逐帧断言（C1）用 `harness.event`
//   单事件入队再逐次 `step()`；
// - **像素读数**：`render_locked` 全程持文件顶 RENDER_LOCK（文件头「断言
//   测试不渲染」说的是 stage1 / 2——本节 A5-A7 / G1 读像素，走锁）；
//   合成光标关停；坐标即像素索引（ppp = 1）；点采样精确等值 ±1（dark 侧
//   layer_bg 与 panel_bg 逐通道差仅 (4,3,1)，容差不得放宽）；扫描类
//   「与底色差 > 24」判有/无；具值区间按像素索引半开 [min, max)；
// - **0.1s 点击闸**（G4③）：egui 规定「指针最近一次移动落在一次点击之后
//   不足 0.1s」就不开 tooltip——点框外失焦后须静置 ≥ 7 帧再移入锚钮；
//   立即移入则此后指针不动也不回（r2 探针实测：立即移入静置 30 帧不回）。
// ---------------------------------------------------------------------------

use egui_kittest::kittest::{AccessKitNode, By};

/// 载体 E 的 tooltip 锚钮文案与提示文本（40 §0）。
const TIP_ANCHOR_LABEL: &str = "提示锚";
const TIP_ANCHOR_TEXT: &str = "TIP";

/// D 组「Inline + Compact 两档各跑」的档位表（range 0..=10）。
const ENDPOINT_PLACEMENTS: [NumberBoxSpinButtonPlacement; 2] = [
    NumberBoxSpinButtonPlacement::Inline,
    NumberBoxSpinButtonPlacement::Compact,
];

/// Compact 档夹具状态袋（40 §0 载体 A-E）。
///
/// `disabled` / `placement` 闭包每帧读——测试中途可改（载体 D 切档改
/// `placement`；聚焦途中禁用改 `disabled`）。`tab_text` 是载体 C 下方
/// TextEdit 的缓冲；`anchor` 是载体 E 锚钮 rect 回存（tests/tooltip.rs
/// `anchor_center` 同法——egui 0.38 `Rect` 无 Default，用 Option）。
#[derive(Default)]
struct CompactState {
    value: Option<f64>,
    disabled: bool,
    placement: NumberBoxSpinButtonPlacement,
    tab_text: String,
    anchor: Option<egui::Rect>,
}

/// Compact 档夹具配置（40 §0 载体 A-E——载体 = 字段组合）。
#[derive(Clone, Copy)]
struct CompactCfg {
    value: Option<f64>,
    min: f64,
    max: f64,
    wrap: bool,
    /// 窗尺寸与框上方留白（载体 B 收成 320×96 无留白）。
    size: egui::Vec2,
    top_space: f32,
    /// 框禁用初值（G1——`add_enabled_ui(false)`）。
    disabled: bool,
    /// 载体 C：Some(hint) = 框下方 `add_space(40)` + 一枚原生 TextEdit
    /// （给 Tab 一个去处；hint 兼作无障碍名——无名 input 过不了 kittest
    /// 可访问性检查）。
    tab_target_hint: Option<&'static str>,
    /// 载体 E：框下方 `add_space(24)` + 一枚带本库 tooltip 的 Button（与
    /// 数字框同层）；context setup 追加 `tooltip_delay = 0.0`。
    tooltip_anchor: bool,
    /// 主题档（T7 light 复跑的换装位——缺省 dark，T1~T6 调用面零波及；
    /// pips / scroll 快照载体 theme 参数同法）。
    theme: egui::Theme,
}

impl CompactCfg {
    /// 载体 A（Compact 标准载体：窗 368×192 + `add_space(56)`），默认范围。
    fn a(value: Option<f64>) -> Self {
        Self {
            value,
            min: f64::MIN,
            max: f64::MAX,
            wrap: false,
            size: egui::vec2(368.0, 192.0),
            top_space: 56.0,
            disabled: false,
            tab_target_hint: None,
            tooltip_anchor: false,
            theme: egui::Theme::Dark,
        }
    }

    /// 载体 B（窗边约束锚：窗 320×96 无留白——框 (16,16)-(296,48)）。
    fn b(value: Option<f64>) -> Self {
        Self {
            size: egui::vec2(320.0, 96.0),
            top_space: 0.0,
            ..Self::a(value)
        }
    }

    /// 载体 E（弹层期间 tooltip 抑制锚：载体 A + 框下方 tooltip 锚钮）。
    fn e(value: Option<f64>) -> Self {
        Self {
            tooltip_anchor: true,
            ..Self::a(value)
        }
    }

    /// 载体 C（Tab 链：载体 A + 框下方 `add_space(40)` + 一枚原生
    /// TextEdit——`hint` 兼作占位文本；t1-r1 移交「T4 顺手补具名构造」）。
    fn c(value: Option<f64>, hint: &'static str) -> Self {
        Self {
            tab_target_hint: Some(hint),
            ..Self::a(value)
        }
    }

    /// 值域与环绕（C 组 range 0..=1000 / D 组 range 0..=10）。
    fn ranged(mut self, min: f64, max: f64, wrap: bool) -> Self {
        self.min = min;
        self.max = max;
        self.wrap = wrap;
        self
    }

    /// 框禁用（G1）。
    fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 主题换装（T7 light 复跑——`Theme::Light` 即取 LIGHT 槽；dark 面不调）。
    fn with_theme(mut self, theme: egui::Theme) -> Self {
        self.theme = theme;
        self
    }
}

/// Compact 档夹具（40 §0 载体 A-E 共用一座）：帧步钉死 1/60 + 上限 16 帧、
/// 合成光标关停、主题取 `cfg.theme`（缺省 dark；T7 起参数化——light 复跑经
/// `CompactCfg::with_theme` 换装，dark 面不调即原行为）；值域 / 环绕 / 档位 /
/// 禁用逐帧生效。
fn build_compact(cfg: CompactCfg) -> egui_kittest::Harness<'static, CompactState> {
    let zero_tooltip_delay = cfg.tooltip_anchor;
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（采样点不被指针图形遮挡）
        .with_size(cfg.size)
        .with_theme(cfg.theme)
        .with_step_dt(1.0 / 60.0) // 帧步钉死（40 §0）
        .with_max_steps(16)
        .with_context_setup(move |ctx| {
            egui_fluent2::install_styles(ctx);
            // egui 0.38 无 Context::style_mut，双主题同改走 all_styles_mut
            ctx.all_styles_mut(|style| {
                style.visuals.text_cursor.blink = false;
                if zero_tooltip_delay {
                    // 载体 E：tooltip 首显第二帧起（tests/tooltip.rs P3 定稿手法）
                    style.interaction.tooltip_delay = 0.0;
                }
            });
        })
        .build_ui_state(
            move |ui, st: &mut CompactState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    if cfg.top_space > 0.0 {
                        ui.add_space(cfg.top_space);
                    }
                    ui.add_enabled_ui(!st.disabled, |ui| {
                        egui_fluent2::NumberBox::new()
                            .range(cfg.min..=cfg.max)
                            .wrap(cfg.wrap)
                            .spin_button_placement(st.placement)
                            .show(ui, &mut st.value, HINT);
                    });
                    // 载体 C：框下方 add_space(40) + 一枚原生 TextEdit（Tab 去处）
                    if let Some(hint) = cfg.tab_target_hint {
                        ui.add_space(40.0);
                        ui.add(egui::TextEdit::singleline(&mut st.tab_text).hint_text(hint));
                    }
                    // 载体 E：框下方 add_space(24) + 带 tooltip 的锚钮（同层）
                    if cfg.tooltip_anchor {
                        ui.add_space(24.0);
                        let anchor = ui.add(egui::Button::new(TIP_ANCHOR_LABEL));
                        egui_fluent2::tooltip(&anchor, TIP_ANCHOR_TEXT);
                        st.anchor = Some(anchor.rect);
                    }
                });
            },
            CompactState {
                value: cfg.value,
                disabled: cfg.disabled,
                placement: NumberBoxSpinButtonPlacement::Compact,
                ..Default::default()
            },
        )
}

/// 端点禁用 Inline 载体（40 §0——现役 `build_inline` 形另建、range 可传；
/// D 组「Inline + Compact 两档各跑」的 Inline 半边。现役 helper 零触碰）。
/// T7 起为薄封装：主题固定 dark 转 `build_inline_ranged_themed`（K1-K6 / D 组
/// dark 面调用签名与行为不变）。
fn build_inline_ranged(
    state: Option<f64>,
    min: f64,
    max: f64,
    wrap: bool,
) -> egui_kittest::Harness<'static, Option<f64>> {
    build_inline_ranged_themed(egui::Theme::Dark, state, min, max, wrap)
}

/// 端点禁用 Inline 载体——主题参数版（T7 light 复跑的换装位；原
/// `build_inline_ranged` 函数体逐行移此，差异恰一项 = `.with_theme(theme)`
/// ——egui_kittest 0.38 `builder.rs:43` 缺省主题即 Dark，dark 面显式传
/// `Theme::Dark` 与原缺省逐帧等价）。
fn build_inline_ranged_themed(
    theme: egui::Theme,
    state: Option<f64>,
    min: f64,
    max: f64,
    wrap: bool,
) -> egui_kittest::Harness<'static, Option<f64>> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 96.0))
        .with_theme(theme)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, value: &mut Option<f64>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::NumberBox::new()
                        .range(min..=max)
                        .wrap(wrap)
                        .spin_button_placement(NumberBoxSpinButtonPlacement::Inline)
                        .show(ui, value, HINT);
                });
            },
            state,
        )
}

/// Tab 授焦并跨过弹层测量帧（40 §0 聚焦驱动①：`key_press(Key::Tab)` 后
/// `run()` 两次——几何断言与点击一律从获焦后第 2 帧起）。
fn focus_by_tab<S>(harness: &mut egui_kittest::Harness<'static, S>) {
    harness.key_press(egui::Key::Tab);
    harness.run();
    harness.run();
}

/// 弹层钮节点（40 §0 查询通道——按名「增大」/「减小」）。不在树时给一句
/// 可读的失败（kittest `get_by_label` 缺节点时倒整棵无障碍树）：获焦当帧
/// 是弹层测量帧，节点从获焦后第 2 帧起才建。
fn popup_button<'h, S>(
    harness: &'h egui_kittest::Harness<'static, S>,
    label: &'h str,
) -> egui_kittest::Node<'h> {
    harness.query_by_label(label).unwrap_or_else(|| {
        panic!("弹层钮「{label}」不在树——弹层未开，或还停在获焦当帧（测量帧不建节点）")
    })
}

/// 步进钮 enabled 读数 → (「增大」, 「减小」)。a11y disabled 断言通道 =
/// `accesskit_node().is_disabled()` 取反（egui fill_accesskit_node_common
/// `!enabled → set_disabled`——breadcrumb / pivot 同口径）。
fn spin_enabled<S>(harness: &egui_kittest::Harness<'static, S>) -> (bool, bool) {
    let up = popup_button(harness, "增大").accesskit_node().is_disabled();
    let down = popup_button(harness, "减小").accesskit_node().is_disabled();
    (!up, !down)
}

/// 端点禁用两档读数（40 §一 D 组：Inline + Compact 两档各跑）。`ranged` =
/// range 0..=10（D1-D5）；false = 默认范围（D6 回归锚——Inline 半边直接用
/// 现役 `build_inline`，存量 Inline 用例形态）。Inline 未聚焦即可读；
/// Compact 须聚焦才有弹层钮节点（聚焦本身不改可用性）。
fn endpoint_enabled(
    placement: NumberBoxSpinButtonPlacement,
    value: Option<f64>,
    wrap: bool,
    ranged: bool,
) -> (bool, bool) {
    match placement {
        NumberBoxSpinButtonPlacement::Inline => {
            let harness = if ranged {
                build_inline_ranged(value, 0.0, 10.0, wrap)
            } else {
                build_inline(value)
            };
            spin_enabled(&harness)
        }
        NumberBoxSpinButtonPlacement::Compact => {
            let mut harness = if ranged {
                build_compact(CompactCfg::a(value).ranged(0.0, 10.0, wrap))
            } else {
                build_compact(CompactCfg::a(value))
            };
            focus_by_tab(&mut harness);
            spin_enabled(&harness)
        }
        NumberBoxSpinButtonPlacement::Hidden => {
            panic!("D 组只跑 Inline / Compact 两档")
        }
    }
}

/// 具值矩形（值前置块逐字落笔——A3 / A8 / G3 的比对源）。
fn rect_of(left: f32, top: f32, right: f32, bottom: f32) -> egui::Rect {
    egui::Rect::from_min_max(egui::pos2(left, top), egui::pos2(right, bottom))
}

/// rect 四边 ±0.5 比对（40 §一 A 组转写列；scroll_viewer.rs 同款）。
fn assert_rect_close(got: egui::Rect, want: egui::Rect, what: &str) {
    assert!(
        (got.left() - want.left()).abs() <= 0.5
            && (got.top() - want.top()).abs() <= 0.5
            && (got.right() - want.right()).abs() <= 0.5
            && (got.bottom() - want.bottom()).abs() <= 0.5,
        "{what}：实测 [{},{}]–[{},{}]（{}×{}），预期 [{},{}]–[{},{}]（{}×{}）",
        got.left(),
        got.top(),
        got.right(),
        got.bottom(),
        got.width(),
        got.height(),
        want.left(),
        want.top(),
        want.right(),
        want.bottom(),
        want.width(),
        want.height(),
    );
}

/// 渲染取图（40 §0 像素读数：全程持文件顶 RENDER_LOCK；合成光标关停——
/// kittest 默认往帧面画指针图形，会盖住采样点，button.rs:454 家规）。
fn render_locked<S>(harness: &mut egui_kittest::Harness<'static, S>) -> image::RgbaImage {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.render().expect("harness.render 失败")
}

/// 断言单像素 RGB 逐通道 = expected ±1（平涂色点采样——精确等值 ±1）。
fn assert_pixel_close(img: &image::RgbaImage, x: u32, y: u32, expected: egui::Color32, what: &str) {
    let px = img.get_pixel(x, y).0;
    for (name, got, want) in [
        ('R', px[0], expected.r()),
        ('G', px[1], expected.g()),
        ('B', px[2], expected.b()),
    ] {
        assert!(
            got.abs_diff(want) <= 1,
            "{what}：像素 ({x}, {y}) {name} 通道实测 {got}，预期 {} ±1（像素 {px:?}）",
            want
        );
    }
}

/// 断言区域内全部像素与期望色逐通道 ±1（平涂带「无」判据）。区域按像素
/// 索引的半开区间 [min, max) 扫描——40 §0 具值区间的右 / 下端点是开端点。
fn assert_region_is_color(
    img: &image::RgbaImage,
    region: egui::Rect,
    expected: egui::Color32,
    what: &str,
) {
    for y in region.top() as u32..region.bottom() as u32 {
        for x in region.left() as u32..region.right() as u32 {
            assert_pixel_close(img, x, y, expected, what);
        }
    }
}

/// 区域内存在与参照色差 > 24 的像素（「有字形墨迹」——40 §一 A6 / A7 判据
/// 值；最大单通道差，半开区间同上）。
fn region_has_ink(img: &image::RgbaImage, region: egui::Rect, base: egui::Color32) -> bool {
    for y in region.top() as u32..region.bottom() as u32 {
        for x in region.left() as u32..region.right() as u32 {
            let px = img.get_pixel(x, y).0;
            let diff = px[0]
                .abs_diff(base.r())
                .max(px[1].abs_diff(base.g()))
                .max(px[2].abs_diff(base.b()));
            if diff > 24 {
                return true;
            }
        }
    }
    false
}

// ---- A 组：几何与静态呈现（载体 A，dark） ----

/// A1：框矩形夹具锚——未聚焦 run 2 帧 → 框 rect == (16,72)-(296,104)
/// （Compact 不改框外沿：宽 280、高 32）。存量行为回归锚（夹具几何）。
#[test]
fn compact_a1_frame_rect_anchor() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)));
    harness.run();
    harness.run();
    assert_rect_close(
        harness.get_by_role(Role::SpinButton).rect(),
        rect_of(16.0, 72.0, 296.0, 104.0),
        "A1 框矩形（载体 A 夹具锚）",
    );
}

/// A2：未聚焦无弹层——同帧「增大」「减小」「清除」节点均 None。
#[test]
fn compact_a2_unfocused_has_no_popup_nodes() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)));
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("增大").is_none(),
        "A2 未聚焦：「增大」节点不在树"
    );
    assert!(
        harness.query_by_label("减小").is_none(),
        "A2 未聚焦：「减小」节点不在树"
    );
    assert!(
        harness.query_by_label("清除").is_none(),
        "A2 未聚焦：「清除」节点不在树"
    );
}

/// A3：弹层钮矩形精确——Tab 授焦 + run×2 → 上钮 == (282,52)-(318,88)、
/// 下钮 == (282,92)-(318,128)；相对式：上钮 [R−14, R+22] × [T−20, T+16]、
/// 下钮 [R−14, R+22] × [T+20, T+56]。
#[test]
fn compact_a3_popup_button_rects_exact() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)));
    focus_by_tab(&mut harness);
    let frame = harness.get_by_role(Role::SpinButton).rect();
    let (r, t) = (frame.right(), frame.top());
    let up = popup_button(&harness, "增大").rect();
    let down = popup_button(&harness, "减小").rect();
    assert_rect_close(up, rect_of(282.0, 52.0, 318.0, 88.0), "A3 上钮");
    assert_rect_close(down, rect_of(282.0, 92.0, 318.0, 128.0), "A3 下钮");
    assert_rect_close(
        up,
        rect_of(r - 14.0, t - 20.0, r + 22.0, t + 16.0),
        "A3 上钮相对框",
    );
    assert_rect_close(
        down,
        rect_of(r - 14.0, t + 20.0, r + 22.0, t + 56.0),
        "A3 下钮相对框",
    );
}

/// A4：钮尺寸与间距——上 / 下钮 36×36；下钮顶 − 上钮底 == 4。
#[test]
fn compact_a4_button_size_and_gap() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)));
    focus_by_tab(&mut harness);
    let up = popup_button(&harness, "增大").rect();
    let down = popup_button(&harness, "减小").rect();
    for (name, rect) in [("上钮", up), ("下钮", down)] {
        assert!(
            (rect.width() - 36.0).abs() <= 0.5,
            "A4 {name}宽 == 36（实测 {}）",
            rect.width()
        );
        assert!(
            (rect.height() - 36.0).abs() <= 0.5,
            "A4 {name}高 == 36（实测 {}）",
            rect.height()
        );
    }
    assert!(
        (down.top() - up.bottom() - 4.0).abs() <= 0.5,
        "A4 下钮顶 − 上钮底 == 4（实测 {}）",
        down.top() - up.bottom()
    );
}

/// A5：弹层表面四角点采样——聚焦 settled → 像素 (278,48) / (321,48) /
/// (278,131) / (321,131) == `palette(Dark).layer_bg`（精确等值 ±1）。
///
/// 右列勘正留痕（设计期采样点笔误，T1 期桩实测纠正——主控批准，40 §一
/// A5 行同注）：原取 322（= 325 − 3），按像素索引内缩不对称（左 / 上 /
/// 下像素中心距边 3.5px、右只 2.5px），骑在圆角内弯的 1px 描边带上——
/// 静态壳桩实测 (322,48) / (322,131) = [42,45,48] ≈ `border_default`；
/// 对称内缩点 (321,48) / (321,131) = [33,34,36] 纯填充。㊵ F3 同型，
/// 禁反向改渲染凑绿。
#[test]
fn compact_a5_popup_surface_corner_samples() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)));
    focus_by_tab(&mut harness);
    let img = render_locked(&mut harness);
    let layer_bg = egui_fluent2::DARK.layer_bg;
    // 弹层 (275,45)-(325,135) 四角内缩 3px（内边距带；右列按像素索引取 321）
    for (x, y) in [(278, 48), (321, 48), (278, 131), (321, 131)] {
        assert_pixel_close(&img, x, y, layer_bg, "A5 弹层表面角采样");
    }
}

/// A6：指示符像素——未聚焦（value Some(42)）→ 槽 (275,82)-(287,94) 内存在
/// 与 `input_bg` 差 > 24 的像素（字形墨迹——内置链替换形，判位置不判
/// 字形）；右边距带 (287,82)-(295,94) 全 == `input_bg` ±1。
#[test]
fn compact_a6_indicator_pixels() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)));
    harness.run();
    harness.run();
    let img = render_locked(&mut harness);
    let input_bg = egui_fluent2::DARK.input_bg;
    assert!(
        region_has_ink(&img, rect_of(275.0, 82.0, 287.0, 94.0), input_bg),
        "A6 指示符槽内应有字形墨迹"
    );
    assert_region_is_color(
        &img,
        rect_of(287.0, 82.0, 295.0, 94.0),
        input_bg,
        "A6 右边距带",
    );
}

/// A7：文字区右缘让位——value Some(f64::MAX)（显示串 309 字符）未聚焦 →
/// 行带 y ∈ [T+6, T+26] 内：让位边界 R−30 与指示符列 R−21 之间的 7px
/// 空带 x ∈ [268, 274] **无**文字像素、贴让位边界左侧**有**（文字确实排
/// 到让位边界）；判别力对照——Hidden（现役 `build`，框右缘同为 296）同值
/// → 同带内**有**文字像素（Hidden 让位 10，文字延伸到 R−10）。
#[test]
fn compact_a7_text_area_yields_to_indicator() {
    let input_bg = egui_fluent2::DARK.input_bg;
    // 空带 [R−28, R−21) = [268, 275)：让位边界 R−30 右侧留 2px 抗锯齿护栏
    let gap_band = |frame: egui::Rect| {
        rect_of(
            frame.right() - 28.0,
            frame.top() + 6.0,
            frame.right() - 21.0,
            frame.top() + 26.0,
        )
    };

    let mut harness = build_compact(CompactCfg::a(Some(f64::MAX)));
    harness.run();
    harness.run();
    let img = render_locked(&mut harness);
    let frame = harness.get_by_role(Role::SpinButton).rect();
    assert!(
        !region_has_ink(&img, gap_band(frame), input_bg),
        "A7 让位空带 [268, 274] 内不应有文字像素"
    );
    // 「有」扫让位边界左侧 10 列 [R−40, R−30)（x ≤ 265 内——让位过宽则此带也空）
    assert!(
        region_has_ink(
            &img,
            rect_of(
                frame.right() - 40.0,
                frame.top() + 6.0,
                frame.right() - 30.0,
                frame.top() + 26.0
            ),
            input_bg
        ),
        "A7 让位边界左侧应有文字像素（文字排到让位边界）"
    );

    // 判别力对照：Hidden 现役夹具同值——让位 10，文字延伸到 R−10
    let mut hidden = build(Some(f64::MAX));
    hidden.run();
    hidden.run();
    let img = render_locked(&mut hidden);
    let frame = hidden.get_by_role(Role::SpinButton).rect();
    assert!(
        region_has_ink(&img, gap_band(frame), input_bg),
        "A7 对照：Hidden 让位 10，同带内应有文字像素"
    );
}

/// A8：清除钮矩形——value Some(42) 聚焦 settled → 「清除」rect ==
/// (245,76)-(275,100)（= [R−51, R−21] × [T+4, B−4]）；右缘 == 上钮左缘 − 7
/// （= 弹层左缘）。
#[test]
fn compact_a8_clear_button_rect() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)));
    focus_by_tab(&mut harness);
    let frame = harness.get_by_role(Role::SpinButton).rect();
    let clear = harness.get_by_label("清除").rect();
    assert_rect_close(clear, rect_of(245.0, 76.0, 275.0, 100.0), "A8 清除钮");
    assert_rect_close(
        clear,
        rect_of(
            frame.right() - 51.0,
            frame.top() + 4.0,
            frame.right() - 21.0,
            frame.bottom() - 4.0,
        ),
        "A8 清除钮相对框",
    );
    let up_left = popup_button(&harness, "增大").rect().left();
    assert!(
        (clear.right() - (up_left - 7.0)).abs() <= 0.5,
        "A8 清除钮右缘 == 上钮左缘 − 7（实测 {}，上钮左缘 {up_left}）",
        clear.right()
    );
}

/// A9：其它档不串味——Hidden（现役 `build`）聚焦后树内无「增大」节点；
/// Inline（现役 `build_inline`）上钮 rect.right == R − 40（现役
/// [R−72, R−40]——本批不改内联钮几何）。存量行为回归锚。
#[test]
fn compact_a9_other_placements_unaffected() {
    let mut hidden = build(Some(42.0));
    focus_settled(&mut hidden);
    assert!(
        hidden.query_by_label("增大").is_none(),
        "A9 Hidden 档聚焦后树内无「增大」节点"
    );

    let inline = build_inline(Some(42.0));
    let r = inline.get_by_role(Role::SpinButton).rect().right();
    let up = inline.get_by_label("增大").rect();
    assert!(
        (up.right() - (r - 40.0)).abs() <= 0.5,
        "A9 Inline 上钮右缘 == R − 40（实测 {}，R = {r}）",
        up.right()
    );
}

// ---- B 组：常量与码位（值前置——50-plan §3 块逐字） ----

/// B1：Compact 档 8 枚常量逐字（20-api §4）。
#[test]
fn compact_b1_compact_constants() {
    assert_eq!(egui_fluent2::COMPACT_SPIN_BUTTON_SIZE, 36.0);
    assert_eq!(egui_fluent2::COMPACT_SPIN_BUTTON_GLYPH_SIZE, 16.0);
    assert_eq!(egui_fluent2::COMPACT_SPIN_BUTTON_GAP, 4.0);
    assert_eq!(egui_fluent2::COMPACT_POPUP_PADDING, 6.0);
    assert_eq!(egui_fluent2::COMPACT_POPUP_OFFSET_X, 21.0);
    assert_eq!(egui_fluent2::COMPACT_POPUP_OFFSET_Y, 27.0);
    assert_eq!(egui_fluent2::COMPACT_INDICATOR_SIZE, 12.0);
    assert_eq!(egui_fluent2::COMPACT_INDICATOR_MARGIN, 8.0);

    // 现役常量回归锚（本批不动——防误改）
    assert_eq!(egui_fluent2::SPIN_BUTTON_MIN_WIDTH, 32.0);
    assert_eq!(egui_fluent2::SPIN_BUTTON_GLYPH_SIZE, 12.0);
    assert_eq!(egui_fluent2::SPIN_REPEAT_DELAY, 0.4);
    assert_eq!(egui_fluent2::SPIN_REPEAT_RATE, 0.06);
    assert_eq!(egui_fluent2::INLINE_MIN_WIDTH, 120.0);
}

/// B2：码位 `icon::SCROLL_UP_DOWN` == U+EC8F（20-api §5）。
#[test]
fn compact_b2_scroll_up_down_codepoint() {
    assert_eq!(egui_fluent2::icon::SCROLL_UP_DOWN as u32, 0xEC8F);
}

// ---- C 组：开合状态机（T1 只写 C1——C2-C12 归 T4） ----

/// C1：测量帧帧序（单事件入队驱动——40 §0「kittest 帧语义」）：Tab 按下
/// 事件入队后逐次 `step()`——**获焦当帧**：`is_focused()` true、「增大」
/// 节点**查无**（测量帧内容不可见、不建节点）；**下一帧**：节点在树、
/// rect == A3 精确位 (282,52)-(318,88)。
#[test]
fn compact_c1_focus_frame_order() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)).ranged(0.0, 1000.0, false));
    // 单事件入队（只入队、不跑帧）——不用 key_press（入队按下 + 抬起两事件）
    harness.event(egui::Event::Key {
        key: egui::Key::Tab,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
        physical_key: None,
    });
    harness.step(); // 获焦当帧 = 弹层测量帧
    assert!(
        harness.get_by_role(Role::SpinButton).is_focused(),
        "C1 获焦当帧：框已聚焦"
    );
    assert!(
        harness.query_by_label("增大").is_none(),
        "C1 获焦当帧（测量帧）：弹层钮不建无障碍节点"
    );
    harness.step(); // 下一帧
    assert_rect_close(
        popup_button(&harness, "增大").rect(),
        rect_of(282.0, 52.0, 318.0, 88.0),
        "C1 次帧上钮落位（A3 精确位）",
    );
}

// ---- D 组：端点禁用——静态 enabled 标志（Inline + Compact 两档各跑；
// range 0..=10） ----

/// D1：value 10、wrap false → (「增大」enabled, 「减小」enabled) ==
/// (false, true)。
#[test]
fn compact_d1_value_at_max_disables_up() {
    for placement in ENDPOINT_PLACEMENTS {
        let (up, down) = endpoint_enabled(placement, Some(10.0), false, true);
        assert!(!up, "D1 {placement:?}：到上端点「增大」应禁用");
        assert!(down, "D1 {placement:?}：到上端点「减小」应可用");
    }
}

/// D2：value 0、wrap false → (true, false)。
#[test]
fn compact_d2_value_at_min_disables_down() {
    for placement in ENDPOINT_PLACEMENTS {
        let (up, down) = endpoint_enabled(placement, Some(0.0), false, true);
        assert!(up, "D2 {placement:?}：到下端点「增大」应可用");
        assert!(!down, "D2 {placement:?}：到下端点「减小」应禁用");
    }
}

/// D3：value 5 → (true, true)。
#[test]
fn compact_d3_mid_value_both_enabled() {
    for placement in ENDPOINT_PLACEMENTS {
        let (up, down) = endpoint_enabled(placement, Some(5.0), false, true);
        assert!(up && down, "D3 {placement:?}：区间内两钮均可用");
    }
}

/// D4：value 10、wrap true → (true, true)。
#[test]
fn compact_d4_wrap_keeps_both_enabled_at_endpoint() {
    for placement in ENDPOINT_PLACEMENTS {
        let (up, down) = endpoint_enabled(placement, Some(10.0), true, true);
        assert!(up && down, "D4 {placement:?}：wrap 开时端点两钮均可用");
    }
}

/// D5：value None → (false, false)（现役 None 态回归锚）。
#[test]
fn compact_d5_none_disables_both() {
    for placement in ENDPOINT_PLACEMENTS {
        let (up, down) = endpoint_enabled(placement, None, false, true);
        assert!(!up && !down, "D5 {placement:?}：None 态两钮均禁用");
    }
}

/// D6：默认范围、value 42 → (true, true)（回归锚——存量 Inline 用例形态）。
#[test]
fn compact_d6_default_range_both_enabled() {
    for placement in ENDPOINT_PLACEMENTS {
        let (up, down) = endpoint_enabled(placement, Some(42.0), false, false);
        assert!(up && down, "D6 {placement:?}：默认范围两钮均可用");
    }
}

// ---- F 组：a11y（T1 只写 F1 / F6 / F7——F2-F5 归 T4） ----

/// F1：弹层钮节点在树——聚焦 + Some → 「增大」「减小」节点均 Some 且
/// role == Role::Button。
#[test]
fn compact_f1_popup_button_nodes_in_tree() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)));
    focus_by_tab(&mut harness);
    for label in ["增大", "减小"] {
        let node = harness
            .query_by_label(label)
            .unwrap_or_else(|| panic!("F1：聚焦 + Some 后「{label}」节点应在树"));
        assert_eq!(
            node.accesskit_node().role(),
            Role::Button,
            "F1「{label}」节点 role"
        );
    }
}

/// F6：按钮节点计数——未聚焦 Compact → 全树 Role::Button 节点数 == 0
/// （无内联钮、无弹层钮、指示符不注册）；聚焦 + Some → == 3（清除 /
/// 增大 / 减小）。
#[test]
fn compact_f6_button_node_count() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)));
    harness.run();
    harness.run();
    assert_eq!(
        harness.query_all_by_role(Role::Button).count(),
        0,
        "F6 未聚焦：全树 Role::Button 节点数 == 0"
    );
    focus_by_tab(&mut harness);
    assert_eq!(
        harness.query_all_by_role(Role::Button).count(),
        3,
        "F6 聚焦 + Some：全树 Role::Button 节点数 == 3（清除 / 增大 / 减小）"
    );
}

/// F7：表面不注册节点——聚焦态全树，矩形盖住点 (278,48)（弹层内边距带 ·
/// 框矩形外）的节点数 == 0（弹层载体感知不带可聚焦位、不调 widget_info）。
#[test]
fn compact_f7_surface_registers_no_node() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)));
    focus_by_tab(&mut harness);
    assert!(
        harness.query_by_label("增大").is_some(),
        "F7 前置：聚焦后弹层钮在树（弹层开着——防空转假绿）"
    );
    // 只有弹层载体自身的节点会盖住 (278,48)：框矩形外、两钮矩形外
    let surface_point = egui::pos2(278.0, 48.0);
    let covering: Vec<String> = harness
        .query_all(By::new().predicate(|n: &AccessKitNode<'_>| {
            // 全节点扫描读 raw_bounds()（egui 写入的逻辑坐标矩形）——树里
            // 有不带矩形的容器节点，kittest Node::rect() 遇到它们直接
            // panic（scroll_viewer.rs J6 首跑教训）
            n.raw_bounds().is_some_and(|b| {
                egui::Rect::from_min_max(
                    egui::pos2(b.x0 as f32, b.y0 as f32),
                    egui::pos2(b.x1 as f32, b.y1 as f32),
                )
                .contains(surface_point)
            })
        }))
        .map(|n| format!("{n:?}"))
        .collect();
    assert!(
        covering.is_empty(),
        "F7 弹层表面不应注册无障碍节点，矩形盖住 (278, 48) 的节点 {} 个：\n{}",
        covering.len(),
        covering.join("\n")
    );
}

// ---- G 组：禁用与申报面（T1 只写 G1 / G3 / G4——G2 归 T4） ----

/// G1：禁用不可聚焦——框禁用载体（`add_enabled_ui(false)`）→ Tab →
/// `is_focused()` false；无弹层钮节点；指示符槽仍有字形像素（A6 同扫描
/// ——弱化程度归快照 S6 与读图 R7）。
#[test]
fn compact_g1_disabled_not_focusable() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)).with_disabled(true));
    harness.key_press(egui::Key::Tab);
    harness.run();
    harness.run();
    assert!(
        !harness.get_by_role(Role::SpinButton).is_focused(),
        "G1 框禁用：Tab 不取焦"
    );
    assert!(
        harness.query_by_label("增大").is_none() && harness.query_by_label("减小").is_none(),
        "G1 框禁用：无弹层钮节点"
    );
    let img = render_locked(&mut harness);
    assert!(
        region_has_ink(
            &img,
            rect_of(275.0, 82.0, 287.0, 94.0),
            egui_fluent2::DARK.input_bg
        ),
        "G1 框禁用：指示符槽仍有字形像素"
    );
}

/// G3：窗边约束锚（载体 B）——Compact 聚焦 → 上钮 rect == (277,7)-(313,43)
/// （弹层被推回窗内 = (270,0)-(320,90)；自然位 (275,−11)-(325,79)）。
/// **申报面锚**：egui 改约束算术即红，提醒重审坑注。
#[test]
fn compact_g3_window_edge_constraint_anchor() {
    let mut harness = build_compact(CompactCfg::b(Some(42.0)));
    focus_by_tab(&mut harness);
    assert_rect_close(
        popup_button(&harness, "增大").rect(),
        rect_of(277.0, 7.0, 313.0, 43.0),
        "G3 贴窗边：弹层被推回窗内后的上钮",
    );
}

/// G4：弹层期间 tooltip 抑制锚（载体 E）——**申报面锚**：① 未聚焦：悬停
/// 锚钮 → run×2 → `Role::Tooltip` 节点 Some；② Tab 聚焦（弹层开）后指针
/// 留在锚钮上：`key_press(Tab)` + `run()`×2 之后起逐帧计数 → step 10 帧 →
/// 逐帧 `Role::Tooltip` 节点 None、`is_focused()` true；③ 点框外空白
/// (200,180) 失焦 → 静置 ≥ 7 帧再移入锚钮 → run×2 → `Role::Tooltip` 节点
/// Some（恢复）。egui 改弹层登记或 tooltip 判定链即红，提醒重审坑注。
#[test]
fn compact_g4_tooltip_suppressed_while_popup_open() {
    let mut harness = build_compact(CompactCfg::e(Some(42.0)));
    let anchor = harness
        .state()
        .anchor
        .expect("载体 E：首帧后应有锚钮 rect")
        .center();

    // ① 未聚焦悬停锚钮 → tooltip 出
    harness.hover_at(anchor);
    harness.run();
    harness.run();
    assert!(
        harness.query_by_role(Role::Tooltip).is_some(),
        "G4① 未聚焦悬停锚钮应出 tooltip"
    );

    // ② Tab 聚焦（弹层开）后指针留在锚钮上——逐帧恒无 tooltip
    harness.key_press(egui::Key::Tab);
    harness.run();
    harness.run();
    for frame in 0..10 {
        harness.step();
        assert!(
            harness.get_by_role(Role::SpinButton).is_focused(),
            "G4② 第 {frame} 帧：框保持聚焦"
        );
        assert!(
            harness.query_by_role(Role::Tooltip).is_none(),
            "G4② 第 {frame} 帧：弹层开着期间同层 tooltip 被抑制"
        );
    }

    // ③ 点框外空白失焦 → 静置 ≥ 7 帧跨过 0.1s 点击闸 → 移入锚钮 → 恢复
    let outside = egui::pos2(200.0, 180.0);
    harness.hover_at(outside);
    harness.drag_at(outside);
    harness.drop_at(outside);
    harness.run();
    harness.run();
    assert!(
        !harness.get_by_role(Role::SpinButton).is_focused(),
        "G4③ 前置：点框外已失焦"
    );
    for _ in 0..8 {
        harness.step();
    }
    harness.hover_at(anchor);
    harness.run();
    harness.run();
    assert!(
        harness.query_by_role(Role::Tooltip).is_some(),
        "G4③ 失焦后 tooltip 恢复"
    );
}

// ---------------------------------------------------------------------------
// stage4（迭代㊶ T4）：Compact 档——行为域断言（40 §一 C2-C12 / K1-K6 /
// E1-E5 / F2-F5 / G2 = 27 条——50-plan §4 T4「跑红 = 行为缺失级」，阶段一
// 绿不被打破；T5 转绿）。
//
// 红形态注记（T4 时点——丙 + 补强①② 已随 T2+T3 落地（t2t3-r1 §3-§4），弹
// 层钮仍 hover-only（50-plan §0 阶段一「简化交互」口径），交互升级归 T5）：
// - **行为缺失红 8 条**：C2 / C3 / C6 / C12 / K1 / K2 / K4 / E5——点弹层钮
//   不步进、长按不重复、按住无 pressed 色档；红锚逐条见各测试 doc。T5 弹层
//   钮升级（可用钮 Sense::CLICK + clicked() → Steps + spin_hold_step 复用 +
//   pressed 档随按压归属到位）后转绿；
// - **写入即绿 19 条**：C4 / C5 / C7 / C8 / C9 / C10 / C11 / K3 / K5 / K6 /
//   E1 / E2 / E3 / E4 / F2 / F3 / F4 / F5 / G2——丙 / 补强①② / 失焦沿 /
//   键盘步进 / 端点可用性 / 色档 available 门 / anchor 父链均已随 T2+T3 落
//   地；逐条判别力推演（实现若坏在哪一步它会红）见各测试 doc——㊵ 意外绿
//   方法论，不留恒真断言。
//   K3 例外说明（t6-r1 M2b，T7 期补注）：K3 是弱哨兵，不属于「实现坏在
//   某一步它会红」的推演对象——现值域（0..=10 无 wrap）下无单变异可红：
//   端点值 10 的每一步被 `step_value` clamp 吸收、`apply_steps` 的 EPSILON
//   守卫判无变更，value 断言照绿（t5-r1 M1；机理链见 K3 doc）。它不恒真
//   （端点长按步进会移动值的变异——如 clamp 误改 wrap——即红），故保留；
//   「禁用钮不长按」行为面由 sense 门 + K2 / K4 / D 组 / K6 钉住。
//
// 载体消费：C 组载体 A（C8 加载体 C）；K 组两档各跑（Inline =
// build_inline_ranged、Compact = build_compact——两档构造与值通道不同型，
// 各条显式两分支落笔，见 K 组节头注）；E 组 / F2 / F4 / F5 / G2 载体 A；
// F3 载体 C。载体 C / D 开工冒烟
// 留档 t4-smoke-cd.log（t1-r1 M1：Tab 去处可查、无障碍名检查不报错、载体
// D 中途切档不报错）。
//
// 查询通道增补（载体 C 的 Tab 去处——t1-r1 移交 + 冒烟实测）：下方原生
// TextEdit 的无障碍名走 placeholder 通道、get_by_label(hint) 不可达——按
// role=TextInput 查（载体内唯一 TextInput）。
//
// F2 转写勘正（40 §一 F2 字面不可直译——egui 0.38 实测树形）：框与弹层钮
// 之间有 egui 自动容器层（Frame 内容根 GenericContainer + 弹层内容根
// Dialog——t2t3 F7 变异倾倒已证），「弹层钮 parent_id == 框节点 id」的直接
// 父子不存在；按「祖先链上行必达框节点」转写（anchor_widget 注册链：钮 →
// Frame 内容根 → Dialog → 框；判别力 = 拆 anchor_widget 即红）。勘正随交
// 付申报留痕。
//
// 驱动写法（40 §0 + 现役手法）：聚焦驱动 / 表面点 hover_at + drag_at +
// step + drop_at + step / type_text 后 run 收敛（现役 a4 / a10 同法——多
// 字符入队逐事件一帧，单 step 吃不满）/ 像素经 render_locked / 帧步钉死
// 1/60（40 帧 ≈ 0.667s < 0.8s click 阈——长按释放仍计一次 click，丙照常
// 命中：C6 / K3 注）。
// ---------------------------------------------------------------------------

use egui::accesskit::Action;

/// 载体 A 几何的框外点击失焦（现役 `blur_outside` 钉死 320×96 几何——
/// (160,88) 落在载体 A 框 (16,72)-(296,104) 内不可用；此处按 40 §0 表面点
/// 手法点窗内框外指定位置）。帧序同 `blur_outside`：hover → press →
/// release → 两帧收敛。
fn blur_compact_at(harness: &mut egui_kittest::Harness<'static, CompactState>, pos: egui::Pos2) {
    harness.hover_at(pos);
    harness.drag_at(pos); // press
    harness.drop_at(pos); // release → 点击语义 → 失焦
    harness.run();
    harness.run();
}

// ---- C 组：开合状态机与焦点保挂（载体 A，dark；值域 range 0..=1000 除注明） ----

/// C2：点上钮步进保焦——聚焦 settled（value 5）→ 点「增大」→ run×2 →
/// value == 6、`is_focused()` true、「增大」仍在树、值通道 == "6"；再点
/// 「减小」→ value == 5。
///
/// 红形态（T4 实测）：弹层钮 hover-only、点击不步进——value 停在 5，红在
/// 第一锚（value == 6；焦点 / 节点半边由丙保住）。T5 弹层钮升级
/// `Sense::CLICK` + `clicked() → Steps.small_up` 后转绿。
#[test]
fn compact_c2_popup_click_steps_and_keeps_focus() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    popup_button(&harness, "增大").click();
    harness.run();
    harness.run();
    assert_eq!(
        harness.state().value,
        Some(6.0),
        "C2 点「增大」步进 +1（点击丢失 / 不步进即红——T5 面）"
    );
    assert!(
        harness.get_by_role(Role::SpinButton).is_focused(),
        "C2 点弹层钮保焦（丙）"
    );
    assert!(
        harness.query_by_label("增大").is_some(),
        "C2 弹层钮仍在树（弹层不关）"
    );
    assert_eq!(
        harness.get_by_role(Role::SpinButton).value().as_deref(),
        Some("6"),
        "C2 值通道 == 6（步进缓冲归一）"
    );
    popup_button(&harness, "减小").click();
    harness.run();
    harness.run();
    assert_eq!(harness.state().value, Some(5.0), "C2 再点「减小」回到 5");
}

/// C3：点钮后光标在末尾——另起聚焦 settled（value 5）→ 点「增大」→ run×2
/// → `type_text("9")` → run → 值通道 == "69"（追加——步后光标到末尾、全选
/// 不在）。
///
/// 红形态（T4 实测）：点击不步进（value 仍 5），且补强②回写的获焦全选仍在
/// ——键入 "9" 替换全选，值通道 "9" ≠ "69"。T5 后：步进走 `apply_steps`
/// 归一 + 「步后光标到末尾」（官方 MoveCaretToTextEnd 同构）→ 键入追加
/// → "69"。
#[test]
fn compact_c3_cursor_at_end_after_popup_step() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    popup_button(&harness, "增大").click();
    harness.run();
    harness.run();
    harness.get_by_role(Role::SpinButton).type_text("9");
    harness.run();
    assert_eq!(
        harness.get_by_role(Role::SpinButton).value().as_deref(),
        Some("69"),
        "C3 点钮步进后光标在末尾：键入追加 → 69（不步进 + 全选被回写 → 替换为 9，T5 面）"
    );
}

/// C4：表面空白不动选区（框矩形外点）——聚焦 settled（value 500）→ 点
/// (278,48)（弹层内边距带 · 框矩形外）→ run×2 → 保焦、value 仍 500、弹层
/// 钮在树；`type_text("1")` → run → 值通道 == "1"（全选仍在 · 替换）。
///
/// 写入即绿（丙 + 补强② T2+T3 已落地）。判别力：丙缺失 → 点表面
/// `pointer_clicked_elsewhere` 令框失焦 → `is_focused()` false 且弹层当帧
/// 关（「增大」不在树）；补强②缺失 → 同帧交焦把选区坍缩到主光标 → 键入
/// 追加，值通道 "15001" ≠ "1"。
#[test]
fn compact_c4_surface_click_keeps_selection() {
    let mut harness = build_compact(CompactCfg::a(Some(500.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    let surface = egui::pos2(278.0, 48.0);
    harness.hover_at(surface);
    harness.drag_at(surface); // press
    harness.step();
    harness.drop_at(surface); // release → 点击语义
    harness.step();
    harness.run();
    harness.run();
    assert!(
        harness.get_by_role(Role::SpinButton).is_focused(),
        "C4 表面空白点击保焦（丙）"
    );
    assert_eq!(
        harness.state().value,
        Some(500.0),
        "C4 value 不变（无失焦提交）"
    );
    assert!(
        harness.query_by_label("增大").is_some(),
        "C4 弹层钮仍在树（弹层不关）"
    );
    harness.get_by_role(Role::SpinButton).type_text("1");
    harness.run();
    assert_eq!(
        harness.get_by_role(Role::SpinButton).value().as_deref(),
        Some("1"),
        "C4 全选仍在：键入替换全文 → 值通道 1（补强②缺失即追加，红）"
    );
}

/// C5：重叠区不下沉（框矩形内点）——聚焦 settled（value 500）→ 点
/// (278,100)（弹层 ∩ 框矩形 21px 竖带内）→ 保焦、value 仍 500；
/// `type_text("1")` → 值通道 == "1"。
///
/// 写入即绿（补强① drag 位 T2+T3 已落地）。判别力：弹层载体误丢 drag 位
/// → 下层输入框（click + drag）成为 drag 命中顶物 → 按下即把选区当点击
/// 处理坍缩 → 键入追加 "15001" ≠ "1"（t2t3 变异 M-b 同源实证）；丙缺失
/// → 点重叠区失焦弹层关 → 首锚红。
#[test]
fn compact_c5_overlap_click_sinks_not() {
    let mut harness = build_compact(CompactCfg::a(Some(500.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    let overlap = egui::pos2(278.0, 100.0);
    harness.hover_at(overlap);
    harness.drag_at(overlap); // press
    harness.step();
    harness.drop_at(overlap); // release → 点击语义
    harness.step();
    harness.run();
    harness.run();
    assert!(
        harness.get_by_role(Role::SpinButton).is_focused(),
        "C5 重叠区点击保焦（丙）"
    );
    assert_eq!(harness.state().value, Some(500.0), "C5 value 不变");
    harness.get_by_role(Role::SpinButton).type_text("1");
    harness.run();
    assert_eq!(
        harness.get_by_role(Role::SpinButton).value().as_deref(),
        Some("1"),
        "C5 选区未坍缩：键入替换全文 → 值通道 1（补强①缺失即按下坍缩选区，红）"
    );
}

/// C6：长按保焦——聚焦 settled（value 0，range 0..=10）→ 按住上钮 40 帧
/// → 逐帧 `is_focused()` true；释放 → run×2 → value ≥ 2、弹层钮在树。
///
/// 焦点半边写入即绿（按住期间无 click、无失焦沿；40 帧 ≈ 0.667s < 0.8s
/// click 阈——释放仍计一次 click，丙照常命中，弹层不关）。红形态（T4
/// 实测）：value 停 0——弹层钮长按重复未实现（T5 面），红在 value ≥ 2 锚。
/// T5 `spin_hold_step` 复用后转绿（0.4s 首延迟 + 0.06s 速率，40 帧内可步
/// ≥4 次，断言 ≥2 留帧界漂移余量——a14 同口径）。
#[test]
fn compact_c6_hold_keeps_focus_and_repeats() {
    let mut harness = build_compact(CompactCfg::a(Some(0.0)).ranged(0.0, 10.0, false));
    focus_by_tab(&mut harness);
    let up_center = popup_button(&harness, "增大").rect().center();
    harness.hover_at(up_center);
    harness.drag_at(up_center); // press → 按住
    for frame in 0..40 {
        harness.step();
        assert!(
            harness.get_by_role(Role::SpinButton).is_focused(),
            "C6 按住第 {frame} 帧保持聚焦（按压归属在弹层载体——无失焦沿）"
        );
    }
    harness.drop_at(up_center); // release（0.667s < 0.8s → 计一次 click → 丙保焦）
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("增大").is_some(),
        "C6 释放后弹层钮仍在树（弹层不关）"
    );
    let value = harness.state().value;
    assert!(
        value.is_some_and(|v| v >= 2.0),
        "C6 长按重复步进 ≥2（实况 {value:?}——弹层钮长按未实现即红，T5 面）"
    );
}

/// C7：失焦即关并提交——聚焦 → type "7" → run → 点框外 (60,180) → run×2
/// → 无「增大」节点、`is_focused()` false、value == 7。
///
/// 写入即绿（现役失焦提交路径 + `open(has_focus)` 随焦点关——a4 / a11 同
/// 源）。判别力：弹层若改持态开启（`open(true)` 恒开）→ 失焦后「增大」
/// 残留 → 首锚红；失焦提交缺失 → value 停 5 → 末锚红。
#[test]
fn compact_c7_blur_closes_and_commits() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    harness.get_by_role(Role::SpinButton).type_text("7");
    harness.run();
    blur_compact_at(&mut harness, egui::pos2(60.0, 180.0));
    assert!(
        harness.query_by_label("增大").is_none(),
        "C7 失焦即关：无弹层钮节点"
    );
    assert!(
        !harness.get_by_role(Role::SpinButton).is_focused(),
        "C7 失焦"
    );
    assert_eq!(
        harness.state().value,
        Some(7.0),
        "C7 失焦提交（缓冲 7 → value）"
    );
}

/// C8：Tab 离开即关 / 回焦重开（载体 C）——Tab → 焦点落到下方 TextEdit、
/// 无弹层钮节点；Shift+Tab → 焦点回框、run×2 后弹层钮重现。
///
/// 写入即绿（弹层开合唯一触发 = 焦点——`open(has_focus)` 无持态；Tab /
/// Shift+Tab 走 egui 全局焦点导航）。查询通道注：下方 TextEdit 按
/// role=TextInput 查（placeholder 通道，get_by_label 不可达——节头注）。
/// 判别力：弹层若改持态开启 → Tab 离开后「增大」残留 → 中锚红。
#[test]
fn compact_c8_tab_out_closes_tab_back_reopens() {
    let mut harness = build_compact(CompactCfg::c(Some(5.0), "Tab 去处"));
    focus_by_tab(&mut harness);
    assert!(
        harness.query_by_label("增大").is_some(),
        "C8 前置：框聚焦后弹层开"
    );
    harness.key_press(egui::Key::Tab);
    harness.run();
    harness.run();
    assert!(
        !harness.get_by_role(Role::SpinButton).is_focused(),
        "C8 Tab 离开：框失焦"
    );
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "C8 焦点落到下方 TextEdit"
    );
    assert!(
        harness.query_by_label("增大").is_none(),
        "C8 Tab 离开即关：无弹层钮节点"
    );
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
    harness.run();
    harness.run();
    assert!(
        harness.get_by_role(Role::SpinButton).is_focused(),
        "C8 Shift+Tab 回焦"
    );
    assert!(
        harness.query_by_label("增大").is_some(),
        "C8 回焦重开：弹层钮重现"
    );
}

/// C9：Esc 关并回退——聚焦（value 5）→ type "9" → run → Esc → run×2 →
/// 无弹层钮、value == 5、值通道 == "5"。
///
/// 写入即绿（现役「Esc 丢焦豁免」——a11 同源；egui 全局 Esc 清焦点 →
/// 失焦沿 → 弹层随焦点关）。判别力：豁免缺失 → Esc 帧把回退后的缓冲再提
/// 交回去 → value == 9 ≠ 5（a11 同红）；弹层持态开启 → 「增大」残留红。
#[test]
fn compact_c9_escape_closes_and_reverts() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    harness.get_by_role(Role::SpinButton).type_text("9");
    harness.run();
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("增大").is_none(),
        "C9 Esc 关弹层：无弹层钮节点"
    );
    assert_eq!(
        harness.state().value,
        Some(5.0),
        "C9 缓冲回退不提交（value 不变）"
    );
    assert_eq!(
        harness.get_by_role(Role::SpinButton).value().as_deref(),
        Some("5"),
        "C9 值通道回退为 5"
    );
}

/// C10：Enter 关并提交——聚焦 → type "7" → run → Enter → run×2 →
/// value == 7、无弹层钮、`is_focused()` false。
///
/// 写入即绿（egui singleline Enter 即交焦 → 失焦提交——a10 邻接路径；弹
/// 层随焦点关）。判别力：失焦提交缺失 → value 停 5 → 红；弹层持态开启 →
/// 「增大」残留红。
#[test]
fn compact_c10_enter_closes_and_commits() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    harness.get_by_role(Role::SpinButton).type_text("7");
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
    harness.run();
    assert_eq!(harness.state().value, Some(7.0), "C10 Enter 提交");
    assert!(
        harness.query_by_label("增大").is_none(),
        "C10 Enter 关弹层：无弹层钮节点"
    );
    assert!(
        !harness.get_by_role(Role::SpinButton).is_focused(),
        "C10 Enter 交焦（单行输入框 Enter 即失焦）"
    );
}

/// C11：陈旧矩形不误取焦——聚焦 → 点框外失焦（弹层关）→ 点 (308,60)（旧
/// 弹层矩形内 · 框矩形外）→ run×2 → `is_focused()` false、无弹层钮。
///
/// 写入即绿（popup_rect 关闭帧写 None——丙判据对 None 恒不命中；探针 S5
/// 同源）。判别力：popup_rect 残留（如关弹层时不清）→ (308,60) 落在陈旧
/// 矩形内被误复焦 → `is_focused()` true → 红。
#[test]
fn compact_c11_stale_rect_not_refocuses() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    blur_compact_at(&mut harness, egui::pos2(60.0, 180.0));
    assert!(
        !harness.get_by_role(Role::SpinButton).is_focused(),
        "C11 前置：点框外已失焦"
    );
    // 旧弹层矩形 (275,45)-(325,135) 内、框矩形外——弹层关闭后 popup_rect
    // 已清，此点击不得复焦
    harness.hover_at(egui::pos2(308.0, 60.0));
    harness.drag_at(egui::pos2(308.0, 60.0));
    harness.step();
    harness.drop_at(egui::pos2(308.0, 60.0));
    harness.step();
    harness.run();
    harness.run();
    assert!(
        !harness.get_by_role(Role::SpinButton).is_focused(),
        "C11 陈旧矩形不误取焦（popup_rect 残留即红）"
    );
    assert!(
        harness.query_by_label("增大").is_none(),
        "C11 陈旧矩形不误开弹层"
    );
}

/// C12：运行中切档（载体 D）——① Compact 聚焦 → 改 Hidden → run×2 → 无弹
/// 层钮、指示符槽内 == `input_bg`（指示符消失）；② 切档后长按不续步：
/// Compact 聚焦（value 0，range 0..=1000）→ 按住上钮 30 帧 → value ≥ 1
/// （长按已生效）→ **保持按住**改 Hidden → 足步 40 帧 → value 不再增加。
///
/// ①写入即绿（非 Compact 档清 popup_rect + 指示符仅 Compact 档绘制 + 弹层
/// 仅 Compact 档构造；value 取 None 免清除钮字形墨迹干扰槽区采样——条目未
/// 规定值，转写选择随申报）。①判别力（t4-r1 N1 补）：切档清面缺失 → 改
/// Hidden 后「增大」残留红 / 指示符槽区采样有色红——交叉面 = C11 / A2。
/// 红形态（T4 实测）：②的前置锚「value ≥ 1」
/// 红——弹层钮长按未实现（T5 面），value 停 0。T5 后整条转绿：切档前
/// 「长按已生效」的证明句在场（少了它本条在长按未实现时也会通过——40
/// C12② 说明），切档后原钮离树、egui 即作废其按下归属（[EG-IA] L118-123
/// ——10-ui §6 T13：长按计时锚清空无独立可观测面），value 冻结。
#[test]
fn compact_c12_switch_placement_mid_run() {
    // ① 切档收面：无弹层钮 + 指示符消失
    let mut harness = build_compact(CompactCfg::a(None).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    assert!(
        harness.query_by_label("增大").is_some(),
        "C12① 前置：聚焦后弹层开（None 态双钮禁用但节点在）"
    );
    harness.state_mut().placement = NumberBoxSpinButtonPlacement::Hidden;
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("增大").is_none() && harness.query_by_label("减小").is_none(),
        "C12① 切 Hidden：无弹层钮节点"
    );
    let img = render_locked(&mut harness);
    assert_region_is_color(
        &img,
        rect_of(275.0, 82.0, 287.0, 94.0),
        egui_fluent2::DARK.input_bg,
        "C12① 指示符槽（Hidden 档不绘制指示符——槽区回落框底色）",
    );

    // ② 切档后长按不续步
    let mut harness = build_compact(CompactCfg::a(Some(0.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    let up_center = popup_button(&harness, "增大").rect().center();
    harness.hover_at(up_center);
    harness.drag_at(up_center); // press → 按住
    for _ in 0..30 {
        harness.step();
    }
    let value_held = harness.state().value;
    assert!(
        value_held.is_some_and(|v| v >= 1.0),
        "C12② 前置：切档前长按已生效（实况 {value_held:?}——弹层钮长按未实现即红，T5 面）"
    );
    harness.state_mut().placement = NumberBoxSpinButtonPlacement::Hidden;
    harness.step(); // 切档帧（保持按住）
    let value_at_switch = harness.state().value;
    for _ in 0..40 {
        harness.step();
    }
    assert_eq!(
        harness.state().value,
        value_at_switch,
        "C12② 切档后长按不续步（原钮离树 → 按压归属作废，value 冻结）"
    );
}

// ---- K 组：端点禁用——行为（Inline + Compact 两档各跑；range 0..=10） ----
//
// 两档载体构造与值通道不同型（Inline = `build_inline_ranged`——`Option<f64>`
// 直读；Compact = `build_compact` 状态袋——`.value` 字段），驱动序列又各条
// 独立，故各条以显式两分支落笔、不做统一循环 helper（D 组的统一 helper 承
// 载的是静态 enabled 读；此处承载的是行为序列）。

/// K1：点禁用钮无步进——value 10 → 点「增大」→ value 仍 10；点「减小」→ 9。
///
/// 红形态（T4 实测）：Compact 半边第二锚红——「减小」可用但 hover-only、
/// 点击不步进（value 停 10）；Inline 半边绿（可用钮 `Sense::CLICK` 现役）。
/// T5 弹层钮升级后转绿。第一锚（点禁用「增大」无步进）为弱哨兵（t5-r1
/// M1 勘正——原「误给点击位 → 走步进路径 → 红」推演不成立）：现值域
/// （0..=10 无 wrap）下无单变异可红——误给点击位被 `if up_available` 门
/// 挡住、走不到步进路径；门与 sense 双缺失时步进虽发生，但端点值 10 的每
/// 一步被 `step_value` clamp 吸收、`apply_steps` 的 EPSILON 守卫判无变更
/// （值 / 缓冲 / last_seen 三通道均无差），value 断言照绿。「禁用钮不响
/// 应」行为面由 sense 门 + 第二锚（点可用「减小」点击步进——T4 实红）/
/// K2 / K4 / D 组 enabled 标志 / K6 hover 底钉住，行为实现本身无虞。
#[test]
fn compact_k1_disabled_up_click_no_step() {
    // Inline 半边：value 10 点「增大」（禁用）无步进；点「减小」步进到 9
    let mut harness = build_inline_ranged(Some(10.0), 0.0, 10.0, false);
    harness.get_by_label("增大").click();
    harness.run();
    harness.run();
    assert_eq!(
        *harness.state(),
        Some(10.0),
        "K1 Inline：点禁用「增大」无步进"
    );
    harness.get_by_label("减小").click();
    harness.run();
    harness.run();
    assert_eq!(*harness.state(), Some(9.0), "K1 Inline：点「减小」步进到 9");

    // Compact 半边：同序列（弹层钮须聚焦才在树）
    let mut harness = build_compact(CompactCfg::a(Some(10.0)).ranged(0.0, 10.0, false));
    focus_by_tab(&mut harness);
    popup_button(&harness, "增大").click();
    harness.run();
    harness.run();
    assert_eq!(
        harness.state().value,
        Some(10.0),
        "K1 Compact：点禁用「增大」无步进"
    );
    popup_button(&harness, "减小").click();
    harness.run();
    harness.run();
    assert_eq!(
        harness.state().value,
        Some(9.0),
        "K1 Compact：点「减小」步进到 9（hover-only 不步进即红，T5 面）"
    );
}

/// K2：步到端点次帧转禁——value 9 → 点「增大」→ run×2 → value == 10 且
/// 「增大」enabled == false。
///
/// 红形态（T4 实测）：Compact 半边红——点击不步进（value 停 9、「增大」
/// enabled 仍 true）；Inline 半边绿。T5 后转绿（点击帧按帧首值 9 < 10 判
/// 可用、步到 10、次帧转禁——10-ui §9「帧首权威值」条款，D 组同源）。
#[test]
fn compact_k2_step_to_endpoint_disables_next_frame() {
    // Inline 半边
    let mut harness = build_inline_ranged(Some(9.0), 0.0, 10.0, false);
    harness.get_by_label("增大").click();
    harness.run();
    harness.run();
    assert_eq!(
        *harness.state(),
        Some(10.0),
        "K2 Inline：点「增大」步到上端点"
    );
    let (up, _) = spin_enabled(&harness);
    assert!(!up, "K2 Inline：步到端点次帧「增大」转禁");

    // Compact 半边
    let mut harness = build_compact(CompactCfg::a(Some(9.0)).ranged(0.0, 10.0, false));
    focus_by_tab(&mut harness);
    popup_button(&harness, "增大").click();
    harness.run();
    harness.run();
    assert_eq!(
        harness.state().value,
        Some(10.0),
        "K2 Compact：点「增大」步到上端点（hover-only 不步进即红，T5 面）"
    );
    let (up, _) = spin_enabled(&harness);
    assert!(!up, "K2 Compact：步到端点次帧「增大」转禁");
}

/// K3：禁用钮不长按——value 10 → 按住「增大」40 帧（释放计入）→ value 仍
/// 10。
///
/// 写入即绿。判别力弱哨兵（t5-r1 M1 勘正——两半原「门控漏失即红」推演
/// 均不成立）：现值域（0..=10 无 wrap）下无单变异可红——门拆而 sense=
/// hover 时按压归属不落到钮（`is_pointer_button_down_on` 恒假、释放沿直
/// 接清锚）、步进不发生；门与 sense 双缺失时步进虽发生，但端点值 10 的
/// 每一步被 `step_value` clamp 吸收、`apply_steps` 的 EPSILON 守卫判无变
/// 更，value 断言照绿（仅未来「端点长按步进会移动值」类变异——如 clamp
/// 误改 wrap——才红）。「禁用钮不长按」行为面由 sense 门 + K2 / K4 /
/// D 组 enabled 标志 / K6 hover 底钉住，行为实现本身无虞。
#[test]
fn compact_k3_disabled_up_hold_no_repeat() {
    // Inline 半边
    let mut harness = build_inline_ranged(Some(10.0), 0.0, 10.0, false);
    let up_center = harness.get_by_label("增大").rect().center();
    harness.hover_at(up_center);
    harness.drag_at(up_center); // press → 按住
    for _ in 0..40 {
        harness.step();
    }
    harness.drop_at(up_center); // release（0.667s < 0.8s click 阈——禁用钮无点击处理）
    harness.run();
    assert_eq!(
        *harness.state(),
        Some(10.0),
        "K3 Inline：按住禁用「增大」40 帧 value 仍 10（弱哨兵——端点 clamp 吸收步进、单变异无红；行为面由 sense 门 + K2 / K4 / D 组 / K6 钉住，见本测试 doc）"
    );

    // Compact 半边
    let mut harness = build_compact(CompactCfg::a(Some(10.0)).ranged(0.0, 10.0, false));
    focus_by_tab(&mut harness);
    let up_center = popup_button(&harness, "增大").rect().center();
    harness.hover_at(up_center);
    harness.drag_at(up_center); // press → 按住
    for _ in 0..40 {
        harness.step();
    }
    harness.drop_at(up_center);
    harness.run();
    assert_eq!(
        harness.state().value,
        Some(10.0),
        "K3 Compact：按住禁用「增大」40 帧 value 仍 10（弱哨兵——端点 clamp 吸收步进、单变异无红；行为面由 sense 门 + K2 / K4 / D 组 / K6 钉住，见本测试 doc）"
    );
}

/// K4：wrap 端点环绕——value 10、wrap true → 点「增大」→ 0。
///
/// 红形态（T4 实测）：Compact 半边红——点击不步进（value 停 10）；Inline
/// 绿（a9_wrap 同源路径）。T5 后转绿。
#[test]
fn compact_k4_wrap_endpoint_cycles() {
    // Inline 半边
    let mut harness = build_inline_ranged(Some(10.0), 0.0, 10.0, true);
    harness.get_by_label("增大").click();
    harness.run();
    harness.run();
    assert_eq!(
        *harness.state(),
        Some(0.0),
        "K4 Inline：wrap 开时点「增大」环绕跳 min"
    );

    // Compact 半边
    let mut harness = build_compact(CompactCfg::a(Some(10.0)).ranged(0.0, 10.0, true));
    focus_by_tab(&mut harness);
    popup_button(&harness, "增大").click();
    harness.run();
    harness.run();
    assert_eq!(
        harness.state().value,
        Some(0.0),
        "K4 Compact：wrap 开时点「增大」环绕跳 min（hover-only 不步进即红，T5 面）"
    );
}

/// K5：键盘不受端点影响——value 10 聚焦 → ArrowUp → 仍 10；ArrowDown → 9
/// （两档聚焦态各跑）。
///
/// 写入即绿（键盘预消费 + `apply_steps` 夹回——现役
/// a9_no_wrap_clamps_at_max 同源；Compact 聚焦态弹层开着键盘照走——10-ui
/// §6 T6）。判别力：键盘步进若误并入端点门控（可用性判键盘）→ ArrowUp 被
/// 吞、ArrowDown 异常 → 红。
#[test]
fn compact_k5_keyboard_ignores_endpoints() {
    // Inline 半边（键盘步进须聚焦）
    let mut harness = build_inline_ranged(Some(10.0), 0.0, 10.0, false);
    focus_settled(&mut harness);
    harness.key_press(egui::Key::ArrowUp);
    harness.run();
    harness.run();
    assert_eq!(
        *harness.state(),
        Some(10.0),
        "K5 Inline：到上端点 ArrowUp 夹回 max（键盘不受端点影响）"
    );
    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    harness.run();
    assert_eq!(*harness.state(), Some(9.0), "K5 Inline：ArrowDown 步进到 9");

    // Compact 半边（弹层开着键盘照走）
    let mut harness = build_compact(CompactCfg::a(Some(10.0)).ranged(0.0, 10.0, false));
    focus_by_tab(&mut harness);
    harness.key_press(egui::Key::ArrowUp);
    harness.run();
    harness.run();
    assert_eq!(
        harness.state().value,
        Some(10.0),
        "K5 Compact：到上端点 ArrowUp 夹回 max"
    );
    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    harness.run();
    assert_eq!(
        harness.state().value,
        Some(9.0),
        "K5 Compact：ArrowDown 步进到 9"
    );
}

/// K6：禁用钮无 hover 底色——value 10 → 悬停「增大」→ 钮内采样点（左缘内
/// 2px、纵向居中）== 底色（Inline：`input_bg` DARK #131416；Compact：
/// `layer_bg` DARK #212223）±1；对照悬停「减小」→ 同位采样 == `hover_bg`
/// DARK #26282C ±1。
///
/// 写入即绿（`paint_spin_button` 的 available 门——底色只在
/// `available ∧ hovered / pressed` 时画；悬停归属沿 egui 非按压期规则
/// 「叠在交互件顶上的非交互件仍被悬停」——弹层钮叠弹层载体顶）。判别力：
/// available 门漏失 → 禁用钮悬停画出 hover 底 → 采样点 == hover_bg → 红。
#[test]
fn compact_k6_disabled_button_no_hover_bg() {
    // Inline 半边：底色 = 框底 input_bg
    let mut harness = build_inline_ranged(Some(10.0), 0.0, 10.0, false);
    let up = harness.get_by_label("增大").rect();
    harness.hover_at(up.center());
    harness.step();
    let img = render_locked(&mut harness);
    assert_pixel_close(
        &img,
        (up.left() + 2.0) as u32,
        up.center().y as u32,
        egui_fluent2::DARK.input_bg,
        "K6 Inline：禁用「增大」无 hover 底色",
    );
    let down = harness.get_by_label("减小").rect();
    harness.hover_at(down.center());
    harness.step();
    let img = render_locked(&mut harness);
    assert_pixel_close(
        &img,
        (down.left() + 2.0) as u32,
        down.center().y as u32,
        egui_fluent2::DARK.hover_bg,
        "K6 Inline：对照可用「减小」hover 底在",
    );

    // Compact 半边：底色 = 弹层面 layer_bg
    let mut harness = build_compact(CompactCfg::a(Some(10.0)).ranged(0.0, 10.0, false));
    focus_by_tab(&mut harness);
    let up = popup_button(&harness, "增大").rect();
    harness.hover_at(up.center());
    harness.step();
    let img = render_locked(&mut harness);
    assert_pixel_close(
        &img,
        (up.left() + 2.0) as u32,
        up.center().y as u32,
        egui_fluent2::DARK.layer_bg,
        "K6 Compact：禁用「增大」无 hover 底色",
    );
    let down = popup_button(&harness, "减小").rect();
    harness.hover_at(down.center());
    harness.step();
    let img = render_locked(&mut harness);
    assert_pixel_close(
        &img,
        (down.left() + 2.0) as u32,
        down.center().y as u32,
        egui_fluent2::DARK.hover_bg,
        "K6 Compact：对照可用「减小」hover 底在",
    );
}

// ---- E 组：弹层交互与色档（载体 A，dark） ----

/// E1：清除钮点击（弹层开）——value Some(5) 聚焦 settled → 点「清除」→
/// run×2 → value None、保焦、弹层钮仍在树且 enabled false、「清除」节点
/// 消失。
///
/// 写入即绿（案 B 手势锁存分流 + 清除置 None + None 态可用性
/// (false,false)——a12 同源；清除钮点击点 (260,88) 在弹层矩形外、丙不误
/// 取）。判别力：清除分流矩形分档错（如误用 Inline 专位 [R−102,R−72]）→
/// 点击点不落在分流矩形内 → value 不清 → 红（A8 已锚矩形几何）。
#[test]
fn compact_e1_clear_button_click_while_popup_open() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)));
    focus_by_tab(&mut harness);
    assert!(
        harness.query_by_label("清除").is_some(),
        "E1 前置：聚焦 + Some 清除钮可见"
    );
    harness.get_by_label("清除").click();
    harness.run();
    harness.run();
    assert_eq!(harness.state().value, None, "E1 点清除 → value = None");
    assert!(
        harness.get_by_role(Role::SpinButton).is_focused(),
        "E1 焦点留在框内"
    );
    assert!(
        harness.query_by_label("清除").is_none(),
        "E1 清除钮消失（None 态 value-based 判定）"
    );
    let (up, down) = spin_enabled(&harness);
    assert!(
        !up && !down,
        "E1 弹层钮仍在树且双禁用（None 态——spin_enabled 内含在树断言）"
    );
}

/// E2：表面拖动弹层不位移——聚焦 settled → 按住 (278,48) 分 5 步拖到
/// (318,88) → 期间与释放后「增大」rect 四边不变（== A3）。
///
/// 写入即绿（弹层载体 `fixed_pos`（`movable=false`）拖不动 + 补强① drag
/// 位吸收按压——探针 S3「弹层未被拖走」同源）。判别力：载体 movable（如
/// 误用 Popup 默认拖动位）→ 拖动位移弹层 → rect 变 → 红；补强①缺失 →
/// 按压穿透下层输入框触发拖选/选区坍缩（C5 同源）→ rect 断言外的行为面
/// 由 C4 / C5 钉。
#[test]
fn compact_e2_surface_drag_does_not_move_popup() {
    let mut harness = build_compact(CompactCfg::a(Some(500.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    let want = rect_of(282.0, 52.0, 318.0, 88.0);
    let from = egui::pos2(278.0, 48.0);
    let to = egui::pos2(318.0, 88.0);
    harness.hover_at(from);
    harness.drag_at(from); // press
    harness.step();
    assert_rect_close(
        popup_button(&harness, "增大").rect(),
        want,
        "E2 按住帧弹层未位移",
    );
    for step in 1..=5 {
        let t = step as f32 / 5.0;
        harness.hover_at(egui::pos2(
            from.x + (to.x - from.x) * t,
            from.y + (to.y - from.y) * t,
        ));
        harness.step();
        assert_rect_close(
            popup_button(&harness, "增大").rect(),
            want,
            "E2 拖动中弹层未位移",
        );
    }
    harness.drop_at(to); // release（位移 45px > click 阈——不计点击，无失焦沿）
    harness.step();
    harness.run();
    harness.run();
    assert_rect_close(
        popup_button(&harness, "增大").rect(),
        want,
        "E2 释放后弹层未位移",
    );
    assert!(
        harness.query_by_label("增大").is_some(),
        "E2 拖动全程弹层不关（无点击 → 无失焦沿）"
    );
}

/// E3：弹层盖住指示符——聚焦 settled → 像素 (281,88)（指示符槽中心）==
/// `layer_bg` ±1；(291,88)（右边距带内 · 钮间 4px 间隙行）== `layer_bg` ±1。
///
/// 写入即绿（弹层 [R−21, R+29] 恰盖住指示符整列——A3 / A5 已锚几何；两钮
/// rest 态透明底、间隙行露弹层面）。判别力：弹层左缘错位（如 offset_x 算
/// 式错）→ (281,88) 露指示符墨迹或框底 → 红。
#[test]
fn compact_e3_popup_covers_indicator() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)));
    focus_by_tab(&mut harness);
    let img = render_locked(&mut harness);
    let layer_bg = egui_fluent2::DARK.layer_bg;
    assert_pixel_close(&img, 281, 88, layer_bg, "E3 指示符槽中心被弹层盖住");
    assert_pixel_close(&img, 291, 88, layer_bg, "E3 右边距带 · 钮间间隙行为弹层面");
}

/// E4：hover 色档——聚焦 settled → 悬停「增大」中心 → 采样 (284,70)（钮
/// 左缘内 2px、纵向居中，避字形）== `hover_bg` DARK #26282C ±1。
///
/// 写入即绿（弹层钮 hover-only 仍报悬停——egui 非按压期「叠在交互件顶上
/// 的非交互件仍被悬停」；`paint_spin_button` available 门放行 + 整格底）。
/// 判别力：available 门漏失或 hover 感知缺失 → 采样点回落 `layer_bg` → 红。
#[test]
fn compact_e4_up_button_hover_bg() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    harness.hover_at(popup_button(&harness, "增大").rect().center());
    harness.step();
    let img = render_locked(&mut harness);
    assert_pixel_close(
        &img,
        284,
        70,
        egui_fluent2::DARK.hover_bg,
        "E4 悬停「增大」hover 底（避字形采样点）",
    );
}

/// E5：pressed 色档——聚焦 settled → 按住「增大」不释放 → 采样 (284,70) ==
/// `pressed_bg` DARK #2C2F33 ±1。
///
/// 红形态（T4 实测）：弹层钮 hover-only 拿不到按压归属——egui
/// `IS_POINTER_BUTTON_DOWN_ON` 只给 click / drag 命中候选（按压被弹层载体
/// 收走），`paint_spin_button` 的 pressed 档不触发；按压期「唯持有者被悬
/// 停」→ hover 底同样缺席，采样点 == `layer_bg` ≠ `pressed_bg`。T5 可用钮
/// 升级 `Sense::CLICK` 后转绿。
#[test]
fn compact_e5_up_button_pressed_bg() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    let up_center = popup_button(&harness, "增大").rect().center();
    harness.hover_at(up_center);
    harness.drag_at(up_center); // press 不释放
    harness.step();
    let img = render_locked(&mut harness);
    assert_pixel_close(
        &img,
        284,
        70,
        egui_fluent2::DARK.pressed_bg,
        "E5 按住「增大」pressed 底（hover-only 无按压归属即红，T5 面）",
    );
}

// ---- F 组：a11y（T1 已写 F1 / F6 / F7——F2-F5 归 T4） ----

/// F2：父节点指回框——两弹层钮节点沿无障碍 parent 链上行**必达框节点**。
///
/// 转写勘正（40 §一 F2 字面「parent_id == 框节点 id」不可直译——egui 0.38
/// 实测树形，节头注）：egui 自动容器层在场，实际链 = 钮 → Frame 内容根
/// （GenericContainer）→ Dialog（弹层内容根）→ 框——「指回框」的语义由
/// `anchor_widget(id)` 的注册链承担（popup.rs:645-647 area
/// accessibility_parent → move 中间节点 → 框）。判别力：拆 `anchor_widget`
/// → Dialog 的父链上行断在树根（move 中间节点无节点、parent_map 无
/// move→框注册）→ 链上永不到框 → 红。
#[test]
fn compact_f2_popup_buttons_anchored_to_frame() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)));
    focus_by_tab(&mut harness);
    let frame_id = harness.get_by_role(Role::SpinButton).accesskit_node().id();
    for label in ["增大", "减小"] {
        let mut chain = Vec::new();
        let mut reaches_frame = false;
        let mut current = popup_button(&harness, label).accesskit_node().parent();
        while let Some(node) = current {
            chain.push(format!("{:?}", node.role()));
            if node.id() == frame_id {
                reaches_frame = true;
                break;
            }
            current = node.parent();
        }
        assert!(
            reaches_frame,
            "F2「{label}」祖先链应指回框节点（anchor_widget 注册链；实测链 {chain:?}）"
        );
    }
}

/// F3：不进 Tab 链（载体 C）——Tab 三按焦点轨迹 == [框 → 下方 TextEdit →
/// 框]（弹层钮从不落焦）；两钮节点无 Focus 动作。
///
/// 写入即绿（弹层载体感知 = `Sense::CLICK | Sense::DRAG` 常量位、不带可聚
/// 焦位——弹层钮亦 hover-only）。判别力：载体或钮误带可聚焦位
/// （`Sense::click()` = CLICK | FOCUSABLE）→ Tab 轨迹中途落到弹层钮 /
/// 载体、节点带 Focus 动作 → 双锚红（㊵ 条带 Tab 链教训 + t2t3 F7 变异同
/// 源——「载体带可聚焦位 → 建无障碍节点」实证）。
#[test]
fn compact_f3_not_in_tab_order() {
    let mut harness = build_compact(CompactCfg::c(Some(5.0), "Tab 去处"));
    for round in 0..3 {
        harness.key_press(egui::Key::Tab);
        harness.run();
        harness.run();
        let frame_focused = harness.get_by_role(Role::SpinButton).is_focused();
        let edit_focused = harness.get_by_role(Role::TextInput).is_focused();
        match round {
            0 => assert!(
                frame_focused && !edit_focused,
                "F3 第 1 按：焦点落框（弹层钮不在 Tab 序——首跳直达框）"
            ),
            1 => {
                assert!(
                    !frame_focused && edit_focused,
                    "F3 第 2 按：焦点落下方 TextEdit（弹层钮插队即红）"
                );
                assert!(
                    harness.query_by_label("增大").is_none(),
                    "F3 焦点离开框 → 弹层关（关随失焦）"
                );
            }
            _ => assert!(
                frame_focused && !edit_focused,
                "F3 第 3 按：焦点回框（两枚可聚焦件循环——弹层钮不在链上）"
            ),
        }
    }
    // 弹层重开态：两钮节点不得带 Focus 动作（读屏不可请求聚焦到弹层钮）
    for label in ["增大", "减小"] {
        assert!(
            !popup_button(&harness, label)
                .accesskit_node()
                .data()
                .supports_action(Action::Focus),
            "F3「{label}」节点不应带 Focus 动作（不进 Tab 链）"
        );
    }
}

/// F4：关即无节点——失焦 run×2 → 两弹层钮节点均 None。
///
/// 写入即绿（`open(has_focus)` 无持态——弹层随焦点开合，关闭当帧
/// `show` 直接返回 None、节点同帧离开无障碍树——10-ui §5 帧序）。判别
/// 力：弹层改持态开启（`open(true)` 恒开）→ 失焦后节点残留 → 红。
#[test]
fn compact_f4_nodes_gone_on_blur() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)));
    focus_by_tab(&mut harness);
    assert!(
        harness.query_by_label("增大").is_some() && harness.query_by_label("减小").is_some(),
        "F4 前置：聚焦后两弹层钮在树"
    );
    blur_compact_at(&mut harness, egui::pos2(60.0, 180.0));
    assert!(
        harness.query_by_label("增大").is_none() && harness.query_by_label("减小").is_none(),
        "F4 失焦即关：两弹层钮节点均离开无障碍树"
    );
}

/// F5：禁用标志——Compact 聚焦：value None → 两钮 enabled false；value 10
/// （range 0..=10，wrap false）→ (false, true)（与 D 组同源，这里钉 Compact
/// 聚焦态）。
///
/// 写入即绿（`WidgetInfo::labeled(Role::Button, 可用性, …)` 的 enabled 实参
/// ——D 组 Compact 半边已绿）。判别力：enabled 实参误传恒 true → None 态
/// / 端点态「增大」enabled true → 红。
#[test]
fn compact_f5_disabled_flags_on_focused_compact() {
    let mut harness = build_compact(CompactCfg::a(None).ranged(0.0, 10.0, false));
    focus_by_tab(&mut harness);
    assert_eq!(
        spin_enabled(&harness),
        (false, false),
        "F5 None 态：两弹层钮 enabled false"
    );
    let mut harness = build_compact(CompactCfg::a(Some(10.0)).ranged(0.0, 10.0, false));
    focus_by_tab(&mut harness);
    assert_eq!(
        spin_enabled(&harness),
        (false, true),
        "F5 到上端点：「增大」禁、「减小」可用"
    );
}

// ---- G 组：禁用与申报面（T1 已写 G1 / G3 / G4——G2 归 T4） ----

/// G2：聚焦途中禁用——聚焦 → type "7" → run → 外部置 disabled → run×2 →
/// `is_focused()` false、无弹层钮、value == 7（失焦沿照走提交）。
///
/// 写入即绿。机理：egui 对 disabled 的持焦控件当帧 `ignore_focus`（context.rs
/// create_widget「Not interested or allowed input」枝——enabled=false 时
/// interested_in_focus 为假）→ `lost_focus()` 两帧窗判据成立 → 现役失焦提
/// 交路径照走 + 弹层随焦点关（10-ui §6 T12 / [FPROBE] L205-208）。判别
/// 力：若实现给失焦提交加「disabled 豁免」→ value 停 5 → 红。
#[test]
fn compact_g2_disabled_mid_focus_commits() {
    let mut harness = build_compact(CompactCfg::a(Some(5.0)).ranged(0.0, 1000.0, false));
    focus_by_tab(&mut harness);
    harness.get_by_role(Role::SpinButton).type_text("7");
    harness.run();
    harness.state_mut().disabled = true;
    harness.run();
    harness.run();
    assert!(
        !harness.get_by_role(Role::SpinButton).is_focused(),
        "G2 聚焦途中禁用 → 失焦"
    );
    assert!(
        harness.query_by_label("增大").is_none(),
        "G2 弹层随焦点关：无弹层钮节点"
    );
    assert_eq!(
        harness.state().value,
        Some(7.0),
        "G2 失焦沿照走提交（缓冲 7 → value）"
    );
}

// ---------------------------------------------------------------------------
// stage5（迭代㊶ T6）：Compact 快照矩阵（40-acceptance §二 S1-S9 = dark 6 +
// light 3）+ Inline 端点禁用锚（S10）——合计 10 张集中生成（T3 顺延静态
// 5 张 S1/S2/S5/S6/S10 + T6 行为 2 张 S3/S4 + light 3 张 S7-S9；50-plan T3
// 条款勘正 / t2t3-r1 §8 裁定⑤）。
//
// 家规四项同 Hidden / Inline 段（RENDER_LOCK 串行 / set_render_cursor(false)
// / 内置字体 allow_missing_glyphs / a11y 名检查按通道先例）；快照 harness
// 不设 step_dt（40 §0）。Compact 载体 = 载体 A 快照版（窗 368×192 +
// add_space(56) + add_enabled_ui——40 §0，独立 builder，不复用断言夹具
// `build_compact`）；S10 = Inline 载体（现役 `build_inline_snap` 形
// 另建 range 版——D 组 `build_inline_ranged` 同法）。
//
// 开合态构造（40 §二）：rest / disabled / open / none-open = 直拍或 Tab 授焦
// run×2（`focus_by_tab`——越过弹层测量帧）；up-hover / up-pressed = 聚焦
// settled 后 hover_at / drag_at（不释放）+ step（E4 / E5 像素断言同驱动）。
//
// 内置字体链下指示符（EC8F）与弹层钮字形（E70E/E70D）均为替换形——判位置
// 与占位不判字形形状；真形只在系统模式本地基线可见（读图 R3/R8）。
// ---------------------------------------------------------------------------

/// Compact 档快照载体（40 §二：载体 A 形——窗 368×192 + `add_space(56)` +
/// `add_enabled_ui`；快照家规 `snapshot_opts` + `context_setup` +
/// `allow_missing_glyphs`，不设 step_dt）。
fn build_compact_snap(
    theme: egui::Theme,
    value: Option<f64>,
    disabled: bool,
) -> egui_kittest::Harness<'static, Option<f64>> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(368.0, 192.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, value: &mut Option<f64>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_space(56.0);
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::NumberBox::new()
                            .spin_button_placement(NumberBoxSpinButtonPlacement::Compact)
                            .show(ui, value, HINT);
                    });
                });
            },
            value,
        )
}

/// Inline 端点禁用快照载体（40 §二 S10——现役 `build_inline_snap` 形另建、
/// range/wrap 可传，现役 helper 零触碰）。
fn build_inline_snap_ranged(
    theme: egui::Theme,
    state: Option<f64>,
    min: f64,
    max: f64,
    wrap: bool,
) -> egui_kittest::Harness<'static, Option<f64>> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(320.0, 96.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, value: &mut Option<f64>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::NumberBox::new()
                        .range(min..=max)
                        .wrap(wrap)
                        .spin_button_placement(NumberBoxSpinButtonPlacement::Inline)
                        .show(ui, value, HINT);
                });
            },
            state,
        )
}

/// Compact 快照直拍（家规：渲染全程持 RENDER_LOCK；合成光标关停——Hidden
/// 段 `snap` 同款，泛型化独立命名，现役 helper 零触碰）。
fn snap_compact<S>(mut harness: egui_kittest::Harness<'static, S>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

/// S1：rest——value Some(42) 未聚焦直拍（指示符位置 / 文字不压指示符 /
/// 无弹层）。
#[test]
fn snapshot_compact_dark_rest() {
    snap_compact(
        build_compact_snap(egui::Theme::Dark, Some(42.0), false),
        "number-box-compact-dark-rest",
    );
}

/// S2：open——Tab 授焦 + run×2（越过测量帧）直拍（弹层 50×90 落位 / 双钮
/// rest / 全选高亮 + 下划线 / 清除钮贴弹层左缘）。
#[test]
fn snapshot_compact_dark_open() {
    let mut harness = build_compact_snap(egui::Theme::Dark, Some(42.0), false);
    focus_by_tab(&mut harness);
    snap_compact(harness, "number-box-compact-dark-open");
}

/// S3：up-hover——S2 后悬停上钮中心 + step（钮 hover 底整格——E4 同驱动）。
#[test]
fn snapshot_compact_dark_up_hover() {
    let mut harness = build_compact_snap(egui::Theme::Dark, Some(42.0), false);
    focus_by_tab(&mut harness);
    let center = popup_button(&harness, "增大").rect().center();
    harness.hover_at(center);
    harness.step();
    snap_compact(harness, "number-box-compact-dark-up-hover");
}

/// S4：up-pressed——S2 后悬停 + 按住上钮不释放 + step（钮 pressed 底 +
/// 前景弱化——E5 同驱动；button 家族 pressed 档同规程）。
#[test]
fn snapshot_compact_dark_up_pressed() {
    let mut harness = build_compact_snap(egui::Theme::Dark, Some(42.0), false);
    focus_by_tab(&mut harness);
    let center = popup_button(&harness, "增大").rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // press 不释放
    harness.step();
    snap_compact(harness, "number-box-compact-dark-up-pressed");
}

/// S5：none-open——value None + Tab 授焦 + run×2（弹层开着但双钮灰——
/// None 态可用性 (false, false)，D5 同源）。
#[test]
fn snapshot_compact_dark_none_open() {
    let mut harness = build_compact_snap(egui::Theme::Dark, None, false);
    focus_by_tab(&mut harness);
    snap_compact(harness, "number-box-compact-dark-none-open");
}

/// S6：disabled——value Some(42) + `add_enabled_ui(false)` 未聚焦直拍
/// （指示符随框架体弱化 / 无弹层——G1 同载体）。
#[test]
fn snapshot_compact_dark_disabled() {
    snap_compact(
        build_compact_snap(egui::Theme::Dark, Some(42.0), true),
        "number-box-compact-dark-disabled",
    );
}

// ---- light 3 态 ----

/// S7：light rest——S1 构造 light（light 指示符 / 让位）。
#[test]
fn snapshot_compact_light_rest() {
    snap_compact(
        build_compact_snap(egui::Theme::Light, Some(42.0), false),
        "number-box-compact-light-rest",
    );
}

/// S8：light open——S2 构造 light（light 弹层表面 layer_bg #FAFBFC 对白
/// 面板 + 1px 边框承担层级）。
#[test]
fn snapshot_compact_light_open() {
    let mut harness = build_compact_snap(egui::Theme::Light, Some(42.0), false);
    focus_by_tab(&mut harness);
    snap_compact(harness, "number-box-compact-light-open");
}

/// S9：light up-hover——S3 构造 light（light 钮 hover 底）。
#[test]
fn snapshot_compact_light_up_hover() {
    let mut harness = build_compact_snap(egui::Theme::Light, Some(42.0), false);
    focus_by_tab(&mut harness);
    let center = popup_button(&harness, "增大").rect().center();
    harness.hover_at(center);
    harness.step();
    snap_compact(harness, "number-box-compact-light-up-hover");
}

/// S10：Inline 端点禁用——Inline、range 0..=10、value Some(10)、wrap false，
/// 未聚焦直拍（内联档端点禁用：上钮弱化、下钮如常——D1 / K6 同载体）。
#[test]
fn snapshot_inline_dark_up_disabled() {
    snap_compact(
        build_inline_snap_ranged(egui::Theme::Dark, Some(10.0), 0.0, 10.0, false),
        "number-box-inline-dark-up-disabled",
    );
}

// ---------------------------------------------------------------------------
// stage6（迭代㊶ T7）：light 断言复跑（50-plan §4 T7 条款——阶段三收口域）
// + t6-r1 随件 M1 批补快照 1 张。本节新增函数放文件尾（㊴ pips T7 同法）；
// 中段的改动只有下面「夹具参数化」三项（改前副本 before-t7/ 与差量档
// t7-test-diff.log 可逐块对账），其后各行号相应下移。
//
// **0 新断言行申报**（40 §五分工表第 1 层无 T7 行——断言仍 52 条；50-plan §0
// 阶段三「0 新断言——light 是复跑非新面」）：本节 7 条 light 复跑函数是 A5 /
// D1-D6 七条现役条目的 **light 面执行**——判据、采样点、值域、档位表、驱动
// 序列逐字同 dark 面，唯一差异 = 夹具主题换装 + 期望色槽 DARK → LIGHT
// （㊵ scroll `c1_light` / `e2_light`、㊴ pips `i5_light`「复跑非新功能」同
// 语义）。条款面 = 50-plan §4 T7「light 断言复跑（A5 四角点采样对
// `LIGHT.layer_bg` #FAFBFC、D 组 light 载体）」；light 快照 3 张（S7-S9）已随
// T6 生成，本阶段无快照面义务（M1 批补张除外）。
//
// 夹具参数化（「只参数化载体」——现役断言函数体零触碰，判据零触碰）：
// - `CompactCfg.theme` 字段（`CompactCfg::a` 缺省 `Theme::Dark`——T1~T6 全部
//   调用面零波及）+ `with_theme` 换装入口；`build_compact` 的 `.with_theme`
//   改读 `cfg.theme`；
// - `build_inline_ranged` 改为薄封装 → `build_inline_ranged_themed(
//   egui::Theme::Dark, …)`（egui_kittest 0.38 `builder.rs:43` 缺省主题即
//   Dark——K1-K6 / D 组 dark 面行为逐帧不变）；
// - `endpoint_enabled`（dark 面读数）函数体零触碰——light 面另立逐臂同构的
//   `endpoint_enabled_light`（D6 的 Inline 半边 dark 面保留现役 `build_inline`
//   形态，不并入参数化）。
//
// 判别力（如实申报）：
// - A5 light 有 light 面专属红形态——light 主题下弹层底槽取错色（读成 dark
//   `layer_bg` #212223 / 落到 `panel_bg` #FFFFFF / 骑到描边带）→ 四角采样与
//   `LIGHT.layer_bg` 逐通道差超出 ±1 → 红；dark 面同变异照绿。**变异实测**
//   （T7 期，隔离副本单行变异「Compact 弹层 Frame 取色写死 dark palette」，
//   档 t7-mut-probe-*.log）：对照 A5 dark / light 均 ok → 变异态 A5 light 红
//   〔像素 (278,48) 实测 (33,34,36)，预期 250 ±1〕、A5 dark 仍 ok；
// - D 组 light 的判别力分两面（措辞订正，T8 期——t7-r1 M2：原「无仅 light 红
//   变异」的绝对表述被评审隔离副本变异实测证伪）：**可用性判定面无仅 light
//   红变异**——enabled 标志出自 `spin_button_availability` 纯函数、与主题
//   无关（上述变异态下 D 组 dark + light 12 条全 ok，实测同此）；
//   **载体链路面有**——t7-r1 §3.2 两类变异实测（dark 面全绿、仅 light 红）：
//   ① 弹层只在 dark 主题开（`.open(popup_open && theme == Dark)`）→
//   D1-D6 light 6 条全败（「弹层钮『增大』不在树」）；② 弹层钮 enabled
//   标志接线按主题取值（再 `&& p.layer_bg == DARK.layer_bg`）→ D1 / D2 /
//   D3 / D4 / D6 light 5 条败（D5 light 期望双禁、变异后亦双禁，判不出）。
//   即 D 组 light 与 A5 light 一起，是断言层发现「Compact 弹层在 light
//   主题下不开 / 标志不随主题正确上报」的防线（light 下 Tab 授焦 → 弹层
//   开 → 节点在树 → 标志可读，Inline 未聚焦可读）；端点禁用行为面的真实
//   判别力仍在 dark 面 D / K 组（各条 dark doc）。
//
// 字体纪律（t6-r1 M6）：本节复跑一律在兜底模式跑（不设
// `FLUENT2_SNAPSHOT_FONTS`）——像素期望值与入库基线同字体源。
// ---------------------------------------------------------------------------

/// Compact 端点禁用快照载体（t6-r1 M1 主控批补张的载体——S10 的 Compact
/// 镜像：`build_compact_snap` 形另建、range / wrap 可传，T6 快照 builder 与
/// `build_inline_snap_ranged` 均零触碰）。与 `build_compact_snap` 逐行同构，
/// 差异 = 参数表（`disabled: bool` 换成 `min` / `max` / `wrap`）、
/// `.range(min..=max)` / `.wrap(wrap)` 两项、`add_enabled_ui(true)`（原
/// `!disabled`）；S10 的 `build_inline_snap_ranged` 对 `build_inline_snap`
/// 同法。
fn build_compact_snap_ranged(
    theme: egui::Theme,
    value: Option<f64>,
    min: f64,
    max: f64,
    wrap: bool,
) -> egui_kittest::Harness<'static, Option<f64>> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(368.0, 192.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, value: &mut Option<f64>| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_space(56.0);
                    ui.add_enabled_ui(true, |ui| {
                        egui_fluent2::NumberBox::new()
                            .range(min..=max)
                            .wrap(wrap)
                            .spin_button_placement(NumberBoxSpinButtonPlacement::Compact)
                            .show(ui, value, HINT);
                    });
                });
            },
            value,
        )
}

/// Compact 端点禁用开态（t6-r1 M1 主控批补——40 §二「10 张」定稿外的只增
/// 张，40 §二不改、50-plan T7 条款留痕）：dark、range 0..=10、value Some(10)、
/// wrap false，Tab 授焦 + run×2（弹层开）直拍——上钮弱化（`text_muted`、
/// 透明底、`enabled = false`）、下钮如常，两钮对比可辨。
///
/// 构造 = S10 的值域与主题（Inline 端点禁用锚）；驱动差异 = S10 未聚焦直拍，
/// Compact 的端点禁用面只在弹层开态可见，故取 S2 的聚焦驱动（Compact 须
/// 聚焦才有弹层钮）。覆盖面缺口来源：S5 是空值态双钮同灰，聚焦后「上钮灰、
/// 下钮亮」的对比此前只有 S10 经共用 `paint_spin_button` 的间接锚与 K6 的
/// 底色锚，无直接视觉锚。读图归属：overall 读图走查单补判本图（R7 的
/// Compact 半边——40 R 清单结构不改）。
#[test]
fn snapshot_compact_dark_up_disabled() {
    let mut harness = build_compact_snap_ranged(egui::Theme::Dark, Some(10.0), 0.0, 10.0, false);
    focus_by_tab(&mut harness);
    // 防空转假绿：直拍前钉住「弹层开 + 上钮禁用 / 下钮可用」（D1 的 Compact
    // 半边同值，非新判据）——聚焦若失败会静默重生一张弹层没开的基线
    assert_eq!(
        spin_enabled(&harness),
        (false, true),
        "M1 前置：弹层开且「增大」禁用、「减小」可用"
    );
    snap_compact(harness, "number-box-compact-dark-up-disabled");
}

// ---- A5 light 载体复跑 ----

/// A5 light 载体复跑（50-plan §4 T7 条款「A5 四角点采样对 `LIGHT.layer_bg`
/// #FAFBFC」；0 新断言行，见 T7 节头申报）：与 dark 面同四角点、同 ±1 精确
/// 等值、同驱动（Tab 授焦 + run×2），期望色槽 DARK → LIGHT（50-plan §3 色值锚
/// LIGHT layer_bg #FAFBFC == palette.rs LIGHT `layer_bg`）；仅夹具主题换装。
///
/// 判别力见节头申报——light 主题下弹层底槽取错色即红、dark 面照绿（T7 期
/// 变异实测，档 t7-mut-probe-mut.log）。
#[test]
fn compact_a5_light_popup_surface_corner_samples() {
    let mut harness = build_compact(CompactCfg::a(Some(42.0)).with_theme(egui::Theme::Light));
    focus_by_tab(&mut harness);
    let img = render_locked(&mut harness);
    let layer_bg = egui_fluent2::LIGHT.layer_bg;
    // 弹层 (275,45)-(325,135) 四角内缩 3px（内边距带；右列按像素索引取 321）
    for (x, y) in [(278, 48), (321, 48), (278, 131), (321, 131)] {
        assert_pixel_close(&img, x, y, layer_bg, "A5 light 弹层表面角采样");
    }
}

// ---- D 组 light 载体复跑（Inline + Compact 两档各跑；range 0..=10） ----

/// D 组两档读数——light 载体（50-plan §4 T7 条款「D 组 light 载体」）。与
/// dark 面 `endpoint_enabled` 逐臂同构、仅夹具换装；dark 面函数体零触碰
/// （D6 的 Inline 半边保留现役 `build_inline` 形态，不并入参数化）。
/// `ranged = false` 的 Inline 半边取默认范围（±f64::MAX、wrap false——
/// `NumberBox` 的 `Default` 同值）。Inline 未聚焦即可读；Compact 须聚焦才有
/// 弹层钮节点（聚焦本身不改可用性）。
fn endpoint_enabled_light(
    placement: NumberBoxSpinButtonPlacement,
    value: Option<f64>,
    wrap: bool,
    ranged: bool,
) -> (bool, bool) {
    let theme = egui::Theme::Light;
    match placement {
        NumberBoxSpinButtonPlacement::Inline => {
            let (min, max) = if ranged {
                (0.0, 10.0)
            } else {
                (f64::MIN, f64::MAX)
            };
            let harness = build_inline_ranged_themed(theme, value, min, max, wrap);
            spin_enabled(&harness)
        }
        NumberBoxSpinButtonPlacement::Compact => {
            let mut cfg = CompactCfg::a(value).with_theme(theme);
            if ranged {
                cfg = cfg.ranged(0.0, 10.0, wrap);
            }
            let mut harness = build_compact(cfg);
            focus_by_tab(&mut harness);
            spin_enabled(&harness)
        }
        NumberBoxSpinButtonPlacement::Hidden => {
            panic!("D 组只跑 Inline / Compact 两档")
        }
    }
}

/// D1 light 载体复跑（0 新断言行，见 T7 节头申报）：value 10、wrap false →
/// (「增大」enabled, 「减小」enabled) == (false, true)——判据 / 值域 / 档位表
/// 同 dark 面，仅夹具主题换装。
#[test]
fn compact_d1_light_value_at_max_disables_up() {
    for placement in ENDPOINT_PLACEMENTS {
        let (up, down) = endpoint_enabled_light(placement, Some(10.0), false, true);
        assert!(!up, "D1 light {placement:?}：到上端点「增大」应禁用");
        assert!(down, "D1 light {placement:?}：到上端点「减小」应可用");
    }
}

/// D2 light 载体复跑（0 新断言行，见 T7 节头申报）：value 0、wrap false →
/// (true, false)。
#[test]
fn compact_d2_light_value_at_min_disables_down() {
    for placement in ENDPOINT_PLACEMENTS {
        let (up, down) = endpoint_enabled_light(placement, Some(0.0), false, true);
        assert!(up, "D2 light {placement:?}：到下端点「增大」应可用");
        assert!(!down, "D2 light {placement:?}：到下端点「减小」应禁用");
    }
}

/// D3 light 载体复跑（0 新断言行，见 T7 节头申报）：value 5 → (true, true)。
#[test]
fn compact_d3_light_mid_value_both_enabled() {
    for placement in ENDPOINT_PLACEMENTS {
        let (up, down) = endpoint_enabled_light(placement, Some(5.0), false, true);
        assert!(up && down, "D3 light {placement:?}：区间内两钮均可用");
    }
}

/// D4 light 载体复跑（0 新断言行，见 T7 节头申报）：value 10、wrap true →
/// (true, true)。
#[test]
fn compact_d4_light_wrap_keeps_both_enabled_at_endpoint() {
    for placement in ENDPOINT_PLACEMENTS {
        let (up, down) = endpoint_enabled_light(placement, Some(10.0), true, true);
        assert!(
            up && down,
            "D4 light {placement:?}：wrap 开时端点两钮均可用"
        );
    }
}

/// D5 light 载体复跑（0 新断言行，见 T7 节头申报）：value None →
/// (false, false)。
#[test]
fn compact_d5_light_none_disables_both() {
    for placement in ENDPOINT_PLACEMENTS {
        let (up, down) = endpoint_enabled_light(placement, None, false, true);
        assert!(!up && !down, "D5 light {placement:?}：None 态两钮均禁用");
    }
}

/// D6 light 载体复跑（0 新断言行，见 T7 节头申报）：默认范围、value 42 →
/// (true, true)。
#[test]
fn compact_d6_light_default_range_both_enabled() {
    for placement in ENDPOINT_PLACEMENTS {
        let (up, down) = endpoint_enabled_light(placement, Some(42.0), false, false);
        assert!(up && down, "D6 light {placement:?}：默认范围两钮均可用");
    }
}
