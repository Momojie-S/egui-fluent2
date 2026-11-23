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
//! with_context_setup / 钉死主题）；断言测试不渲染，不走 RENDER_LOCK。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——快照渲染经此锁全局串行；断言测试不渲染、
/// 不受影响。cargo 对不同 test 二进制本就顺序执行，锁只需管住本文件内并发。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

const HINT: &str = "占位文本";

/// 默认 helper：快捷函数 + 默认 range/步长。
fn build(state: Option<f64>) -> egui_kittest::Harness<'static, Option<f64>> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 96.0))
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            // egui 0.37 无 Context::style_mut，双主题同改走 all_styles_mut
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
            // egui 0.37 无 Context::style_mut，双主题同改走 all_styles_mut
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
