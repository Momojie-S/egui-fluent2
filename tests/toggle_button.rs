//! toggle_button + pill_button 断言（40-acceptance §一 A/B/C/D 组）+
//! 快照矩阵（§二表：TB 13 + PB 11 = 24 张）。
//!
//! C 组 a11y 实测结论：`WidgetInfo::selected(Role::Button, …)` 组合框架
//! 透传成立——`accesskit_node().role()` == Button、`toggled()` ==
//! Some(False/True) 随态读回、label 直传（egui-0.37.0 response.rs:1034-1042
//! `info.selected` → `set_toggled` 无条件写入，与 role 无关）。
//!
//! 确定性来源与 button.rs 家族相同（内置字体 / allow_missing_glyphs /
//! install_styles / 行为 harness 直建、D 组 harness 走 common 快照
//! 驱动面）。
//!
//! 值前置纪律（AGENTS.md §4.4 / 50-plan 值前置块）：断言中的规格值为
//! tokens.md / 10-ui §1.3/§1.4 权威表逐字复制，有意与实现常量解耦——
//! 值是决策，写法是劳动。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::FontId;
use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（RDP 会话对并发
/// GPU 实例敏感）——D 组渲染采样经此锁全局串行；纯断言测试不渲染、
/// 不受影响。（button.rs 家族先例原样随迁）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

// ==== 10-ui §1.3/§1.4 权威表逐字（截断口径 tokens.md——50-plan §2 值前置块）====
// 几何
const H: f32 = 32.0; // BUTTON_HEIGHT
const W_PAD_TOTAL: f32 = 22.0; // 2 × BUTTON_PADDING 水平 11

// dark 未选中域（D1）
const D_UNCHECKED_REST: egui::Color32 = egui::Color32::from_rgb(0x2A, 0x2C, 0x2F); // control_fill_default
const D_UNCHECKED_HOVER: egui::Color32 = egui::Color32::from_rgb(0x30, 0x31, 0x34); // control_fill_hover
const D_UNCHECKED_PRESSED: egui::Color32 = egui::Color32::from_rgb(0x24, 0x26, 0x29); // control_fill_pressed
const D_UNCHECKED_DISABLED: egui::Color32 = egui::Color32::from_rgb(0x27, 0x29, 0x2C); // control_fill_disabled
// dark 选中域（D2）
const D_CHECKED_REST: egui::Color32 = egui::Color32::from_rgb(0x00, 0x78, 0xD4); // accent
const D_CHECKED_HOVER: egui::Color32 = egui::Color32::from_rgb(0x02, 0x6F, 0xC2); // mix 0.9 截断
const D_CHECKED_PRESSED: egui::Color32 = egui::Color32::from_rgb(0x05, 0x66, 0xB0); // mix 0.8 截断
const D_CHECKED_DISABLED: egui::Color32 = egui::Color32::from_rgb(0x40, 0x42, 0x44); // accent_disabled_bg
// light 未选中域（D3）
const L_UNCHECKED_REST: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xFF, 0xFF);
const L_UNCHECKED_HOVER: egui::Color32 = egui::Color32::from_rgb(0xFC, 0xFC, 0xFC);
const L_UNCHECKED_PRESSED: egui::Color32 = egui::Color32::from_rgb(0xFD, 0xFD, 0xFD); // == disabled 同值收敛
const L_UNCHECKED_DISABLED: egui::Color32 = egui::Color32::from_rgb(0xFD, 0xFD, 0xFD);
// light 选中域（D4）
const L_CHECKED_REST: egui::Color32 = egui::Color32::from_rgb(0x00, 0x5F, 0xB8);
const L_CHECKED_HOVER: egui::Color32 = egui::Color32::from_rgb(0x19, 0x6F, 0xBF);
const L_CHECKED_PRESSED: egui::Color32 = egui::Color32::from_rgb(0x33, 0x7F, 0xC6);
const L_CHECKED_DISABLED: egui::Color32 = egui::Color32::from_rgb(0xC8, 0xC8, 0xC8);

// 描边判别（D6——tokens.md border_default）
const D_BORDER: [u8; 3] = [0x2C, 0x2F, 0x33];
const L_BORDER: [u8; 3] = [0xE1, 0xE3, 0xE6];

// ---------------------------------------------------------------------------
// harness（行为断言——install_styles 直建，check_box 家族先例）
// ---------------------------------------------------------------------------

/// 单件点击 harness：state = (checked, changed 帧计数)。
fn click_harness(pill: bool) -> egui_kittest::Harness<'static, (bool, u32)> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, (checked, changed_count)| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = if pill {
                        egui_fluent2::pill_button(ui, checked, "Toggle")
                    } else {
                        egui_fluent2::toggle_button(ui, checked, "Toggle")
                    };
                    if resp.changed() {
                        *changed_count += 1;
                    }
                });
            },
            (false, 0),
        )
}

/// B2 双件共存 harness：state = (tb_checked, pb_checked)——两件独立
/// `&mut bool`，点击其一另一件不变（双件独立态不串扰）。
fn coexist_harness() -> egui_kittest::Harness<'static, (bool, bool)> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 120.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, (tb, pb)| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::toggle_button(ui, tb, "Switch");
                    egui_fluent2::pill_button(ui, pb, "Pill");
                });
            },
            (false, false),
        )
}

/// B3 disabled harness：外层 `add_enabled_ui(false)`，state = (checked,
/// changed 帧计数)——点击不翻转、计数不增。
fn disabled_click_harness(pill: bool) -> egui_kittest::Harness<'static, (bool, u32)> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, (checked, changed_count)| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        let resp = if pill {
                            egui_fluent2::pill_button(ui, checked, "Toggle")
                        } else {
                            egui_fluent2::toggle_button(ui, checked, "Toggle")
                        };
                        if resp.changed() {
                            *changed_count += 1;
                        }
                    });
                });
            },
            (false, 0),
        )
}

/// B4 键盘 harness：state = checked（.focus() 聚焦唯一交互控件后键入）。
fn keyboard_harness(pill: bool) -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, checked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    if pill {
                        egui_fluent2::pill_button(ui, checked, "Toggle");
                    } else {
                        egui_fluent2::toggle_button(ui, checked, "Toggle");
                    }
                });
            },
            false,
        )
}

/// C 组 a11y harness：state = checked（role/toggled/label 读回）。
fn a11y_harness(pill: bool) -> egui_kittest::Harness<'static, bool> {
    keyboard_harness(pill)
}

/// A1 几何 harness：单件直建。
fn geom_harness(pill: bool) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let mut on = false;
                    if pill {
                        egui_fluent2::pill_button(ui, &mut on, "Toggle");
                    } else {
                        egui_fluent2::toggle_button(ui, &mut on, "Toggle");
                    }
                });
            },
            (),
        )
}

/// A2 宽度探针 harness：item_spacing 归零 + 同文本两件同框 + Button 档
/// 字体（proportional 14）galley 实量文本宽（sb_width 同法——值前置
/// 解耦：宽期望 = 文本宽 + 22，文本宽运行时实量非硬编码）。
fn width_probe_harness() -> egui_kittest::Harness<'static, (f32, f32, f32)> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 160.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, (text_w, tb_w, pb_w)| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.scope(|ui| {
                        ui.style_mut().spacing.item_spacing = egui::Vec2::ZERO;
                        let galley = ui.painter().layout_no_wrap(
                            "Toggle".to_owned(),
                            FontId::proportional(14.0),
                            egui::Color32::WHITE,
                        );
                        *text_w = galley.size().x;
                        let mut a = false;
                        let tb = egui_fluent2::toggle_button(ui, &mut a, "Toggle");
                        *tb_w = tb.rect.width();
                        let mut b = false;
                        let pb = egui_fluent2::pill_button(ui, &mut b, "Toggle");
                        *pb_w = pb.rect.width();
                    });
                });
            },
            (0.0, 0.0, 0.0),
        )
}

// ---------------------------------------------------------------------------
// A 组：几何（断言）
// ---------------------------------------------------------------------------

/// A1a：toggle_button rect 高 == 32（BUTTON_HEIGHT）。
#[test]
fn a1a_toggle_button_height_is_32() {
    let harness = geom_harness(false);
    let rect = harness.get_by_label("Toggle").rect();
    assert_eq!(rect.height(), H, "toggle_button 高 = BUTTON_HEIGHT 32");
}

/// A1b：pill_button rect 高 == 32（两件同构——形状不影响布局）。
#[test]
fn a1b_pill_button_height_is_32() {
    let harness = geom_harness(true);
    let rect = harness.get_by_label("Toggle").rect();
    assert_eq!(rect.height(), H, "pill_button 高 = BUTTON_HEIGHT 32");
}

/// A2：两件（同文本）rect 宽相等，且 == 文本宽 + 22（2×11，
/// BUTTON_PADDING 水平分量；item_spacing 归零构造）。
#[test]
fn a2_pill_and_toggle_same_width_text_plus_padding() {
    let mut harness = width_probe_harness();
    harness.run();
    let (text_w, tb_w, pb_w) = *harness.state();
    assert_eq!(tb_w, pb_w, "同文本两件 rect 宽相等（胶囊圆角不影响布局）");
    assert_eq!(
        tb_w,
        text_w + W_PAD_TOTAL,
        "toggle_button 宽 = 文本宽 + BUTTON_PADDING.x×2"
    );
    assert_eq!(
        pb_w,
        text_w + W_PAD_TOTAL,
        "pill_button 宽 = 文本宽 + BUTTON_PADDING.x×2"
    );
}

// ---------------------------------------------------------------------------
// B 组：行为（断言）
// ---------------------------------------------------------------------------

/// B1：点击 toggle_button 翻转 `*checked` false→true→false；每次翻转帧
/// `resp.changed()` 置位（计数 == 2）。
#[test]
fn b1_click_toggles_and_reports_changed() {
    let mut harness = click_harness(false);
    harness.get_by_label("Toggle").click();
    harness.run();
    let (checked, changed_count) = *harness.state();
    assert!(checked, "第一次点击后 checked 应为 true");
    assert_eq!(changed_count, 1, "第一次翻转帧 changed() 应置位");
    harness.get_by_label("Toggle").click();
    harness.run();
    let (checked, changed_count) = *harness.state();
    assert!(!checked, "第二次点击后 checked 应翻回 false");
    assert_eq!(changed_count, 2, "两次翻转帧 changed() 均置位");
}

/// B2：点击 pill_button 同构翻转（独立 `&mut bool`）；双件同框共存场景
/// 点击 toggle_button，pill 的 `*checked` 不变（双件独立态不串扰）。
#[test]
fn b2_pill_click_toggles_independent_state() {
    let mut harness = click_harness(true);
    harness.get_by_label("Toggle").click();
    harness.run();
    let (checked, changed_count) = *harness.state();
    assert!(checked, "pill 第一次点击后 checked 应为 true");
    assert_eq!(changed_count, 1, "pill 翻转帧 changed() 应置位");

    let mut harness = coexist_harness();
    harness.get_by_label("Switch").click();
    harness.run();
    let (tb, pb) = *harness.state();
    assert!(tb, "toggle_button 点击后应为 checked");
    assert!(!pb, "pill_button 未被点击应保持 unchecked（不串扰）");
}

/// B3：disabled（外层 `add_enabled_ui(false)`）点击不翻转、changed()
/// 不置位（toggle_button 单件直测——pill 行为面同内核结构兜底，
/// 40-acceptance B5 申报）。
#[test]
fn b3_disabled_click_does_not_toggle() {
    let mut harness = disabled_click_harness(false);
    harness.get_by_label("Toggle").click();
    harness.run();
    let (checked, changed_count) = *harness.state();
    assert!(!checked, "disabled 点击不得翻转");
    assert_eq!(changed_count, 0, "disabled 点击 changed() 不得置位");
}

/// B4a：`.focus()` 后 run 一帧 → `has_focus()` == true。
#[test]
fn b4a_focus_via_focus_action() {
    let mut harness = keyboard_harness(false);
    harness.get_by_label("Toggle").focus();
    harness.run();
    assert!(
        harness.get_by_label("Toggle").is_focused(),
        "focus 动作后 toggle_button 应持焦点"
    );
}

/// B4b：聚焦后 Space 键事件 → 翻转（官方双键接受语义零偏离——断言
/// 钉死防回归）。
#[test]
fn b4b_space_toggles_when_focused() {
    let mut harness = keyboard_harness(false);
    harness.get_by_label("Toggle").focus();
    harness.run();
    harness.key_press(egui::Key::Space);
    harness.run();
    assert!(*harness.state(), "Space 应翻转 checked");
}

/// B4c：聚焦后 Enter 键事件 → 翻转（[TB-C] SetAcceptsReturn(true) 直译
/// ——egui `clicked()` 白得双键，零偏离）。
#[test]
fn b4c_enter_toggles_when_focused() {
    let mut harness = keyboard_harness(false);
    harness.get_by_label("Toggle").focus();
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(*harness.state(), "Enter 应翻转 checked");
}

// ---------------------------------------------------------------------------
// C 组：a11y（断言——T1 首步实测：透传成立，预案不触发）
// ---------------------------------------------------------------------------

/// C1：`accesskit_node().role()` == Button（toggle_button 与 pill_button
/// 各一——官方 AutomationControlType=Button 直译）。
#[test]
fn c1_role_is_button() {
    let harness = a11y_harness(false);
    assert_eq!(
        harness.get_by_label("Toggle").accesskit_node().role(),
        egui::accesskit::Role::Button,
        "toggle_button role = Button"
    );
    let harness = a11y_harness(true);
    assert_eq!(
        harness.get_by_label("Toggle").accesskit_node().role(),
        egui::accesskit::Role::Button,
        "pill_button role = Button"
    );
}

/// C2：`accesskit_node().toggled()` 随态——checked=false 时 == Some(False)、
/// true 时 == Some(True)（点击后 run 一帧读回翻转；未选中也写 False，
/// check_box 家族口径）。T1 探针实测透传成立（文件头注）。
#[test]
fn c2_toggled_channel_tracks_checked() {
    let mut harness = a11y_harness(false);
    harness.run();
    assert_eq!(
        harness.get_by_label("Toggle").accesskit_node().toggled(),
        Some(Toggled::False),
        "unchecked 应读回 Toggled::False"
    );
    harness.get_by_label("Toggle").click();
    harness.run();
    assert_eq!(
        harness.get_by_label("Toggle").accesskit_node().toggled(),
        Some(Toggled::True),
        "Toggled 通道应随点击翻转读回 True"
    );
}

/// C3：label == 传入文本纯文本面（get_by_label 命中即证 + label 读回复核）。
#[test]
fn c3_label_is_text() {
    let harness = a11y_harness(false);
    let node = harness.get_by_label("Toggle");
    assert_eq!(
        node.accesskit_node().label().as_deref(),
        Some("Toggle"),
        "label = 原始文本（着色前纯文本面）"
    );
}

// ---------------------------------------------------------------------------
// D 组 harness（色档像素采样——common 快照驱动面，sb 同款收敛配置）
// ---------------------------------------------------------------------------

/// D 组采样 harness：state = checked（选中域场景直置 true）。disabled
/// 不设采样臂——D 组 disabled 档走槽值本体断言（框架 disabled_alpha 单重
/// 弱化使手绘底不进像素采样——D1 doc 口径），采样场景恒可交互。
fn color_harness(
    theme: egui::Theme,
    pill: bool,
    checked: bool,
) -> egui_kittest::Harness<'static, bool> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, checked| {
                egui::CentralPanel::default().show(ui, |ui| {
                    if pill {
                        egui_fluent2::pill_button(ui, checked, "Toggle");
                    } else {
                        egui_fluent2::toggle_button(ui, checked, "Toggle");
                    }
                });
            },
            checked,
        )
}

/// Color32 → [u8; 3]（采样值三元组比对用——to_array 带 alpha 通道不匹配）。
fn rgb(c: egui::Color32) -> [u8; 3] {
    [c.r(), c.g(), c.b()]
}

/// 底色采样：中心列、顶缘内 3px（描边带外、文字带外——sb 同款采样点）。
fn sample_top_fill(img: &image::RgbaImage, rect: egui::Rect) -> [u8; 3] {
    let px = img.get_pixel(rect.center().x.round() as u32, (rect.min.y + 3.0) as u32);
    [px[0], px[1], px[2]]
}

/// 渲染收敛拍：持锁 + set_render_cursor(false) + run（with_step_dt 足步
/// 收敛 hover/pressed 淡入终态）。
fn settled_render(harness: &mut egui_kittest::Harness<'static, bool>) -> image::RgbaImage {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.render().unwrap()
}

/// D 组共享驱动：rest 直拍（返回渲染图与 rect——D6 边缘判别复用同一图）。
fn d_rest(theme: egui::Theme, pill: bool, checked: bool) -> (image::RgbaImage, egui::Rect) {
    let mut harness = color_harness(theme, pill, checked);
    let rect = harness.get_by_label("Toggle").rect();
    let img = settled_render(&mut harness);
    (img, rect)
}

/// D 组共享驱动：hover 淡入收敛拍。
fn d_hover(theme: egui::Theme, pill: bool, checked: bool) -> [u8; 3] {
    let mut harness = color_harness(theme, pill, checked);
    harness.get_by_label("Toggle").hover();
    let rect = harness.get_by_label("Toggle").rect();
    let img = settled_render(&mut harness);
    sample_top_fill(&img, rect)
}

/// D 组共享驱动：pressed 收敛拍（按下不释放）。
fn d_pressed(theme: egui::Theme, pill: bool, checked: bool) -> [u8; 3] {
    let mut harness = color_harness(theme, pill, checked);
    let center = harness.get_by_label("Toggle").rect().center();
    harness.hover_at(center);
    harness.drag_at(center);
    let rect = harness.get_by_label("Toggle").rect();
    let img = settled_render(&mut harness);
    sample_top_fill(&img, rect)
}

// ---------------------------------------------------------------------------
// D 组：色档（断言——底色像素采样 + 公式单源锁）
// ---------------------------------------------------------------------------

/// D1：dark 未选中域四态底色。rest/hover/pressed 像素采样（hover/pressed
/// 淡入收敛终态）；disabled 档槽值本体断言（框架 disabled_alpha 单重弱化
/// 使手绘底不进像素采样——sb_disabled_fill 家族口径，视觉归快照 + 读图）。
#[test]
fn d1_dark_unchecked_fills() {
    let (img, rect) = d_rest(egui::Theme::Dark, false, false);
    let rest = sample_top_fill(&img, rect);
    assert_eq!(
        rest,
        rgb(D_UNCHECKED_REST),
        "dark unchecked rest = control_fill_default #2A2C2F"
    );
    let hover = d_hover(egui::Theme::Dark, false, false);
    assert_eq!(
        hover,
        rgb(D_UNCHECKED_HOVER),
        "dark unchecked hover = control_fill_hover #303134"
    );
    let pressed = d_pressed(egui::Theme::Dark, false, false);
    assert_eq!(
        pressed,
        rgb(D_UNCHECKED_PRESSED),
        "dark unchecked pressed = control_fill_pressed #242629"
    );
    // disabled：槽值本体（实装引用名钉定——弱化合成归快照承担）
    assert_eq!(
        egui_fluent2::DARK.control_fill_disabled,
        D_UNCHECKED_DISABLED,
        "dark unchecked disabled = control_fill_disabled #27292C（槽值本体）"
    );
}

/// D2：dark 选中域四态底色（采样口径同 D1——checked=true 初始态）。
#[test]
fn d2_dark_checked_fills() {
    let (img, rect) = d_rest(egui::Theme::Dark, false, true);
    let rest = sample_top_fill(&img, rect);
    assert_eq!(
        rest,
        rgb(D_CHECKED_REST),
        "dark checked rest = accent #0078D4"
    );
    let hover = d_hover(egui::Theme::Dark, false, true);
    assert_eq!(
        hover,
        rgb(D_CHECKED_HOVER),
        "dark checked hover = mix 0.9 截断 #026FC2"
    );
    let pressed = d_pressed(egui::Theme::Dark, false, true);
    assert_eq!(
        pressed,
        rgb(D_CHECKED_PRESSED),
        "dark checked pressed = mix 0.8 截断 #0566B0"
    );
    // disabled：槽值本体
    assert_eq!(
        egui_fluent2::DARK.accent_disabled_bg,
        D_CHECKED_DISABLED,
        "dark checked disabled = accent_disabled_bg #404244（槽值本体）"
    );
}

/// D3：light 未选中域底色（rest/hover/pressed 采样；disabled 槽值本体；
/// pressed == disabled 同值收敛也是断言——固有限度防回归）。
#[test]
fn d3_light_unchecked_fills() {
    let (img, rect) = d_rest(egui::Theme::Light, false, false);
    let rest = sample_top_fill(&img, rect);
    assert_eq!(
        rest,
        rgb(L_UNCHECKED_REST),
        "light unchecked rest = #FFFFFF"
    );
    let hover = d_hover(egui::Theme::Light, false, false);
    assert_eq!(
        hover,
        rgb(L_UNCHECKED_HOVER),
        "light unchecked hover = #FCFCFC"
    );
    let pressed = d_pressed(egui::Theme::Light, false, false);
    assert_eq!(
        pressed,
        rgb(L_UNCHECKED_PRESSED),
        "light unchecked pressed = #FDFDFD"
    );
    assert_eq!(
        egui_fluent2::LIGHT.control_fill_disabled,
        L_UNCHECKED_DISABLED,
        "light unchecked disabled = control_fill_disabled #FDFDFD（槽值本体）"
    );
    assert_eq!(
        egui_fluent2::LIGHT.control_fill_pressed,
        egui_fluent2::LIGHT.control_fill_disabled,
        "light pressed == disabled 同值收敛（官方半透明刷白底固有限度）"
    );
}

/// D4：light 选中域底色（采样口径同 D2）。
#[test]
fn d4_light_checked_fills() {
    let (img, rect) = d_rest(egui::Theme::Light, false, true);
    let rest = sample_top_fill(&img, rect);
    assert_eq!(
        rest,
        rgb(L_CHECKED_REST),
        "light checked rest = accent #005FB8"
    );
    let hover = d_hover(egui::Theme::Light, false, true);
    assert_eq!(
        hover,
        rgb(L_CHECKED_HOVER),
        "light checked hover = mix 0.9 截断 #196FBF"
    );
    let pressed = d_pressed(egui::Theme::Light, false, true);
    assert_eq!(
        pressed,
        rgb(L_CHECKED_PRESSED),
        "light checked pressed = mix 0.8 截断 #337FC6"
    );
    // disabled：槽值本体
    assert_eq!(
        egui_fluent2::LIGHT.accent_disabled_bg,
        L_CHECKED_DISABLED,
        "light checked disabled = accent_disabled_bg #C8C8C8（槽值本体）"
    );
}

/// D5：公式单源锁（消费面 == 公式输出，与 D2/D4 字面值交叉锁定）——
/// `mix_colors(p.panel_bg, p.accent, ACCENT_*_OPACITY)` 截断 == 10-ui
/// §1.4 字面值（dark + light 双域四行）。
#[test]
fn d5_formula_single_source_lock() {
    let p = egui_fluent2::palette(egui::Theme::Dark);
    assert_eq!(
        egui_fluent2::mix_colors(p.panel_bg, p.accent, egui_fluent2::ACCENT_HOVER_OPACITY),
        D_CHECKED_HOVER,
        "dark hover 公式输出 == #026FC2"
    );
    assert_eq!(
        egui_fluent2::mix_colors(p.panel_bg, p.accent, egui_fluent2::ACCENT_PRESSED_OPACITY),
        D_CHECKED_PRESSED,
        "dark pressed 公式输出 == #0566B0"
    );
    let p = egui_fluent2::palette(egui::Theme::Light);
    assert_eq!(
        egui_fluent2::mix_colors(p.panel_bg, p.accent, egui_fluent2::ACCENT_HOVER_OPACITY),
        L_CHECKED_HOVER,
        "light hover 公式输出 == #196FBF"
    );
    assert_eq!(
        egui_fluent2::mix_colors(p.panel_bg, p.accent, egui_fluent2::ACCENT_PRESSED_OPACITY),
        L_CHECKED_PRESSED,
        "light pressed 公式输出 == #337FC6"
    );
}

/// D6：描边判别式——未选中 rest 边缘像素 == border_default（dark
/// #2C2F33 / light #E1E3E6——sb_stroke 手法：顶缘中心列 ±2px 带扫描）；
/// 选中 rest **带扫描补形**：egui Frame 描边画 rect 内缘，整对齐格下
/// 1px 描边恰占第 0 行 `[min.y, min.y+1)`，定点 `min.y+1` 恒落纯填充
/// 区漏报（逐行探针实测：行 min.y = 描边色、行 min.y+1 = 纯 accent）
/// ——改 ±2px 顶缘带扫描找描边色带：unchecked 带内**必有** border_default /
/// checked 带内**必无**；定点 `min.y+1 == accent` 锚保留（半格对齐下
/// 1px 描边溢出第 1 行成混色、非纯 accent，被此锚捕获——任意像素对齐
/// 下双锚合围）。
#[test]
fn d6_stroke_discriminant() {
    // 未选中 rest：顶缘带扫描存在 border_default 像素（dark + light）
    {
        let mut harness = color_harness(egui::Theme::Dark, false, false);
        let rect = harness.get_by_label("Toggle").rect();
        let img = settled_render(&mut harness);
        let cx = rect.center().x.round() as i64;
        let found = (-2i64..=2).any(|dy| {
            let y = (rect.min.y.round() as i64 + dy).max(0) as u32;
            let px = img.get_pixel(cx as u32, y);
            [px[0], px[1], px[2]] == D_BORDER
        });
        assert!(
            found,
            "dark unchecked rest 顶缘带应存在 border_default 描边像素 #2C2F33"
        );
    }
    {
        let mut harness = color_harness(egui::Theme::Light, false, false);
        let rect = harness.get_by_label("Toggle").rect();
        let img = settled_render(&mut harness);
        let cx = rect.center().x.round() as i64;
        let found = (-2i64..=2).any(|dy| {
            let y = (rect.min.y.round() as i64 + dy).max(0) as u32;
            let px = img.get_pixel(cx as u32, y);
            [px[0], px[1], px[2]] == L_BORDER
        });
        assert!(
            found,
            "light unchecked rest 顶缘带应存在 border_default 描边像素 #E1E3E6"
        );
    }
    // 选中 rest：带内必无描边色带 + 边缘/中心 == accent（dark + light；
    // 无描边判别——带扫描双锚合围见上 doc）
    {
        let (img, rect) = d_rest(egui::Theme::Dark, false, true);
        let cx = rect.center().x.round() as i64;
        let stroke_band = (-2i64..=2).any(|dy| {
            let y = (rect.min.y.round() as i64 + dy).max(0) as u32;
            let px = img.get_pixel(cx as u32, y);
            [px[0], px[1], px[2]] == D_BORDER
        });
        assert!(
            !stroke_band,
            "dark checked rest 顶缘带不得存在 border_default 描边带（无描边）"
        );
        let edge = img.get_pixel(rect.center().x.round() as u32, (rect.min.y + 1.0) as u32);
        assert_eq!(
            [edge[0], edge[1], edge[2]],
            rgb(D_CHECKED_REST),
            "dark checked rest 边缘 == accent #0078D4（无描边）"
        );
        let center = sample_top_fill(&img, rect);
        assert_eq!(
            center,
            rgb(D_CHECKED_REST),
            "dark checked rest 中心 == accent（同上互证）"
        );
    }
    {
        let (img, rect) = d_rest(egui::Theme::Light, false, true);
        let cx = rect.center().x.round() as i64;
        let stroke_band = (-2i64..=2).any(|dy| {
            let y = (rect.min.y.round() as i64 + dy).max(0) as u32;
            let px = img.get_pixel(cx as u32, y);
            [px[0], px[1], px[2]] == L_BORDER
        });
        assert!(
            !stroke_band,
            "light checked rest 顶缘带不得存在 border_default 描边带（无描边）"
        );
        let edge = img.get_pixel(rect.center().x.round() as u32, (rect.min.y + 1.0) as u32);
        assert_eq!(
            [edge[0], edge[1], edge[2]],
            rgb(L_CHECKED_REST),
            "light checked rest 边缘 == accent #005FB8（无描边）"
        );
    }
}

/// D7：pill_button 与 toggle_button 逐档同值（40 D7「D1–D6 各抽」宽
/// 读法）——checked rest / unchecked rest / checked hover 三档填充对
/// pill_button 复测同值 + D6 维两向描边探针随档补测：unchecked rest
/// 顶缘带**存在** border_default 描边（qfw pill unchecked 结构 = 底 +
/// 描边直证）、checked rest 带内**必无**描边带 + 边缘 == 中心 == accent
/// （d6 同款双锚合围，判定方向一致）；dark 域抽测（light 维单内核同
/// 代码路径结构兜底 + TB d6 light 载体在档）。
#[test]
fn d7_pill_same_values_as_toggle() {
    // unchecked rest：填充 == #2A2C2F + 顶缘带存在 border_default 描边
    let (img, rect) = d_rest(egui::Theme::Dark, true, false);
    let rest = sample_top_fill(&img, rect);
    assert_eq!(
        rest,
        rgb(D_UNCHECKED_REST),
        "pill unchecked rest == toggle_button 同档 #2A2C2F"
    );
    let cx = rect.center().x.round() as i64;
    let found = (-2i64..=2).any(|dy| {
        let y = (rect.min.y.round() as i64 + dy).max(0) as u32;
        let px = img.get_pixel(cx as u32, y);
        [px[0], px[1], px[2]] == D_BORDER
    });
    assert!(
        found,
        "pill unchecked rest 顶缘带应存在 border_default 描边像素 #2C2F33"
    );
    // checked rest：填充 == accent + 带内必无描边带 + 边缘/中心双锚 == accent
    let (img, rect) = d_rest(egui::Theme::Dark, true, true);
    let rest = sample_top_fill(&img, rect);
    assert_eq!(
        rest,
        rgb(D_CHECKED_REST),
        "pill checked rest == toggle_button 同档 #0078D4"
    );
    let cx = rect.center().x.round() as i64;
    let stroke_band = (-2i64..=2).any(|dy| {
        let y = (rect.min.y.round() as i64 + dy).max(0) as u32;
        let px = img.get_pixel(cx as u32, y);
        [px[0], px[1], px[2]] == D_BORDER
    });
    assert!(
        !stroke_band,
        "pill checked rest 顶缘带不得存在 border_default 描边带（无描边）"
    );
    let edge = img.get_pixel(rect.center().x.round() as u32, (rect.min.y + 1.0) as u32);
    assert_eq!(
        [edge[0], edge[1], edge[2]],
        rgb(D_CHECKED_REST),
        "pill checked rest 边缘 == accent #0078D4（无描边）"
    );
    let center = sample_top_fill(&img, rect);
    assert_eq!(
        center,
        rgb(D_CHECKED_REST),
        "pill checked rest 中心 == accent（同上互证）"
    );
    // checked hover：填充 == #026FC2
    let hover = d_hover(egui::Theme::Dark, true, true);
    assert_eq!(
        hover,
        rgb(D_CHECKED_HOVER),
        "pill checked hover == toggle_button 同档 #026FC2"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance §二 toggle_button + pill_button 表）：TB 13 张
// + PB 11 张 = 24 张。PB 表构成：dark unchecked 4 态 / dark checked
// 4 态 + focus（与 TB 对称）/ light 2 档——light 多档无载体走同表兜底
// 链申报（单内核同代码路径 + D7 同构抽测 + TB light 载体，§二申报面）。
//
// 驱动口径（随 button.rs 家族手法 + §二总则；共享助手 snap / snap_hover /
// snap_pressed / snap_focus 与 button.rs 同名同构——家族命名对齐）：
// - 快照驱动面 harness 取数 common::snapshot_opts()（基线路由随字体源
//   resolved 双路由——内置默认 tests/snapshots）+ common::context_setup
//   换装；行为断言 harness 不取数（10-mechanics §6 两面分立）
// - 夹具英文词 "Toggle"（内置字体链常态无替换形——R9 口径；两件同词，
//   R4 同构对照可比）
// - hover 淡入 0.083s 拍稳定终态：with_step_dt(1/60) + max_steps(16)
//   足步推进收敛，动画中态不拍（hover/pressed 张构造后由 snap 内 run
//   收敛）
// - pressed：hover_at + drag_at 指针按下不释放（无对应 drop_at）
// - focus：Tab 聚焦唯一交互控件（指针不入场——避免叠 hover 改色面）
// - disabled：外层 add_enabled_ui(false) 包裹（B3 断言同口径）
// - RENDER_LOCK 串行 + set_render_cursor(false)（§二总则）
// - checked 直落初始态（快照不交互、逐张逐态独立构造）
// ---------------------------------------------------------------------------

/// TB 快照 harness：`checked` 直落初始态 / `disabled` 外层断交互包裹。
fn tb_snap_harness(
    theme: egui::Theme,
    checked: bool,
    disabled: bool,
) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        let mut on = checked;
                        egui_fluent2::toggle_button(ui, &mut on, "Toggle");
                    });
                });
            },
            (),
        )
}

/// 快照落盘：渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行 +
/// 光标不画 + run 足步收敛（hover/pressed 淡入终态）后比对/生成基线。
fn snap(mut harness: egui_kittest::Harness<'static, ()>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

fn snap_hover(harness: egui_kittest::Harness<'static, ()>) -> egui_kittest::Harness<'static, ()> {
    harness.get_by_label("Toggle").hover();
    harness
}

fn snap_pressed(harness: egui_kittest::Harness<'static, ()>) -> egui_kittest::Harness<'static, ()> {
    let center = harness.get_by_label("Toggle").rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    harness
}

fn snap_focus(harness: egui_kittest::Harness<'static, ()>) -> egui_kittest::Harness<'static, ()> {
    harness.key_press(egui::Key::Tab); // 聚焦唯一交互控件
    harness
}

// ---- TB dark 未选中域 4 态 ----

#[test]
fn snapshot_tb_dark_rest() {
    snap(
        tb_snap_harness(egui::Theme::Dark, false, false),
        "tb-dark-rest",
    );
}

#[test]
fn snapshot_tb_dark_hover() {
    snap(
        snap_hover(tb_snap_harness(egui::Theme::Dark, false, false)),
        "tb-dark-hover",
    );
}

#[test]
fn snapshot_tb_dark_pressed() {
    snap(
        snap_pressed(tb_snap_harness(egui::Theme::Dark, false, false)),
        "tb-dark-pressed",
    );
}

#[test]
fn snapshot_tb_dark_disabled() {
    snap(
        tb_snap_harness(egui::Theme::Dark, false, true),
        "tb-dark-disabled",
    );
}

// ---- TB dark 选中域 4 态 + focus ----

#[test]
fn snapshot_tb_dark_checked() {
    snap(
        tb_snap_harness(egui::Theme::Dark, true, false),
        "tb-dark-checked",
    );
}

#[test]
fn snapshot_tb_dark_checked_hover() {
    snap(
        snap_hover(tb_snap_harness(egui::Theme::Dark, true, false)),
        "tb-dark-checked-hover",
    );
}

#[test]
fn snapshot_tb_dark_checked_pressed() {
    snap(
        snap_pressed(tb_snap_harness(egui::Theme::Dark, true, false)),
        "tb-dark-checked-pressed",
    );
}

#[test]
fn snapshot_tb_dark_checked_disabled() {
    snap(
        tb_snap_harness(egui::Theme::Dark, true, true),
        "tb-dark-checked-disabled",
    );
}

/// checked=true + 聚焦（Outside 环在 accent 底邻接——R6 判读载体）。
#[test]
fn snapshot_tb_dark_checked_focus() {
    snap(
        snap_focus(tb_snap_harness(egui::Theme::Dark, true, false)),
        "tb-dark-checked-focus",
    );
}

// ---- TB light 4 档 ----

#[test]
fn snapshot_tb_light_rest() {
    snap(
        tb_snap_harness(egui::Theme::Light, false, false),
        "tb-light-rest",
    );
}

#[test]
fn snapshot_tb_light_checked() {
    snap(
        tb_snap_harness(egui::Theme::Light, true, false),
        "tb-light-checked",
    );
}

/// light checked hover 载体——R2 light 半句判读（pressed 比 hover 浅）
/// 的 hover 基准张。
#[test]
fn snapshot_tb_light_checked_hover() {
    snap(
        snap_hover(tb_snap_harness(egui::Theme::Light, true, false)),
        "tb-light-checked-hover",
    );
}

#[test]
fn snapshot_tb_light_checked_pressed() {
    snap(
        snap_pressed(tb_snap_harness(egui::Theme::Light, true, false)),
        "tb-light-checked-pressed",
    );
}

/// PB 快照 harness：`checked` 直落初始态 / `disabled` 外层断交互包裹
/// （tb_snap_harness 同构——唯入口换 `pill_button`；夹具同词 "Toggle"，
/// R4 同构对照可比）。
fn pb_snap_harness(
    theme: egui::Theme,
    checked: bool,
    disabled: bool,
) -> egui_kittest::Harness<'static, ()> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(theme)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(!disabled, |ui| {
                        let mut on = checked;
                        egui_fluent2::pill_button(ui, &mut on, "Toggle");
                    });
                });
            },
            (),
        )
}

// ---- PB dark 未选中域 4 态 ----

#[test]
fn snapshot_pb_dark_rest() {
    snap(
        pb_snap_harness(egui::Theme::Dark, false, false),
        "pb-dark-rest",
    );
}

#[test]
fn snapshot_pb_dark_hover() {
    snap(
        snap_hover(pb_snap_harness(egui::Theme::Dark, false, false)),
        "pb-dark-hover",
    );
}

#[test]
fn snapshot_pb_dark_pressed() {
    snap(
        snap_pressed(pb_snap_harness(egui::Theme::Dark, false, false)),
        "pb-dark-pressed",
    );
}

#[test]
fn snapshot_pb_dark_disabled() {
    snap(
        pb_snap_harness(egui::Theme::Dark, false, true),
        "pb-dark-disabled",
    );
}

// ---- PB dark 选中域 4 态 + focus ----

#[test]
fn snapshot_pb_dark_checked() {
    snap(
        pb_snap_harness(egui::Theme::Dark, true, false),
        "pb-dark-checked",
    );
}

#[test]
fn snapshot_pb_dark_checked_hover() {
    snap(
        snap_hover(pb_snap_harness(egui::Theme::Dark, true, false)),
        "pb-dark-checked-hover",
    );
}

/// PB dark checked pressed 载体（R2 dark 半句判读 + checked 域与 TB
/// 对称面）。
#[test]
fn snapshot_pb_dark_checked_pressed() {
    snap(
        snap_pressed(pb_snap_harness(egui::Theme::Dark, true, false)),
        "pb-dark-checked-pressed",
    );
}

/// PB dark checked disabled 载体（R5 四张之一 + checked 域与 TB 对称面）。
#[test]
fn snapshot_pb_dark_checked_disabled() {
    snap(
        pb_snap_harness(egui::Theme::Dark, true, true),
        "pb-dark-checked-disabled",
    );
}

/// checked=true + 聚焦（Outside 环角随形贴合胶囊——R3/R6 判读载体）。
#[test]
fn snapshot_pb_dark_checked_focus() {
    snap(
        snap_focus(pb_snap_harness(egui::Theme::Dark, true, false)),
        "pb-dark-checked-focus",
    );
}

// ---- PB light 2 档 ----

#[test]
fn snapshot_pb_light_rest() {
    snap(
        pb_snap_harness(egui::Theme::Light, false, false),
        "pb-light-rest",
    );
}

#[test]
fn snapshot_pb_light_checked() {
    snap(
        pb_snap_harness(egui::Theme::Light, true, false),
        "pb-light-checked",
    );
}
