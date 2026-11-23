//! info_bar 行为断言 + 规格值断言 + 快照矩阵（迭代规格
//! .temp/changes/2026-11-17-info-bar/）。
//!
//! 断言六条（40-acceptance #1/#2/#3/#4/#8 + 本体/段 Role 核实）+ 规格值断言
//! （#5/#7，值前置代码块照 40）+ 快照矩阵 11 张（dark×9 + light×2，#9）。
//!
//! 确定性来源与 combo_box.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死主题）；helper 520 宽保证横排成立（r2-I3：钉死
//! 文案横排预算 405 vs available ≈488 余量 83；420 窗 ≈388 < 405 恒翻纵排）。
//! 测试时序规范（40-acceptance 尾注）：InfoBar 无弹层——`click()` 只入队，
//! run 后状态才翻，步骤顺序 click → run → 断言；塌回当帧可断言。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

/// 钉死 helper 状态袋（open 由调用方持 + 动作钮 flag——闭包字段不相交借用，
/// r1 探针实证可编译）
#[derive(Default)]
struct InfoState {
    open: bool,
    action_fired: bool,
}

/// 钉死文案（横排预算 405 的口径文案——r2-I3）
const TITLE: &str = "保存失败";
const MESSAGE: &str = "无法写入配置文件，请检查磁盘空间。";

fn build() -> egui_kittest::Harness<'static, InfoState> {
    build_with_theme(egui::Theme::Dark)
}

/// 钉死 helper 主体（快照主题手段——combo 家规；severity 显式落字 Warning，
/// 双段文本 + 动作钮示例；动作钮闭包置 state.action_fired）
fn build_with_theme(theme: egui::Theme) -> egui_kittest::Harness<'static, InfoState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(520.0, 200.0)) // 宽窗保证横排成立（r2-I3）
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut InfoState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::info_bar(
                        ui,
                        &mut state.open,
                        egui_fluent2::InfoBarSeverity::Warning,
                        Some(TITLE),
                        MESSAGE,
                        Some(|ui: &mut egui::Ui| {
                            if ui.button("重试").clicked() {
                                state.action_fired = true; // 动作示例：翻转 flag
                            }
                        }),
                    );
                });
            },
            InfoState {
                open: true,
                ..Default::default()
            },
        )
}

/// 快照基础张构造（informational/success/warning/error + light 两张——
/// severity 显式落字不靠 helper 默认（r3-m6）；title=None + action=None
/// 单段直拍，逐张构造参数钉死见 50-plan 快照清单）
fn build_base(
    theme: egui::Theme,
    severity: egui_fluent2::InfoBarSeverity,
) -> egui_kittest::Harness<'static, InfoState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(520.0, 200.0))
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut InfoState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::info_bar(
                        ui,
                        &mut state.open,
                        severity,
                        None::<&str>,
                        MESSAGE,
                        None::<fn(&mut egui::Ui)>,
                    );
                });
            },
            InfoState {
                open: true,
                ..Default::default()
            },
        )
}

/// 键盘/焦点规程专用 harness（action=None——r2-I4：Tab 落点依赖未钉注册序
/// 二值不定，focus() 直连要求无动作钮竞争项）
fn build_without_action() -> egui_kittest::Harness<'static, InfoState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(520.0, 200.0))
        .with_theme(egui::Theme::Dark)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut InfoState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::info_bar(
                        ui,
                        &mut state.open,
                        egui_fluent2::InfoBarSeverity::Warning,
                        Some(TITLE),
                        MESSAGE,
                        None::<fn(&mut egui::Ui)>,
                    );
                });
            },
            InfoState {
                open: true,
                ..Default::default()
            },
        )
}

/// 窄窗 harness（钉窄宽 220——available ≈188 < 横排预算 405，稳翻纵排）
fn build_narrow() -> egui_kittest::Harness<'static, InfoState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(220.0, 200.0))
        .with_theme(egui::Theme::Dark)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut InfoState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::info_bar(
                        ui,
                        &mut state.open,
                        egui_fluent2::InfoBarSeverity::Warning,
                        Some(TITLE),
                        MESSAGE,
                        Some(|ui: &mut egui::Ui| {
                            if ui.button("重试").clicked() {
                                state.action_fired = true;
                            }
                        }),
                    );
                });
            },
            InfoState {
                open: true,
                ..Default::default()
            },
        )
}

// ---------------------------------------------------------------------------
// 行为断言（40-acceptance #1/#2/#3/#4/#8 + Role 核实）
// ---------------------------------------------------------------------------

/// #1 开合：open = true 渲染（本体固定名「信息条」可查）；点关闭钮 →
/// `*open` 置 false → 本体查不到（塌回）。顺序 = click → run → 断言。
#[test]
fn close_button_closes() {
    let mut harness = build();
    harness.run();
    assert!(
        harness.query_by_label("信息条").is_some(),
        "open = true 时本体渲染（本体 a11y 固定名在场）"
    );
    harness.get_by_label("关闭").click();
    harness.run();
    assert!(!harness.state().open, "点关闭钮 → *open 置 false");
    assert!(
        harness.query_by_label("信息条").is_none(),
        "关闭后本体不渲染（布局塌回 = 官方 Collapsed）"
    );
}

/// #2 键盘提交：action=None harness + `get_by_label("关闭").focus()` 直连
/// （r2-I4 规避 Tab 落点不定）→ key Enter → `*open` 置 false（Enter/Space
/// 白得机制的验收载体，r1-I3）。
#[test]
fn keyboard_close_submits() {
    let mut harness = build_without_action();
    harness.get_by_label("关闭").focus();
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert!(
        !harness.state().open,
        "Enter 提交焦点关闭钮（聚焦 Sense::click 控件合成点击，combo 同机制）"
    );
}

/// #3 动作钮：`action` 闭包内控件渲染且点击生效（状态袋 flag 翻转）。
#[test]
fn action_button_fires() {
    let mut harness = build();
    harness.run();
    assert!(
        !harness.state().action_fired,
        "初始 flag false（动作钮未点击）"
    );
    harness.get_by_label("重试").click();
    harness.run();
    assert!(
        harness.state().action_fired,
        "动作钮点击 → 闭包内 flag 翻转（闭包内联行为，不自动关层）"
    );
    assert!(harness.state().open, "动作钮点击不自动关层（官方语义）");
}

/// #4 Title 可选：`title = None` 只渲染 Message 段（Title 段节点 label 查不
/// 到、Message 段节点在场——载体 = 段级 a11y 节点通道，r1-I1）。
#[test]
fn title_optional() {
    let mut harness = build_base(egui::Theme::Dark, egui_fluent2::InfoBarSeverity::Warning);
    harness.run();
    assert!(
        harness.query_by_label(TITLE).is_none(),
        "title = None 时 Title 段节点不存在"
    );
    assert!(
        harness.query_by_label(MESSAGE).is_some(),
        "Message 段节点在场（单段渲染）"
    );
}

/// #8 换向：宽窗横排（Title/Message 段节点 rect.top 相等——同行）；窄窗
/// 纵向（Title.top < Message.top，各占一行）。载体 = 段级 a11y 节点 rect
/// 对比（r1-I1）。
#[test]
fn narrow_wraps_vertical() {
    let mut wide = build();
    wide.run();
    let t_wide = wide.get_by_label(TITLE).rect();
    let m_wide = wide.get_by_label(MESSAGE).rect();
    assert_eq!(
        t_wide.top(),
        m_wide.top(),
        "宽窗横排：Title/Message 同行（top 相等）"
    );
    let mut narrow = build_narrow();
    narrow.run();
    let t = narrow.get_by_label(TITLE).rect();
    let m = narrow.get_by_label(MESSAGE).rect();
    assert!(
        t.top() < m.top(),
        "窄窗纵向：Title 在 Message 之上（各占一行，整组换向）"
    );
}

/// 本体/段节点 Role 断言：关闭钮 Role = Button；本体 Role = Dialog（核实项
/// 结论——`WidgetInfo::labeled` 对 `Role::Dialog` 构造可用，官方 IsDialog
/// 直译）；段节点 Role 同本体（50-plan role_assertions）。
#[test]
fn role_assertions() {
    let mut harness = build();
    harness.run();
    let close_role = harness.get_by_label("关闭").accesskit_node().role();
    assert_eq!(close_role, Role::Button, "关闭钮 Role = Button");
    let body_role = harness.get_by_label("信息条").accesskit_node().role();
    assert_eq!(body_role, Role::Dialog, "本体 Role = Dialog（核实项结论）");
    let title_role = harness.get_by_label(TITLE).accesskit_node().role();
    assert_eq!(title_role, body_role, "Title 段节点 Role 同本体");
    let message_role = harness.get_by_label(MESSAGE).accesskit_node().role();
    assert_eq!(message_role, body_role, "Message 段节点 Role 同本体");
}

// ---------------------------------------------------------------------------
// 规格值断言（40-acceptance #5/#7；值前置代码块照 40 == 50-plan 同源）
// ---------------------------------------------------------------------------

/// #5 规格值：本体最小高 48（单行横排恒等）；关闭钮 rect == 38×38；图标盘
/// 径 16 具名常量兜底（图标区无 a11y 节点，r1-m1 如实归属——把关以读图
/// #13 为主，本断言兜底）。
#[test]
fn info_bar_geometry_matches_spec() {
    let mut harness = build();
    harness.run();
    let body_rect = harness.get_by_label("信息条").rect();
    let close_rect = harness.get_by_label("关闭").rect();
    // 本体规格（open 态，宽窗横排）
    assert_eq!(
        body_rect.height(),
        48.0,
        "InfoBar 高 = INFOBAR_MIN_HEIGHT（图标 margin 纵和 32 + 字形 16）"
    );
    assert_eq!(
        close_rect.width(),
        38.0,
        "关闭钮宽 = INFOBAR_CLOSE_BUTTON_SIZE"
    );
    assert_eq!(
        close_rect.height(),
        38.0,
        "关闭钮高 = INFOBAR_CLOSE_BUTTON_SIZE"
    );
    assert_eq!(
        egui_fluent2::INFOBAR_ICON_SIZE,
        16.0,
        "图标盘径 16（INFOBAR_ICON_SIZE 具名常量兜底）"
    );
    assert_eq!(egui_fluent2::INFOBAR_MIN_HEIGHT, 48.0, "本体最小高常量兜底");
}

/// #7 icons 码位：ERROR = E783（真新增——红先）；现役复用核对断言
/// INFO = E946 / CHECKMARK = E73E / WARNING = E7BA（r3-I2 基线钉死）。
#[test]
fn severity_icon_codepoints_match_spec() {
    assert_eq!(egui_fluent2::icon::INFO, '\u{E946}');
    assert_eq!(egui_fluent2::icon::CHECKMARK, '\u{E73E}');
    assert_eq!(egui_fluent2::icon::WARNING, '\u{E7BA}');
    assert_eq!(egui_fluent2::icon::ERROR, '\u{E783}');
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #9）：11 张 = dark×9（informational / success /
// warning / error / closed-hover / closed-pressed / closed-focused /
// with-title-action / narrow-vertical）+ light×2（informational / error），
// 名 `info-{theme}-{state}`。
//
// 逐态规程（50-plan 快照清单——逐张构造参数钉死，r2-m-a）：四档基础张 =
// build_base（severity 显式落字，title=None + action=None 单段直拍）；with-
// title-action = 主 helper（severity Warning、双段 + action，r3-m6 落字）；
// narrow-vertical = 窄 harness 220 + 双段 + action（severity Warning）；
// closed-hover = hover_at 关闭钮中心 → run → set_render_cursor(false)（家族
// hover 规程——指针 hover 必须在，合成光标不入图）；closed-pressed = hover_at
// 关闭钮中心 → 按下不释放（menu_item_pressed 家规——pressed 静态换色档）；
// closed-focused = action=None harness + `get_by_label("关闭").focus()` 直连
// → run（指针不入场，check_box focused 家规——r2-I4 规避 Tab 落点不定）；
// light 两张 = build_base 传 Light（combo build_with_theme 参数化先例）。
// 多快照 RENDER_LOCK 串行家规照抄。
// ---------------------------------------------------------------------------

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——快照渲染经此锁全局串行（tests/combo_box.rs
/// 家规）；断言测试不渲染、不受影响
static RENDER_LOCK: Mutex<()> = Mutex::new(());

fn snap(mut harness: egui_kittest::Harness<'static, InfoState>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

/// closed-hover 态规程：hover 关闭钮中心 → run → set_render_cursor(false)
///（指针 hover 必须在——拍 hover 底色档本身；合成光标不入图）
fn closed_hovered() -> egui_kittest::Harness<'static, InfoState> {
    let mut harness = build();
    let center = harness.get_by_label("关闭").rect().center();
    harness.hover_at(center);
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// closed-pressed 态规程（menu_item_pressed 家规）：hover_at 关闭钮中心 →
/// drag_at 同点按下不释放——关闭钮 pressed 静态换色档、无动画，按下不释放
/// 帧静态确定
fn closed_pressed() -> egui_kittest::Harness<'static, InfoState> {
    let harness = build();
    let center = harness.get_by_label("关闭").rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    harness
}

/// closed-focused 态规程（check_box focused 家规 + r2-I4 钉死）：action=None
/// harness + focus() 直连（键盘焦点在关闭钮、指针不入场——焦点环独占图）
fn closed_focused() -> egui_kittest::Harness<'static, InfoState> {
    let harness = build_without_action();
    harness.get_by_label("关闭").focus();
    harness
}

// ---- dark 9 张 ----

/// informational 基础张：severity Informational + title=None + action=None
#[test]
fn snapshot_info_dark_informational() {
    snap(
        build_base(
            egui::Theme::Dark,
            egui_fluent2::InfoBarSeverity::Informational,
        ),
        "info-dark-informational",
    );
}

/// success 基础张：同构造仅 severity Success
#[test]
fn snapshot_info_dark_success() {
    snap(
        build_base(egui::Theme::Dark, egui_fluent2::InfoBarSeverity::Success),
        "info-dark-success",
    );
}

/// warning 基础张：同构造仅 severity Warning
#[test]
fn snapshot_info_dark_warning() {
    snap(
        build_base(egui::Theme::Dark, egui_fluent2::InfoBarSeverity::Warning),
        "info-dark-warning",
    );
}

/// error 基础张：同构造仅 severity Error
#[test]
fn snapshot_info_dark_error() {
    snap(
        build_base(egui::Theme::Dark, egui_fluent2::InfoBarSeverity::Error),
        "info-dark-error",
    );
}

/// closed-hover：主 helper（Warning、双段 + action）+ 关闭钮 hover 档
#[test]
fn snapshot_info_dark_closed_hover() {
    snap(closed_hovered(), "info-dark-closed-hover");
}

/// closed-pressed：主 helper + 关闭钮按下不释放（pressed_bg + 前景退档在图）
#[test]
fn snapshot_info_dark_closed_pressed() {
    snap(closed_pressed(), "info-dark-closed-pressed");
}

/// closed-focused：action=None harness + focus() 直连（焦点环在图）
#[test]
fn snapshot_info_dark_closed_focused() {
    snap(closed_focused(), "info-dark-closed-focused");
}

/// with-title-action：主 helper 构造期直拍（Title+Message 双段 + 动作钮
/// accent 形态，severity Warning）
#[test]
fn snapshot_info_dark_with_title_action() {
    snap(build(), "info-dark-with-title-action");
}

/// narrow-vertical：窄 harness 220 + 双段 + action（severity Warning，纵向
/// 三行布局在图）
#[test]
fn snapshot_info_dark_narrow_vertical() {
    snap(build_narrow(), "info-dark-narrow-vertical");
}

// ---- light 2 张 ----

#[test]
fn snapshot_info_light_informational() {
    snap(
        build_base(
            egui::Theme::Light,
            egui_fluent2::InfoBarSeverity::Informational,
        ),
        "info-light-informational",
    );
}

#[test]
fn snapshot_info_light_error() {
    snap(
        build_base(egui::Theme::Light, egui_fluent2::InfoBarSeverity::Error),
        "info-light-error",
    );
}
