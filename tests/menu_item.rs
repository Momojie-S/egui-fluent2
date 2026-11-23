//! menu_item 家族新能力断言 + 快照矩阵（迭代⑳ menu_item 家族补齐——
//! 图标位 / 勾选标记 / 子菜单；规格权威 .temp/changes/2026-11-19-menuflyout/
//! 10-ui.md，值前置照修改面清单）。
//!
//! 确定性来源与 popup.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 钉死 pixels_per_point 与主题）。
//! 测试时序（popup.rs 先例）：开弹层 → `run()` 收敛 → 断言；关闭类断言
//! 双帧推进；两帧自锁占位/容器宽断言统一双帧收敛后读取。
//! 子菜单 400ms 时序测试：`.with_step_dt(0.1)` 钉 time（每帧 0.1s），
//! run_steps(n) 精确步进（multiline_text_edit.rs 先例）。
mod common;

use egui::Rect;
use egui_kittest::kittest::Queryable;

/// 菜单内容变体（build 闭包按变体分叉——popup.rs `rich` 先例的枚举版）
#[derive(Clone, Copy, PartialEq)]
enum MiVariant {
    /// 两普通项（无占位无 accelerator——Δ=0 自门控、基宽 96 档）
    Plain,
    /// 普通项 + 勾选项（Check 占位档 28 → 容器 124）
    Checked,
    /// 普通项 + 图标项（Icon 占位档 28 → 容器 124）
    Icon,
    /// 四项：普通 + 勾选 + 图标 + 勾选图标双槽（CheckAndIcon 档 56 → 容器 152）
    Combo,
    /// 普通项 + 子菜单行（子层两项）
    Submenu,
    /// 子菜单行带图标（组合：子菜单+图标）
    SubmenuIcon,
    /// 普通项 + 两个子菜单行（互斥断言载体）
    SubmenuTwo,
    /// 嵌套二层：动作甲 + 子菜单A（内含普通项 + 子菜单B——B 层两项），
    /// F1 嵌套链标志/最深消费门控断言载体
    Nested,
}

/// 测试本地状态袋（字段初值语义同 popup.rs：Rect=NOTHING 未测量、bool=false）
struct MiState {
    variant: MiVariant,
    open: bool,
    checked_a: bool,
    checked_b: bool,
    actioned: bool,
    sub_actioned: bool,
    /// 嵌套 B 层首项「子动作甲2」点击载体（F1 深层项点击断言）
    deep_actioned: bool,
    outside_clicked: bool,
    /// 容器内容宽载体（contents 闭包尾 min_rect = set_width 终宽——双帧收敛）
    content_w: f32,
    item_a_rect: Rect,
    item_b_rect: Rect,
    item_c_rect: Rect,
}

impl Default for MiState {
    fn default() -> Self {
        Self {
            variant: MiVariant::Plain,
            open: false,
            checked_a: false,
            checked_b: false,
            actioned: false,
            sub_actioned: false,
            deep_actioned: false,
            outside_clicked: false,
            content_w: 0.0,
            item_a_rect: Rect::NOTHING,
            item_b_rect: Rect::NOTHING,
            item_c_rect: Rect::NOTHING,
        }
    }
}

/// 子菜单系变体窗加高（子层开在菜单右侧——320×260 留够落位；Nested 二层
/// 子层 B 再右移一层、320×300 留够落位）
fn window_of(variant: MiVariant) -> egui::Vec2 {
    match variant {
        MiVariant::Nested => egui::vec2(320.0, 300.0),
        MiVariant::Submenu | MiVariant::SubmenuIcon | MiVariant::SubmenuTwo => {
            egui::vec2(320.0, 260.0)
        }
        _ => egui::vec2(320.0, 200.0),
    }
}

/// 基础 harness：锚件「菜单锚件」+「层外按钮」+ menu_flyout（内容按变体分叉）。
///
/// 几何实测（popup.rs 同口径：外层 outer_margin(8) + CentralPanel inner(8) →
/// 内容起点 (16,16)；内置字体快照环境——CJK 替换形 7px@14px）：
/// - 菜单锚件 (16,16)-(68,44)，层外按钮 (76,16)-(126,44)——两钮 y≤44，
///   菜单弹层 y≥44 不相交；层外按钮 x≥76 亦在 plain 菜单 (16,44)-(114,107)
///   与子层 (≈110,75)-(≈208,138) 两矩形之外（链外点击断言载体）
/// - 菜单弹层 BOTTOM_START 锚下：(16,44) 起，plain 内容宽 96（总宽 98）
/// - 子层 RIGHT_START 行右缘 −4 重叠（MENU_SUBMENU_OVERLAP）：行本体右缘
///   ≈(112,y) → 子层左缘 ≈108
fn build_full(
    variant: MiVariant,
    theme: egui::Theme,
    step_dt: Option<f32>,
) -> egui_kittest::Harness<'static, MiState> {
    let mut builder = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(window_of(variant))
        .with_theme(theme) // 主题手段（tests/check_box.rs 家规）
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup);
    if let Some(dt) = step_dt {
        builder = builder.with_step_dt(dt); // 400ms 时序测试钉 time（每帧 dt 秒）
    }
    builder.build_ui_state(
        |ui, state: &mut MiState| {
            egui::CentralPanel::default().show(ui, |ui| {
                let (menu_anchor, outside) = ui
                    .horizontal(|ui| {
                        let menu_anchor = ui.button("菜单锚件");
                        let outside = ui.button("层外按钮");
                        (menu_anchor, outside)
                    })
                    .inner;
                if menu_anchor.clicked() {
                    state.open = !state.open;
                }
                if outside.clicked() {
                    state.outside_clicked = true;
                }
                let _ = egui_fluent2::menu_flyout(ui, &menu_anchor, &mut state.open, |ui| {
                    let a = egui_fluent2::menu_item(ui, "动作甲");
                    if a.clicked() {
                        state.actioned = true;
                    }
                    state.item_a_rect = a.rect;
                    let mut c = Rect::NOTHING;
                    let b = match state.variant {
                        MiVariant::Plain => egui_fluent2::menu_item(ui, "动作乙").rect,
                        MiVariant::Checked => {
                            egui_fluent2::MenuItem::new("勾选项")
                                .checked(&mut state.checked_a)
                                .show(ui)
                                .rect
                        }
                        MiVariant::Icon => {
                            egui_fluent2::MenuItem::new("图标项")
                                .icon(egui_fluent2::icon::PAGE)
                                .show(ui)
                                .rect
                        }
                        MiVariant::Combo => {
                            let b = egui_fluent2::MenuItem::new("勾选")
                                .checked(&mut state.checked_a)
                                .show(ui)
                                .rect;
                            let _ = egui_fluent2::MenuItem::new("图标")
                                .icon(egui_fluent2::icon::PAGE)
                                .show(ui);
                            let _ = egui_fluent2::MenuItem::new("双槽")
                                .checked(&mut state.checked_b)
                                .icon(egui_fluent2::icon::SETTINGS)
                                .show(ui);
                            b
                        }
                        MiVariant::Submenu | MiVariant::SubmenuIcon => {
                            let row = egui_fluent2::MenuItem::new("子菜单");
                            let row = if state.variant == MiVariant::SubmenuIcon {
                                row.icon(egui_fluent2::icon::PAGE)
                            } else {
                                row
                            };
                            row.submenu(|ui| {
                                let s1 = egui_fluent2::menu_item(ui, "子动作甲");
                                if s1.clicked() {
                                    state.sub_actioned = true;
                                }
                                egui_fluent2::menu_item(ui, "子动作乙");
                            })
                            .show(ui)
                            .rect
                        }
                        MiVariant::SubmenuTwo => {
                            let b = egui_fluent2::MenuItem::new("子菜单甲")
                                .submenu(|ui| {
                                    let s1 = egui_fluent2::menu_item(ui, "子动作甲1");
                                    if s1.clicked() {
                                        state.sub_actioned = true;
                                    }
                                    egui_fluent2::menu_item(ui, "子动作乙1");
                                })
                                .show(ui)
                                .rect;
                            c = egui_fluent2::MenuItem::new("子菜单乙")
                                .submenu(|ui| {
                                    egui_fluent2::menu_item(ui, "子动作甲2");
                                    egui_fluent2::menu_item(ui, "子动作乙2");
                                })
                                .show(ui)
                                .rect;
                            b
                        }
                        MiVariant::Nested => {
                            egui_fluent2::MenuItem::new("子菜单A")
                                .submenu(|ui| {
                                    egui_fluent2::menu_item(ui, "子动作甲1");
                                    let _ = egui_fluent2::MenuItem::new("子菜单B")
                                        .submenu(|ui| {
                                            let s2 = egui_fluent2::menu_item(ui, "子动作甲2");
                                            if s2.clicked() {
                                                state.deep_actioned = true;
                                            }
                                            egui_fluent2::menu_item(ui, "子动作乙2");
                                        })
                                        .show(ui);
                                })
                                .show(ui)
                                .rect
                        }
                    };
                    state.item_b_rect = b;
                    state.item_c_rect = c;
                    // 容器宽载体（Δ/占位档断言——闭包尾 min_rect = 终宽）
                    state.content_w = ui.min_rect().width();
                });
            });
        },
        MiState {
            variant,
            ..MiState::default()
        },
    )
}

fn build(variant: MiVariant) -> egui_kittest::Harness<'static, MiState> {
    build_full(variant, egui::Theme::Dark, None)
}

fn build_dt(variant: MiVariant, step_dt: f32) -> egui_kittest::Harness<'static, MiState> {
    build_full(variant, egui::Theme::Dark, Some(step_dt))
}

/// 点锚件开菜单 + run() 收敛（sizing pass + 两帧自锁次帧——容器宽断言前置）
fn opened(variant: MiVariant) -> egui_kittest::Harness<'static, MiState> {
    let mut harness = build(variant);
    harness.get_by_label("菜单锚件").click();
    harness.run();
    harness.run(); // 两帧自锁：首帧 sizing 收集档位/Δ，次帧容器终宽生效
    harness
}

// ---------------------------------------------------------------------------
// 占位 × 容器宽（10-ui 测试面「占位」组——Q11 值前置）
// ---------------------------------------------------------------------------

/// 四档容器宽：基宽 96 + 占位增量 0/28/28/56 → 内容宽 96/124/124/152
/// （item 本体 = 内容宽 − 沟 8 = 88/116/116/144；文本列 = 本体 − padding 22
/// − 占位带 = 恒 66——占位右移吃新增宽度不挤文本列，推导见 10-ui Q11）。
#[test]
fn container_width_bands_match_spec() {
    // 无占位无 accelerator：Δ=0 自门控、基宽 96 档（既有菜单零变化）
    let h = opened(MiVariant::Plain);
    assert_eq!(h.state().content_w, 96.0, "plain 容器内容宽 = 基宽 96");
    assert_eq!(
        h.state().item_a_rect.width(),
        88.0,
        "plain item 本体宽 = 96 − 沟 8"
    );

    // Check 档（勾选项在菜单）→ 124
    let h = opened(MiVariant::Checked);
    assert_eq!(
        h.state().content_w,
        124.0,
        "Check 档容器内容宽 = 96 + 占位 28"
    );
    assert_eq!(
        h.state().item_a_rect.width(),
        116.0,
        "Check 档 item 本体宽 = 124 − 沟 8"
    );

    // Icon 档（图标项在菜单）→ 同 124
    let h = opened(MiVariant::Icon);
    assert_eq!(
        h.state().content_w,
        124.0,
        "Icon 档容器内容宽 = 96 + 占位 28"
    );

    // CheckAndIcon 档（勾选 + 图标并存）→ 152（双槽 56）
    let h = opened(MiVariant::Combo);
    assert_eq!(
        h.state().content_w,
        152.0,
        "CheckAndIcon 档容器内容宽 = 96 + 双槽 56"
    );
    assert_eq!(
        h.state().item_a_rect.width(),
        144.0,
        "双槽档 item 本体宽 = 152 − 沟 8"
    );
}

/// 混合菜单（无占位普通项 + 勾选项）双帧收敛后全项本体对齐（同 x 同宽）：
/// 文本左缘 = 本体左 + padding 11 + 占位带 28 全菜单统一——文本 x 在库内布局，
/// 机器断言本体几何 + 快照读图核对文本对齐（10-ui 测试面「占位」组）。
#[test]
fn mixed_menu_placeholder_alignment_converges() {
    let h = opened(MiVariant::Checked);
    let s = h.state();
    assert!(
        s.item_a_rect.width() > 0.0 && s.item_b_rect.width() > 0.0,
        "两项均应已测量（双帧收敛）"
    );
    assert_eq!(
        s.item_a_rect.left(),
        s.item_b_rect.left(),
        "全项本体左缘对齐（容器左 + 沟 4）"
    );
    assert_eq!(
        s.item_a_rect.width(),
        s.item_b_rect.width(),
        "全项本体等宽（item 宽随容器）"
    );
}

/// 勾选 + 图标双槽组合态：档位 56 对齐（容器 152）+ 行高窄档（24..=28）。
#[test]
fn combo_dual_slot_56() {
    let h = opened(MiVariant::Combo);
    let s = h.state();
    assert_eq!(s.content_w, 152.0, "双槽档容器 152（Q11 组合态断言）");
    assert!(
        (24.0..=28.0).contains(&s.item_a_rect.height()),
        "组合态行高仍窄档 ≈26，实测 {}",
        s.item_a_rect.height()
    );
}

// ---------------------------------------------------------------------------
// 勾选（10-ui 测试面「勾选」组）
// ---------------------------------------------------------------------------

/// 勾选项点击：翻转后照常关层（官方 ToggleMenuFlyoutItem 语义直译——不保开）。
#[test]
fn checked_item_toggles_and_closes() {
    let mut harness = opened(MiVariant::Checked);
    assert!(!harness.state().checked_a, "初始未勾选");
    harness.get_by_label("勾选项").click();
    harness.run();
    harness.run(); // 双帧：关闭当帧层仍渲染
    assert!(harness.state().checked_a, "点击后勾选态应翻转");
    assert!(!harness.state().open, "勾选点击后菜单应照常关层（不保开）");
}

/// 勾选字形 Opacity 门控（官方 Checked 只切 Opacity 0→1、几何不动）：
/// on/off 两态渲染图采样对勾字形区域——off 区域全底色（透明）、on 含字形像素。
/// 像素断言持 RENDER_LOCK（wgpu 串行家规）。
#[test]
fn check_glyph_opacity_switches() {
    static RENDER_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let sample = |checked: bool| -> bool {
        let mut harness = opened(MiVariant::Checked);
        if checked {
            harness.state_mut().checked_a = true;
            harness.run(); // 写回次帧生效（builder checked 借用每帧重读）
        }
        let glyph_area = {
            let r = harness.state().item_b_rect;
            // 对勾字形区 = 本体左 + padding 11 起槽首 12px、行垂直居中 ±10
            // （真 MDL2 E73E 与测试环境替换形都落此框——12px 字形口径）
            Rect::from_min_size(
                egui::pos2(r.left() + 11.0, r.center().y - 10.0),
                egui::vec2(14.0, 20.0),
            )
        };
        let _guard = RENDER_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let img = harness.render().expect("渲染勾选快照帧");
        region_has_glyph(&img, glyph_area)
    };
    assert!(!sample(false), "未勾选态对勾字形区域应全底色（Opacity 0）");
    assert!(sample(true), "勾选态对勾字形区域应含字形像素（Opacity 1）");
}

/// 渲染图区域内是否存在显著亮于弹层底的像素（dark 底 #212223 亮度 <0x50、
/// 对勾 text_secondary #9AA0A6 >0x50——亮度阈值二分）
fn region_has_glyph(img: &image::RgbaImage, area: Rect) -> bool {
    let x0 = area.left().round().max(0.0) as u32;
    let y0 = area.top().round().max(0.0) as u32;
    let x1 = (area.right().round() as u32).min(img.width().saturating_sub(1));
    let y1 = (area.bottom().round() as u32).min(img.height().saturating_sub(1));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let px = img.get_pixel(x, y);
            if px[0] > 0x50 || px[1] > 0x50 || px[2] > 0x50 {
                return true;
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------
// 子菜单编排（10-ui 测试面「子菜单」组——时序总表逐行）
// ---------------------------------------------------------------------------

/// 点击子菜单行：未开即开（跳 400ms）+ 根层链不关（豁免位——Q12/Q14）。
#[test]
fn submenu_row_click_opens_and_keeps_chain() {
    let mut harness = opened(MiVariant::Submenu);
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲").is_some(),
        "点击子菜单行应立即开子层（跳 400ms）"
    );
    assert!(harness.state().open, "点击子菜单行不应关链（豁免位）");
    // 已开保持开：再点行不关不翻（无点击关闭语义）
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲").is_some(),
        "已开再点行应保持开"
    );
    assert!(harness.state().open, "已开再点行链不关");
}

/// hover 开：指针入父行 400ms 后开子层（MENU_SHOW_DELAY_SECS，step_dt 时间轴；
/// run() 是跑到收敛、时序断言用 run_steps 精确步进）。
#[test]
fn submenu_hover_opens_after_400ms() {
    let mut harness = build_dt(MiVariant::Submenu, 0.1);
    harness.get_by_label("菜单锚件").click();
    harness.run();
    harness.run();
    let row_center = harness.get_by_label("子菜单").rect().center();
    harness.hover_at(row_center);
    harness.run_steps(1); // 帧 1：指针进入边沿、开定时启动（t=0）
    harness.run_steps(3); // t=0.3s：< 400ms 未到期
    assert!(
        harness.query_by_label("子动作甲").is_none(),
        "hover 不足 400ms 不应开子层"
    );
    harness.run_steps(2); // t=0.5s：≥ 400ms 到期帧开
    assert!(
        harness.query_by_label("子动作甲").is_some(),
        "hover 400ms 后应开子层"
    );
}

/// hover 关：指针移出「父行 ∪ 子层」命中区延迟 400ms 关（期间未到不关）；
/// 关的只是子层、根层菜单保持开（官方 DelayCloseSubMenu 语义）。
#[test]
fn submenu_hover_out_closes_after_400ms() {
    let mut harness = build_dt(MiVariant::Submenu, 0.1);
    harness.get_by_label("菜单锚件").click();
    harness.run();
    harness.run();
    harness.get_by_label("子菜单").click(); // 点击开（跳 400ms）
    harness.run();
    harness.run();
    assert!(harness.query_by_label("子动作甲").is_some(), "前置：子层开");
    harness.hover_at(egui::pos2(300.0, 250.0)); // 移出命中区
    harness.run_steps(1); // 关定时启动（t=0）
    harness.run_steps(3); // t=0.3s：< 400ms 未关
    assert!(
        harness.query_by_label("子动作甲").is_some(),
        "移出不足 400ms 不应关子层"
    );
    harness.run_steps(2); // t=0.5s：到期关
    assert!(
        harness.query_by_label("子动作甲").is_none(),
        "移出 400ms 后应关子层"
    );
    assert!(harness.state().open, "hover 关只关子层、根层保持开");
}

/// 同层互斥：开子菜单乙时子菜单甲先关（open_item 单槽——决策 #3）。
#[test]
fn submenu_mutex() {
    let mut harness = opened(MiVariant::SubmenuTwo);
    harness.get_by_label("子菜单甲").click();
    harness.run();
    harness.run();
    assert!(harness.query_by_label("子动作甲1").is_some(), "前置：甲开");
    harness.get_by_label("子菜单乙").click();
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲1").is_none(),
        "开乙应先关甲（同层互斥）"
    );
    assert!(
        harness.query_by_label("子动作甲2").is_some(),
        "子菜单乙应开"
    );
    assert!(harness.state().open, "互斥切换不关链");
}

/// 键盘链：Right 开子层（焦点入子层首项）→ Left 关回父行。
#[test]
fn submenu_keyboard_right_left_chain() {
    let mut harness = opened(MiVariant::Submenu);
    harness.remove_cursor();
    harness.run();
    // ArrowDown 经 from_empty 聚焦首项（popup.rs focused 规程先例）
    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    assert!(
        harness.get_by_label("动作甲").is_focused(),
        "ArrowDown 应聚焦首项"
    );
    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    assert!(
        harness.get_by_label("子菜单").is_focused(),
        "ArrowDown 应聚焦子菜单行"
    );
    harness.key_press(egui::Key::ArrowRight);
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲").is_some(),
        "Right 应开子层"
    );
    assert!(
        harness.get_by_label("子动作甲").is_focused(),
        "键盘开后焦点应入子层首项（Q16）"
    );
    harness.key_press(egui::Key::ArrowLeft);
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲").is_none(),
        "Left 应关子层"
    );
    assert!(
        harness.get_by_label("子菜单").is_focused(),
        "Left 关后焦点应回父行（Q16 关侧）"
    );
    assert!(harness.state().open, "键盘开关子层不关链");
}

/// Escape 链（逐层消费——Q14 r2 扩展）：子层开 → Escape 关子层、根层保持；
/// 再 Escape → 关整链。hover 开与点击行开两种指针开法同语义（Q16）。
#[test]
fn submenu_escape_chain_hover_open() {
    let mut harness = build_dt(MiVariant::Submenu, 0.1);
    harness.get_by_label("菜单锚件").click();
    harness.run();
    harness.run();
    harness.get_by_label("子菜单").hover();
    harness.run(); // hover 命中
    harness.run_steps(5); // 400ms 到期开
    assert!(harness.query_by_label("子动作甲").is_some(), "前置：子层开");
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲").is_none(),
        "Escape 应关子层（逐层消费）"
    );
    assert!(
        harness.query_by_label("动作甲").is_some(),
        "Escape 关子层后根层应保持开"
    );
    assert!(harness.state().open, "根层开态应保持（仲裁恢复）");
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("动作甲").is_none(),
        "子层未开时 Escape 应关整链"
    );
    assert!(!harness.state().open, "第二次 Escape 后整链应关");
}

/// Escape 链（点击行开的指针开法——Q16 同轨验证）。
#[test]
fn submenu_escape_chain_click_open() {
    let mut harness = opened(MiVariant::Submenu);
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    assert!(harness.query_by_label("子动作甲").is_some(), "前置：子层开");
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲").is_none(),
        "Escape 关子层"
    );
    assert!(
        harness.query_by_label("动作甲").is_some(),
        "根层保持开（点击行开法同语义）"
    );
    assert!(harness.state().open, "根层开态保持");
}

/// 点击子层内项：动作同帧执行 + 整链关（Q13 单帧等价——项动作 + 关链同帧）。
#[test]
fn submenu_item_click_closes_chain_and_runs() {
    let mut harness = opened(MiVariant::Submenu);
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    harness.get_by_label("子动作甲").click();
    harness.run();
    harness.run();
    assert!(harness.state().sub_actioned, "子层项动作应执行");
    assert!(!harness.state().open, "子层项点击应关整链");
    assert!(
        harness.query_by_label("动作甲").is_none(),
        "整链应关（根层消失）"
    );
}

/// 点击父层其他项（子层开着）：该项动作执行 + 整链关（官方 Invoke 先关子再关
/// 父的单帧等价——Q13）。
#[test]
fn parent_other_item_click_closes_and_runs() {
    let mut harness = opened(MiVariant::Submenu);
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    assert!(harness.query_by_label("子动作甲").is_some(), "前置：子层开");
    harness.get_by_label("动作甲").click();
    harness.run();
    harness.run();
    assert!(harness.state().actioned, "父层项动作应执行");
    assert!(!harness.state().open, "父层项点击应关整链");
}

/// 空档点击关整链：子层开着点父层项间空档 → 关链（根层编排几何路由——Q14）。
#[test]
fn parent_gap_click_closes_chain() {
    let mut harness = opened(MiVariant::Submenu);
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    let (a_bottom, b_top) = {
        let s = harness.state();
        (s.item_a_rect.bottom(), s.item_b_rect.top())
    };
    let gap_center = egui::pos2(
        harness.get_by_label("菜单锚件").rect().center().x,
        (a_bottom + b_top) * 0.5,
    );
    harness.drag_at(gap_center);
    harness.drop_at(gap_center);
    harness.run();
    harness.run();
    assert!(!harness.state().open, "父层空档点击应关整链");
}

/// 子层空档点击关整链（与官方 no-op 的申报差异——家族「点容器=关层」语义）。
#[test]
fn submenu_gap_click_closes_chain() {
    let mut harness = opened(MiVariant::Submenu);
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    // 子层空档：子层内两项之间的纵隙（以子层两项 rect 定位——
    // 第一项 bottom 与第二项 top 的中点落在 4px 空档带内，与项内点击路径
    // 隔离；impl-r1 M1：旧采样 row.bottom()+10 落在第二项内部）
    let first = harness.get_by_label("子动作甲").rect();
    let second = harness.get_by_label("子动作乙").rect();
    let sub_gap = egui::pos2(first.center().x, (first.bottom() + second.top()) * 0.5);
    harness.drag_at(sub_gap);
    harness.drop_at(sub_gap);
    harness.run();
    harness.run();
    assert!(!harness.state().open, "子层空档点击应关整链（申报差异档）");
}

/// 链外点击关整链且链外控件照常触发（egui 无层外吸收——现役语义在子链下保持）。
#[test]
fn outside_click_closes_chain_and_triggers() {
    let mut harness = opened(MiVariant::Submenu);
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    assert!(harness.query_by_label("子动作甲").is_some(), "前置：子层开");
    harness.get_by_label("层外按钮").click();
    harness.run();
    harness.run();
    assert!(!harness.state().open, "链外点击应关整链");
    assert!(
        harness.state().outside_clicked,
        "链外控件应照常触发（无层外吸收）"
    );
}

/// 层序（Q15）：父行被按压的帧子层 move_to_top 保居顶——按压后子层项仍可
/// 查询、释放后仍可点击（egui SubMenu 先例同法）。drop_at 后补 hover_at：
/// kittest 释放自带 remove_cursor（PointerGone——模拟鼠标离场），真实鼠标
/// 点击释放后指针驻留行上，需还原该状态（否则 hover 关定时误启动）。
#[test]
fn submenu_layer_order_on_parent_press() {
    let mut harness = opened(MiVariant::Submenu);
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    let row_center = harness.get_by_label("子菜单").rect().center();
    harness.drag_at(row_center); // 父行按住不释放
    harness.run();
    assert!(
        harness.query_by_label("子动作甲").is_some(),
        "父行按压帧子层应保居顶（move_to_top——项可查询）"
    );
    harness.drop_at(row_center); // 释放落回父行（点击 → 豁免保持开）
    harness.hover_at(row_center); // 还原真实鼠标驻留（drop_at 自带指针离场）
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲").is_some(),
        "释放后子层保持开（点击行=保持开）"
    );
}

/// 开层焦点（Q16）——hover 开：开即焦点入子层首项（首个可聚焦 item——M7 兜底）。
#[test]
fn submenu_focus_enters_first_item_on_hover_open() {
    let mut harness = build_dt(MiVariant::Submenu, 0.1);
    harness.get_by_label("菜单锚件").click();
    harness.run();
    harness.run();
    harness.get_by_label("子菜单").hover();
    harness.run();
    harness.run_steps(5);
    assert!(harness.query_by_label("子动作甲").is_some(), "前置：子层开");
    assert!(
        harness.get_by_label("子动作甲").is_focused(),
        "hover 开后焦点应入子层首项（Q16 三通道同轨）"
    );
}

/// 开层焦点（Q16）——点击行开：同轨焦点入首项；Up/Down 在子层内循环（wrap）。
#[test]
fn submenu_focus_click_open_and_updown_cycle() {
    let mut harness = opened(MiVariant::Submenu);
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    assert!(
        harness.get_by_label("子动作甲").is_focused(),
        "点击行开后焦点应入子层首项（Q16）"
    );
    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    assert!(
        harness.get_by_label("子动作乙").is_focused(),
        "ArrowDown 应在子层内下移"
    );
    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    assert!(
        harness.get_by_label("子动作甲").is_focused(),
        "子层末项 ArrowDown 应 wrap 回首项（层内循环）"
    );
}

/// 嵌套二层（F1）：hover 开 A → A 层内 hover 开 B → Escape 只关 B（A 与根
/// 保持）→ Escape 关 A（根保持）→ Escape 关整链——链中最深打开层消费门控
/// + 豁免位链根共享的逐层语义。
#[test]
fn nested_hover_escape_chain_two_levels() {
    let mut harness = build_dt(MiVariant::Nested, 0.1);
    harness.get_by_label("菜单锚件").click();
    harness.run();
    harness.run();
    // hover 开 A（根层子菜单行）
    harness.get_by_label("子菜单A").hover();
    harness.run_steps(1); // 进入边沿、开定时启动
    harness.run_steps(5); // 400ms 到期开
    assert!(
        harness.query_by_label("子动作甲1").is_some(),
        "前置：A 层开"
    );
    // A 层内 hover 开 B（指针移入 A 层 = A 的命中区，A 的关定时取消）
    harness.get_by_label("子菜单B").hover();
    harness.run_steps(1);
    harness.run_steps(5);
    assert!(
        harness.query_by_label("子动作甲2").is_some(),
        "前置：B 层开（嵌套二层）"
    );
    // Escape：只关最深层 B，A 与根保持
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲2").is_none(),
        "Escape 应只关最深层 B"
    );
    assert!(
        harness.query_by_label("子动作甲1").is_some(),
        "A 层应保持开（逐层消费——浅层放行）"
    );
    assert!(harness.state().open, "根层应保持开");
    // Escape：关 A，根保持
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲1").is_none(),
        "第二次 Escape 应关 A"
    );
    assert!(harness.state().open, "根层应仍保持开");
    // Escape：子层未开，关整链
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.run();
    assert!(!harness.state().open, "第三次 Escape 应关整链");
    assert!(
        harness.query_by_label("动作甲").is_none(),
        "整链应关（根层消失）"
    );
}

/// 嵌套二层（F1）：click 开 A → click 开 B → 点 B 层项 → 动作执行 + 整链关
/// （深层行点击豁免失效即本用例反面——豁免位链根共享验证）。
#[test]
fn nested_deep_item_click_closes_chain() {
    let mut harness = build(MiVariant::Nested);
    harness.get_by_label("菜单锚件").click();
    harness.run();
    harness.run();
    harness.get_by_label("子菜单A").click();
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲1").is_some(),
        "前置：A 层开"
    );
    harness.get_by_label("子菜单B").click();
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲2").is_some(),
        "前置：B 层开（点击 A 层行不关链——链根豁免）"
    );
    assert!(harness.state().open, "开 B 后整链保持开");
    harness.get_by_label("子动作甲2").click();
    harness.run();
    harness.run();
    assert!(harness.state().deep_actioned, "B 层项动作应执行");
    assert!(!harness.state().open, "深层项点击应关整链（几何路由）");
    assert!(
        harness.query_by_label("动作甲").is_none(),
        "整链应关（根层消失）"
    );
}

// ---------------------------------------------------------------------------
// 组合（10-ui 测试面「组合」组）+ 图标渲染
// ---------------------------------------------------------------------------

/// 图标项渲染 + 占位对齐：icon 菜单开 → 项可查 + 容器 124（Icon 档）；
/// 字形替换形形态归快照（menu-dark-icon）。
#[test]
fn icon_item_renders_and_aligns() {
    let h = opened(MiVariant::Icon);
    assert!(
        h.query_by_label("图标项").is_some(),
        "图标项应可查询（icon builder）"
    );
    assert_eq!(h.state().content_w, 124.0, "Icon 档容器 124");
}

/// 子菜单 + 图标组合：带图标的子菜单行开链正常（形态归读图）。
#[test]
fn submenu_with_icon_row() {
    let mut harness = opened(MiVariant::SubmenuIcon);
    harness.get_by_label("子菜单").click();
    harness.run();
    harness.run();
    assert!(
        harness.query_by_label("子动作甲").is_some(),
        "带图标子菜单行应正常开子层"
    );
    assert!(harness.state().open, "组合行开链不关链");
}

// ---------------------------------------------------------------------------
// 快照矩阵（新增 5 张——dark 侧；既有 menu 系 8 张重生成归 tests/popup.rs）
// ---------------------------------------------------------------------------

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（popup.rs RENDER_LOCK 家规
/// ——升级说明见彼处/`.cargo/config.toml`：进程级串行已由 RUST_TEST_THREADS
/// 全局强制，本锁保底快照段）
static RENDER_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn snap(mut harness: egui_kittest::Harness<'static, MiState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    harness.run();
    harness.snapshot(name);
}

/// 图标项菜单（普通 + 图标项——Icon 档 28 对齐 + 替换形字形）
#[test]
fn snapshot_menu_dark_icon() {
    snap(opened(MiVariant::Icon), "menu-dark-icon");
}

/// 勾选菜单（未勾选态——Check 档 28 占位 + 对勾 Opacity 0）
#[test]
fn snapshot_menu_dark_checked_off() {
    snap(opened(MiVariant::Checked), "menu-dark-checked-off");
}

/// 勾选菜单（勾选态——对勾 Opacity 1）
#[test]
fn snapshot_menu_dark_checked_on() {
    let mut harness = opened(MiVariant::Checked);
    harness.state_mut().checked_a = true;
    snap(harness, "menu-dark-checked-on");
}

/// 子菜单开（点击行开：父行展开态 hover 底 + chevron + 子层 RIGHT_START −4 重叠）
#[test]
fn snapshot_menu_dark_submenu_open() {
    let harness = opened(MiVariant::Submenu);
    harness.get_by_label("子菜单").click();
    snap(harness, "menu-dark-submenu-open");
}

/// 勾选 + 图标双槽组合态（CheckAndIcon 档 56：勾选字形 + 图标 + 文本三段对齐）
#[test]
fn snapshot_menu_dark_combo() {
    let mut harness = opened(MiVariant::Combo);
    harness.state_mut().checked_a = true;
    harness.state_mut().checked_b = true;
    snap(harness, "menu-dark-combo");
}
