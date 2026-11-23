//! content_dialog 行为断言 + 规格值断言 + 快照矩阵（迭代⑯规格
//! .temp/changes/2026-11-18-content-dialog/）。
//!
//! 断言二十条（40-acceptance #1-#16/#20 逐条转写 + 常量/FONT_SIZE_SUBTITLE
//! 值前置红先）+ 快照矩阵 12 张（dark 8 + light 4，#17）。
//!
//! 确定性来源与 navigation_view.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死主题）；动画不走 egui 动画系统（控件内状态机
//! 以 ctx.time 推进），快照钉 Open 稳定帧直拍（settle_open 推帧过
//! 250+83ms）。退场时序断言钉 time 单帧推进（input_mut().time 显式置
//! ——egui time = raw.time.unwrap_or(prev + dt)，钉帧完全确定）。
//! RENDER_LOCK 串行家规。
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui::{Id, Key, Theme, Vec2};
use egui_kittest::kittest::Queryable;

use egui_fluent2::{ContentDialog, ContentDialogButton, ContentDialogResult};

/// wgpu 头less 设备并行创建在本机触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——渲染（快照 + 像素断言 `render()`）经此
/// 锁全局串行；纯逻辑断言测试不受影响。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 钉死文案（标题/钮文本即 label——20-api 零独立 label 常量口径）。
const TITLE: &str = "对话框标题";
const PRIMARY_LABEL: &str = "主操作";
const SECONDARY_LABEL: &str = "次操作";
const CLOSE_LABEL: &str = "关闭";
const CONTENT_TEXT: &str = "对话框内容";
const EDIT_SALT: &str = "chain_edit";

#[derive(Default)]
struct DialogState {
    open: bool,
    result: Option<ContentDialogResult>,
    /// content_dialog 返回值直录（双 Result 面断言载体——20-api 返回值节）。
    frame_result: Option<ContentDialogResult>,
}

impl DialogState {
    fn open() -> Self {
        Self {
            open: true,
            ..Default::default()
        }
    }
}

/// rest 构造：三钮全显 + default=Primary（10-ui 快照矩阵 rest 口径）。
fn rest_dialog() -> ContentDialog {
    ContentDialog::new(TITLE)
        .primary(PRIMARY_LABEL)
        .secondary(SECONDARY_LABEL)
        .close(CLOSE_LABEL)
        .default_button(ContentDialogButton::Primary)
}

fn harness_dialog(
    dialog: ContentDialog,
    state: DialogState,
) -> egui_kittest::Harness<'static, DialogState> {
    build_with(
        Theme::Dark,
        640.0,
        480.0,
        move |_| dialog.clone(),
        state,
        |ui| {
            ui.label(CONTENT_TEXT);
        },
    )
}

fn build() -> egui_kittest::Harness<'static, DialogState> {
    build_with(
        Theme::Dark,
        640.0,
        480.0,
        |_| rest_dialog(),
        DialogState::open(),
        |ui| {
            ui.label(CONTENT_TEXT);
        },
    )
}

/// 通用构造：主题 / 窗口尺寸 / dialog 参数化 / 初始态 / content 闭包全参数化
/// （50-plan helper 落地版——dialog 构造按断言需求参数化）。
fn build_with(
    theme: Theme,
    width: f32,
    height: f32,
    dialog_fn: impl Fn(&DialogState) -> ContentDialog + 'static,
    state: DialogState,
    content: impl Fn(&mut egui::Ui) + 'static,
) -> egui_kittest::Harness<'static, DialogState> {
    let content = Rc::new(RefCell::new(content));
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(width, height))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut DialogState| {
                let dialog = dialog_fn(state);
                let mut on_result = |r: ContentDialogResult| {
                    state.result = Some(r);
                };
                let mut open = state.open;
                let ret = egui_fluent2::content_dialog(
                    ui.ctx(),
                    Id::NULL.with("test_dialog"),
                    &mut open,
                    &dialog,
                    |ui| (content.borrow_mut())(ui),
                    Some(&mut on_result),
                );
                state.open = open;
                state.frame_result = ret;
            },
            state,
        )
}

/// Open 稳定帧：钉 time 从 1.0s 起每帧 +1/60s 推 20 帧（333ms >
/// 250+83ms 入场动画全长——10-ui 动效节）。
fn settle_open(harness: &mut egui_kittest::Harness<'static, DialogState>) {
    push_frames(harness, 1.0, 20);
}

/// 钉 time 推帧（退场时序断言的确定性载体）。
fn push_frames(harness: &mut egui_kittest::Harness<'static, DialogState>, base: f64, n: usize) {
    for i in 0..n {
        harness.input_mut().time = Some(base + i as f64 * (1.0 / 60.0));
        harness.step();
    }
}

fn snap(mut harness: egui_kittest::Harness<'static, DialogState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

// ---------- #1+#2 值前置（常量 + spec.rs 共享字阶；红先真新增） ----------

/// 40-acceptance #1 + #2：十一常量值逐字 + FONT_SIZE_SUBTITLE == 20.0
/// （值从 20-api 逐字复制——AGENTS §4.4 值前置；FONT_SIZE_TITLE→SUBTITLE
/// 随迭代㉔正名改名迁移——本断言守护「原 20 档」归宿，改名回归防由
/// tests/typography.rs 双断言承担）。
#[test]
fn constants_match_canon() {
    assert_eq!(egui_fluent2::CONTENT_DIALOG_MIN_WIDTH, 320.0);
    assert_eq!(egui_fluent2::CONTENT_DIALOG_MAX_WIDTH, 548.0);
    assert_eq!(egui_fluent2::CONTENT_DIALOG_MIN_HEIGHT, 184.0);
    assert_eq!(egui_fluent2::CONTENT_DIALOG_MAX_HEIGHT, 756.0);
    assert_eq!(egui_fluent2::CONTENT_DIALOG_PADDING, 24.0);
    assert_eq!(egui_fluent2::CONTENT_DIALOG_TITLE_SPACE_BELOW, 12.0);
    assert_eq!(egui_fluent2::CONTENT_DIALOG_BUTTON_SPACING, 8.0);
    assert_eq!(
        egui_fluent2::CONTENT_DIALOG_SMOKE,
        egui::Color32::from_black_alpha(0x4D)
    );
    assert_eq!(egui_fluent2::CONTENT_DIALOG_OPEN_SCALE_SECS, 0.250);
    assert_eq!(egui_fluent2::CONTENT_DIALOG_CLOSE_SCALE_SECS, 0.167);
    assert_eq!(egui_fluent2::CONTENT_DIALOG_FADE_SECS, 0.083);
    // spec.rs 共享常量（红先——真新增；迭代㉔正名改引 FONT_SIZE_SUBTITLE）
    assert_eq!(egui_fluent2::FONT_SIZE_SUBTITLE, 20.0);
}

// ---------- #4 打开态：标题在档 + 居中 ----------

/// 40-acceptance #4：`open=true` 后标题 label 在档、对话框 rect 中心
/// ≈ 窗口中心 ±1px（Role::Dialog 节点载体）。
#[test]
fn open_centers_and_titles() {
    let mut harness = build();
    settle_open(&mut harness);
    let dialog = harness.get_by_role_and_label(Role::Dialog, TITLE);
    let rect = dialog.rect();
    assert!(
        (rect.center().x - 320.0).abs() <= 1.0 && (rect.center().y - 240.0).abs() <= 1.0,
        "对话框中心 {:?} 应 ≈ 窗口中心 (320, 240)",
        rect.center()
    );
}

// ---------- #5+#16 点击 Primary：双 Result 面 + 退场时序 ----------

/// 40-acceptance #5 + #16：点击 Primary 帧返回 Some(Primary) 且
/// `open` 仍真（退场动画期未写回）→ 推帧过 167+83ms → open==false
/// 且 on_result 收 Primary（Result 退场后才发）。
#[test]
fn primary_click_exit_timing() {
    let mut harness = build();
    settle_open(&mut harness);
    harness
        .get_by_role_and_label(Role::Button, PRIMARY_LABEL)
        .click();
    harness.step(); // 点击帧
    assert_eq!(
        harness.state().frame_result,
        Some(ContentDialogResult::Primary),
        "点击帧返回值 = Some(Primary)（双 Result 面）"
    );
    assert!(harness.state().open, "点击帧 open 仍真（退场动画期未写回）");
    // 推帧过退场动画全长 167+83ms（20 帧 ≈ 333ms 兜底跨完）
    push_frames(&mut harness, 2.0, 20);
    assert!(!harness.state().open, "退场完成后 open 写回 false");
    assert_eq!(
        harness.state().result,
        Some(ContentDialogResult::Primary),
        "on_result 在退场完成后收到 Primary"
    );
}

// ---------- #6 点击 Close：Result None ----------

/// 40-acceptance #6：点击 Close 钮 → 结果 None（非 Primary/Secondary
/// ——三值枚举语义）。
#[test]
fn close_click_gives_none() {
    let mut harness = build();
    settle_open(&mut harness);
    harness
        .get_by_role_and_label(Role::Button, CLOSE_LABEL)
        .click();
    push_frames(&mut harness, 2.0, 20);
    assert!(!harness.state().open, "点击关钮后关闭");
    assert_eq!(
        harness.state().result,
        Some(ContentDialogResult::None),
        "关钮结果 = None（ContentDialogResult::None）"
    );
}

// ---------- #7 Esc 关钮链三分支 ----------

/// 40-acceptance #7a：有关钮对话框 Esc → 与点关钮同结果（None）且关闭。
#[test]
fn esc_with_close_button() {
    let mut harness = build();
    settle_open(&mut harness);
    harness.key_press(Key::Escape);
    push_frames(&mut harness, 2.0, 20);
    assert!(!harness.state().open, "Esc 关闭");
    assert_eq!(harness.state().result, Some(ContentDialogResult::None));
}

/// 40-acceptance #7b：纯双钮（无 close）对话框 Esc → 关闭、结果 None。
#[test]
fn esc_without_close_button() {
    let dialog = ContentDialog::new(TITLE)
        .primary(PRIMARY_LABEL)
        .default_button(ContentDialogButton::Primary);
    let mut harness = harness_dialog(dialog, DialogState::open());
    settle_open(&mut harness);
    harness.key_press(Key::Escape);
    push_frames(&mut harness, 2.0, 20);
    assert!(!harness.state().open, "无关钮 Esc 仍关闭");
    assert_eq!(harness.state().result, Some(ContentDialogResult::None));
}

/// 40-acceptance #7c：无钮对话框 Esc 直关、结果 None（关钮链直关分支）。
#[test]
fn esc_without_buttons() {
    let dialog = ContentDialog::new(TITLE);
    let mut harness = harness_dialog(dialog, DialogState::open());
    settle_open(&mut harness);
    harness.key_press(Key::Escape);
    push_frames(&mut harness, 2.0, 20);
    assert!(!harness.state().open, "无钮对话框 Esc 直关");
    assert_eq!(harness.state().result, Some(ContentDialogResult::None));
}

// ---------- #8 Enter 默认钮 ----------

/// 40-acceptance #8a：default=Primary 按 Enter → 结果 Primary。
#[test]
fn enter_triggers_default() {
    let mut harness = build();
    settle_open(&mut harness);
    harness.key_press(Key::Enter);
    push_frames(&mut harness, 2.0, 20);
    assert!(!harness.state().open, "Enter 触发默认钮关闭");
    assert_eq!(harness.state().result, Some(ContentDialogResult::Primary));
}

/// 40-acceptance #8b：default=None 按 Enter → open 不变、无结果。
#[test]
fn enter_without_default_is_noop() {
    let dialog = ContentDialog::new(TITLE)
        .primary(PRIMARY_LABEL)
        .secondary(SECONDARY_LABEL)
        .close(CLOSE_LABEL);
    let mut harness = harness_dialog(dialog, DialogState::open());
    settle_open(&mut harness);
    harness.key_press(Key::Enter);
    push_frames(&mut harness, 2.0, 8);
    assert!(harness.state().open, "未设默认钮 Enter 无操作");
    assert_eq!(harness.state().result, None, "无结果");
}

// ---------- #9 钮行等分 / 单钮右对齐 ----------

/// 40-acceptance #9：三钮全显等分（rect 宽相等 ±1px）；单钮（仅 close）
/// 右半列右对齐（vendor v2.xaml CloseVisible 仅 Collapsed、列宽不动）：
/// 钮 rect 右缘 == 对话框右缘 − PADDING（±1px），左缘 == 对话框中线 +
/// BUTTON_SPACING/2（±1px，半宽语义双钉防假绿）。
#[test]
fn button_layout_geometry() {
    // 三钮等分
    let mut harness = build();
    settle_open(&mut harness);
    let w1 = harness
        .get_by_role_and_label(Role::Button, PRIMARY_LABEL)
        .rect()
        .width();
    let w2 = harness
        .get_by_role_and_label(Role::Button, SECONDARY_LABEL)
        .rect()
        .width();
    let w3 = harness
        .get_by_role_and_label(Role::Button, CLOSE_LABEL)
        .rect()
        .width();
    assert!(
        (w1 - w2).abs() <= 1.0 && (w2 - w3).abs() <= 1.0,
        "三钮宽 {w1}/{w2}/{w3} 应相等 ±1px"
    );
    // 单钮右半列
    let dialog = ContentDialog::new(TITLE).close(CLOSE_LABEL);
    let mut single = harness_dialog(dialog, DialogState::open());
    settle_open(&mut single);
    let btn = single
        .get_by_role_and_label(Role::Button, CLOSE_LABEL)
        .rect();
    let dlg = single.get_by_role_and_label(Role::Dialog, TITLE).rect();
    assert!(
        (btn.right() - (dlg.right() - egui_fluent2::CONTENT_DIALOG_PADDING)).abs() <= 1.0,
        "单钮右缘 {:.1} 应 == 对话框右缘 {:.1} − PADDING 24",
        btn.right(),
        dlg.right()
    );
    let expect_left = dlg.center().x + egui_fluent2::CONTENT_DIALOG_BUTTON_SPACING / 2.0;
    assert!(
        (btn.left() - expect_left).abs() <= 1.0,
        "单钮左缘 {:.1} 应 == 对话框中线 {:.1} + BUTTON_SPACING/2（右半列语义）",
        btn.left(),
        expect_left
    );
}

// ---------- #10 无钮对话框 ----------

/// 40-acceptance #10：三钮全 None → a11y 面零 Button 节点，且对话框高
/// < 同内容三钮态高（命令区+分隔线整体不画）。
#[test]
fn no_buttons_collapses_command_area() {
    let dialog = ContentDialog::new(TITLE);
    let mut none = harness_dialog(dialog, DialogState::open());
    settle_open(&mut none);
    assert_eq!(
        none.query_all_by_role(Role::Button).count(),
        0,
        "无钮对话框零 Button 节点"
    );
    let none_h = none
        .get_by_role_and_label(Role::Dialog, TITLE)
        .rect()
        .height();

    let mut full = build();
    settle_open(&mut full);
    let full_h = full
        .get_by_role_and_label(Role::Dialog, TITLE)
        .rect()
        .height();
    assert!(
        none_h < full_h,
        "无钮对话框高 {none_h} 应 < 三钮态高 {full_h}"
    );
}

// ---------- #11 disabled 钮 ----------

/// 40-acceptance #11：secondary_enabled=false 点击不响应、无结果；
/// default=Secondary 时 Enter 无操作（跳过不可用钮）。
#[test]
fn disabled_secondary_inert() {
    let dialog = ContentDialog::new(TITLE)
        .primary(PRIMARY_LABEL)
        .secondary(SECONDARY_LABEL)
        .secondary_enabled(false)
        .default_button(ContentDialogButton::Secondary);
    let mut harness = harness_dialog(dialog, DialogState::open());
    settle_open(&mut harness);
    harness
        .get_by_role_and_label(Role::Button, SECONDARY_LABEL)
        .click();
    push_frames(&mut harness, 2.0, 8);
    assert!(harness.state().open, "disabled secondary 点击不关闭");
    assert_eq!(harness.state().result, None, "disabled secondary 无结果");
    harness.key_press(Key::Enter);
    push_frames(&mut harness, 3.0, 8);
    assert!(
        harness.state().open,
        "default 指向 disabled 钮时 Enter 无操作"
    );
    assert_eq!(harness.state().result, None);
}

// ---------- #12 尺寸夹制 ----------

/// 40-acceptance #12：内容窄（单行短文本）→ 对话框宽 == 320（下限夹）；
/// 内容超高（60 行文本）→ 高 ≤ 756（上限夹）。
#[test]
fn size_clamped_to_min_max() {
    // 宽下限夹：单行短文本 → 宽 == 320
    let mut harness = build();
    settle_open(&mut harness);
    let w = harness
        .get_by_role_and_label(Role::Dialog, TITLE)
        .rect()
        .width();
    assert!(
        (w - egui_fluent2::CONTENT_DIALOG_MIN_WIDTH).abs() < 0.5,
        "短内容对话框宽 {w} 应 == 320（下限夹）"
    );
    // 高上限夹：60 行文本 → 高 ≤ 756（窗口 900 让上限先于窗高生效）
    let mut tall = build_with(
        Theme::Dark,
        640.0,
        900.0,
        |_| rest_dialog(),
        DialogState::open(),
        |ui| {
            for i in 0..60 {
                ui.label(format!("line {i} of sixty to wrap some height"));
            }
        },
    );
    settle_open(&mut tall);
    let h = tall
        .get_by_role_and_label(Role::Dialog, TITLE)
        .rect()
        .height();
    assert!(
        h <= egui_fluent2::CONTENT_DIALOG_MAX_HEIGHT,
        "超高内容对话框高 {h} 应 ≤ 756（上限夹）"
    );
}

// ---------- #13 FullSizeDesired 两子句 ----------

/// 40-acceptance #13：full_size_desired=true 时窗高 800 → 对话框高 == 756
/// （MaxHeight 夹生效）；窗高 600 → == 600（窗高夹）；两场景均 > 同内容
/// 非 full_size 高。
#[test]
fn full_size_clamps_by_window() {
    let dialog = || {
        ContentDialog::new(TITLE)
            .primary(PRIMARY_LABEL)
            .close(CLOSE_LABEL)
            .full_size_desired(true)
    };
    let mut big = build_with(
        Theme::Dark,
        640.0,
        800.0,
        move |_| dialog(),
        DialogState::open(),
        |ui| {
            ui.label(CONTENT_TEXT);
        },
    );
    settle_open(&mut big);
    let big_h = big
        .get_by_role_and_label(Role::Dialog, TITLE)
        .rect()
        .height();
    assert!(
        (big_h - egui_fluent2::CONTENT_DIALOG_MAX_HEIGHT).abs() < 0.5,
        "窗 800 全尺寸对话框高 {big_h} 应 == 756"
    );
    // 命令区钉底（官方 Row1 Auto 钉底直译）：对话框居中（Modal 锚）、高
    // 已断言 → 内区底缘 = 窗中心 + inner_h/2（inner_h = 高−2×1px 边框），
    // 主钮底缘 == 内区底缘 − PADDING（a11y Dialog rect 与 Modal 烟层取并，
    // 不作视觉基准——故按几何推导）。±1 容差含边框像素取整
    let big_btn = big
        .get_by_role_and_label(Role::Button, PRIMARY_LABEL)
        .rect();
    let big_inner_bottom = (800.0 + (egui_fluent2::CONTENT_DIALOG_MAX_HEIGHT - 2.0)) / 2.0;
    let expect_bottom = big_inner_bottom - egui_fluent2::CONTENT_DIALOG_PADDING;
    assert!(
        (big_btn.bottom() - expect_bottom).abs() <= 1.0,
        "全尺寸主钮底缘 {:.1} 应 == 内区底缘 {:.1} − PADDING（钉底）",
        big_btn.bottom(),
        expect_bottom
    );

    let mut small = build_with(
        Theme::Dark,
        640.0,
        600.0,
        move |_| dialog(),
        DialogState::open(),
        |ui| {
            ui.label(CONTENT_TEXT);
        },
    );
    settle_open(&mut small);
    let small_h = small
        .get_by_role_and_label(Role::Dialog, TITLE)
        .rect()
        .height();
    assert!(
        (small_h - 600.0).abs() < 0.5,
        "窗 600 全尺寸对话框高 {small_h} 应 == 600（窗高夹）"
    );
    let small_btn = small
        .get_by_role_and_label(Role::Button, PRIMARY_LABEL)
        .rect();
    let small_inner_bottom = (600.0 + (600.0 - 2.0)) / 2.0;
    let expect_small_bottom = small_inner_bottom - egui_fluent2::CONTENT_DIALOG_PADDING;
    assert!(
        (small_btn.bottom() - expect_small_bottom).abs() <= 1.0,
        "窗夹 600 主钮底缘 {:.1} 应 == 内区底缘 {:.1} − PADDING（钉底）",
        small_btn.bottom(),
        expect_small_bottom
    );

    // 对照：同内容非 full_size 高应更矮
    let plain = ContentDialog::new(TITLE)
        .primary(PRIMARY_LABEL)
        .close(CLOSE_LABEL);
    let mut base = harness_dialog(plain, DialogState::open());
    settle_open(&mut base);
    let base_h = base
        .get_by_role_and_label(Role::Dialog, TITLE)
        .rect()
        .height();
    assert!(
        big_h > base_h && small_h > base_h,
        "全尺寸高 {big_h}/{small_h} 应 > 非 full_size 高 {base_h}"
    );
}

// ---------- #14 单实例 ----------

/// 40-acceptance #14：首实例已开（动画完成）→ 第二实例 open=true 请求
/// → 单实例冲突（官方多开异常的 egui 化）。debug 构建下冲突帧 debug_assert
/// 触发（写回 open=false 在断言前完成——20-api 单实例节）——测试以
/// should_panic 验证断言路径；写回序见实现「单实例检查」注释。
#[test]
#[should_panic(expected = "ContentDialog 单实例")]
fn second_instance_ignored() {
    #[derive(Default)]
    struct TwoDialogs {
        open1: bool,
        open2: bool,
    }
    let dialog = ContentDialog::new(TITLE).close(CLOSE_LABEL);
    let dialog2 = ContentDialog::new("第二只").close(CLOSE_LABEL);
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(Vec2::new(640.0, 480.0))
        .with_theme(Theme::Dark)
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, st: &mut TwoDialogs| {
                egui_fluent2::content_dialog(
                    ui.ctx(),
                    Id::NULL.with("dialog_a"),
                    &mut st.open1,
                    &dialog,
                    |ui| {
                        ui.label(CONTENT_TEXT);
                    },
                    Option::<fn(ContentDialogResult)>::None,
                );
                egui_fluent2::content_dialog(
                    ui.ctx(),
                    Id::NULL.with("dialog_b"),
                    &mut st.open2,
                    &dialog2,
                    |ui| {
                        ui.label("内容乙");
                    },
                    Option::<fn(ContentDialogResult)>::None,
                );
            },
            TwoDialogs {
                open1: true,
                open2: false,
            },
        );
    // Open 稳定帧推帧（双对话框专用状态，push_frames 泛化不了——复制口径）
    for i in 0..20u32 {
        harness.input_mut().time = Some(1.0 + i as f64 * (1.0 / 60.0));
        harness.step();
    }
    // 第二实例请求打开 → debug 构建下单实例断言触发
    harness.state_mut().open2 = true;
    harness.step();
}

// ---------- #15 焦点链 ----------

/// 40-acceptance #15：content 含 text_edit → 打开后焦点在 text_edit；
/// 纯文本 content → 焦点在默认钮。
#[test]
fn focus_chain_content_then_default() {
    // 场景一：content 含 text_edit → 焦点落 edit（edit 节点 label = 缓冲
    // 文本——空缓冲节点以 Role 查询定位，单 edit 面无歧义）
    let buf = Rc::new(RefCell::new(String::new()));
    let buf2 = buf.clone();
    let dialog = rest_dialog();
    let mut harness = build_with(
        Theme::Dark,
        640.0,
        480.0,
        move |_| dialog.clone(),
        DialogState::open(),
        move |ui| {
            let mut b = buf2.borrow_mut();
            ui.add(
                egui::TextEdit::singleline(&mut *b)
                    .id(Id::NULL.with(EDIT_SALT))
                    .hint_text("编辑框"),
            );
        },
    );
    settle_open(&mut harness);
    let inputs = harness.query_all_by_role(Role::TextInput);
    assert_eq!(inputs.count(), 1, "单 edit 对话框 a11y 面恰一个 TextInput");
    let edit = harness
        .query_all_by_role(Role::TextInput)
        .next()
        .expect("TextInput 在档");
    assert!(
        edit.is_focused(),
        "content 含 text_edit → 打开后焦点在 text_edit"
    );

    // 场景二：纯文本 content → 焦点在默认钮
    let mut plain = build();
    settle_open(&mut plain);
    assert!(
        harness_disabled_check(&plain, PRIMARY_LABEL),
        "纯文本 content → 焦点在默认钮（Primary）"
    );
}

/// is_focused 查询薄封装（NodeT::is_focused 经 Queryable 取节点）。
fn harness_disabled_check(
    harness: &egui_kittest::Harness<'static, DialogState>,
    label: &str,
) -> bool {
    harness
        .get_by_role_and_label(Role::Button, label)
        .is_focused()
}

// ---------- #20 程序关闭 ----------

/// 40-acceptance #20：open 期调用方直接写 open=false → 下帧对话框不可见、
/// on_result 未触发、状态机清（重开正常进 Opening）。
#[test]
fn program_close_is_immediate() {
    let mut harness = build();
    settle_open(&mut harness);
    harness.state_mut().open = false;
    harness.step();
    assert!(
        harness.query_all_by_role(Role::Dialog).count() == 0,
        "程序关闭后对话框不可见"
    );
    assert_eq!(harness.state().result, None, "程序关闭不发 Result");
    // 重开正常进 Opening（状态机清）；Dialog 节点 = 容器注册 + Modal scope
    // 自动 Role（UiKind::Modal → Role::Dialog，ui_stack 直译）= 2 节点
    harness.state_mut().open = true;
    push_frames(&mut harness, 3.0, 20);
    assert!(
        harness.query_all_by_role(Role::Dialog).count() >= 1,
        "重开正常回档"
    );
}

// ---------- 快照矩阵（12 张，10-ui 决策 18） ----------

/// hover 到钮中心并关渲染光标（navigation_view hover 手法同款）。
fn hover_button(
    mut harness: egui_kittest::Harness<'static, DialogState>,
    label: &str,
) -> egui_kittest::Harness<'static, DialogState> {
    let pos = harness
        .get_by_role_and_label(Role::Button, label)
        .rect()
        .center();
    harness.hover_at(pos);
    settle_open(&mut harness);
    harness.set_render_cursor(false);
    harness
}

#[test]
fn snapshot_content_dialog_dark_rest() {
    snap(build(), "content-dialog-dark-rest");
}

#[test]
fn snapshot_content_dialog_dark_two_button() {
    let dialog = ContentDialog::new(TITLE)
        .primary(PRIMARY_LABEL)
        .close(CLOSE_LABEL)
        .default_button(ContentDialogButton::Primary);
    snap(
        harness_dialog(dialog, DialogState::open()),
        "content-dialog-dark-two-button",
    );
}

#[test]
fn snapshot_content_dialog_dark_single_close() {
    let dialog = ContentDialog::new(TITLE).close(CLOSE_LABEL);
    snap(
        harness_dialog(dialog, DialogState::open()),
        "content-dialog-dark-single-close",
    );
}

#[test]
fn snapshot_content_dialog_dark_primary_hover() {
    // 普通钮 hover 档：default 未设 → Primary 为普通钮（hover 底 = hover_bg）
    let dialog = ContentDialog::new(TITLE)
        .primary(PRIMARY_LABEL)
        .secondary(SECONDARY_LABEL)
        .close(CLOSE_LABEL);
    snap(
        hover_button(harness_dialog(dialog, DialogState::open()), PRIMARY_LABEL),
        "content-dialog-dark-primary-hover",
    );
}

#[test]
fn snapshot_content_dialog_dark_default_hover() {
    // 默认钮 hover 档：default=Primary → Primary accent 底 hover。
    // hover_at 必须先于推帧（hover_button 同款帧序）：accent hover 底走
    // read_response 上一帧链 + animate_bg 插值收敛——settle 后再 hover
    // 的帧序下 run 因无 repaint 请求提前停，hover 档进不了基线（I-5）
    let dialog = rest_dialog();
    snap(
        hover_button(harness_dialog(dialog, DialogState::open()), PRIMARY_LABEL),
        "content-dialog-dark-default-hover",
    );
}

#[test]
fn snapshot_content_dialog_dark_full_size() {
    let dialog = ContentDialog::new(TITLE)
        .primary(PRIMARY_LABEL)
        .close(CLOSE_LABEL)
        .full_size_desired(true);
    let mut harness = build_with(
        Theme::Dark,
        640.0,
        800.0,
        move |_| dialog.clone(),
        DialogState::open(),
        |ui| {
            ui.label(CONTENT_TEXT);
        },
    );
    settle_open(&mut harness);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot("content-dialog-dark-full-size");
}

#[test]
fn snapshot_content_dialog_dark_no_title() {
    let dialog = ContentDialog::new("")
        .primary(PRIMARY_LABEL)
        .secondary(SECONDARY_LABEL)
        .close(CLOSE_LABEL)
        .default_button(ContentDialogButton::Primary);
    let mut harness = harness_dialog(dialog, DialogState::open());
    settle_open(&mut harness);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot("content-dialog-dark-no-title");
}

#[test]
fn snapshot_content_dialog_dark_disabled_button() {
    let dialog = ContentDialog::new(TITLE)
        .primary(PRIMARY_LABEL)
        .secondary(SECONDARY_LABEL)
        .secondary_enabled(false)
        .close(CLOSE_LABEL)
        .default_button(ContentDialogButton::Primary);
    let mut harness = harness_dialog(dialog, DialogState::open());
    settle_open(&mut harness);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot("content-dialog-dark-disabled-button");
}

#[test]
fn snapshot_content_dialog_light_rest() {
    let mut harness = build_with(
        Theme::Light,
        640.0,
        480.0,
        |_| rest_dialog(),
        DialogState::open(),
        |ui| {
            ui.label(CONTENT_TEXT);
        },
    );
    settle_open(&mut harness);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot("content-dialog-light-rest");
}

#[test]
fn snapshot_content_dialog_light_full_size() {
    let dialog = ContentDialog::new(TITLE)
        .primary(PRIMARY_LABEL)
        .close(CLOSE_LABEL)
        .full_size_desired(true);
    let mut harness = build_with(
        Theme::Light,
        640.0,
        800.0,
        move |_| dialog.clone(),
        DialogState::open(),
        |ui| {
            ui.label(CONTENT_TEXT);
        },
    );
    settle_open(&mut harness);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot("content-dialog-light-full-size");
}

#[test]
fn snapshot_content_dialog_light_default_hover() {
    // 默认钮 hover 档（浅主题）——hover_at 先于推帧，dark 档同款帧序（I-5）
    let harness = build_with(
        Theme::Light,
        640.0,
        480.0,
        |_| rest_dialog(),
        DialogState::open(),
        |ui| {
            ui.label(CONTENT_TEXT);
        },
    );
    snap(
        hover_button(harness, PRIMARY_LABEL),
        "content-dialog-light-default-hover",
    );
}

#[test]
fn snapshot_content_dialog_light_two_button() {
    let dialog = ContentDialog::new(TITLE)
        .primary(PRIMARY_LABEL)
        .close(CLOSE_LABEL)
        .default_button(ContentDialogButton::Primary);
    let mut harness = build_with(
        Theme::Light,
        640.0,
        480.0,
        move |_| dialog.clone(),
        DialogState::open(),
        |ui| {
            ui.label(CONTENT_TEXT);
        },
    );
    settle_open(&mut harness);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot("content-dialog-light-two-button");
}

// ---------- #21 accent 让位色面（r2：r1 探针态正式化 + M-4 disabled 灰档） ----------

/// accent 让位焦点色面断言：default=Primary 静置 → Primary 呈 accent、
/// Secondary 呈普通钮底；Tab 焦点移到 Secondary → accent 移到 Secondary
/// （像素呈 accent 原值）、Primary 退普通钮底（与静置 Secondary 同值）。
/// 像素取样 = 钮左内缘 (left+10, 垂直中)——避开中心文字字形；渲染像素
/// 与 Color32 逐值一致（kittest 直出，探针实证）。`render()` 是渲染——
/// 全程持 RENDER_LOCK（并发 wgpu 设备创建 = 驱动级崩溃家族病，M-4 批
/// 实测撞上：原「断言测试不渲染」前提被像素断言打破）。
#[test]
fn accent_moves_to_focused_button() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let sample =
        |harness: &mut egui_kittest::Harness<'static, DialogState>, label: &str| -> [u8; 3] {
            let rect = harness.get_by_role_and_label(Role::Button, label).rect();
            let img = harness.render().expect("渲染成功");
            let px = img.get_pixel((rect.left() as u32) + 10, rect.center().y as u32);
            [px.0[0], px.0[1], px.0[2]]
        };
    const ACCENT: [u8; 3] = [0x00, 0x78, 0xD4];

    // 静置：Primary accent / Secondary 普通底
    let mut harness = harness_dialog(rest_dialog(), DialogState::open());
    settle_open(&mut harness);
    let rest_primary = sample(&mut harness, PRIMARY_LABEL);
    let rest_secondary = sample(&mut harness, SECONDARY_LABEL);
    assert_eq!(rest_primary, ACCENT, "静置 Primary 应呈 accent 原值");
    assert_ne!(rest_secondary, ACCENT, "静置 Secondary 不应呈 accent");

    // Tab → 焦点到 Secondary：accent 移位（官方 GotFocus 重算直译）
    harness.key_press(Key::Tab);
    push_frames(&mut harness, 2.0, 20);
    let tab_primary = sample(&mut harness, PRIMARY_LABEL);
    let tab_secondary = sample(&mut harness, SECONDARY_LABEL);
    assert_eq!(
        tab_secondary, ACCENT,
        "焦点 Secondary 应呈 accent 原值（让位移入）"
    );
    assert_eq!(
        tab_primary, rest_secondary,
        "失焦 Primary 应退普通钮底（与静置 Secondary 同值）"
    );
}

/// M-4 形态回归钉：default 指向 disabled 钮的渲染像素（两层口径——迭代㉑
/// 决策 #3：值面 = 直填官方灰 `accent_disabled_bg`；渲染面 = egui
/// `add_enabled` disabled 淡化把填充整体褪向对话框底，值面差异被淡化
/// 抹平——disabled 身份由淡化本身承载。hover/pressed 短路不进插值链）。
/// 实测（迭代㉑换轨后）：直填灰 `#404244` + 同款淡化渲染像素与旧 45% mix
/// 档完全相同（[31,32,33] ≈ 对话框底）——淡化抹平值面差异在直填灰下仍
/// 成立，断言无需重钉（overview 验收门槛/N1 预判实测兑现），本断言继续
/// 为 disabled 色面形态回归钉（防未来 disabled 面漂移）。
#[test]
fn disabled_accent_renders_faded() {
    // render() 是渲染——持锁同 accent_moves_to_focused_button（家族病防御）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let dialog = ContentDialog::new(TITLE)
        .primary(PRIMARY_LABEL)
        .secondary(SECONDARY_LABEL)
        .close(CLOSE_LABEL)
        .default_button(ContentDialogButton::Primary)
        .primary_enabled(false);
    let mut harness = harness_dialog(dialog, DialogState::open());
    settle_open(&mut harness);
    let rect = harness
        .get_by_role_and_label(Role::Button, PRIMARY_LABEL)
        .rect();
    let img = harness.render().expect("渲染成功");
    let px = img.get_pixel((rect.left() as u32) + 10, rect.center().y as u32);
    assert_eq!(
        [px.0[0], px.0[1], px.0[2]],
        [31, 32, 33],
        "disabled accent 渲染形态漂移（淡化后 ≈ 对话框底）"
    );
}
