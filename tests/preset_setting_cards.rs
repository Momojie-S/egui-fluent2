//! 预装档设置卡六组装函数断言 + 快照（迭代㉖——规格权威
//! .temp/changes/2026-11-20-preset-setting-cards/10-preset-cards.md 测试面
//! 表；值前置照表逐字）。
//!
//! 测试落点申报：组装件测试归本新文件（setting_card.rs 既有测试是卡本体
//! 规格面，组装件是家族 API 面——体量与内聚两向权衡，主控申报项）。
//!
//! 确定性来源与 button.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / RENDER_LOCK 快照串行 / with_step_dt 淡入收敛）；
//! 宽窗 520 保证横排成立（available ≈488 ≥ WRAP_THRESHOLD 476）、420 稳
//! 翻换向（setting_card.rs 测试先例同口径）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备全局串行（button.rs 家规）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// combo 选项值（本地类型——combo_box 泛型要求 PartialEq + Clone）
#[derive(PartialEq, Clone, Debug)]
enum Choice {
    Red,
    Green,
    Blue,
}

/// 组装件状态袋（六件信号旗标 + 立即式持态——闭包字段不相交借用，
/// setting_card.rs CardState 先例同构）
#[derive(Default)]
struct CardState {
    checked: bool,
    switch_changed: bool,
    value: f32,
    slider_changed: bool,
    push_clicked: bool,
    primary_clicked: bool,
    link_clicked: bool,
    combo_choice: Option<Choice>,
    combo_body_clicked: bool,
}

// ---------------------------------------------------------------------------
// harness（六件各自构造；签名逐字照 API 草案——存在性即编译）
// ---------------------------------------------------------------------------

fn build_switch(initial: bool) -> egui_kittest::Harness<'static, CardState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        // 纯开关无文本参数（PC-3 无伴随文本）——可访问性名检查关闭
        // （caption/slider 先例同口径）
        .with_accessibility_check(false)
        .with_size(egui::vec2(520.0, 300.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut CardState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = egui_fluent2::switch_setting_card(
                        ui,
                        "开关卡",
                        Some("连接与同步"),
                        Some(egui_fluent2::icon::SETTINGS),
                        &mut state.checked,
                    );
                    // 返回内件 Response（PC-2——changed()/clicked() 双通道）
                    let _: &egui::Response = &resp;
                    if resp.changed() {
                        state.switch_changed = true;
                    }
                });
            },
            CardState {
                checked: initial,
                ..CardState::default()
            },
        )
}

fn build_range(step: f32, initial: f32) -> egui_kittest::Harness<'static, CardState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        // 滑杆无文本参数（值标签是独立 Label 非滑杆 a11y 名）——检查关闭
        //（slider 测试先例同口径）
        .with_accessibility_check(false)
        .with_size(egui::vec2(520.0, 300.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut CardState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = egui_fluent2::range_setting_card(
                        ui,
                        "亮度",
                        Some("拖动调节"),
                        Some(egui_fluent2::icon::BRIGHTNESS),
                        &mut state.value,
                        0.0..=100.0,
                        step,
                    );
                    if resp.changed() {
                        state.slider_changed = true;
                    }
                });
            },
            CardState {
                value: initial,
                ..CardState::default()
            },
        )
}

fn build_push() -> egui_kittest::Harness<'static, CardState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(520.0, 300.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut CardState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = egui_fluent2::push_setting_card(
                        ui,
                        "账户",
                        Some("管理登录选项"),
                        Some(egui_fluent2::icon::PAGE),
                        "管理",
                    );
                    if resp.clicked() {
                        state.push_clicked = true;
                    }
                });
            },
            CardState::default(),
        )
}

fn build_primary() -> egui_kittest::Harness<'static, CardState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(520.0, 300.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut CardState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = egui_fluent2::primary_push_setting_card(
                        ui,
                        "订阅",
                        Some("选择方案"),
                        Some(egui_fluent2::icon::ADD),
                        "升级",
                    );
                    if resp.clicked() {
                        state.primary_clicked = true;
                    }
                });
            },
            CardState::default(),
        )
}

fn build_hyperlink() -> egui_kittest::Harness<'static, CardState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(520.0, 300.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut CardState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = egui_fluent2::hyperlink_setting_card(
                        ui,
                        "帮助",
                        Some("文档与支持"),
                        Some(egui_fluent2::icon::GLOBE),
                        "打开帮助文档",
                    );
                    if resp.clicked() {
                        state.link_clicked = true;
                    }
                });
            },
            CardState::default(),
        )
}

fn build_combo() -> egui_kittest::Harness<'static, CardState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(520.0, 400.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut CardState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    // G8：combo_box 返回 () 无内件 Response——组装函数返回
                    // 本体 Response（静态卡恒无交互语义）
                    let body = egui_fluent2::combo_box_setting_card(
                        ui,
                        "语言",
                        Some("界面显示语言"),
                        Some(egui_fluent2::icon::GLOBE),
                        &mut state.combo_choice,
                        "选择一个语言",
                        [
                            (Choice::Red, "红色"),
                            (Choice::Green, "绿色"),
                            (Choice::Blue, "蓝色"),
                        ],
                    );
                    if body.clicked() {
                        state.combo_body_clicked = true;
                    }
                });
            },
            CardState::default(),
        )
}

/// 六件同窗排布 harness（存在性 + 返回类型编译期断言载体）
fn build_all_six() -> egui_kittest::Harness<'static, CardState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false) // 含纯开关/滑杆无文本件——先例口径
        .with_size(egui::vec2(520.0, 640.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state: &mut CardState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let r1: egui::Response = egui_fluent2::switch_setting_card(
                        ui,
                        "开关卡",
                        None::<&str>,
                        Some(egui_fluent2::icon::SETTINGS),
                        &mut state.checked,
                    );
                    let r2: egui::Response = egui_fluent2::range_setting_card(
                        ui,
                        "亮度",
                        None::<&str>,
                        None::<char>,
                        &mut state.value,
                        0.0..=100.0,
                        1.0,
                    );
                    let r3: egui::Response = egui_fluent2::push_setting_card(
                        ui,
                        "账户",
                        None::<&str>,
                        None::<char>,
                        "管理",
                    );
                    let r4: egui::Response = egui_fluent2::primary_push_setting_card(
                        ui,
                        "订阅",
                        None::<&str>,
                        None::<char>,
                        "升级",
                    );
                    let r5: egui::Response = egui_fluent2::hyperlink_setting_card(
                        ui,
                        "帮助",
                        None::<&str>,
                        None::<char>,
                        "打开帮助文档",
                    );
                    let r6: egui::Response = egui_fluent2::combo_box_setting_card(
                        ui,
                        "语言",
                        None::<&str>,
                        None::<char>,
                        &mut state.combo_choice,
                        "选择一个语言",
                        [
                            (Choice::Red, "红色"),
                            (Choice::Green, "绿色"),
                            (Choice::Blue, "蓝色"),
                        ],
                    );
                    // 六返回值可形参绑定 egui::Response（返回面编译期断言
                    // ——PC-2 内件五件 + combo 本体）
                    let _ = (r1, r2, r3, r4, r5, r6);
                });
            },
            CardState::default(),
        )
}

// ---------------------------------------------------------------------------
// 断言（10-preset-cards.md 测试面表逐条——层 1）
// ---------------------------------------------------------------------------

/// 值前置：RANGE_VALUE_LABEL_SPACING = 6.0（qfw :216 直译——本迭代唯一
/// 新增常量）。
#[test]
fn range_value_label_spacing_is_6() {
    assert_eq!(egui_fluent2::RANGE_VALUE_LABEL_SPACING, 6.0);
}

/// 六组装函数存在、返回 Response（编译期 + 运行期双证——六件同窗排布）。
#[test]
fn six_functions_exist_and_run() {
    let mut harness = build_all_six();
    // 六件同窗共存零 panic 即运行期证（Group 节点六件各一——多匹配不可
    // 唯一查询，逐件唯一命中由 six_card_bodies_are_static_groups 单件
    // harness 承担）
    harness.run();
    assert!(
        harness.query_by_label("管理").is_some(),
        "六件共存下 push 内件应落位"
    );
}

/// switch 点击 → `*checked` 翻转 + changed()（toggle 现役 mark_changed）。
#[test]
fn switch_click_flips_checked_and_reports_changed() {
    let mut harness = build_switch(false);
    harness.get_by_role(Role::Switch).click();
    harness.run();
    assert!(harness.state().checked, "点击后 checked 应写回 true");
    assert!(harness.state().switch_changed, "Response.changed() 应置位");
    harness.get_by_role(Role::Switch).click();
    harness.run();
    assert!(!harness.state().checked, "再点击应翻回 false（双态往返）");
}

/// range 拖动 → changed() + `*value` 更新 + 值标签文本可读且随动
/// （kittest 文本通道——整数步进渲染无小数点）。
#[test]
fn range_drag_updates_value_and_label() {
    let mut harness = build_range(1.0, 50.0);
    harness.run();
    // 初值标签「50」（f32 Display 最短表示：整数步进无小数点）
    assert!(
        harness.query_by_label("50").is_some(),
        "值标签应显示 Display 直出文本「50」"
    );
    let rect = harness.get_by_role(Role::Slider).rect();
    // 拖到行程 25% 处（thumb 外圈 22 内缩同 slider 测试先例——行程映射
    //两端各内缩 11；此处点轨道即跳值）
    let x = rect.left() + 11.0 + (rect.width() - 22.0) * 0.25;
    harness.drag_at(egui::pos2(x, rect.center().y));
    harness.run();
    assert!(harness.state().slider_changed, "拖动后 changed() 应置位");
    assert!(
        (harness.state().value - 25.0).abs() < 1.0,
        "拖到行程 25% 后 value ≈ 25，实际 {}",
        harness.state().value
    );
    let new_label = format!("{}", harness.state().value);
    assert!(
        harness.query_by_label(&new_label).is_some(),
        "值标签应随拖动刷新为「{new_label}」"
    );
    assert!(
        harness.query_by_label("50").is_none(),
        "旧值标签「50」不应残留（值随拖动实时刷新）"
    );
}

/// 值标签 Display 两档之二：step=0.5 值 0.5 渲染含小数「0.5」。
#[test]
fn range_half_step_renders_decimal() {
    let mut harness = build_range(0.5, 0.5);
    harness.run();
    assert!(
        harness.query_by_label("0.5").is_some(),
        "小数步进值标签应含小数（Display 语义「0.5」）"
    );
}

/// push / primary clicked()（内件 Response——唯一信号通道）。
#[test]
fn push_and_primary_click_fire() {
    let mut push = build_push();
    push.get_by_label("管理").click();
    push.run();
    assert!(push.state().push_clicked, "push 内件 clicked() 应触发");

    let mut primary = build_primary();
    primary.get_by_label("升级").click();
    primary.run();
    assert!(
        primary.state().primary_clicked,
        "primary 内件 clicked() 应触发"
    );
}

/// 内件底色引用名断言（值前置逐字）：push 内件 rest 底 =
/// DARK.control_fill_default #2A2C2F；primary 内件 rest 底 = DARK.accent
/// #0078D4（filled_button fill 直传——设计预授权：filled 现役 accent_fg
/// 规则恰是 accent 底正确配）。像素采样中心列顶带（文字带外——A7 先例）。
#[test]
fn push_and_primary_inner_fill_colors() {
    let mut push = build_push();
    let rect = push.get_by_label("管理").rect();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    push.set_render_cursor(false);
    push.run();
    let img = push.render().unwrap();
    let px = img.get_pixel(rect.center().x.round() as u32, (rect.min.y + 3.0) as u32);
    assert_eq!(
        [px[0], px[1], px[2]],
        [0x2A, 0x2C, 0x2F],
        "push 内件 rest 底 = control_fill_default（standard_button 标准钮档）"
    );
    drop(_guard);

    let mut primary = build_primary();
    let rect = primary.get_by_label("升级").rect();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    primary.set_render_cursor(false);
    primary.run();
    let img = primary.render().unwrap();
    let px = img.get_pixel(rect.center().x.round() as u32, (rect.min.y + 3.0) as u32);
    assert_eq!(
        [px[0], px[1], px[2]],
        [0x00, 0x78, 0xD4],
        "primary 内件 rest 底 = accent（filled_button 主色档）"
    );
}

/// hyperlink clicked()。
#[test]
fn hyperlink_click_fires() {
    let mut harness = build_hyperlink();
    harness.get_by_label("打开帮助文档").click();
    harness.run();
    assert!(
        harness.state().link_clicked,
        "hyperlink 内件 clicked() 应触发"
    );
}

/// combo：placeholder 未选态显示 → 点开选「蓝色」→ `*selected` 写回 +
/// 值-文本对映射（关闭态 label = 选中项文本）+ 本体 Response 无 clicked
/// 语义（G8）。
#[test]
fn combo_selects_and_writes_back() {
    let mut harness = build_combo();
    harness.run();
    assert!(
        harness.query_by_label("选择一个语言").is_some(),
        "未选态关闭态按钮应显示 placeholder"
    );
    // 点开层（双帧推进——弹层 sizing pass + 两帧自锁，combo 测试先例）
    harness.get_by_label("选择一个语言").click();
    harness.run();
    harness.run();
    harness.get_by_label("蓝色").click();
    harness.run();
    harness.run();
    assert_eq!(
        harness.state().combo_choice,
        Some(Choice::Blue),
        "点项应写回 *selected = Some(Blue)（值-文本对映射）"
    );
    assert!(
        harness.query_by_label("蓝色").is_some(),
        "选中后关闭态应显示选中项文本「蓝色」"
    );
    assert!(
        !harness.state().combo_body_clicked,
        "本体 Response 恒无 clicked 语义（G8——静态卡）"
    );
}

/// 六件卡本体静态（Role::Group 单命中——卡本体无 Button 节点不进 Tab
/// 序；push/primary 内件自身 Button 节点属内件不在此列）。
#[test]
fn six_card_bodies_are_static_groups() {
    // 逐件单命中（get_by_role 唯一性——多匹配即 panic，本体静态先例
    // tests/setting_card.rs a11y_split 同口径）
    let switch = build_switch(false);
    switch.get_by_role(Role::Group);
    let range = build_range(1.0, 50.0);
    range.get_by_role(Role::Group);
    let push = build_push();
    push.get_by_role(Role::Group);
    let primary = build_primary();
    primary.get_by_role(Role::Group);
    let link = build_hyperlink();
    link.get_by_role(Role::Group);
    let combo = build_combo();
    combo.get_by_role(Role::Group);
}

/// 卡本体不进 Tab 序：Tab 后焦点落在内件（可聚焦交互件），Group 本体
/// 不持焦点（Sense::hover——静态卡）。
#[test]
fn card_body_not_in_tab_order() {
    let mut harness = build_switch(false);
    harness.key_press(egui::Key::Tab);
    harness.run();
    let group = harness.get_by_role(Role::Group);
    assert!(!group.is_focused(), "静态卡本体不得进 Tab 序");
    assert!(
        harness.get_by_role(Role::Switch).is_focused(),
        "Tab 焦点应落在内件开关"
    );
}

/// push 卡的 Button 角色节点 = 内件（非本体）：命中唯一且 rect 窄于卡
/// （内件按钮 ≠ Group 本体矩形——主语限定断言，r2-M4）。
#[test]
fn push_button_node_is_inner_widget() {
    let harness = build_push();
    let group = harness.get_by_role(Role::Group).rect();
    let button = harness.get_by_role(Role::Button);
    let btn_rect = button.rect();
    assert!(
        btn_rect.width() < group.width(),
        "Button 节点 = 内件（宽 < 卡宽）——本体不是 Button"
    );
    assert_eq!(
        button.accesskit_node().label().as_deref(),
        Some("管理"),
        "Button label = 内件文本"
    );
}

/// 卡面继承抽项一（换向）：宽 420 < 476 阈值 → 开关落行 2、卡高 > 68
/// （换向态自然高——组装层不得破坏现役换向）。
#[test]
fn card_surface_inheritance_wrap() {
    // 换向 harness（宽 420 < 476 阈值）
    let harness = wrap_harness();
    let group = harness.get_by_role(Role::Group).rect();
    let toggle = harness.get_by_role(Role::Switch).rect();
    assert!(
        group.height() > 68.0,
        "换向态卡高应超恒高 68，实际 {}",
        group.height()
    );
    assert!(
        toggle.center().y > group.top() + 68.0 * 0.5,
        "开关应落行 2（y 越过横排中线）"
    );
}

/// 换向 harness（宽 420——阈值构造独立函数）
fn wrap_harness() -> egui_kittest::Harness<'static, CardState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false) // 纯开关无文本件——先例口径
        .with_size(egui::vec2(420.0, 400.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state: &mut CardState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::switch_setting_card(
                        ui,
                        "开关卡",
                        Some("连接与同步"),
                        Some(egui_fluent2::icon::SETTINGS),
                        &mut state.checked,
                    );
                });
            },
            CardState::default(),
        )
}

/// 换向 harness range 变体（宽 420——评审 r1-M1 补覆盖：Min 分支自动化）
fn wrap_range_harness() -> egui_kittest::Harness<'static, CardState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false) // 滑杆无文本件——先例口径
        .with_size(egui::vec2(420.0, 400.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            |ui, state: &mut CardState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::range_setting_card(
                        ui,
                        "亮度",
                        Some("拖动调节"),
                        Some(egui_fluent2::icon::BRIGHTNESS),
                        &mut state.value,
                        0.0..=100.0,
                        1.0,
                    );
                });
            },
            CardState {
                value: 50.0,
                ..CardState::default()
            },
        )
}

/// 换向态 range 分支（Align::Min 顶对齐——评审 r1-M1 补覆盖）：420 < 476
/// 触发换向，值标签与滑块落行 2；Min 分支核心断言 = 内件不下漂（换向
/// 行 2 region 纵向无界，Center 在此会漂出卡底——r1 申报 2 的机制面）；
/// 排布机制换向态同样成立（标签在滑块左侧）。
#[test]
fn card_wrap_range_inner_stays_in_card() {
    let harness = wrap_range_harness();
    let group = harness.get_by_role(Role::Group).rect();
    assert!(
        group.height() > 68.0,
        "换向态卡高应超恒高 68，实际 {}",
        group.height()
    );
    let slider = harness.get_by_role(Role::Slider).rect();
    let label = harness.get_by_label("50").rect();
    // 行 2 抽验：滑块顶越过横排中线（换向落行 2）
    assert!(
        slider.top() > group.top() + 68.0 * 0.5,
        "滑块应落行 2（y 越过横排中线）"
    );
    // Min 分支核心断言：内件不下漂（滑块底不超卡底——Center 分支在此
    // 纵向无界 region 会漂出卡底之外）
    assert!(
        slider.bottom() <= group.bottom() + 0.5,
        "滑块底 {} 应不超卡底 {}（Min 顶对齐不下漂）",
        slider.bottom(),
        group.bottom()
    );
    assert!(
        label.bottom() <= group.bottom() + 0.5,
        "值标签底 {} 应不超卡底 {}",
        label.bottom(),
        group.bottom()
    );
    // 排布机制换向态成立：标签右缘 ≤ 滑块左缘（标签在滑块左侧）
    assert!(
        label.right() <= slider.left() + 1.0,
        "值标签应在滑块左侧（标签右缘 {} ≤ 滑块左缘 {}）",
        label.right(),
        slider.left()
    );
}

/// 卡面继承抽项二（右槽右对齐）：宽 520 横排 → 内件右缘 = 卡右缘 −
/// padding 16（右槽右对齐锚定现役面）。
#[test]
fn card_surface_inheritance_right_align() {
    let harness = build_switch(false);
    let group = harness.get_by_role(Role::Group).rect();
    let toggle = harness.get_by_role(Role::Switch).rect();
    assert!(
        (group.right() - 16.0 - toggle.right()).abs() <= 1.0,
        "内件右缘应贴卡右缘 − padding 16（右槽右对齐），差 {}",
        group.right() - 16.0 - toggle.right()
    );
}

// ---------------------------------------------------------------------------
// 快照（10-preset-cards.md 测试面表——组装件六函数各一张 dark + combo 弹
// 展开态 + expander items 内嵌例；PC-8 范例）
// ---------------------------------------------------------------------------

fn snap(mut harness: egui_kittest::Harness<'static, CardState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

#[test]
fn snapshot_preset_card_switch_dark() {
    snap(build_switch(true), "preset-card-switch-dark");
}

#[test]
fn snapshot_preset_card_range_dark() {
    snap(build_range(1.0, 50.0), "preset-card-range-dark");
}

#[test]
fn snapshot_preset_card_push_dark() {
    snap(build_push(), "preset-card-push-dark");
}

#[test]
fn snapshot_preset_card_primary_dark() {
    snap(build_primary(), "preset-card-primary-dark");
}

#[test]
fn snapshot_preset_card_hyperlink_dark() {
    snap(build_hyperlink(), "preset-card-hyperlink-dark");
}

#[test]
fn snapshot_preset_card_combo_dark() {
    snap(build_combo(), "preset-card-combo-dark");
}

/// combo 弹层展开态（点开后弹层撑宽 + 选项列表——弹层行为全随现役）
#[test]
fn snapshot_preset_card_combo_dark_open() {
    let mut harness = build_combo();
    harness.get_by_label("选择一个语言").click();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.run();
    harness.snapshot("preset-card-combo-dark-open");
}

/// settings_expander items 内嵌组装卡一例（PC-8——现役 items 通道自由
/// 闭包天然兼容；展开态起步）
#[test]
fn snapshot_preset_card_expander_dark() {
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false) // 内嵌纯开关无文本件——先例口径
        .with_size(egui::vec2(520.0, 420.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(16)
        .build_ui_state(
            |ui, state: &mut CardState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let mut open = true;
                    let _ = egui_fluent2::settings_expander(
                        ui,
                        &mut open,
                        "分组设置",
                        Some("展开查看组内设置项"),
                        Some(egui_fluent2::icon::SETTINGS),
                        None::<fn(&mut egui::Ui)>,
                        |ui: &mut egui::Ui| {
                            // PC-8 范例：items 闭包内自然组合组装函数
                            let _ = egui_fluent2::switch_setting_card(
                                ui,
                                "组内开关卡",
                                None::<&str>,
                                None::<char>,
                                &mut state.checked,
                            );
                        },
                    );
                });
            },
            CardState::default(),
        );
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.run();
    harness.snapshot("preset-card-expander-dark");
}
