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
        // menu_separator 挂 Role::Splitter（无名语义），egui 0.38 is_input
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
    // 开层手段 = state_mut() 置位（kittest lib.rs:666 在位）；无指针注入故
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

// ---------------------------------------------------------------------------
// Flyout 方位预设（迭代㊺——flyout_with_placement / menu_flyout_with_placement +
// FlyoutPlacement；断言值逐字 50-plan §3.2 值前置块，夹具 40-acceptance §0）
//
// 测试先行（AGENTS §4.3「断言先行」）：本节测试先于实现落盘。几何主红 19 条
// （G1–G14 / GM1–GM5——择位与再量的红 → 绿证据）与快照 21 张；契约继承锚
// 8 条（K1–K8——弹层 id 派生 / 关闭语义 / 子菜单链编排 / 拆分按钮开合检测）
// 锚「组装没有走样」，从最小桩期起就是绿的，不充当新功能的红证据。方位
// 变体：断言 27 条、快照 21 张。下文各条 doc 注里的「桩期」指两个新入口还是
// 最小桩的时候（逐字转调现役函数、方位未做）——那里的矩形是现役链的落位，
// 留作回归参照：测试重新红、且左值等于它，说明择位整体退回了现役链。
//
// 夹具前提（期望值在什么条件下量得——换前提即换数；10-ui §5.1）：
// - 窗 320×200（按帧载体 400×200、十二档图鉴 400×240），CentralPanel
//   `Frame::NONE`——内容区起点 (0,0)，没有上面夹具那两层 8px 内边距；
// - 锚件由 `scope_builder(max_rect)` + `allocate_exact_size` 钉位：命中矩形 =
//   绘制矩形 = 锚矩形，`widget_info` 命名「方位锚」；
// - 钉尺寸夹具的内容闭包只设最小尺寸、不放文字（flyout 96×16 → 弹层 130×50；
//   menu `set_min_height(44)` → 弹层 98×50）——期望矩形与字体源无关。往几何
//   夹具里加文字、按钮、分隔线都属换前提。唯一例外 GM4 / GM5：放两个真实
//   快捷键项，判读只取与字体源无关的量；
// - 读数写在面板闭包尾、弹层调用返回之后（本帧的读数）——pass 结束后从
//   harness 外面读 `read_response` 读到的是上一帧的响应。构建期即开层：
//   `build_ui_state` 先跑的那一帧是测量帧（不可见、原点矩形），随后 kittest
//   自己跑到稳定，测试里的 `run()` 只多补一帧、属保险；
// - 无障碍名检查照开（kittest 缺省）——本节夹具零豁免。
// ---------------------------------------------------------------------------

use egui_fluent2::FlyoutPlacement;

/// 钉尺寸内容（载体 G：96×16 → 弹层 130×50 = 内容 + 内距 16/15/16/17 + 描边 2）
const C: egui::Vec2 = egui::vec2(96.0, 16.0);
/// 中部锚件矩形（载体 G / N / B 共用）
const MID: egui::Rect = r(110.0, 86.0, 210.0, 114.0);
/// G13 宽锚 (80,75)-(240,125)——上、下装得下，左、右装不下（锚宽 160 大于
/// 弹层宽 130：缘对齐与居中、左缘与右缘都分得开）
const WIDE: egui::Rect = r(80.0, 75.0, 240.0, 125.0);
/// 按帧载体的窗 400×200（右侧空档 100——装得下基宽 98、装不下加宽后的宽）
const FP_FRAMES_WIN: egui::Vec2 = egui::vec2(400.0, 200.0);
/// 十二档图鉴窗 400×240 与锚件 (150,106)-(250,134)——四侧都装得下
const FP_GALLERY_WIN: egui::Vec2 = egui::vec2(400.0, 240.0);
const FP_GALLERY_ANCHOR: egui::Rect = r(150.0, 106.0, 250.0, 134.0);
/// 其余快照景的窗 320×200
const FP_SMALL_WIN: egui::Vec2 = egui::vec2(320.0, 200.0);

/// 取矩形（值前置块原名单字 `r`——断言行逐字照抄的前提）
const fn r(min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> egui::Rect {
    egui::Rect::from_min_max(egui::pos2(min_x, min_y), egui::pos2(max_x, max_y))
}

/// 钉位锚件：`scope_builder(max_rect = 锚矩形)` 里按锚矩形大小占位——命中矩形
/// = 绘制矩形 = 锚矩形；`widget_info` 命名（kittest 无障碍名检查照开）
fn fp_place_anchor(ui: &mut egui::Ui, anchor: egui::Rect) -> egui::Response {
    let response = ui
        .scope_builder(
            egui::UiBuilder::new()
                .max_rect(anchor)
                .layout(egui::Layout::top_down(egui::Align::LEFT)),
            |ui| ui.allocate_exact_size(anchor.size(), egui::Sense::click()),
        )
        .inner
        .1;
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "方位锚".to_owned()));
    response
}

/// 钉位夹具的内容闭包（载体 G / N / F 共用一套构造，只差内容）
#[derive(Clone, Copy)]
enum FpPinned {
    /// flyout：内容只设最小尺寸（载体 G）
    Flyout(egui::Vec2),
    /// menu：内容 `set_min_height(44)`（载体 N——弹层 98×50）
    MenuPinned,
    /// menu：两个快捷键项 "Action A" / "Ctrl+A"、"Action B" / "Ctrl+B"（载体 F）
    MenuAccel,
}

/// 钉位夹具状态袋：`open` 初值真（构建期即开层）；`frames` 逐帧读数，元素 =
/// (开层段号, 本帧弹层矩形与可见性)，None = 弹层 id 下本帧没有响应
#[derive(Default)]
struct FpPinnedState {
    open: bool,
    /// 开层段号：0 = 首次开层、1 = 关层、2 = 再次开层（载体 F 关层再开用）
    phase: u8,
    frames: Vec<(u8, Option<(egui::Rect, bool)>)>,
}

/// 钉位夹具（载体 G / N / F）：行为断言 harness——不换装快照选项；读数写在
/// 面板闭包尾、弹层调用返回之后。flyout 读默认派生的弹层 id，menu 读
/// `anchor.id.with("menu_flyout")`（与 menu_flyout 同一字面量）
fn fp_pinned_harness(
    window: egui::Vec2,
    anchor: egui::Rect,
    placement: FlyoutPlacement,
    content: FpPinned,
) -> egui_kittest::Harness<'static, FpPinnedState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(window)
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut FpPinnedState| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| {
                        let anchor_resp = fp_place_anchor(ui, anchor);
                        let popup_id = match content {
                            FpPinned::Flyout(_) => egui::Popup::default_response_id(&anchor_resp),
                            FpPinned::MenuPinned | FpPinned::MenuAccel => {
                                anchor_resp.id.with("menu_flyout")
                            }
                        };
                        match content {
                            FpPinned::Flyout(min) => {
                                let _ = egui_fluent2::flyout_with_placement(
                                    ui,
                                    &anchor_resp,
                                    &mut state.open,
                                    placement,
                                    |ui| ui.set_min_size(min),
                                );
                            }
                            FpPinned::MenuPinned => {
                                let _ = egui_fluent2::menu_flyout_with_placement(
                                    ui,
                                    &anchor_resp,
                                    &mut state.open,
                                    placement,
                                    |ui| ui.set_min_height(44.0),
                                );
                            }
                            FpPinned::MenuAccel => {
                                let _ = egui_fluent2::menu_flyout_with_placement(
                                    ui,
                                    &anchor_resp,
                                    &mut state.open,
                                    placement,
                                    |ui| {
                                        let _ = egui_fluent2::menu_item_accelerator(
                                            ui, "Action A", "Ctrl+A",
                                        );
                                        let _ = egui_fluent2::menu_item_accelerator(
                                            ui, "Action B", "Ctrl+B",
                                        );
                                    },
                                );
                            }
                        }
                        state.frames.push((
                            state.phase,
                            ui.ctx()
                                .read_response(popup_id)
                                .map(|response| (response.rect, response.visible())),
                        ));
                    });
            },
            FpPinnedState {
                open: true,
                ..FpPinnedState::default()
            },
        )
}

/// 末帧弹层矩形（载体 G / N 的读数——收敛后的画面）
fn fp_last_rect(harness: &egui_kittest::Harness<'static, FpPinnedState>) -> egui::Rect {
    harness
        .state()
        .frames
        .last()
        .and_then(|(_, frame)| *frame)
        .map(|(rect, _)| rect)
        .expect("弹层矩形应在档（读到 None = 夹具坏了，不是被测行为）")
}

/// 载体 G：窗 320×200、flyout 弹层——返回收敛后的弹层矩形
fn fp_flyout(anchor: egui::Rect, placement: FlyoutPlacement, content: egui::Vec2) -> egui::Rect {
    let mut harness = fp_pinned_harness(
        egui::vec2(320.0, 200.0),
        anchor,
        placement,
        FpPinned::Flyout(content),
    );
    harness.run();
    fp_last_rect(&harness)
}

/// 载体 N：窗 320×200、menu 弹层 98×50——返回收敛后的弹层矩形
fn fp_menu(anchor: egui::Rect, placement: FlyoutPlacement) -> egui::Rect {
    let mut harness = fp_pinned_harness(
        egui::vec2(320.0, 200.0),
        anchor,
        placement,
        FpPinned::MenuPinned,
    );
    harness.run();
    fp_last_rect(&harness)
}

/// 载体 F 的逐帧读数列表（下标 = 帧序；元素 = 本帧弹层矩形与可见性，None =
/// 本帧弹层 id 下没有响应）
type FpFrames = Vec<Option<(egui::Rect, bool)>>;

/// 某一开层段的逐帧读数（下标 = 该段帧序，帧 0 = 测量帧）
fn fp_frames_of(harness: &egui_kittest::Harness<'static, FpPinnedState>, phase: u8) -> FpFrames {
    harness
        .state()
        .frames
        .iter()
        .filter(|(p, _)| *p == phase)
        .map(|(_, frame)| *frame)
        .collect()
}

/// 保险：某一开层段的读数不足四帧再 `step()` 补（kittest 构建期自己跑到稳定，
/// 下标 0–3 在构建返回时就已齐——10-ui §3.3；每步必推进一帧，上限只是防呆）
fn fp_fill_frames(harness: &mut egui_kittest::Harness<'static, FpPinnedState>, phase: u8) {
    for _ in 0..8 {
        if fp_frames_of(harness, phase).len() >= 4 {
            break;
        }
        harness.step();
    }
}

/// 载体 F：载体 N 的构造 + 逐帧记录（两个快捷键项）——返回首次开层的逐帧读数
/// （下标 = 帧序：帧 0 = 测量帧、帧 1 = 再量帧）
fn fp_menu_frames(anchor: egui::Rect, placement: FlyoutPlacement) -> FpFrames {
    let mut harness = fp_pinned_harness(FP_FRAMES_WIN, anchor, placement, FpPinned::MenuAccel);
    harness.run();
    fp_fill_frames(&mut harness, 0);
    fp_frames_of(&harness, 0)
}

/// 载体 F 关层再开（两段之间菜单内容不变：open 置假、run()；置真、run()）——
/// 返回（首次开层那一段, 再次开层那一段），每段的元素同 fp_menu_frames
fn fp_menu_frames_reopen(anchor: egui::Rect, placement: FlyoutPlacement) -> (FpFrames, FpFrames) {
    let mut harness = fp_pinned_harness(FP_FRAMES_WIN, anchor, placement, FpPinned::MenuAccel);
    harness.run();
    fp_fill_frames(&mut harness, 0);
    harness.state_mut().phase = 1;
    harness.state_mut().open = false;
    harness.run();
    harness.state_mut().phase = 2;
    harness.state_mut().open = true;
    harness.run();
    fp_fill_frames(&mut harness, 2);
    (fp_frames_of(&harness, 0), fp_frames_of(&harness, 2))
}

/// 行为夹具状态袋（载体 B）：计数位 + 闭包尾读数
#[derive(Default)]
struct FpBehaviorState {
    /// 调用方持态（锚件点击 toggle 接线）
    open: bool,
    /// 闭包尾读数：弹层 id 下本帧有没有响应
    id_seen: bool,
    /// 闭包尾读数：拆分按钮返回面 `r.open`（K6）
    open_now: bool,
    inside_clicked: u32,
    outside_clicked: u32,
    actioned: u32,
}

/// 载体 B（flyout）：中部钉位锚 + 左上角「层外钮」+ 层内「flyout 内容」标签与
/// 「层内按钮」；窗 320×200。层外钮在任何落位形态下都在弹层矩形外
fn fp_flyout_behavior(
    placement: FlyoutPlacement,
) -> egui_kittest::Harness<'static, FpBehaviorState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 200.0))
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut FpBehaviorState| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| {
                        let outside = ui
                            .scope_builder(
                                egui::UiBuilder::new().max_rect(r(8.0, 8.0, 88.0, 36.0)),
                                |ui| ui.button("层外钮"),
                            )
                            .inner;
                        if outside.clicked() {
                            state.outside_clicked += 1;
                        }
                        let anchor = fp_place_anchor(ui, MID);
                        if anchor.clicked() {
                            state.open = !state.open;
                        }
                        let _ = egui_fluent2::flyout_with_placement(
                            ui,
                            &anchor,
                            &mut state.open,
                            placement,
                            |ui| {
                                ui.label("flyout 内容");
                                if ui.button("层内按钮").clicked() {
                                    state.inside_clicked += 1;
                                }
                            },
                        );
                        state.id_seen = ui
                            .ctx()
                            .read_response(egui::Popup::default_response_id(&anchor))
                            .is_some();
                    });
            },
            FpBehaviorState {
                open: true,
                ..FpBehaviorState::default()
            },
        )
}

/// 载体 B（menu）：中部钉位锚 + menu 弹层；`with_submenu` 分叉链含 / 不含
/// 子菜单行（不放分隔线——kittest 无障碍名检查照开）
fn fp_menu_behavior(
    placement: FlyoutPlacement,
    with_submenu: bool,
) -> egui_kittest::Harness<'static, FpBehaviorState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 200.0))
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut FpBehaviorState| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| {
                        let anchor = fp_place_anchor(ui, MID);
                        if anchor.clicked() {
                            state.open = !state.open;
                        }
                        let _ = egui_fluent2::menu_flyout_with_placement(
                            ui,
                            &anchor,
                            &mut state.open,
                            placement,
                            |ui| {
                                let item = egui_fluent2::menu_item(ui, "动作甲");
                                if item.clicked() {
                                    state.actioned += 1;
                                }
                                if with_submenu {
                                    let _ = egui_fluent2::MenuItem::new("子菜单")
                                        .submenu(|ui| {
                                            let _ = egui_fluent2::menu_item(ui, "子动作甲");
                                            let _ = egui_fluent2::menu_item(ui, "子动作乙");
                                        })
                                        .show(ui);
                                } else {
                                    let _ = egui_fluent2::menu_item(ui, "动作乙");
                                }
                            },
                        );
                        state.id_seen = ui
                            .ctx()
                            .read_response(anchor.id.with("menu_flyout"))
                            .is_some();
                    });
            },
            FpBehaviorState {
                open: true,
                ..FpBehaviorState::default()
            },
        )
}

/// 载体 B（拆分按钮——SB-10 契约的标准编排样板，标签照 tests/split_button.rs）：
/// 次半 clicked 置 open，flyout 锚 primary、层内「层内容」
fn fp_split_button_behavior(
    placement: FlyoutPlacement,
) -> egui_kittest::Harness<'static, FpBehaviorState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 200.0))
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut FpBehaviorState| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| {
                        let r = egui_fluent2::split_button(ui, "执行");
                        if r.secondary.clicked() {
                            state.open = true;
                        }
                        state.open_now = r.open;
                        if state.open {
                            let _ = egui_fluent2::flyout_with_placement(
                                ui,
                                &r.primary,
                                &mut state.open,
                                placement,
                                |ui| ui.label("层内容"),
                            );
                        }
                    });
            },
            FpBehaviorState::default(),
        )
}

/// 快照景内容（载体 P——演示同款内容）
#[derive(Clone, Copy)]
enum FpSnapContent {
    /// 标签「flyout 内容」+ 按钮「层内按钮」
    Flyout,
    /// 「动作甲」+「动作乙」带快捷键「Ctrl+乙」
    MenuAccel,
    /// 「动作甲」+ 子菜单行「子菜单」（子层两项）
    MenuSubmenu,
}

/// 快照载体（载体 P）：钉位矩形同载体 G，锚件换成真按钮——只登记命中区的
/// 钉位锚在图上看不见，读图判据「缝、对齐、不压锚件」要有参照物；窗与主题
/// 按景给。合成光标不入图；落盘走上面的 snap
fn fp_snap(
    window: egui::Vec2,
    anchor: egui::Rect,
    placement: FlyoutPlacement,
    theme: egui::Theme,
    content: FpSnapContent,
) -> egui_kittest::Harness<'static, PopupState> {
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(window)
        .with_theme(theme)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut PopupState| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| {
                        let anchor_resp = ui
                            .scope_builder(
                                egui::UiBuilder::new()
                                    .max_rect(anchor)
                                    .layout(egui::Layout::top_down(egui::Align::LEFT)),
                                |ui| ui.add_sized(anchor.size(), egui::Button::new("方位锚")),
                            )
                            .inner;
                        match content {
                            FpSnapContent::Flyout => {
                                state.flyout_open = true;
                                let _ = egui_fluent2::flyout_with_placement(
                                    ui,
                                    &anchor_resp,
                                    &mut state.flyout_open,
                                    placement,
                                    |ui| {
                                        ui.label("flyout 内容");
                                        let _ = ui.button("层内按钮");
                                    },
                                );
                            }
                            FpSnapContent::MenuAccel | FpSnapContent::MenuSubmenu => {
                                state.menu_open = true;
                                let _ = egui_fluent2::menu_flyout_with_placement(
                                    ui,
                                    &anchor_resp,
                                    &mut state.menu_open,
                                    placement,
                                    |ui| {
                                        let _ = egui_fluent2::menu_item(ui, "动作甲");
                                        match content {
                                            FpSnapContent::MenuAccel => {
                                                let _ = egui_fluent2::menu_item_accelerator(
                                                    ui,
                                                    "动作乙",
                                                    "Ctrl+乙",
                                                );
                                            }
                                            _ => {
                                                let _ = egui_fluent2::MenuItem::new("子菜单")
                                                    .submenu(|ui| {
                                                        let _ =
                                                            egui_fluent2::menu_item(ui, "子动作甲");
                                                        let _ =
                                                            egui_fluent2::menu_item(ui, "子动作乙");
                                                    })
                                                    .show(ui);
                                            }
                                        }
                                    },
                                );
                            }
                        }
                    });
            },
            PopupState::default(),
        );
    harness.set_render_cursor(false);
    harness
}

// ---- G 组：flyout 弹层几何主红项（载体 G；期望矩形 10-ui §5.2 / §5.3）----
//
// 十四条在最小桩期全红（转调现役 flyout：落位是现役链——下方左对齐 / egui
// 缺省备选链 / 间距 0；断言红，非 panic）。各条 doc 注里的「桩期 (矩形)」即
// 该行的现役落位，留作回归参照。

/// G1 基本落位 + 间距 4（锚底 114 + 4 = 弹层顶 118）；桩期 (110,114)-(240,164)
#[test]
fn fp_bottom_edge_aligned_left_mid_anchor() {
    assert_eq!(
        fp_flyout(MID, FlyoutPlacement::BottomEdgeAlignedLeft, C),
        r(110.0, 118.0, 240.0, 168.0)
    );
}

/// G2 居中档落到上方（锚中心 x=160 = 弹层中心）；桩期 (110,114)-(240,164)
#[test]
fn fp_top_centered_mid_anchor() {
    assert_eq!(
        fp_flyout(MID, FlyoutPlacement::Top, C),
        r(95.0, 32.0, 225.0, 82.0)
    );
}

/// G3 沿缘滑动：右缘对齐要落到 x=−14，滑到窗口左缘 0；桩期 (16,44)-(146,94)
#[test]
fn fp_bottom_edge_aligned_right_slides_to_window_edge() {
    assert_eq!(
        fp_flyout(
            r(16.0, 16.0, 116.0, 44.0),
            FlyoutPlacement::BottomEdgeAlignedRight,
            C
        ),
        r(0.0, 48.0, 130.0, 98.0)
    );
}

/// G4 回退顺序：左、右都装不下，回退到上（第三步）；桩期 (110,114)-(240,164)
#[test]
fn fp_left_falls_back_to_top() {
    assert_eq!(
        fp_flyout(MID, FlyoutPlacement::Left, C),
        r(95.0, 32.0, 225.0, 82.0)
    );
}

/// G5 回退带着对齐方式走：右侧装不下，落到上侧左缘对齐；桩期 (110,114)-(240,164)
#[test]
fn fp_right_edge_top_falls_back_to_top_with_start() {
    assert_eq!(
        fp_flyout(MID, FlyoutPlacement::RightEdgeAlignedTop, C),
        r(110.0, 32.0, 240.0, 82.0)
    );
}

/// G6 回退带着对齐方式走：左侧装不下，落到上侧右缘对齐；桩期 (110,114)-(240,164)
#[test]
fn fp_left_edge_bottom_falls_back_to_top_with_end() {
    assert_eq!(
        fp_flyout(MID, FlyoutPlacement::LeftEdgeAlignedBottom, C),
        r(80.0, 32.0, 210.0, 82.0)
    );
}

/// G7 贴右边：上侧装不下，回退到下侧并滑到窗口右缘；桩期 (174,44)-(304,94)
#[test]
fn fp_top_edge_left_falls_back_to_bottom_and_slides() {
    assert_eq!(
        fp_flyout(
            r(204.0, 16.0, 304.0, 44.0),
            FlyoutPlacement::TopEdgeAlignedLeft,
            C
        ),
        r(190.0, 48.0, 320.0, 98.0)
    );
}

/// G8 贴左上角：回退到下侧，居中后滑到窗口左缘，不压锚件；桩期 (8,36)-(138,86)
#[test]
fn fp_top_corner_falls_back_to_bottom_without_covering() {
    assert_eq!(
        fp_flyout(r(8.0, 8.0, 108.0, 36.0), FlyoutPlacement::Top, C),
        r(0.0, 40.0, 130.0, 90.0)
    );
}

/// G9 贴右下角：右侧装不下，回退到左侧，顶缘对齐后再钳到窗口下缘；桩期
/// (174,106)-(304,156)
#[test]
fn fp_right_edge_top_corner_falls_back_to_left_and_clamps() {
    assert_eq!(
        fp_flyout(
            r(204.0, 156.0, 304.0, 184.0),
            FlyoutPlacement::RightEdgeAlignedTop,
            C
        ),
        r(70.0, 150.0, 200.0, 200.0)
    );
}

/// G10 边缝：右侧空档恰等于弹层宽 130，装得下；间距把弹层顶出右缘、被推回
/// （与锚件的缝是 0）；桩期 (90,36)-(220,86)
#[test]
fn fp_flush_window_edge_room_equals_width() {
    assert_eq!(
        fp_flyout(
            r(90.0, 8.0, 190.0, 36.0),
            FlyoutPlacement::RightEdgeAlignedTop,
            C
        ),
        r(190.0, 8.0, 320.0, 58.0)
    );
}

/// G11 四侧都放不下（内容 400×300 → 弹层 434×334）：取首选侧、不缩小、由
/// egui 推回；桩期 (0,0)-(434,334)
#[test]
fn fp_oversized_popup_keeps_preferred_side_unshrunk() {
    assert_eq!(
        fp_flyout(MID, FlyoutPlacement::Top, egui::vec2(400.0, 300.0)),
        r(-57.0, -134.0, 377.0, 200.0)
    );
}

/// G12 左侧装得下：左侧居中落位 + 间距 4（左缘 = 150 − 4 − 130）；桩期
/// (150,114)-(280,164)
#[test]
fn fp_left_fits_beside_anchor() {
    assert_eq!(
        fp_flyout(r(150.0, 86.0, 250.0, 114.0), FlyoutPlacement::Left, C),
        r(16.0, 75.0, 146.0, 125.0)
    );
}

/// G13 十二档总表（宽锚——上、下装得下，左、右装不下）：映射 + 回退带对齐方式
/// 的集成面；桩期十二档同一处 (80,125)-(210,175)
#[test]
fn fp_twelve_placements_table_on_wide_anchor() {
    assert_eq!(
        fp_flyout(WIDE, FlyoutPlacement::Top, C),
        r(95.0, 21.0, 225.0, 71.0)
    );
    assert_eq!(
        fp_flyout(WIDE, FlyoutPlacement::Bottom, C),
        r(95.0, 129.0, 225.0, 179.0)
    );
    assert_eq!(
        fp_flyout(WIDE, FlyoutPlacement::Left, C),
        r(95.0, 21.0, 225.0, 71.0)
    );
    assert_eq!(
        fp_flyout(WIDE, FlyoutPlacement::Right, C),
        r(95.0, 21.0, 225.0, 71.0)
    );
    assert_eq!(
        fp_flyout(WIDE, FlyoutPlacement::TopEdgeAlignedLeft, C),
        r(80.0, 21.0, 210.0, 71.0)
    );
    assert_eq!(
        fp_flyout(WIDE, FlyoutPlacement::TopEdgeAlignedRight, C),
        r(110.0, 21.0, 240.0, 71.0)
    );
    assert_eq!(
        fp_flyout(WIDE, FlyoutPlacement::BottomEdgeAlignedLeft, C),
        r(80.0, 129.0, 210.0, 179.0)
    );
    assert_eq!(
        fp_flyout(WIDE, FlyoutPlacement::BottomEdgeAlignedRight, C),
        r(110.0, 129.0, 240.0, 179.0)
    );
    assert_eq!(
        fp_flyout(WIDE, FlyoutPlacement::LeftEdgeAlignedTop, C),
        r(80.0, 21.0, 210.0, 71.0)
    );
    assert_eq!(
        fp_flyout(WIDE, FlyoutPlacement::LeftEdgeAlignedBottom, C),
        r(110.0, 21.0, 240.0, 71.0)
    );
    assert_eq!(
        fp_flyout(WIDE, FlyoutPlacement::RightEdgeAlignedTop, C),
        r(80.0, 21.0, 210.0, 71.0)
    );
    assert_eq!(
        fp_flyout(WIDE, FlyoutPlacement::RightEdgeAlignedBottom, C),
        r(110.0, 21.0, 240.0, 71.0)
    );
}

/// G14 上下都装不下、左右都装得下（内容 96×66 → 弹层 130×100）：取左（官方序
/// 第三步），底缘对齐；桩期 (190,14)-(320,114)
#[test]
fn fp_bottom_falls_back_to_left_when_top_and_bottom_do_not_fit() {
    assert_eq!(
        fp_flyout(
            r(134.0, 86.0, 190.0, 114.0),
            FlyoutPlacement::BottomEdgeAlignedRight,
            egui::vec2(96.0, 66.0)
        ),
        r(0.0, 14.0, 130.0, 114.0)
    );
}

// ---- GM 组：menu 弹层几何主红项（载体 N / F；期望值 10-ui §5.4）----
//
// 五条在最小桩期全红（转调现役 menu_flyout，同 G 组的道理）。

/// GM1 菜单弹层走同一套择位：下方左缘对齐 + 间距 4；桩期 (110,114)-(208,164)
#[test]
fn fp_menu_bottom_edge_aligned_left_mid_anchor() {
    assert_eq!(
        fp_menu(MID, FlyoutPlacement::BottomEdgeAlignedLeft),
        r(110.0, 118.0, 208.0, 168.0)
    );
}

/// GM2 贴右边：上侧装不下，回退到下侧（右缘 302 未越界，不滑动）；桩期
/// (204,44)-(302,94)
#[test]
fn fp_menu_top_edge_left_falls_back_to_bottom() {
    assert_eq!(
        fp_menu(
            r(204.0, 16.0, 304.0, 44.0),
            FlyoutPlacement::TopEdgeAlignedLeft
        ),
        r(204.0, 48.0, 302.0, 98.0)
    );
}

/// GM3 贴右下角：右侧装不下，回退到左侧，再钳到窗口下缘；桩期
/// (204,106)-(302,156)
#[test]
fn fp_menu_right_edge_top_corner_falls_back_to_left_and_clamps() {
    assert_eq!(
        fp_menu(
            r(204.0, 156.0, 304.0, 184.0),
            FlyoutPlacement::RightEdgeAlignedTop
        ),
        r(102.0, 150.0, 200.0, 200.0)
    );
}

/// GM4 菜单首次开层再量一帧（载体 F）：帧 0（测量帧）、帧 1（再量帧）不可见，
/// 帧 2 是首个可见帧、即终位——宽 = 帧 1 量到的宽；在锚件左侧（左缘小于 200、
/// 右缘 ≈ 锚左缘 − 间距 4 = 196、竖向中心 = 锚竖向中心 100、全在窗内）；帧 3
/// 已收敛。桩期不做再量：帧 1 就可见，落现役位置 (200,114)-(342.41,178)
#[test]
fn fp_menu_first_open_first_visible_frame_is_final() {
    let frames = fp_menu_frames(r(200.0, 86.0, 300.0, 114.0), FlyoutPlacement::Right);
    let f = |i: usize| frames[i].expect("弹层响应在档");
    assert!(!f(0).1); // GM4-1 帧 0 不可见（egui 自己的测量帧）
    assert!(!f(1).1); // GM4-2 帧 1 不可见（再量帧）
    assert!(f(2).1); // GM4-3 帧 2 可见——它是首个可见帧
    assert!((f(2).0.width() - f(1).0.width()).abs() <= 0.01); // GM4-4 帧 2 的宽 = 帧 1 量到的宽
    assert!(
        f(2).0.left() < 200.0
            && (f(2).0.right() - 196.0).abs() <= 0.5
            && ((f(2).0.top() + f(2).0.bottom()) * 0.5 - 100.0).abs() <= 0.5
            && f(2).0.left() >= 0.0
            && f(2).0.top() >= 0.0
            && f(2).0.right() <= 400.0
            && f(2).0.bottom() <= 200.0
    ); // GM4-5 帧 2 在锚件左侧：左缘 < 锚左缘 200、右缘 ≈ 锚左缘 − 间距 4、竖向中心 = 锚竖向中心、全在窗内
    assert!(f(3).1 && f(3).0 == f(2).0); // GM4-6 帧 3 可见、矩形 = 帧 2（已收敛）
}

/// GM5 关层期间菜单内容不变的再次开层不多量（载体 F 关层再开）：第二次开层的
/// 帧 0（egui 自己的测量帧）不可见，帧 1 可见、矩形 = 首次开层帧 2 的矩形，并且
/// 在锚件左侧（位置条件同 GM4 第 5 条——只比「矩形相等」看不出落位没做）。
/// 桩期：帧 1 可见但落现役位置 (200,114)-(342.41,178)——与首次开层同一处，
/// 左缘 200 不小于 200，位置条件不成立
#[test]
fn fp_menu_reopen_unchanged_content_first_visible_frame_is_final() {
    let (first, again) =
        fp_menu_frames_reopen(r(200.0, 86.0, 300.0, 114.0), FlyoutPlacement::Right);
    let g = |i: usize| again[i].expect("弹层响应在档");
    let final_rect = first[2].expect("弹层响应在档").0;
    assert!(!g(0).1); // GM5-1 第二次开层的帧 0 不可见（egui 自己的测量帧）
    assert!(g(1).1 && g(1).0 == final_rect); // GM5-2 帧 1 可见、矩形 = 首次开层帧 2 的矩形
    assert!(
        g(1).0.left() < 200.0
            && (g(1).0.right() - 196.0).abs() <= 0.5
            && ((g(1).0.top() + g(1).0.bottom()) * 0.5 - 100.0).abs() <= 0.5
            && g(1).0.left() >= 0.0
            && g(1).0.top() >= 0.0
            && g(1).0.right() <= 400.0
            && g(1).0.bottom() <= 200.0
    ); // GM5-2（续）帧 1 在锚件左侧：位置条件同 GM4-5——只比「矩形相等」看不出落位没做
}

// ---- K 组：契约继承锚（载体 B；桩期即绿，实现后仍绿）----
//
// 新函数体是独立组装，现役协议本体（两帧扫描、壳、链收尾编排、egui 关闭通道）
// 只是再组装一次。这八条锚「组装没有走样」——驱动序列写法照本文件上面的
// 行为断言与 tests/menu_item.rs 的子菜单链测试；关闭类断言双帧推进。

/// K1 契约锚：flyout 弹层 id 从锚件派生（`Popup::default_response_id`——拆分
/// 按钮开合检测的前提）。实现落地后抓：新函数另设了弹层 id
#[test]
fn fp_flyout_popup_id_derives_from_anchor() {
    let mut harness = fp_flyout_behavior(FlyoutPlacement::BottomEdgeAlignedLeft);
    harness.run();
    assert!(harness.state().id_seen, "开层后默认弹层 id 下应有响应");
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run(); // 双帧推进：关闭当帧弹层仍渲染
    assert!(
        !harness.state().id_seen,
        "Escape 关层双帧后默认弹层 id 下应无响应"
    );
}

/// K2 行为继承锚：flyout 轻扫关闭——Escape 关（open 翻假、层消失）；层外点击
/// 关且层外控件照常触发（egui 无层外点击吸收）。实现落地后抓：关闭档换成了
/// 不理点击的档
#[test]
fn fp_flyout_escape_and_outside_click_close() {
    let mut harness = fp_flyout_behavior(FlyoutPlacement::BottomEdgeAlignedLeft);
    harness.run();
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(!harness.state().open, "Escape 后 open 应翻假");
    assert!(
        harness.query_by_label("flyout 内容").is_none(),
        "Escape 后层内容应查无"
    );

    // 重开（锚件 toggle 接线）→ 点层外钮
    harness.get_by_label("方位锚").click();
    harness.run();
    harness.run();
    assert!(harness.state().open, "前置：重开后 open 应为真");
    harness.get_by_label("层外钮").click();
    harness.run();
    harness.run();
    assert_eq!(harness.state().outside_clicked, 1, "层外控件应照常触发");
    assert!(!harness.state().open, "层外点击后 open 应翻假");
}

/// K7 行为继承锚：flyout 层内点击不关——层内按钮动作执行、弹层保持开（关闭档
/// 是 CloseOnClickOutside，不是 egui 缺省的「点任意处关」）。实现落地后抓：新
/// 函数丢了关闭档那一行
#[test]
fn fp_flyout_inside_click_keeps_open() {
    let mut harness = fp_flyout_behavior(FlyoutPlacement::BottomEdgeAlignedLeft);
    harness.run();
    harness.get_by_label("层内按钮").click();
    harness.run();
    harness.run();
    assert_eq!(harness.state().inside_clicked, 1, "层内按钮动作应执行");
    assert!(harness.state().open, "层内点击后弹层应保持开");
}

/// K3 契约锚：menu 弹层 id = `anchor.id.with("menu_flyout")`（两帧扫描的键、链根
/// 登记同键）。实现落地后抓：新函数改了 id 字面量
#[test]
fn fp_menu_popup_id_is_menu_flyout() {
    let mut harness = fp_menu_behavior(FlyoutPlacement::BottomEdgeAlignedLeft, false);
    harness.run();
    assert!(harness.state().id_seen, "开层后 menu_flyout id 下应有响应");
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(
        !harness.state().id_seen,
        "关层双帧后 menu_flyout id 下应无响应"
    );
}

/// K4 行为继承锚：menu 关闭继承（链不含子菜单行——点任意处关的档）：点菜单项后
/// 动作执行、层关；重开后 Escape 关。实现落地后抓：关闭档分档条件写反
#[test]
fn fp_menu_escape_and_item_click_close() {
    let mut harness = fp_menu_behavior(FlyoutPlacement::BottomEdgeAlignedLeft, false);
    harness.run();
    harness.get_by_label("动作甲").click();
    harness.run();
    harness.run();
    assert_eq!(harness.state().actioned, 1, "菜单项动作应执行");
    assert!(!harness.state().open, "项点后 menu 层应自动关");

    // 重开（锚件 toggle 接线）→ Escape
    harness.get_by_label("方位锚").click();
    harness.run();
    assert!(harness.state().open, "前置：重开后 open 应为真");
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(!harness.state().open, "Escape 后 menu 层应关");
}

/// K5 行为继承锚：子菜单链·Escape 逐层——链收尾编排的调用（egui 的 Escape 判定
/// 不分层，没有仲裁一次 Escape 关整链）。实现落地后抓：新函数体漏了链收尾编排
/// 的调用
#[test]
fn fp_menu_submenu_escape_closes_deepest_first() {
    let mut harness = fp_menu_behavior(FlyoutPlacement::BottomEdgeAlignedLeft, true);
    harness.run();
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲").is_some(),
        "前置：点击子菜单行应开子层"
    );
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲").is_none(),
        "一次 Escape 只关子层"
    );
    assert!(
        harness.query_by_label("动作甲").is_some(),
        "Escape 关子层后根层应保持"
    );
    assert!(harness.state().open, "根层开态应保持（仲裁恢复）");
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("动作甲").is_none(),
        "再一次 Escape 应关根层"
    );
    assert!(!harness.state().open, "第二次 Escape 后整链应关");
}

/// K8 行为继承锚：子菜单链·几何路由关链——链收尾编排的另一条通道（根层这一档
/// 不理点击，关链全靠编排的几何路由）。实现落地后抓：新函数体漏了链收尾编排
/// 的调用
#[test]
fn fp_menu_submenu_open_root_item_click_closes_chain() {
    let mut harness = fp_menu_behavior(FlyoutPlacement::BottomEdgeAlignedLeft, true);
    harness.run();
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲").is_some(),
        "前置：点击子菜单行应开子层"
    );
    harness.get_by_label("动作甲").click();
    harness.run();
    harness.run();
    assert_eq!(harness.state().actioned, 1, "根层项动作应执行");
    assert!(!harness.state().open, "根层项点击应关整链");
    assert!(harness.query_by_label("动作甲").is_none(), "整链应关");
}

/// K6 契约锚：拆分按钮开合检测——`split_button` 每帧读 primary 默认弹层 id 判开合
/// （SB-10），在新函数下成立：点次半开层后 `r.open` 为真（滞后一帧）；Escape 后
/// 为假。实现落地后抓：新函数改了 id 派生——flyoutOpen 视觉与 `open` 字段静默
/// 失效
#[test]
fn fp_split_button_open_tracks_flyout_with_placement() {
    let mut harness = fp_split_button_behavior(FlyoutPlacement::BottomEdgeAlignedLeft);
    harness.run();
    harness.get_by_label("更多").click(); // 次半点击 → 调用方 open = true
    harness.run();
    harness.run(); // 开层帧 + 弹层 sizing pass
    assert!(
        harness.query_by_label("层内容").is_some(),
        "前置：flyout 已开"
    );
    assert!(harness.state().open_now, "推进一帧后 r.open 应为真");
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(!harness.state().open_now, "Escape 后 r.open 应为假");
}

// ---- 快照 21 张（载体 P；40-acceptance §二 S1–S21）----
//
// 十二档图鉴（S1–S12）窗 400×240、锚件四侧都装得下；边界四景（S13–S16）与
// 菜单三张（S19–S21）窗 320×200；深浅对照两张（S17 / S18）light。落位对照值在
// 10-ui §8——只供读图，不入断言。落盘名 = flyout-placement-<名称>。

/// S1 上 · 居中
#[test]
fn snapshot_flyout_placement_dark_top() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::Top,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-top",
    );
}

/// S2 上 · 左缘对齐
#[test]
fn snapshot_flyout_placement_dark_top_start() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::TopEdgeAlignedLeft,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-top-start",
    );
}

/// S3 上 · 右缘对齐
#[test]
fn snapshot_flyout_placement_dark_top_end() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::TopEdgeAlignedRight,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-top-end",
    );
}

/// S4 下 · 居中
#[test]
fn snapshot_flyout_placement_dark_bottom() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::Bottom,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-bottom",
    );
}

/// S5 下 · 左缘对齐（现役档的对照位）
#[test]
fn snapshot_flyout_placement_dark_bottom_start() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::BottomEdgeAlignedLeft,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-bottom-start",
    );
}

/// S6 下 · 右缘对齐
#[test]
fn snapshot_flyout_placement_dark_bottom_end() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::BottomEdgeAlignedRight,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-bottom-end",
    );
}

/// S7 左 · 居中
#[test]
fn snapshot_flyout_placement_dark_left() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::Left,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-left",
    );
}

/// S8 左 · 顶缘对齐
#[test]
fn snapshot_flyout_placement_dark_left_start() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::LeftEdgeAlignedTop,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-left-start",
    );
}

/// S9 左 · 底缘对齐
#[test]
fn snapshot_flyout_placement_dark_left_end() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::LeftEdgeAlignedBottom,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-left-end",
    );
}

/// S10 右 · 居中
#[test]
fn snapshot_flyout_placement_dark_right() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::Right,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-right",
    );
}

/// S11 右 · 顶缘对齐
#[test]
fn snapshot_flyout_placement_dark_right_start() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::RightEdgeAlignedTop,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-right-start",
    );
}

/// S12 右 · 底缘对齐
#[test]
fn snapshot_flyout_placement_dark_right_end() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::RightEdgeAlignedBottom,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-right-end",
    );
}

/// S13 沿缘滑动：弹层贴窗口左缘、与锚件右缘不对齐
#[test]
fn snapshot_flyout_placement_dark_slide_to_window_edge() {
    snap(
        fp_snap(
            FP_SMALL_WIN,
            r(16.0, 16.0, 116.0, 44.0),
            FlyoutPlacement::BottomEdgeAlignedRight,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-slide-to-window-edge",
    );
}

/// S14 角位回退到下侧、贴窗口左缘、不压锚件
#[test]
fn snapshot_flyout_placement_dark_corner_fallback_no_cover() {
    snap(
        fp_snap(
            FP_SMALL_WIN,
            r(8.0, 8.0, 108.0, 36.0),
            FlyoutPlacement::Top,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-corner-fallback-no-cover",
    );
}

/// S15 角位回退到左侧、底缘钳到窗口下缘
#[test]
fn snapshot_flyout_placement_dark_corner_fallback_clamped() {
    snap(
        fp_snap(
            FP_SMALL_WIN,
            r(204.0, 156.0, 304.0, 184.0),
            FlyoutPlacement::RightEdgeAlignedTop,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-corner-fallback-clamped",
    );
}

/// S16 贴窗口右缘不伸出（边缝差异的可见形态：缝为 0）
#[test]
fn snapshot_flyout_placement_dark_flush_window_edge() {
    snap(
        fp_snap(
            FP_SMALL_WIN,
            r(90.0, 8.0, 190.0, 36.0),
            FlyoutPlacement::RightEdgeAlignedTop,
            egui::Theme::Dark,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-dark-flush-window-edge",
    );
}

/// S17 深浅对照 · 下（light）
#[test]
fn snapshot_flyout_placement_light_bottom_start() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::BottomEdgeAlignedLeft,
            egui::Theme::Light,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-light-bottom-start",
    );
}

/// S18 深浅对照 · 上（light）
#[test]
fn snapshot_flyout_placement_light_top() {
    snap(
        fp_snap(
            FP_GALLERY_WIN,
            FP_GALLERY_ANCHOR,
            FlyoutPlacement::Top,
            egui::Theme::Light,
            FpSnapContent::Flyout,
        ),
        "flyout-placement-light-top",
    );
}

/// S19 菜单弹层随档位落位、容器宽不随方位变、快捷键列完整
#[test]
fn snapshot_flyout_placement_menu_dark_bottom_start() {
    snap(
        fp_snap(
            FP_SMALL_WIN,
            MID,
            FlyoutPlacement::BottomEdgeAlignedLeft,
            egui::Theme::Dark,
            FpSnapContent::MenuAccel,
        ),
        "flyout-placement-menu-dark-bottom-start",
    );
}

/// S20 菜单回退到下侧
#[test]
fn snapshot_flyout_placement_menu_dark_fallback_to_bottom() {
    snap(
        fp_snap(
            FP_SMALL_WIN,
            r(204.0, 16.0, 304.0, 44.0),
            FlyoutPlacement::TopEdgeAlignedLeft,
            egui::Theme::Dark,
            FpSnapContent::MenuAccel,
        ),
        "flyout-placement-menu-dark-fallback-to-bottom",
    );
}

/// S21 菜单落左侧居中 + 子菜单层在父行右侧展开（点击行开子层；指针停在行上——
/// 移出命中区会启动 400ms 的延迟关，合成光标已关不入图）
#[test]
fn snapshot_flyout_placement_menu_dark_left_with_submenu() {
    let mut harness = fp_snap(
        FP_SMALL_WIN,
        MID,
        FlyoutPlacement::Left,
        egui::Theme::Dark,
        FpSnapContent::MenuSubmenu,
    );
    harness.get_by_label("子菜单").click();
    harness.run();
    snap(harness, "flyout-placement-menu-dark-left-with-submenu");
}
