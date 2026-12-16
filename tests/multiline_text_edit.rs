//! multiline_text_edit 行为断言 + 快照矩阵（迭代规格
//! .temp/changes/2026-11-18-multiline-text-edit/）。
//!
//! 断言 #1-#13（40-acceptance 逐条转写）+ 快照 11 张（dark 7 + light 4，
//! 10-ui 快照矩阵）。查询通道：`Role::MultilineTextInput`（egui multiline
//! 内建——单行版 TextInput 通道查不到，10-ui a11y 节口径）；hint 断言走
//! placeholder 通道（TextEdit 节点无 label 通道——迭代⑨ r1-C1 口径）。
//!
//! 框 rect 载体（核实项 3 结构探针结论）：返回 Response 的 rect = 可见框
//! 外沿（视口 + 2px 边框）；内层 TextEdit 自然高经 a11y 节点 rect 通道。
//! 两通道均经测试闭包 Cell 捕获 / a11y 查询取样。
//!
//! 确定性来源与 text_edit.rs 相同（内置字体 / allow_missing_glyphs /
//! install_styles / 钉死主题与光标闪烁）；高度动画 100ms：run() 跑到收敛
//! （knob 同型）；**像素断言测试全程持 RENDER_LOCK**（wgpu 并发家族病——
//! content_dialog 迭代 M-4 批教训）。
mod common;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备并行创建触发驱动级崩溃（STATUS_ACCESS_VIOLATION 家族病
/// ——RDP 会话对并发 GPU 实例敏感）——渲染（快照 + 像素断言 `render()`）
/// 经此锁全局串行；纯逻辑断言测试不受影响。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 钉死 helper 状态袋（多行文本内容，调用方持——20-api 口径）
#[derive(Default)]
struct MlState {
    text: String,
}

/// 框高采样 Cell（测试闭包 → 断言主体传递——闭包 Fn 不可变捕获，Rc<Cell>
/// 家族先例）
type BoxH = Rc<Cell<f32>>;

/// 多行 harness 构造（hint / max_height / disabled 参数化——断言矩阵共
/// 用）。返回 (harness, 框高采样 Cell)。
fn harness_ml(
    text: String,
    hint: &'static str,
    max_height: Option<f32>,
    disabled: bool,
    width: f32,
) -> (egui_kittest::Harness<'static, MlState>, BoxH) {
    let box_h: BoxH = Rc::new(Cell::new(0.0));
    let cell = box_h.clone();
    let hint_text: egui::WidgetText = hint.into();
    let harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        // 步长 1/60s（kittest 默认 0.25s 一步越过高动画全程——100ms 动画
        // 插值采样需亚 100ms 步长，#6/#6b 取中间帧依赖此值）
        .with_step_dt(1.0 / 60.0)
        // 步长变小后 max_steps 默认仍按 0.25s 档折算（4 步 = 66ms < 100ms 动画全程）——放宽到 16 步覆盖动画收敛
        .with_max_steps(16)
        .with_size(egui::vec2(width, 300.0))
        .with_theme(egui::Theme::Dark)
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, state: &mut MlState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let mut resp = None;
                    ui.add_enabled_ui(!disabled, |ui| {
                        resp = Some(egui_fluent2::multiline_text_edit(
                            ui,
                            &mut state.text,
                            hint_text.clone(),
                            max_height,
                        ));
                    });
                    cell.set(resp.expect("disabled 分支必赋值").rect.height());
                });
            },
            MlState { text },
        );
    (harness, box_h)
}

/// 快照构造 helper（初始态参数化 + max_height + disabled——11 张名册载体）
fn build_snap(
    theme: egui::Theme,
    text: String,
    hint: &'static str,
    max_height: Option<f32>,
    disabled: bool,
) -> egui_kittest::Harness<'static, MlState> {
    let hint_text: egui::WidgetText = hint.into();
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(320.0, 300.0))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, state: &mut MlState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        egui_fluent2::multiline_text_edit(
                            ui,
                            &mut state.text,
                            hint_text.clone(),
                            max_height,
                        );
                    });
                });
            },
            MlState { text },
        )
}

fn snap(mut harness: egui_kittest::Harness<'static, MlState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    // kittest 默认往帧面合成白色软指针（combo_box 家规——指针入场的态必关）
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

// ---------------------------------------------------------------------------
// #1 基础视觉同单行（rest 空框：地板高 + input_bg 底 + 1px 边框）
// ---------------------------------------------------------------------------

/// 探针实测地板高（核实项 1 结论值——desired_rows(2) 自然高 32.25 + Fluent
/// 框 1px 边框 ×2，kittest 内置字体下实现期实测 = 34.25）
const FLOOR_H: f32 = 34.25;

#[test]
fn rest_box_floor_and_visual_language() {
    // 专项 inline harness：box rect 直采（像素取证锚框外沿——a11y node
    // rect 是内容区，顶缘采样会落到 TextEdit margin 侧非框边框）
    let box_rect: Rc<Cell<egui::Rect>> = Rc::new(Cell::new(egui::Rect::NOTHING));
    let cell = box_rect.clone();
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_step_dt(1.0 / 60.0)
        // 步长变小后 max_steps 默认仍按 0.25s 档折算（4 步 = 66ms < 100ms 动画全程）——放宽到 16 步覆盖动画收敛
        .with_max_steps(16)
        .with_size(egui::vec2(320.0, 300.0))
        .with_theme(egui::Theme::Dark)
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, state: &mut MlState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp =
                        egui_fluent2::multiline_text_edit(ui, &mut state.text, "占位文本", None);
                    cell.set(resp.rect);
                });
            },
            MlState::default(),
        );
    harness.run();
    assert_eq!(
        box_rect.get().height(),
        FLOOR_H,
        "rest 空框高 == desired_rows(2) 地板（核实项 1 结论值）"
    );
    // 像素取证：input_bg 底 + 1px border_default 边（对照单行 rest 同语言；
    // 指针未入场——软指针零渲染，锁与 set_render_cursor 均为家族规程冗余面）
    harness.set_render_cursor(false);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let box_r = box_rect.get();
    let cx = box_r.center().x as u32;
    let bg = img.get_pixel(cx, box_r.center().y as u32);
    assert_eq!(
        [bg.0[0], bg.0[1], bg.0[2]],
        [
            egui_fluent2::DARK.input_bg.r(),
            egui_fluent2::DARK.input_bg.g(),
            egui_fluent2::DARK.input_bg.b()
        ],
        "rest 框内底色 == input_bg"
    );
    let border = img.get_pixel(cx, box_r.top() as u32);
    assert_eq!(
        [border.0[0], border.0[1], border.0[2]],
        [
            egui_fluent2::DARK.border_default.r(),
            egui_fluent2::DARK.border_default.g(),
            egui_fluent2::DARK.border_default.b()
        ],
        "框顶缘 1px == border_default"
    );
}

// ---------------------------------------------------------------------------
// #2 Enter 换行不丢焦（单行版同场景丢焦——差异点断言）
// ---------------------------------------------------------------------------

#[test]
fn enter_inserts_newline_and_keeps_focus() {
    let (mut harness, _box_h) = harness_ml(String::new(), "", None, false, 320.0);
    harness.run();
    harness.get_by_role(Role::MultilineTextInput).click();
    harness.run();
    harness.event(egui::Event::Text("abc".into()));
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(
        harness.state().text.contains('\n'),
        "Enter 插入换行（text 含 \\n）"
    );
    assert!(
        harness.get_by_role(Role::MultilineTextInput).is_focused(),
        "Enter 后焦点仍在框内（单行版同场景丢焦——差异点）"
    );
}

// ---------------------------------------------------------------------------
// #3 高度自适应（None 态：5 行 settle 后框高 > 地板）
// ---------------------------------------------------------------------------

#[test]
fn none_state_grows_with_content() {
    let (mut harness, box_h) = harness_ml(String::new(), "", None, false, 320.0);
    harness.run();
    let floor = box_h.get();
    harness.state_mut().text = "l1\nl2\nl3\nl4\nl5".to_string();
    harness.run();
    assert!(
        box_h.get() > floor,
        "5 行内容后框高 {:.1} > 空框地板 {floor:.1}（高度自适应——anim 稳定收敛）",
        box_h.get()
    );
}

// ---------------------------------------------------------------------------
// #4 max_height 封顶（框高 == h 恒定 + 内层自然高 > 框高——滚动能力载体）
// ---------------------------------------------------------------------------

#[test]
fn max_height_clamps_and_content_overflows() {
    let (mut harness, box_h) = harness_ml(
        "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8".to_string(),
        "",
        Some(60.0),
        false,
        320.0,
    );
    harness.run();
    let h1 = box_h.get();
    harness.run();
    let h2 = box_h.get();
    assert_eq!(h1, 60.0, "封顶态框高 == max_height 60（含边框口径，恒定）");
    assert_eq!(h2, h1, "封顶态无动画面（逐帧恒定）");
    let inner = harness
        .get_by_role(Role::MultilineTextInput)
        .rect()
        .height();
    assert!(
        inner > h1,
        "内层 TextEdit 自然高 {inner:.1} > 框高 {h1:.1}（内容被视口裁——滚动能力载体）"
    );
}

// ---------------------------------------------------------------------------
// #5 None 态自然长高差分（6 行 − 3 行 ≥ 2 行行高）
// ---------------------------------------------------------------------------

#[test]
fn none_state_height_tracks_content_delta() {
    let (mut h6, box6) = harness_ml("l1\nl2\nl3\nl4\nl5\nl6".to_string(), "", None, false, 320.0);
    h6.run();
    let (mut h3, box3) = harness_ml("l1\nl2\nl3".to_string(), "", None, false, 320.0);
    h3.run();
    assert!(
        box6.get() - box3.get() >= 30.0,
        "6 行框高 {:.1} − 3 行框高 {:.1} ≥ 2 行行高 30（内容增量驱动显示高）",
        box6.get(),
        box3.get()
    );
}

// ---------------------------------------------------------------------------
// #6 高度动画（有焦点增高向逐帧插值 + 无焦点布局性变化即变——门槛③）
// ---------------------------------------------------------------------------

#[test]
fn height_anim_focused_grows_interpolated() {
    let (mut harness, box_h) = harness_ml(String::new(), "", None, false, 320.0);
    harness.run();
    harness.get_by_role(Role::MultilineTextInput).click();
    harness.run();
    let before = box_h.get();
    // 焦点保持下内容增高（state 外部注入 = 布局性变化 + 焦点在——动画期）。
    // 帧序（锚回写在帧末）：step 1 = 锚帧（显示高仍地板，帧末锚定
    // from=地板）；step 2 = 首个插值帧（进度 = 步长/100ms）
    harness.state_mut().text = "l1\nl2\nl3\nl4\nl5".to_string();
    harness.step();
    harness.step();
    let mid = box_h.get();
    harness.run();
    let after = box_h.get();
    assert!(
        mid > before,
        "插值首帧 {mid:.1} 已开始增长（>{before:.1}——anim_height 插值中）"
    );
    assert!(
        mid < after,
        "插值首帧 {mid:.1} 未达内容自然高 {after:.1}（ScrollArea max_height 侧载体）"
    );
    assert!(
        after - mid > 1.0 && after >= mid,
        "settle 后框高 == 内容自然高（收敛，{after:.1} − {mid:.1} > 1）"
    );
}

#[test]
fn height_layout_change_unfocused_is_instant() {
    let (mut harness, box_h) = harness_ml(String::new(), "", None, false, 320.0);
    harness.run();
    let before = box_h.get();
    // 门槛③帧序（锚回写在帧末）：step 1 = 锚帧（显示高仍地板）；step 2 =
    // 直落帧（显示高 == 内容自然高，无插值中间帧——10-ui 核实项 2 结论
    // 「帧间直跳」同型）。有动画（bug）则 step 2 呈中间值 ≠ settle 值
    harness.state_mut().text = "l1\nl2\nl3\nl4\nl5".to_string();
    harness.step();
    harness.step();
    let after_step = box_h.get();
    harness.run();
    let after_run = box_h.get();
    assert!(
        after_step == after_run,
        "无焦点布局性变化即变（{after_step:.1} == {after_run:.1}——直落无插值，门槛③直译）"
    );
    assert!(
        after_step > before,
        "增高向生效（{after_step:.1} > {before:.1}）"
    );
}

// ---------------------------------------------------------------------------
// #7 动画门槛②（<1px 高度变化不动画——同行键入高度不变）
// ---------------------------------------------------------------------------

#[test]
fn same_line_typing_no_height_change() {
    let (mut harness, box_h) = harness_ml(String::new(), "", None, false, 320.0);
    harness.run();
    harness.get_by_role(Role::MultilineTextInput).click();
    harness.run();
    let h1 = box_h.get();
    harness.event(egui::Event::Text("x".into()));
    harness.step();
    harness.event(egui::Event::Text("y".into()));
    harness.run();
    let h2 = box_h.get();
    assert_eq!(h1, h2, "同行键入高度不变（<1px 门槛——无动画期断言）");
}

// ---------------------------------------------------------------------------
// #8 disabled（键入不响应 + text_muted 档像素）
// ---------------------------------------------------------------------------

#[test]
fn disabled_inert_and_muted() {
    let (mut harness, _box_h) = harness_ml("预设文本".to_string(), "占位文本", None, true, 320.0);
    harness.run();
    harness.get_by_role(Role::MultilineTextInput).click();
    harness.run();
    harness.event(egui::Event::Text("xyz".into()));
    harness.run();
    assert_eq!(harness.state().text, "预设文本", "disabled 键入不响应");
    // 像素取证：文本呈 text_muted 档。实况（探针申报）：egui `Ui::disable`
    // 对 painter 叠加 disabled_alpha(0.5，style.rs 保持默认) 半透明——
    // 精确 text_muted RGB 不可达，实测呈 (muted+input_bg)/2 混合当量。
    // 断言目标 = 混合当量 ±8（抗锯齿容差）；同行无亮墨（text_primary 族
    // 半透明下限 132 > muted 族上限 69，间隙干净无歧义）。指针点击入场
    // ——kittest 白色软指针必须关（combo_box 家规）
    harness.set_render_cursor(false);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let rect = harness.get_by_role(Role::MultilineTextInput).rect();
    let muted_core = [
        (egui_fluent2::DARK.text_muted.r() + egui_fluent2::DARK.input_bg.r()) / 2,
        (egui_fluent2::DARK.text_muted.g() + egui_fluent2::DARK.input_bg.g()) / 2,
        (egui_fluent2::DARK.text_muted.b() + egui_fluent2::DARK.input_bg.b()) / 2,
    ];
    let mut has_muted_ink = false;
    let mut has_bright_ink = false;
    for y in rect.top() as u32..rect.bottom() as u32 {
        for x in rect.left() as u32..rect.right() as u32 {
            let px = img.get_pixel(x, y);
            let near = |a: u8, b: u8| (i32::from(a) - i32::from(b)).abs() <= 8;
            if near(px.0[0], muted_core[0])
                && near(px.0[1], muted_core[1])
                && near(px.0[2], muted_core[2])
            {
                has_muted_ink = true;
            }
            if px.0[0] >= 100 && px.0[1] >= 100 && px.0[2] >= 100 {
                has_bright_ink = true;
            }
        }
    }
    assert!(
        has_muted_ink,
        "disabled 文本 text_muted 半透明档在档（混合当量 {muted_core:?}）"
    );
    assert!(
        !has_bright_ink,
        "disabled 文本无 text_primary 族亮墨（阈值 100）"
    );
}

// ---------------------------------------------------------------------------
// #9 hint（placeholder 通道在档 + 键入后消失）
// ---------------------------------------------------------------------------

#[test]
fn hint_via_placeholder_channel() {
    let (mut harness, _box_h) = harness_ml(String::new(), "占位文本", None, false, 320.0);
    harness.run();
    let node = harness.get_by_role(Role::MultilineTextInput);
    assert_eq!(
        node.accesskit_node().placeholder().map(|p| p.to_string()),
        Some("占位文本".to_string()),
        "空框 hint 经 placeholder 通道在档（label 通道不存在）"
    );
    harness.get_by_role(Role::MultilineTextInput).click();
    harness.run();
    harness.event(egui::Event::Text("x".into()));
    harness.run();
    let node = harness.get_by_role(Role::MultilineTextInput);
    assert!(
        node.accesskit_node().placeholder().is_none(),
        "键入后 hint 消失（placeholder 通道清空）"
    );
}

// ---------------------------------------------------------------------------
// #10 a11y role（MultilineTextInput——TextInput 查不到）
// ---------------------------------------------------------------------------

#[test]
fn a11y_role_multiline() {
    let (mut harness, _box_h) = harness_ml(String::new(), "占位文本", None, false, 320.0);
    harness.run();
    assert_eq!(
        harness.query_all_by_role(Role::MultilineTextInput).count(),
        1,
        "role == MultilineTextInput 单节点"
    );
    assert_eq!(
        harness.query_all_by_role(Role::TextInput).count(),
        0,
        "单行版 TextInput 通道查不到多行节点"
    );
}

// ---------------------------------------------------------------------------
// #11 折行（同字符数：窄容器折行态框高 > 宽容器不折行态框高）
// ---------------------------------------------------------------------------

#[test]
fn long_line_wraps_and_grows() {
    let long = "x".repeat(200);
    let (mut narrow, narrow_h) = harness_ml(long.clone(), "", None, false, 160.0);
    narrow.run();
    let (mut wide, wide_h) = harness_ml(long, "", None, false, 320.0);
    wide.run();
    assert!(
        narrow_h.get() > wide_h.get(),
        "窄容器折行态框高 {:.1} > 宽容器 {:.1}（折行增行驱动高度）",
        narrow_h.get(),
        wide_h.get()
    );
}

// ---------------------------------------------------------------------------
// #12 清除钮不存在（多行任何态右缘无清除钮节点）
// ---------------------------------------------------------------------------

#[test]
fn no_clear_button_node() {
    let (mut harness, _box_h) = harness_ml("非空文本".to_string(), "", None, false, 320.0);
    harness.run();
    harness.get_by_role(Role::MultilineTextInput).click();
    harness.run();
    assert_eq!(
        harness.query_all_by_label("清除").count(),
        0,
        "多行无清除钮节点（官方多行恒无）"
    );
}

// ---------------------------------------------------------------------------
// #13 封顶态聚焦下划线视口底（内容滚动后下划线位置恒定）
// ---------------------------------------------------------------------------

#[test]
fn clamped_focus_underline_at_viewport_bottom() {
    // 专项 inline harness：box rect 直采（Rc<Cell<Rect>>）——End 键滚动后
    // a11y node rect 随内容滚动位移，不能作框底基准（r1 前帧序实测），
    // 框外沿必须从返回 Response rect 闭包侧捕获
    let box_rect: Rc<Cell<egui::Rect>> = Rc::new(Cell::new(egui::Rect::NOTHING));
    let cell = box_rect.clone();
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_step_dt(1.0 / 60.0)
        // 步长变小后 max_steps 默认仍按 0.25s 档折算（4 步 = 66ms < 100ms 动画全程）——放宽到 16 步覆盖动画收敛
        .with_max_steps(16)
        .with_size(egui::vec2(320.0, 300.0))
        .with_theme(egui::Theme::Dark)
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, state: &mut MlState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp =
                        egui_fluent2::multiline_text_edit(ui, &mut state.text, "", Some(60.0));
                    cell.set(resp.rect);
                });
            },
            MlState {
                text: "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8".to_string(),
            },
        );
    harness.run();
    // 聚焦走 accesskit Focus action（node.click() 打节点 rect 中心——封顶
    // 态节点 rect = 内容自然高，中心在视口外落到背景，点不到框；focus()
    // 走 egui request_focus 通路与几何无关）
    harness.get_by_role(Role::MultilineTextInput).focus();
    harness.run();
    harness.key_press(egui::Key::End); // 光标到末尾——内容滚到底
    harness.run();
    assert_eq!(box_rect.get().height(), 60.0, "封顶框高恒定");
    harness.set_render_cursor(false);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let node_rect = harness.get_by_role(Role::MultilineTextInput).rect();
    // 下划线：视口底缘内缩 1px、2px 厚（覆盖行 = 框底−3 与框底−2）。
    // 取样：框 rect 直采坐标扫 accent（±4 内缩避开 4px 圆角）；
    // 内容底缘（node rect 底——滚动后停在视口内下缘）扫「无 accent」
    let accent = [
        egui_fluent2::DARK.accent.r(),
        egui_fluent2::DARK.accent.g(),
        egui_fluent2::DARK.accent.b(),
    ];
    let box_r = box_rect.get();
    let box_left = box_r.left() as u32;
    let box_right = box_r.right() as u32;
    let mut accent_at_viewport_bottom = false;
    let mut accent_at_content_bottom = false;
    for dx in (box_left + 4)..(box_right - 4) {
        for dy in (box_r.bottom() as u32 - 3)..(box_r.bottom() as u32 - 1) {
            let px = img.get_pixel(dx, dy);
            if [px.0[0], px.0[1], px.0[2]] == accent {
                accent_at_viewport_bottom = true;
            }
        }
        let content_bottom = img.get_pixel(dx, node_rect.bottom() as u32 - 2);
        if [
            content_bottom.0[0],
            content_bottom.0[1],
            content_bottom.0[2],
        ] == accent
        {
            accent_at_content_bottom = true;
        }
    }
    assert!(
        accent_at_viewport_bottom,
        "封顶态聚焦下划线呈视口底缘内缩处（内容滚动后位置恒定）"
    );
    assert!(
        !accent_at_content_bottom,
        "内容底缘（node rect 底）无下划线——分形态目标非内容底"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #14：dark 7 + light 4）
// ---------------------------------------------------------------------------

#[test]
fn snapshot_ml_edit_dark_rest() {
    snap(
        build_snap(egui::Theme::Dark, String::new(), "占位文本", None, false),
        "ml-edit-dark-rest",
    );
}

#[test]
fn snapshot_ml_edit_dark_focus() {
    let harness = build_snap(egui::Theme::Dark, String::new(), "占位文本", None, false);
    harness.get_by_role(Role::MultilineTextInput).focus();
    snap(harness, "ml-edit-dark-focus");
}

#[test]
fn snapshot_ml_edit_dark_typed() {
    snap(
        build_snap(
            egui::Theme::Dark,
            "alpha\nbeta\ngamma\ndelta".to_string(),
            "",
            None,
            false,
        ),
        "ml-edit-dark-typed",
    );
}

#[test]
fn snapshot_ml_edit_dark_disabled() {
    snap(
        build_snap(
            egui::Theme::Dark,
            "预设文本\n第二行".to_string(),
            "占位文本",
            None,
            true,
        ),
        "ml-edit-dark-disabled",
    );
}

#[test]
fn snapshot_ml_edit_dark_scrolled() {
    let mut harness = build_snap(
        egui::Theme::Dark,
        "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8".to_string(),
        "",
        Some(60.0),
        false,
    );
    harness.run();
    // 滚动位：滚轮注入固定行进（滚动 offset 确定）
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, -3.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::default(),
    });
    snap(harness, "ml-edit-dark-scrolled");
}

#[test]
fn snapshot_ml_edit_dark_focused_scrolled() {
    let mut harness = build_snap(
        egui::Theme::Dark,
        "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8".to_string(),
        "",
        Some(60.0),
        false,
    );
    // 聚焦走 accesskit Focus action（封顶态节点中心在视口外——click 落
    // 背景点不到框，同 #13 探针结论）
    harness.get_by_role(Role::MultilineTextInput).focus();
    harness.run();
    harness.key_press(egui::Key::End); // 光标末尾——滚动跟随到内容底
    snap(harness, "ml-edit-dark-focused-scrolled");
}

#[test]
fn snapshot_ml_edit_dark_long_line() {
    snap(
        build_snap(egui::Theme::Dark, "x".repeat(200), "", None, false),
        "ml-edit-dark-long-line",
    );
}

#[test]
fn snapshot_ml_edit_light_rest() {
    snap(
        build_snap(egui::Theme::Light, String::new(), "占位文本", None, false),
        "ml-edit-light-rest",
    );
}

#[test]
fn snapshot_ml_edit_light_focus() {
    let harness = build_snap(egui::Theme::Light, String::new(), "占位文本", None, false);
    harness.get_by_role(Role::MultilineTextInput).focus();
    snap(harness, "ml-edit-light-focus");
}

#[test]
fn snapshot_ml_edit_light_typed() {
    snap(
        build_snap(
            egui::Theme::Light,
            "alpha\nbeta\ngamma\ndelta".to_string(),
            "",
            None,
            false,
        ),
        "ml-edit-light-typed",
    );
}

#[test]
fn snapshot_ml_edit_light_scrolled() {
    let mut harness = build_snap(
        egui::Theme::Light,
        "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8".to_string(),
        "",
        Some(60.0),
        false,
    );
    harness.run();
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, -3.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::default(),
    });
    snap(harness, "ml-edit-light-scrolled");
}

/// C1 两多行框滚动隔离 + 无 ScrollArea ID 冲突警告（egui 0.38 适配批）。
/// 红档（未修 id_salt）：滚 A 框时 B 框文本 y 跟着变（共享 State）或输出
/// 含 🔥 警告形状；绿档：A 滚 B 不动、无警告。
#[derive(Default)]
struct TwoState {
    a: String,
    b: String,
}

fn collect_text_shapes(shape: &egui::Shape, out: &mut Vec<(String, f32)>) {
    match shape {
        egui::Shape::Text(text) => out.push((text.galley.text().to_owned(), text.pos.y)),
        egui::Shape::Vec(inner) => {
            for s in inner {
                collect_text_shapes(s, out);
            }
        }
        _ => {}
    }
}

fn output_text_shapes<S>(h: &egui_kittest::Harness<'_, S>) -> Vec<(String, f32)> {
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        collect_text_shapes(&clipped.shape, &mut out);
    }
    out
}

fn assert_no_clash_warnings<S>(h: &egui_kittest::Harness<'_, S>) {
    let warnings: Vec<String> = output_text_shapes(h)
        .into_iter()
        .map(|(text, _)| text)
        .filter(|text| text.contains("use of ") || text.starts_with('\u{1F525}'))
        .collect();
    assert!(
        warnings.is_empty(),
        "多行框不应触发 egui ID 冲突警告：{warnings:?}"
    );
}

fn text_y_positions<S>(h: &egui_kittest::Harness<'_, S>, expected: &str) -> Vec<f32> {
    let mut ys: Vec<f32> = output_text_shapes(h)
        .into_iter()
        .filter(|(text, _)| text == expected)
        .map(|(_, y)| y)
        .collect();
    ys.sort_by(|a, b| a.total_cmp(b));
    ys
}

#[test]
fn two_multiline_boxes_isolate_scroll_state() {
    let rects: Rc<Cell<(egui::Rect, egui::Rect)>> =
        Rc::new(Cell::new((egui::Rect::NOTHING, egui::Rect::NOTHING)));
    let rects_c = rects.clone();
    let content = "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8".to_string();
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .with_size(egui::vec2(320.0, 300.0))
        .with_theme(egui::Theme::Dark)
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, state: &mut TwoState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let a = egui_fluent2::multiline_text_edit(ui, &mut state.a, "", Some(60.0));
                    let b = egui_fluent2::multiline_text_edit(ui, &mut state.b, "", Some(60.0));
                    rects_c.set((a.rect, b.rect));
                });
            },
            TwoState {
                a: content.clone(),
                b: content.clone(),
            },
        );
    harness.run();
    assert_no_clash_warnings(&harness);

    let before = text_y_positions(&harness, &content);
    assert_eq!(before.len(), 2, "应有两个多行文本字形：{before:?}");
    let (a_rect, b_rect) = rects.get();
    assert!(
        a_rect.bottom() <= b_rect.top(),
        "两个多行框应上下排列：A={a_rect:?} B={b_rect:?}"
    );

    harness.hover_at(a_rect.center());
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, -3.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::default(),
    });
    harness.run();
    assert_no_clash_warnings(&harness);

    let after = text_y_positions(&harness, &content);
    assert_eq!(after.len(), 2, "滚轮后应仍有两个多行文本字形：{after:?}");
    assert!(
        after[0] < before[0] - 1.0,
        "A 框应向上滚动：before={before:?} after={after:?}"
    );
    assert!(
        (after[1] - before[1]).abs() <= 0.5,
        "B 框滚动位置不应变化：before={before:?} after={after:?}"
    );
}
