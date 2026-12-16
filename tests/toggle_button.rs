//! toggle_button + pill_button 断言（40-acceptance §一 A/B/C/D 组）+
//! 快照矩阵（§二表：TB 13 + PB 11 = 24 张）。图标档（toggle_button_icon /
//! toggle_button_icon_only / pill_button_icon / pill_button_icon_only）追加
//! 在文末：断言 G 6 + A 4 + C 2 = 12 条 + 补充回归锚 2 条 + 快照 13 张
//! （定稿 11 张 + 盲区补张 2 张——空文本退化态 / 窄容器截断，t1t2 合审
//! C-5 / C-6）。全文件合计 70 个 `#[test]` = 断言 19 + 12 + 2、快照
//! 24 + 11 + 2（图标档两枚常量的规格锚住 src 模块单测，不计入本文件）。
//!
//! C 组 a11y 实测结论：`WidgetInfo::selected(Role::Button, …)` 组合框架
//! 透传成立——`accesskit_node().role()` == Button、`toggled()` ==
//! Some(False/True) 随态读回、label 直传（egui-0.38.1 response.rs:1063-1072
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
use egui::accesskit::Role;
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

// ---------------------------------------------------------------------------
// 图标档：toggle_button_icon / toggle_button_icon_only / pill_button_icon /
// pill_button_icon_only——断言 G 6 + A 4 + C 2 = 12 条 + 补充回归锚 2 条
// + 快照 13 张（定稿 11 张 + 盲区补张 2 张，t1t2 合审 C-5 / C-6）。
//
// 测试先行口径（断言先于实现落盘）：G2 / G5 / A1 / C1 / C2 五条锚「结构
// 正确性与行为继承」，最小桩期即绿、不充当新功能的红证据；G1 / G3 /
// G4 / G6 / A2 / A3 / A4 七条与定稿 11 张快照在最小桩期红（红因 = 宽度
// 缺图标分量 / 纯图标钉宽缺失 / label 未接 tip / tooltip 未挂 / 缺基线）。
// 图标档两枚常量（16 / 8）的规格锚住 src 模块单测。补充回归锚 2 条
// （纯图标钮 / 空文本退化钮的 role 与 Toggled 通道）是实现落地后补的
// 回归锚——单列，不计入图标档新功能条目。盲区补张 2 张同为实现落地后
// 补（单列）：空文本退化态（图标居中、无幽灵间距——宽度面不可判，只有
// 像素比对能抓住「退化臂被删」）/ 窄容器截断（文字元件的 shrink 生效
// ——删掉则无人截断）。
//
// 夹具豁免面：kittest 的无名控件检查缺省开启，对无无障碍名的可交互
// 控件 panic，检查在 run() 收敛后与每次快照前执行、先于断言。实现态
// 只有一类钮无名——混排入口传空文本的退化钮（设计行为：label 空串、
// egui 不写节点 label）。含它的夹具关闭检查，是唯一的长期豁免面：
// - G6 / 退化钮回归锚（载体 A：harness 按 IconContent::EmptyText 关闭
//   检查）
// - 退化态快照 tb-icon-empty-dark-rest（快照 harness 显式关闭检查）
// 其余夹具检查照开、走缺省：纯图标钮 label = tip 有名（G3 / G4 / A2 /
// A3 / A4 / C2 / 纯图标钮回归锚、载体 I 内联行、icon-only 快照 5 张），
// 混排钮 label = 文字有名。检查开着是第二道防线——label 与 tooltip 都丢
// （钮落到无名）时才在断言之前就 panic（㊸ t3t4-r1 M-3 实测收窄：只丢
// label 时名字由 tooltip 通道补上，检查不响）。
// **新增或修改夹具须逐一核对豁免面**：只有夹具含空文本退化钮才关检查；
// 钮有名的夹具不得关。
//
// 驱动口径：icon-only 条目统一 query_by_role(Role::Button) 驱动。最小桩期
// 纯图标钮 label 未写（egui 对空 label 不写节点、get_by_label 查无），
// 统一按角色驱动是为了桩期与终版驱动一致——现实现 label = tip，按角色
// 驱动照常成立。query_by_role 遇两个及以上匹配同样 panic——同框多件的
// 载体（W 两件 / I 三件）rect 由闭包写进 state 取，不走节点查询。
// ---------------------------------------------------------------------------

/// 图标档夹具的内容形态：四入口 + 混排入口传空文本的退化态。
#[derive(Clone, Copy)]
enum IconContent {
    /// 混排：图标 + 文字「下载」（toggle_button_icon / pill_button_icon）
    Mixed,
    /// 纯图标：图标 + tip「刷新」（toggle_button_icon_only /
    /// pill_button_icon_only）
    Glyph,
    /// 混排入口传空文本（退化态）
    EmptyText,
}

/// 单件图标档钮的构造闭包（图标档各 harness 共用）：`pill` 选方角 / 胶囊
/// 家族，内容对与 demo 同款（DOWNLOAD +「下载」/ REFRESH +「刷新」）。
fn icon_button(
    pill: bool,
    content: IconContent,
) -> impl Fn(&mut egui::Ui, &mut bool) -> egui::Response {
    move |ui, checked| match (pill, content) {
        (false, IconContent::Mixed) => {
            egui_fluent2::toggle_button_icon(ui, checked, egui_fluent2::icon::DOWNLOAD, "下载")
        }
        (false, IconContent::Glyph) => {
            egui_fluent2::toggle_button_icon_only(ui, checked, egui_fluent2::icon::REFRESH, "刷新")
        }
        (false, IconContent::EmptyText) => {
            egui_fluent2::toggle_button_icon(ui, checked, egui_fluent2::icon::DOWNLOAD, "")
        }
        (true, IconContent::Mixed) => {
            egui_fluent2::pill_button_icon(ui, checked, egui_fluent2::icon::DOWNLOAD, "下载")
        }
        (true, IconContent::Glyph) => {
            egui_fluent2::pill_button_icon_only(ui, checked, egui_fluent2::icon::REFRESH, "刷新")
        }
        (true, IconContent::EmptyText) => {
            egui_fluent2::pill_button_icon(ui, checked, egui_fluent2::icon::DOWNLOAD, "")
        }
    }
}

/// 图标档行为 harness（载体 A）：窗 280×80 + install_styles，state =
/// (checked, changed 帧计数)——现役 `click_harness` 同构。无名控件检查走
/// 缺省（本 harness 只承载有名钮）。
fn icon_click_harness(
    pill: bool,
    content: IconContent,
) -> egui_kittest::Harness<'static, (bool, u32)> {
    let button = icon_button(pill, content);
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, (checked, changed_count)| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = button(ui, checked);
                    if resp.changed() {
                        *changed_count += 1;
                    }
                });
            },
            (false, 0),
        )
}

/// 图标档单态 harness（载体 A）：state = checked（a11y 读回 / 几何 / 键盘
/// 驱动用）——现役 `keyboard_harness` 同构。无名控件检查：只有空文本
/// 退化钮关闭（无名是设计行为——载体 A 的唯一豁免变体，见节头）；纯图标
/// 钮 label = tip、混排钮 label = 文字，都有名，走 kittest 缺省。
fn icon_state_harness(pill: bool, content: IconContent) -> egui_kittest::Harness<'static, bool> {
    let button = icon_button(pill, content);
    let builder = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 80.0))
        .with_context_setup(egui_fluent2::install_styles);
    let builder = match content {
        IconContent::EmptyText => builder.with_accessibility_check(false),
        _ => builder,
    };
    builder.build_ui_state(
        move |ui, checked| {
            egui::CentralPanel::default().show(ui, |ui| {
                button(ui, checked);
            });
        },
        false,
    )
}

/// 图标档宽度探针 harness（载体 W）：窗 280×160，item_spacing 归零，同框
/// 用 `layout_no_wrap` 实量图标 galley 宽（16 号）与文本 galley 宽
/// （14 号），并建两件混排钮取 rect——现役 `width_probe_harness` 同法
/// 扩展。字号 16.0 / 14.0 为规格值硬编码（值前置解耦：不从实现常量
/// 取数）。state = (图标 galley 宽 / 文本 galley 宽 / 混排 tb 宽 / 混排
/// tb 高 / 混排 pb 宽 / 混排 pb 高)。
fn icon_width_probe_harness() -> egui_kittest::Harness<'static, (f32, f32, f32, f32, f32, f32)> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 160.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, (icon_w, text_w, tb_w, tb_h, pb_w, pb_h)| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.scope(|ui| {
                        ui.style_mut().spacing.item_spacing = egui::Vec2::ZERO;
                        let icon_galley = ui.painter().layout_no_wrap(
                            egui_fluent2::icon::DOWNLOAD.to_string(),
                            FontId::proportional(16.0),
                            egui::Color32::WHITE,
                        );
                        *icon_w = icon_galley.size().x;
                        let text_galley = ui.painter().layout_no_wrap(
                            "下载".to_owned(),
                            FontId::proportional(14.0),
                            egui::Color32::WHITE,
                        );
                        *text_w = text_galley.size().x;
                        let mut a = false;
                        let tb = egui_fluent2::toggle_button_icon(
                            ui,
                            &mut a,
                            egui_fluent2::icon::DOWNLOAD,
                            "下载",
                        );
                        *tb_w = tb.rect.width();
                        *tb_h = tb.rect.height();
                        let mut b = false;
                        let pb = egui_fluent2::pill_button_icon(
                            ui,
                            &mut b,
                            egui_fluent2::icon::DOWNLOAD,
                            "下载",
                        );
                        *pb_w = pb.rect.width();
                        *pb_h = pb.rect.height();
                    });
                });
            },
            (0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        )
}

/// 内联对照 harness（载体 I）：窗 280×120，CentralPanel 内裸放
/// `toggle_button(ui, &mut a, "Toggle")`（行 1）+ `ui.horizontal` 三钮行
/// （行 2：同文本原钮 + 混排 + 纯图标——gallery 交互行同款组成）。
/// state 记两钮 rect（裸放 / 包裹）。无名控件检查照开——行内三钮都有名
/// （原钮与混排钮 label = 文字、纯图标钮 label = tip）。
fn inline_row_harness() -> egui_kittest::Harness<'static, (egui::Rect, egui::Rect)> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(280.0, 120.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, (bare_rect, wrapped_rect)| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let mut a = false;
                    *bare_rect = egui_fluent2::toggle_button(ui, &mut a, "Toggle").rect;
                    ui.horizontal(|ui| {
                        let mut b = false;
                        *wrapped_rect = egui_fluent2::toggle_button(ui, &mut b, "Toggle").rect;
                        let mut c = false;
                        egui_fluent2::toggle_button_icon(
                            ui,
                            &mut c,
                            egui_fluent2::icon::DOWNLOAD,
                            "下载",
                        );
                        let mut d = false;
                        egui_fluent2::toggle_button_icon_only(
                            ui,
                            &mut d,
                            egui_fluent2::icon::REFRESH,
                            "刷新",
                        );
                    });
                });
            },
            (egui::Rect::NOTHING, egui::Rect::NOTHING),
        )
}

// ---- G 组：几何（断言）----

/// G1：混排档几何（方角件）——高 == 32（BUTTON_HEIGHT）；宽 == 图标
/// galley 宽 + 文本 galley 宽 + 8（图标-文字间距）+ 22（2×
/// BUTTON_PADDING.x）。两个 galley 宽由载体 W 运行时实量——断言钉组合
/// 结构（间距 + 内距），不钉字形 advance（随字体模式变：系统 16.00 /
/// 内置替换形）。
#[test]
fn g1_mixed_width_is_glyph_plus_text_plus_gap_plus_padding() {
    let mut harness = icon_width_probe_harness();
    harness.run();
    let (icon_gal_w, text_gal_w, tb_w, tb_h, _, _) = *harness.state();
    assert_eq!(tb_h, H, "混排档高 = BUTTON_HEIGHT 32");
    assert_eq!(
        tb_w,
        icon_gal_w + text_gal_w + 8.0 + W_PAD_TOTAL,
        "混排档宽 = 图标 galley 宽 + 文本 galley 宽 + 图标-文字间距 8 + BUTTON_PADDING.x×2"
    );
}

/// G2：混排档两件同构（同 glyph 同文本）——胶囊件 rect 宽高与方角件
/// 相等（载体 W 同框；胶囊圆角不影响布局，现役 A2 同构锚同法）。结构
/// 锚：常驻防两件布局漂移。
#[test]
fn g2_pill_mixed_same_size_as_toggle_mixed() {
    let mut harness = icon_width_probe_harness();
    harness.run();
    let (_, _, tb_w, tb_h, pb_w, pb_h) = *harness.state();
    assert_eq!(pb_w, tb_w, "同 glyph 同文本两件 rect 宽相等");
    assert_eq!(pb_h, tb_h, "同 glyph 同文本两件 rect 高相等");
}

/// G3：纯图标档几何（方角件）——rect == (38, 32) 逐值。38 是规格值
/// 字面（16 号图标 + 2×11 水平内距；断言不引用实现常量——否则字号
/// 变异会被断言跟随而逃逸）。载体 A 标准形态（纯图标钮 label = tip 有名，
/// 无名控件检查照开）+ query_by_role 驱动。
#[test]
fn g3_pure_glyph_toggle_is_38x32() {
    let mut harness = icon_state_harness(false, IconContent::Glyph);
    harness.run();
    let rect = harness.query_by_role(Role::Button).unwrap().rect();
    assert_eq!(rect.width(), 38.0, "纯图标档宽 = 38（16 号图标 + 2×11）");
    assert_eq!(rect.height(), H, "纯图标档高 = BUTTON_HEIGHT 32");
}

/// G4：纯图标档几何（胶囊件）——rect == (38, 32) 逐值（同 G3，胶囊件
/// 面）。载体 A 标准形态 + query_by_role 驱动。
#[test]
fn g4_pure_glyph_pill_is_38x32() {
    let mut harness = icon_state_harness(true, IconContent::Glyph);
    harness.run();
    let rect = harness.query_by_role(Role::Button).unwrap().rect();
    assert_eq!(
        rect.width(),
        38.0,
        "纯图标档胶囊件宽 = 38（16 号图标 + 2×11）"
    );
    assert_eq!(rect.height(), H, "纯图标档胶囊件高 = BUTTON_HEIGHT 32");
}

/// G5：内联原钮同位（gallery 把图标钮内联进交互行的结构性前提）——
/// 载体 I 中裸放钮与 horizontal 包裹钮（同文本）left / width / height
/// 逐值相等，两钮 top 差 == 40.0（32 + 行距 8 = item_spacing.y 家族
/// 覆盖值——改项距即红，哨兵语义）。结构锚：常驻防 egui 横排布局
/// 行为变化静默破坏原钮位置。
#[test]
fn g5_inline_wrapped_button_keeps_bare_position() {
    let mut harness = inline_row_harness();
    harness.run();
    let (bare, wrapped) = *harness.state();
    assert_eq!(bare.left(), wrapped.left(), "包裹层不引入 x 偏移");
    assert_eq!(bare.width(), wrapped.width(), "同文本两钮宽相等");
    assert_eq!(bare.height(), wrapped.height(), "同文本两钮高相等");
    assert_eq!(
        wrapped.top() - bare.top(),
        40.0,
        "两行各占一行：top 差 = 32 + item_spacing.y 8（行距恰一行）"
    );
}

/// G6：混排入口传空文本的退化态——rect == (38, 32)（退化面与纯图标档
/// 几何等同），节点 label 为 None（egui 对空 label 不写入节点——读屏
/// 无名字的节点面真表现，非 Some("")）。载体 A 豁免变体（退化钮无名）
/// 配 query_by_role 驱动。
#[test]
fn g6_empty_text_degrades_to_pure_glyph_geometry() {
    let mut harness = icon_state_harness(false, IconContent::EmptyText);
    harness.run();
    let node = harness.query_by_role(Role::Button).unwrap();
    let rect = node.rect();
    assert_eq!(rect.width(), 38.0, "空文本退化面宽 = 纯图标档同款 38");
    assert_eq!(rect.height(), H, "空文本退化面高 = BUTTON_HEIGHT 32");
    assert!(
        node.accesskit_node().label().is_none(),
        "空文本退化钮读屏无名字（节点不写 label）"
    );
}

// ---- A 组：a11y / tooltip（断言）----

/// A1：混排档无障碍三面——role == Button；toggled() == Some(False)
/// （起步读，翻转通道归 C1）；label ==「下载」且不含图标码位
/// '\u{E896}'（label 通道与显示串分离）。标准载体（混排 label 非空，
/// 检查照开）。纯净锚：常驻防「label = 显示串」回归。
#[test]
fn a_mixed_a11y_role_toggled_label_is_pure_text() {
    let mut harness = icon_state_harness(false, IconContent::Mixed);
    harness.run();
    let node = harness.get_by_label("下载").accesskit_node();
    assert_eq!(node.role(), Role::Button, "混排档 role = Button");
    assert_eq!(
        node.toggled(),
        Some(Toggled::False),
        "起步未选中 → Toggled::False"
    );
    assert_eq!(
        node.label().as_deref(),
        Some("下载"),
        "混排档 label = 纯文字"
    );
    assert!(
        !node.label().as_deref().unwrap().contains('\u{E896}'),
        "混排档 label 不得混入图标码位"
    );
}

/// A2：纯图标档名（方角件）——label == tip「刷新」（tip 直通无障碍名）。
/// 载体 A 标准形态 + query_by_role 驱动；本条直读节点 label。
#[test]
fn a_pure_glyph_toggle_label_is_tip() {
    let mut harness = icon_state_harness(false, IconContent::Glyph);
    harness.run();
    let node = harness.query_by_role(Role::Button).unwrap();
    assert_eq!(
        node.accesskit_node().label().as_deref(),
        Some("刷新"),
        "纯图标档 label = tip"
    );
}

/// A3：纯图标档名（胶囊件抽样）——label == tip「刷新」。
#[test]
fn a_pure_glyph_pill_label_is_tip() {
    let mut harness = icon_state_harness(true, IconContent::Glyph);
    harness.run();
    let node = harness.query_by_role(Role::Button).unwrap();
    assert_eq!(
        node.accesskit_node().label().as_deref(),
        Some("刷新"),
        "纯图标档胶囊件 label = tip"
    );
}

/// A4：纯图标档 tooltip——hover 后推进 4 帧（tooltip 延迟链收敛，
/// command_bar 的 a11y_tooltip_label_visibility_rule 同口径）→
/// Role::Tooltip 节点存在，且弹层文字 == tip（带「刷新」名的节点 = 钮 +
/// 弹层标签两处——弹层文字断言是实现落地后补的加固，单列）。载体 A
/// 标准形态 + query_by_role 驱动。
#[test]
fn a_pure_glyph_toggle_hover_shows_tooltip() {
    let mut harness = icon_state_harness(false, IconContent::Glyph);
    harness.run();
    harness.query_by_role(Role::Button).unwrap().hover();
    for _ in 0..4 {
        harness.run();
    }
    assert!(
        harness.query_by_role(Role::Tooltip).is_some(),
        "纯图标档 hover 应挂 tooltip 节点"
    );
    assert_eq!(
        harness.query_all_by_label("刷新").count(),
        2,
        "tooltip 弹层文字 = tip（钮 + 弹层标签两处带「刷新」名）"
    );
}

/// 补充回归锚（纯图标档）：role == Button、Toggled 通道随态——起步
/// Some(False)，点击后 Some(True)；tooltip 弹层挂在其后不冲掉两者。
/// 载体 A 标准形态 + query_by_role 驱动。回归锚单列，不计入图标档新
/// 功能条目。
#[test]
fn a_pure_glyph_toggle_role_and_toggled_channel() {
    let mut harness = icon_state_harness(false, IconContent::Glyph);
    harness.run();
    {
        let node = harness.query_by_role(Role::Button).unwrap();
        assert_eq!(
            node.accesskit_node().role(),
            Role::Button,
            "纯图标档 role = Button"
        );
        assert_eq!(
            node.accesskit_node().toggled(),
            Some(Toggled::False),
            "纯图标档起步未选中 → Toggled::False"
        );
    }
    harness.query_by_role(Role::Button).unwrap().click();
    harness.run();
    let node = harness.query_by_role(Role::Button).unwrap();
    assert_eq!(
        node.accesskit_node().role(),
        Role::Button,
        "点击后 role 仍 = Button"
    );
    assert_eq!(
        node.accesskit_node().toggled(),
        Some(Toggled::True),
        "纯图标档点击后 Toggled::True"
    );
}

/// 补充回归锚（混排入口传空文本的退化钮）：无名但节点在——role ==
/// Button、label 为 None、Toggled 通道随态（起步 Some(False)，点击后
/// Some(True)）。载体 A 豁免变体（退化钮无名——harness 按
/// IconContent::EmptyText 关检查）+ query_by_role 驱动。回归锚单列。
#[test]
fn a_empty_text_toggle_role_and_toggled_channel() {
    let mut harness = icon_state_harness(false, IconContent::EmptyText);
    harness.run();
    {
        let node = harness.query_by_role(Role::Button).unwrap();
        assert_eq!(
            node.accesskit_node().role(),
            Role::Button,
            "退化钮 role = Button"
        );
        assert!(
            node.accesskit_node().label().is_none(),
            "退化钮无名（节点不写 label）"
        );
        assert_eq!(
            node.accesskit_node().toggled(),
            Some(Toggled::False),
            "退化钮起步未选中 → Toggled::False"
        );
    }
    harness.query_by_role(Role::Button).unwrap().click();
    harness.run();
    let node = harness.query_by_role(Role::Button).unwrap();
    assert_eq!(
        node.accesskit_node().role(),
        Role::Button,
        "点击后 role 仍 = Button"
    );
    assert_eq!(
        node.accesskit_node().toggled(),
        Some(Toggled::True),
        "退化钮点击后 Toggled::True"
    );
}

// ---- C 组：行为（断言）----

/// C1：混排档点击翻转——起步 false，两连点 → true → false；每次翻转帧
/// changed() 置位（计数 == 2）。标准载体 + get_by_label 驱动（混排
/// label 非空）。行为继承锚：常驻防变体入口绕过共享内核。
#[test]
fn c_mixed_click_toggles_and_counts_changed() {
    let mut harness = icon_click_harness(false, IconContent::Mixed);
    harness.get_by_label("下载").click();
    harness.run();
    assert_eq!(
        *harness.state(),
        (true, 1),
        "混排档第一次点击：翻为 true，changed() 置位"
    );
    harness.get_by_label("下载").click();
    harness.run();
    assert_eq!(
        *harness.state(),
        (false, 2),
        "混排档第二次点击：翻回 false，changed() 计数 2"
    );
}

/// C2：纯图标档点击 + 键盘抽验——click() → true；Tab 聚焦 + Space →
/// false（驱动序 click → Tab → Space，后两键同帧入队）。载体 A 标准形态，
/// query_by_role 驱动。行为继承锚：常驻防纯图标入口绕过共享内核或
/// 键盘链断。
#[test]
fn c_pure_glyph_toggle_click_and_space() {
    let mut harness = icon_state_harness(false, IconContent::Glyph);
    harness.run();
    harness.query_by_role(Role::Button).unwrap().click();
    harness.run();
    assert!(*harness.state(), "纯图标档点击后 checked = true");
    harness.key_press(egui::Key::Tab);
    harness.key_press(egui::Key::Space);
    harness.run();
    assert!(!*harness.state(), "Tab 聚焦 + Space 后翻回 false");
}

// ---------------------------------------------------------------------------
// 图标档快照：TB 混排 4 张 + TB 纯图标 3 张 + PB 混排 2 张 + PB 纯图标
// 2 张 = 定稿 11 张，另盲区补张 2 张（t1t2 合审 C-5 / C-6，只增不占定稿
// 编号）——合计 13 张。函数名统一含 icon——更新模式按名字过滤的依据
// （现役 24 个快照测试名不含该词；本节断言测试名亦不含该词）。定稿
// 11 张名字过滤恰只命中 11 条；补张 2 条随「icon」过滤一并命中，单张
// 重生须用更长的名字过滤。驱动口径同现役快照矩阵节；无名控件检查走
// 缺省（定稿 11 张的钮都有名），只有退化态补张关闭（退化钮无名）。
// ---------------------------------------------------------------------------

/// 图标档快照 harness：`tb_snap_harness` 同构——`pill` × `icon_only` 选
/// 四入口之一，内容对 DOWNLOAD +「下载」/ REFRESH +「刷新」；`checked`
/// 直落初始态 / `disabled` 外层断交互包裹。
fn icon_snap_harness(
    theme: egui::Theme,
    pill: bool,
    icon_only: bool,
    checked: bool,
    disabled: bool,
) -> egui_kittest::Harness<'static, ()> {
    let button = icon_button(
        pill,
        if icon_only {
            IconContent::Glyph
        } else {
            IconContent::Mixed
        },
    );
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
                        button(ui, &mut on);
                    });
                });
            },
            (),
        )
}

// ---- TB 混排 4 张 ----

#[test]
fn snapshot_tb_icon_dark_rest() {
    snap(
        icon_snap_harness(egui::Theme::Dark, false, false, false, false),
        "tb-icon-dark-rest",
    );
}

#[test]
fn snapshot_tb_icon_dark_checked() {
    snap(
        icon_snap_harness(egui::Theme::Dark, false, false, true, false),
        "tb-icon-dark-checked",
    );
}

#[test]
fn snapshot_tb_icon_dark_disabled() {
    snap(
        icon_snap_harness(egui::Theme::Dark, false, false, false, true),
        "tb-icon-dark-disabled",
    );
}

#[test]
fn snapshot_tb_icon_light_rest() {
    snap(
        icon_snap_harness(egui::Theme::Light, false, false, false, false),
        "tb-icon-light-rest",
    );
}

// ---- TB 纯图标 3 张 ----

#[test]
fn snapshot_tb_icon_only_dark_rest() {
    snap(
        icon_snap_harness(egui::Theme::Dark, false, true, false, false),
        "tb-icon-only-dark-rest",
    );
}

#[test]
fn snapshot_tb_icon_only_dark_checked() {
    snap(
        icon_snap_harness(egui::Theme::Dark, false, true, true, false),
        "tb-icon-only-dark-checked",
    );
}

#[test]
fn snapshot_tb_icon_only_light_rest() {
    snap(
        icon_snap_harness(egui::Theme::Light, false, true, false, false),
        "tb-icon-only-light-rest",
    );
}

// ---- PB 混排 2 张 ----

#[test]
fn snapshot_pb_icon_dark_rest() {
    snap(
        icon_snap_harness(egui::Theme::Dark, true, false, false, false),
        "pb-icon-dark-rest",
    );
}

#[test]
fn snapshot_pb_icon_dark_checked() {
    snap(
        icon_snap_harness(egui::Theme::Dark, true, false, true, false),
        "pb-icon-dark-checked",
    );
}

// ---- PB 纯图标 2 张 ----

#[test]
fn snapshot_pb_icon_only_dark_rest() {
    snap(
        icon_snap_harness(egui::Theme::Dark, true, true, false, false),
        "pb-icon-only-dark-rest",
    );
}

#[test]
fn snapshot_pb_icon_only_dark_checked() {
    snap(
        icon_snap_harness(egui::Theme::Dark, true, true, true, false),
        "pb-icon-only-dark-checked",
    );
}

// ---------------------------------------------------------------------------
// 盲区补张 2 张（t1t2 合审 C-5 / C-6——只增，不占定稿编号，单列）：两张
// 守的都是「几何断言抓不到、只有像素比对能抓住」的实现细节。
// ---------------------------------------------------------------------------

/// 退化态快照 harness：混排入口传空文本的退化钮（方角件，dark 未选中
/// 直拍）。退化钮无名是设计行为——关闭无名控件检查（与 G6 / 退化钮回归
/// 锚同一长期豁免面）。
fn empty_text_snap_harness() -> egui_kittest::Harness<'static, ()> {
    let button = icon_button(false, IconContent::EmptyText);
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(egui::Theme::Dark)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .with_accessibility_check(false)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let mut on = false;
                    let _ = button(ui, &mut on);
                });
            },
            (),
        )
}

/// 窄容器截断快照 harness：混排钮（方角件，dark 未选中直拍）放进宽 46
/// 的横排子 Ui，全局换行模式设 Truncate——钮自然宽 52 大于容器宽 46，
/// 文字元件的 shrink 生效、截断落在文字上。不设 Truncate 时这种不换行
/// 横排子 Ui 的换行模式是 Extend，不触发截断。
fn narrow_truncate_snap_harness() -> egui_kittest::Harness<'static, ()> {
    let button = icon_button(false, IconContent::Mixed);
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(280.0, 80.0))
        .with_theme(egui::Theme::Dark)
        .allow_missing_glyphs()
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            // egui 0.38 无 Context::style_mut，双主题同改走 all_styles_mut
            ctx.all_styles_mut(|style| style.wrap_mode = Some(egui::TextWrapMode::Truncate));
        })
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            move |ui, _| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(46.0, 40.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let mut on = false;
                            let _ = button(ui, &mut on);
                        },
                    );
                });
            },
            (),
        )
}

/// 盲区补张 1（C-5）：空文本退化态——图标在 38 宽钮内居中（单图标元件、
/// 无幽灵间距）。守「退化臂被删（空文本走双元件）」：那种形态下钮宽仍
/// 恰等 38（替换形 advance 8 + 幽灵间距 8 + 内距 22），G6 的宽度断言抓
/// 不到，但图标左移 4px——只有像素比对能抓住。
#[test]
fn snapshot_tb_icon_empty_dark_rest() {
    snap(empty_text_snap_harness(), "tb-icon-empty-dark-rest");
}

/// 盲区补张 2（C-6）：窄容器截断——图标完好、文字换成省略号（文字元件
/// 显式 shrink 生效，截断落在文字上）。守「文字元件的 shrink 被删」：
/// 那时 egui 把首个文本元件（图标）标为收缩元件，内置字体链下图标与
/// 文字都不截、钮保持自然宽 52 溢出容器——画面不同即红。
#[test]
fn snapshot_tb_icon_dark_narrow_truncate() {
    snap(
        narrow_truncate_snap_harness(),
        "tb-icon-dark-narrow-truncate",
    );
}
