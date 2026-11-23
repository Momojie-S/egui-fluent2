//! popup 族行为断言 + 规格值断言 + 快照矩阵（迭代规格
//! .temp/changes/2026-11-17-popup-foundation/）。
//!
//! 确定性来源与 snapshot.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死 pixels_per_point 与主题）。
//! 测试时序规范（40-acceptance 尾注）：开弹层 → `run()` 收敛（sizing pass +
//! fade-in）→ 断言/快照；关闭类断言（Escape/外点）统一双帧推进 `run(); run()`
//! ——关闭当帧 show 先渲染后判关，a11y 树仍含层内容。
mod common;

use std::sync::{Mutex, PoisonError};

use egui_kittest::kittest::Queryable;

/// 钉死 helper：horizontal 行两锚钮 + 下方「被覆盖钮」；锚钮点击开层
/// （toggle 接线——库函数不代开，决策 3「调用方持态」）。
/// menu 菜单内容双变体（`state.rich` 分支）：
/// - plain：动作甲 + 动作乙（两相邻 menu_item——项距断言载体）
/// - rich：动作甲 + 动作乙+accelerator + menu_separator + 动作丙
///
/// 几何实测（kittest 测试闭包外层固定 `Frame::central_panel().outer_margin(8)` + helper CentralPanel inner_margin(8) → 内容起点 (16,16)；
/// 窗高 200 为 rich 落位锚下留白；数值 = 内置字体快照环境实测——CJK 替换形
/// 7px@14px，与探针环境的 9px 恒宽合成 tofu 不同口径）：
/// - 锚件     (16,16)-(54,44)   —— flyout 挂其下（BOTTOM_START, gap 0）
///   (16,44)-(146,94)（宽 130 = 96+32+2）
/// - 菜单锚件 (62,16)-(114,44)  —— 层外安全位：锚行 y≤44，flyout/menu 弹层
///   均 y≥44，两矩形不相交（中线 x=88）
/// - 被覆盖钮 (16,52)-(68,80)   —— flyout 开时整体落在 flyout 矩形内
/// - menu 弹层 (62,44) 起：plain 内容宽 96（总宽 98）；rich 含 accelerator
///   （Caption 12px Small 档，Δ=54+21+32.3−96≈11.3）内容宽 ≈107.3（总宽
///   ≈109.3）——锚正下方，62+109.3=171.3 < 窗宽 320 不翻屏；总高 plain ≈63 /
///   rich ≈96（自然项高 ≈26 = padding 9 + 文本行 ≈16.7；每项另含 margin 上下
///   2+2，rich 另有分隔线 3），窗 200 下均锚下
fn build_with(rich: bool, theme: egui::Theme) -> egui_kittest::Harness<'static, PopupState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        // kittest 可访问性名检查对无名 input 类角色必 panic——SE-4 起
        // menu_separator 挂 Role::Splitter（无名语义），egui 0.37 is_input
        // 把 Splitter 判 input（slider 先例同型豁免：tests/snapshot.rs 注；
        // rich 变体含分隔线，统一豁免）
        .with_accessibility_check(false)
        .with_size(egui::vec2(320.0, 200.0)) // 窗高 200：rich 总高 ≈96 锚下不翻位
        .with_theme(theme) // 主题手段（tests/check_box.rs 家规）
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut PopupState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let (anchor, menu_anchor) = ui
                        .horizontal(|ui| {
                            let anchor = ui.button("锚件");
                            let menu_anchor = ui.button("菜单锚件");
                            (anchor, menu_anchor)
                        })
                        .inner;
                    if anchor.clicked() {
                        state.flyout_open = !state.flyout_open;
                    }
                    if menu_anchor.clicked() {
                        state.menu_open = !state.menu_open;
                    }
                    if ui.button("被覆盖钮").clicked() {
                        state.covered_clicked = true;
                    }
                    let _ = egui_fluent2::flyout(ui, &anchor, &mut state.flyout_open, |ui| {
                        ui.label("flyout 内容");
                        state.flyout_inner_w = ui.min_rect().width();
                    });
                    let _ =
                        egui_fluent2::menu_flyout(ui, &menu_anchor, &mut state.menu_open, |ui| {
                            let a = egui_fluent2::menu_item(ui, "动作甲");
                            // 乙按变体分叉：plain=普通 item（最简对照口径）、
                            // rich=accelerator 项（全件形态）
                            let b = if state.rich {
                                egui_fluent2::menu_item_accelerator(ui, "动作乙", "Ctrl+乙")
                            } else {
                                egui_fluent2::menu_item(ui, "动作乙")
                            };
                            if a.clicked() {
                                state.actioned = true;
                            }
                            state.item_a_rect = a.rect;
                            state.item_b_rect = b.rect;
                            if state.rich {
                                let sep = egui_fluent2::menu_separator(ui);
                                state.sep_h = sep.rect.height();
                                egui_fluent2::menu_item(ui, "动作丙");
                            }
                            // 容器宽载体（Δ 轴断言——闭包尾 min_rect = set_width 终宽）
                            state.menu_content_w = ui.min_rect().width();
                        });
                });
            },
            PopupState {
                rich,
                ..PopupState::default()
            },
        )
}

fn build() -> egui_kittest::Harness<'static, PopupState> {
    build_with(true, egui::Theme::Dark) // 行为断言默认 rich 菜单
}

/// 测试本地状态袋：Rect 字段初值 `Rect::NOTHING`（语义=未测量）。
/// 手写 `impl Default`（egui Rect 不实现 Default，勿 derive——E0277）。
struct PopupState {
    flyout_open: bool,
    menu_open: bool,
    covered_clicked: bool,
    actioned: bool,
    rich: bool,
    flyout_inner_w: f32,
    menu_content_w: f32,
    item_a_rect: egui::Rect,
    item_b_rect: egui::Rect,
    sep_h: f32,
}

impl Default for PopupState {
    fn default() -> Self {
        Self {
            flyout_open: false,
            menu_open: false,
            covered_clicked: false,
            actioned: false,
            rich: false,
            flyout_inner_w: 0.0,
            menu_content_w: 0.0,
            item_a_rect: egui::Rect::NOTHING,
            item_b_rect: egui::Rect::NOTHING,
            sep_h: 0.0,
        }
    }
}

// ---------------------------------------------------------------------------
// 行为断言（40-acceptance #1/#2/#3/#5）
// ---------------------------------------------------------------------------

/// #1 flyout 开关：点锚件开（层内 label 可查）→ Escape 关（state 翻假 + 层消失）。
#[test]
fn flyout_opens_and_escapes() {
    let mut harness = build();
    harness.get_by_label("锚件").click();
    harness.run();
    assert!(harness.state().flyout_open, "点击锚件后 flyout 应开");
    assert!(
        harness.query_by_label("flyout 内容").is_some(),
        "flyout 开后层内 label 应可查询"
    );
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run(); // 双帧推进：关闭当帧层仍渲染、a11y 树仍含层内容
    assert!(!harness.state().flyout_open, "Escape 后 flyout 应关");
    assert!(
        harness.query_by_label("flyout 内容").is_none(),
        "关闭后层内 label 应消失"
    );
}

/// #3 层外点击语义（egui 口径）：flyout 开时点层外按钮「菜单锚件」→
/// 关层且该控件照常触发（无层外点击吸收；载体=helper 内 menu_anchor toggle 接线）。
#[test]
fn flyout_closes_on_outside_click() {
    let mut harness = build();
    harness.get_by_label("锚件").click();
    harness.run();
    harness.get_by_label("菜单锚件").click(); // 层外按钮（几何实测在 flyout 矩形外）
    harness.run();
    harness.run();
    assert!(!harness.state().flyout_open, "层外点击后 flyout 应关");
    assert!(
        harness.state().menu_open,
        "层外控件应照常触发（menu_open 翻转为真——egui 无层外吸收）"
    );
}

/// #3 覆盖区吞击：flyout 开时点其覆盖区内的「被覆盖钮」→ 不关层不触发
/// （单目标吞击）；Escape 关层后同位点击 → 触发。
#[test]
fn click_on_covered_widget_is_swallowed() {
    let mut harness = build();
    let covered_center = harness.get_by_label("被覆盖钮").rect().center();
    harness.get_by_label("锚件").click();
    harness.run();
    harness.drag_at(covered_center);
    harness.drop_at(covered_center);
    harness.run();
    harness.run();
    assert!(harness.state().flyout_open, "覆盖区点击不应关层");
    assert!(
        !harness.state().covered_clicked,
        "覆盖区点击不应落到下层按钮"
    );
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    harness.drag_at(covered_center);
    harness.drop_at(covered_center);
    harness.run();
    assert!(
        harness.state().covered_clicked,
        "关层后同位点击应触发被覆盖钮"
    );
}

/// #2 menu 项点动作：层内 menu_item 点击 → `clicked()` 真（actioned）且
/// 层随 CloseOnClick 自动关。
#[test]
fn menu_item_click_runs_and_closes() {
    let mut harness = build();
    harness.get_by_label("菜单锚件").click();
    harness.run();
    harness.get_by_label("动作甲").click();
    harness.run();
    harness.run();
    assert!(harness.state().actioned, "动作甲点击应执行");
    assert!(!harness.state().menu_open, "项点后 menu 层应自动关");
}

/// #5 Escape 关 menu 层 + 层内非项区域点击关层（CloseOnClick 口径——点项间
/// 空档/沟=点容器）。
#[test]
fn menu_escape_and_inside_click() {
    let mut harness = build();
    harness.get_by_label("菜单锚件").click();
    harness.run();
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(!harness.state().menu_open, "Escape 后 menu 层应关");

    // 再开，点层内项间空档（rect=本体口径下不在命中区 → 命中容器 → CloseOnClick）
    harness.get_by_label("菜单锚件").click();
    harness.run();
    let (a_bottom, b_top) = {
        let s = harness.state();
        (s.item_a_rect.bottom(), s.item_b_rect.top())
    };
    let gap_x = harness.get_by_label("菜单锚件").rect().center().x; // 菜单锚件中线（实测 x=88）
    let gap_center = egui::pos2(gap_x, (a_bottom + b_top) * 0.5);
    harness.drag_at(gap_center);
    harness.drop_at(gap_center);
    harness.run();
    harness.run();
    assert!(
        !harness.state().menu_open,
        "层内非项区域点击应关 menu 层（CloseOnClick）"
    );
}

// ---------------------------------------------------------------------------
// 规格值断言（值前置，rich harness——sep_h 载体只在 rich 变体存在）
// ---------------------------------------------------------------------------

#[test]
fn menu_item_geometry_matches_spec() {
    let mut harness = build_with(true, egui::Theme::Dark);
    // 双层同时置位开（探针 H1 形态）：flyout_inner_w 载体在 flyout 内容闭包里，
    // 只点菜单锚件时 flyout 从未开过、闭包不跑——两层都须开
    harness.state_mut().flyout_open = true;
    harness.state_mut().menu_open = true;
    harness.run();
    // 两帧自锁收敛：首帧（sizing pass 不可见）按基宽收集档位与 Δ，次帧起
    // 容器固定宽生效——宽度断言必须读收敛帧
    harness.run();
    let s = harness.state();
    // flyout 内容最小宽 = FLYOUT_MIN_WIDTH（set_min_width 效应直读）
    assert_eq!(s.flyout_inner_w, 96.0, "flyout 内容宽 = FLYOUT_MIN_WIDTH");
    // 窄档行高 ≈26（padding 纵和 9 + 文本行，实测 ≈26）
    assert!(
        (24.0..=28.0).contains(&s.item_a_rect.height()),
        "menu_item 窄档行高 ≈26（padding 9 + 文本行），实测 {}",
        s.item_a_rect.height()
    );
    // rich accelerator 宽轴（Caption 12px 档：Δ=54+21+32.3−96≈11.3 → 容器
    // ≈107.3；区间含字体漂移余量）：accelerator 菜单容器加宽后行内预算 =
    // 本体 −22 ≈77.3 ≥ 需求 77.3 → 「动作乙」文本完整渲染（现役窄竖痕裁剪
    // 形态解除）
    assert!(
        (105.0..=110.0).contains(&s.menu_content_w),
        "rich 菜单容器宽 = 96+Δ11.3 ≈107.3，实测 {}",
        s.menu_content_w
    );
    // item 本体宽随容器（容器 − 沟 8）
    assert!(
        (s.menu_content_w - 8.0 - s.item_a_rect.width()).abs() < 0.01,
        "item 本体宽 = 容器宽 − 沟 8，容器 {} 本体 {}",
        s.menu_content_w,
        s.item_a_rect.width()
    );
    // 相邻项间距 = item margin 上下 2+2（item_spacing.y 已置 0；
    // rect=本体 + 纵向前后各 2px 手段）
    assert_eq!(
        s.item_b_rect.top() - s.item_a_rect.bottom(),
        4.0,
        "项距 = MENU_ITEM_MARGIN 上下 2+2"
    );
    // 分隔线高 = MENU_SEPARATOR_HEIGHT
    assert_eq!(s.sep_h, 1.0, "分隔线高 = MENU_SEPARATOR_HEIGHT");
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance #6）：12 张。
//
// flyout dark closed/open + light closed/open；menu dark
// open/item-hover/pressed/focused/disabled/rich + light open/rich。
// menu open/item-hover/pressed/focused/disabled 拍 plain 内容、rich 态拍全件
// （两态图不恒等）；menu 不设 closed 张目——两容器 closed 基准恒等，由
// flyout-dark-closed 承载（r4-m4）。
//
// rich 快照预期形态（迭代⑳ Δ 轴 + Caption 12px 修正后更新）：容器加宽
// 96+Δ11.3 ≈107.3 后行内预算 ≈77.3 ≥ 需求 77.3——「动作乙」文本**完整渲染**
// （现役「窄竖痕」裁剪形态按 Δ 轴解除），右对齐「Ctrl+乙」12px Caption 档
// 完整。判据看「加速键列完整、无叠印、文本列完整」——勿报「文本缺失」假
// 阳性，也勿报「叠印」。
// ---------------------------------------------------------------------------

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——快照渲染经此锁全局串行（tests/check_box.rs
/// 家规）。家规升级（impl-r1 F3）：锁只覆盖 render 段、不覆盖 harness 构建
/// 时的设备创建——测试进程级串行由 `.cargo/config.toml`
/// `RUST_TEST_THREADS=1` 全局强制，默认 `cargo test` 即串行
static RENDER_LOCK: Mutex<()> = Mutex::new(());

fn snap(mut harness: egui_kittest::Harness<'static, PopupState>, name: &str) {
    // 渲染（含 LazyRenderer 首次建 wgpu 设备）全程持锁串行
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.run();
    harness.snapshot(name);
}

/// open/rich 态规程（r1-I3/r2-I-b）：点锚件开 → run() 收敛（sizing pass +
/// fade-in）→ remove_cursor → run()——remove_cursor 只入队 PointerGone 不驱动
/// 帧，必须补一帧生效（hover 与合成光标消失、锚件回 inactive 档）
fn opened(
    anchor: &str,
    theme: egui::Theme,
    rich: bool,
) -> egui_kittest::Harness<'static, PopupState> {
    let mut harness = build_with(rich, theme);
    harness.get_by_label(anchor).click();
    harness.run();
    harness.remove_cursor();
    harness.run();
    harness
}

/// item-hover 态规程：开 menu → hover_at item 中心 → run → set_render_cursor
/// (false)——指针 hover 必须在（拍 hover 底色档本身），合成光标不入图
/// （与 check_box hover 快照保留光标家规的差异：彼处测含光标真实观感）
fn menu_item_hovered() -> egui_kittest::Harness<'static, PopupState> {
    let mut harness = build_with(false, egui::Theme::Dark);
    harness.get_by_label("菜单锚件").click();
    harness.run();
    let center = harness.get_by_label("动作甲").rect().center();
    harness.hover_at(center);
    harness.run();
    harness.set_render_cursor(false);
    harness
}

/// pressed 态规程（照 check_box pressed 家规 tests/check_box.rs:111-117）：
/// 开 menu → hover_at item 中心 → drag_at 同点按下不释放——CloseOnClick 释放
/// 才关、按住层保持开（pressed_bg 入图）
fn menu_item_pressed() -> egui_kittest::Harness<'static, PopupState> {
    let mut harness = build_with(false, egui::Theme::Dark);
    harness.get_by_label("菜单锚件").click();
    harness.run();
    let center = harness.get_by_label("动作甲").rect().center();
    harness.hover_at(center);
    harness.drag_at(center); // 按下不释放：无对应 drop_at
    harness
}

/// focused 态规程（照 check_box focus 家规）：开 menu → remove_cursor → run()
/// （指针清场、hover 消）→ 方向键聚焦首项（探针 B 实证：点击不给锚件焦点，
/// ArrowDown 经 from_empty 聚焦首项）→ run()——焦点环独占图、无 hover 叠加
fn menu_item_focused() -> egui_kittest::Harness<'static, PopupState> {
    let mut harness = build_with(false, egui::Theme::Dark);
    harness.get_by_label("菜单锚件").click();
    harness.run();
    harness.remove_cursor();
    harness.run();
    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    harness
}

/// disabled 变体 harness（r7-I-1/r8-I-2）：menu_flyout 内容经
/// `add_enabled_ui(false)` 包 menu_item 单项（check_box.rs:67 家规同款）
fn build_disabled() -> egui_kittest::Harness<'static, PopupState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 200.0))
        .with_theme(egui::Theme::Dark)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            |ui, state: &mut PopupState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let menu_anchor = ui.horizontal(|ui| ui.button("菜单锚件")).inner;
                    if menu_anchor.clicked() {
                        state.menu_open = !state.menu_open;
                    }
                    let _ =
                        egui_fluent2::menu_flyout(ui, &menu_anchor, &mut state.menu_open, |ui| {
                            ui.add_enabled_ui(false, |ui| {
                                egui_fluent2::menu_item(ui, "动作甲");
                            });
                        });
                });
            },
            PopupState::default(),
        )
}

// ---- flyout 4 张 ----

/// closed 态：无指针注入、直接快照（不误显由本张承载）
#[test]
fn snapshot_flyout_dark_closed() {
    snap(build_with(false, egui::Theme::Dark), "flyout-dark-closed");
}

#[test]
fn snapshot_flyout_dark_open() {
    snap(opened("锚件", egui::Theme::Dark, false), "flyout-dark-open");
}

#[test]
fn snapshot_flyout_light_closed() {
    snap(build_with(false, egui::Theme::Light), "flyout-light-closed");
}

#[test]
fn snapshot_flyout_light_open() {
    snap(
        opened("锚件", egui::Theme::Light, false),
        "flyout-light-open",
    );
}

// ---- menu dark 6 张 ----

#[test]
fn snapshot_menu_dark_open() {
    snap(
        opened("菜单锚件", egui::Theme::Dark, false),
        "menu-dark-open",
    );
}

#[test]
fn snapshot_menu_dark_item_hover() {
    snap(menu_item_hovered(), "menu-dark-item-hover");
}

#[test]
fn snapshot_menu_dark_pressed() {
    snap(menu_item_pressed(), "menu-dark-pressed");
}

#[test]
fn snapshot_menu_dark_focused() {
    snap(menu_item_focused(), "menu-dark-focused");
}

#[test]
fn snapshot_menu_dark_disabled() {
    // 开层手段 = state_mut() 置位（kittest lib.rs:638 在位）；无指针注入故
    // 无 hover/光标污染——勿照字面直接 run()：初值 false 走入口短路，弹层
    // 不渲染（r5-I-A 同构教训）
    let mut harness = build_disabled();
    harness.state_mut().menu_open = true;
    snap(harness, "menu-dark-disabled");
}

/// rich 态拍全件（含 accelerator + 分隔线——与 open 的 plain 两项不恒等）
#[test]
fn snapshot_menu_dark_rich() {
    snap(
        opened("菜单锚件", egui::Theme::Dark, true),
        "menu-dark-rich",
    );
}

// ---- menu light 2 张 ----

#[test]
fn snapshot_menu_light_open() {
    snap(
        opened("菜单锚件", egui::Theme::Light, false),
        "menu-light-open",
    );
}

#[test]
fn snapshot_menu_light_rich() {
    snap(
        opened("菜单锚件", egui::Theme::Light, true),
        "menu-light-rich",
    );
}
