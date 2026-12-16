//! pips_pager 断言先行（迭代㊴ T1——阶段一静态域，50-plan §4 T1 任务书）。
//!
//! 面构成（40 §五分工表 T1 行「28 条」的集成/模块内分工）：
//! - **集成面 24 条**（本文件）：A1/A2/A4/A6/A7（5）+ B1-B3（3）+
//!   C1-C5（5）+ G1（1）+ H1/H3a（2）+ I1-I4（4）+ J2-J5（4）；
//! - **回归锚 reg1（T2 修复批新增，t2-r1 I-T2-1）**：溢出态焦点环视口
//!   外零绘制——评审 PoC 场景转正（非 40 §一枚举面，红档
//!   red-t2-fix.log）；现役 24 条断言面零改动；
//! - **模块内 4 条**（`src/widgets/pips_pager.rs` 内 `#[cfg(test)]`，随
//!   T2 模块骨架落位直锁，T1 不占红绿对——B4 归置注 r4-M-X 同型）：
//!   B4 在役锚（`CORNER_CONTROL` pub(crate)，集成面无裸断言）/ I6 色档
//!   探针三分支 / J1 偏移探针四锚 / J7 径探针四格——三探针均
//!   pub(crate)，集成层不可达（r3-M-Q），具值锚住模块内单测 + 绘制
//!   路径消费（segmented `pill_rect` 方案甲同型）；
//! - **T4 行为域断言节（本文件中段——A3/A5/H2/D 组全量/E 组全量/
//!   F 组全量/G2-G6/H3b/I7/J6，50-plan §4 T4）**：断言先行跑红存证
//!   （红档 red-t4.log），T5 实现后转绿；预期红 = 行为缺失级五类，
//!   预期绿 2 条（D1 跳置半边 + D3——T2 interim 闭式恰同期望值，注记
//!   在各测试 doc，r4-M-V / r2-I3(e)）；夹具扩 build_behavior /
//!   build_behavior_full（钮面参数载体）+ PagerState 三字段（wrap /
//!   prev_vis / next_vis——现役构造全走 `..Default::default()` 零波及）。
//!
//! 快照面 10 张齐（40 §二——T3 阶段一 3 张 + T6 阶段二 5 张 + T7 阶段三
//! light 2 张 S9/S10，尾部快照节）：S1 `pp-dark-h5-selected` / S2
//! `pp-dark-h5-hover` / S8 `pp-dark-disabled` / S3 `pp-dark-h9-center` /
//! S4 `pp-dark-h9-end` / S5 `pp-dark-nav-pressed` / S6
//! `pp-dark-v5-visible` / S7 `pp-dark-h-vonpo-hover` / S9
//! `pp-light-h5-selected` / S10 `pp-light-h9-center`。快照载体独立建
//! （T3 `build_snapshot` / T6 `build_snapshot_pager`——T7 起 theme 参数
//! 化；快照管线换装 `common::snapshot_opts`，行为断言 harness 不换装、
//! 不取数的家规对位面）；基线兜底内置字体链入库 `tests/snapshots`（默
//! 认模式——快照字体纪律），透明底与家族面板底观感差异夹具同源自洽（基准同夹具——40 §0 S 系快照注）。
//!
//! 断言值前置（50-plan §3 块逐字——值是决策，数字面量照抄）；行为驱动
//! （kittest 点击 / 键盘 / 悬停 / 采样序列）写法后置现写（AGENTS §4.3
//! 分级：新控件 + 新公开接口 → 断言先行）。
//!
//! 夹具守则（40 §0；T2 转绿首跑实测订正——原「根 Ui 无 margin、渲染底
//! 恒透明」前提失实，实测源 = egui_kittest app_kind.rs `run_ui`：kittest
//! `build_ui*` 闭包实际包在 **CentralPanel（outer_margin 8 + fill =
//! panel_fill，egui 0.38 Frame::central_panel 直译源）** 内）。夹具两项
//! 还原 + 一项锚定：
//! - **合成光标关停**：`.with_render_cursor(false)`（button.rs:454 家规
//!   ——kittest 默认 render_cursor true，白三角画在指针位，恰好盖住
//!   hover/pressed pip 的采样圆心，I2/I3 恒采样到光标色）；
//! - **透明底还原**：context_setup 内 `style_mut_of(Dark, panel_fill =
//!   TRANSPARENT)`——控件的 CentralPanel 外壳 fill 清零，渲染底回落
//!   `LoadOp::Clear(TRANSPARENT)`（40 §0 透明底前提的夹具侧承载——I4
//!   α ≈ 128 弱化先验与 F 组 alpha 扫描语义前提）；
//! - **绝对锚夹具常数**：outer_margin 8 → 容器从 (8, 8) 起排——J3/J4/J5
//!   绝对锚按 8.0/68.0/38.0 锁（kittest 0.38 定版的夹具常数，随版重锚）。
//!
//! 定位通道 = `get_by_label("Page N")`（1 基文案）/ `get_by_role_and_label`；
//! 瞬切纪律（hover/pressed 色档与径变单 run 直拍即终态）；滚动偏移
//! settled 判据（T2 settled 直落 / T5 起 0.25s 动画——`run()` 收敛语义
//! 两阶段通吃）；像素采样仅 pip（圆心实色区与字体无关）；I4 disabled
//! 半透明采样 = α ≈ 128 先验 + 反预乘 RGB 导出式（r4-I-B 案 a）。
//!
//! 时序规范（家族口径）：click() 只入队 → step() 状态翻 → 再 step() a11y
//! 树刷新（toggled 读数前提——pivot 同款）；焦点按键后 run 一帧落定；
//! RENDER_LOCK 串行渲染（wgpu 头less 设备并发创建驱动级崩溃家规——
//! I 组像素断言的 render() 也是渲染）。

mod common;

use std::sync::{Mutex, PoisonError};

use egui::accesskit::{Role, Toggled};
use egui::{Color32, Key, Rect, Sense, Theme, Vec2, pos2};
use egui_kittest::kittest::{NodeT, Queryable};

use egui_fluent2::{
    PipsPager, PipsPagerButtonVisibility, PipsPagerOrientation, install_styles, pips_pager,
};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（RDP 会话对并发 GPU
/// 实例敏感）——渲染经此锁全局串行；I 组像素断言的 `render()` 也是渲染，
/// 引入处同持本锁（content_dialog 家规）。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 状态袋（selected 调用方持——恒有选中签名 `&mut usize` 直译；pages /
/// max_visible / vertical 为静态载体参数；disabled = 容器 `ui.disable()`
/// 构造旗标——H3a / I4 载体，breadcrumb_bar / pivot 先例。T4 行为域扩
/// 三字段：wrap / prev_vis / next_vis——钮面参数与 wrap 载体；现役构造
/// 全走 `..Default::default()` 零波及，None = Collapsed 缺省档）。
#[derive(Default)]
struct PagerState {
    selected: usize,
    pages: Option<usize>,
    max_visible: usize,
    vertical: bool,
    disabled: bool,
    wrap: bool,
    prev_vis: Option<PipsPagerButtonVisibility>,
    next_vis: Option<PipsPagerButtonVisibility>,
}

/// 钮面档解包（None = Collapsed 缺省档——builder 默认值直译）。
fn nav_vis(v: Option<PipsPagerButtonVisibility>) -> PipsPagerButtonVisibility {
    v.unwrap_or(PipsPagerButtonVisibility::Collapsed)
}

/// builder 全参数载体（薄函数默认档外的形态：竖直换装 / max_visible
/// 非 5）。bare build_ui 直绘（夹具还原与锚定见文件头——合成光标关停 +
/// 透明底还原；40 §0 夹具钉死 + 实测订正段）。
fn build_pager(
    pages: Option<usize>,
    selected: usize,
    max_visible: usize,
    vertical: bool,
) -> egui_kittest::Harness<'static, PagerState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规——白三角盖 hover 采样圆心）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(320.0, 320.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原：CentralPanel 外壳 fill 清零（渲染底回落
            // LoadOp::Clear(TRANSPARENT)——40 §0 透明底前提，见文件头）
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut PagerState| {
                let mut selected = state.selected;
                PipsPager::new(state.pages)
                    .max_visible_pips(state.max_visible)
                    .orientation(if state.vertical {
                        PipsPagerOrientation::Vertical
                    } else {
                        PipsPagerOrientation::Horizontal
                    })
                    .show(ui, &mut selected);
                state.selected = selected;
            },
            PagerState {
                pages,
                selected,
                max_visible,
                vertical,
                ..Default::default()
            },
        )
}

/// 薄函数默认形态载体（水平 + MaxVisible 5 + 双钮 Collapsed + 无 wrap
/// ——`pips_pager` 三参便捷入口本身即被断言覆盖；20-api §1 默认档）。
fn build_thin(
    pages: Option<usize>,
    selected: usize,
    disabled: bool,
) -> egui_kittest::Harness<'static, PagerState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规——白三角盖 hover 采样圆心）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(320.0, 320.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原：CentralPanel 外壳 fill 清零（渲染底回落
            // LoadOp::Clear(TRANSPARENT)——40 §0 透明底前提，见文件头）
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut PagerState| {
                // 容器 disabled 走框架通道（`ui.disable()` → painter
                // multiply_opacity(disabled_alpha) 单重弱化——PG-disabled）
                if state.disabled {
                    ui.disable();
                }
                let mut selected = state.selected;
                pips_pager(ui, &mut selected, state.pages);
                state.selected = selected;
            },
            PagerState {
                pages,
                selected,
                disabled,
                ..Default::default()
            },
        )
}

/// pip 圆心像素采样（命中区 rect 中心 = painter 圆圆心实色区，与字体
/// 无关——40 §0 采样点守则）。`render()` 是渲染，调用方须持 RENDER_LOCK。
fn pip_pixel(harness: &mut egui_kittest::Harness<'static, PagerState>, label: &str) -> [u8; 4] {
    let center = harness.get_by_label(label).rect().center();
    let img = harness.render().expect("渲染成功");
    let px = img.get_pixel(center.x as u32, center.y as u32);
    px.0
}

// ---------------------------------------------------------------------------
// A 组：几何（40 §一——A3/A5 随钮件归 T4）
// ---------------------------------------------------------------------------

/// A1 水平档 pip 命中区 12×24（±0.5）。
#[test]
fn a1_pip_hit_size_horizontal() {
    let mut harness = build_thin(Some(5), 2, false);
    harness.run();
    let rect = harness.get_by_label("Page 1").rect();
    assert!(
        (rect.width() - 12.0).abs() <= 0.5,
        "水平 pip 命中区宽 12.0，实测 {}",
        rect.width()
    );
    assert!(
        (rect.height() - 24.0).abs() <= 0.5,
        "水平 pip 命中区高 24.0，实测 {}",
        rect.height()
    );
}

/// A2 竖直档 pip 命中区 24×12（±0.5）——orientation 换装（命中区两轴
/// 互换，[PG-R] L96-97）。
#[test]
fn a2_pip_hit_size_vertical() {
    let mut harness = build_pager(Some(5), 2, 5, true);
    harness.run();
    let rect = harness.get_by_label("Page 1").rect();
    assert!(
        (rect.width() - 24.0).abs() <= 0.5,
        "竖直 pip 命中区宽 24.0，实测 {}",
        rect.width()
    );
    assert!(
        (rect.height() - 12.0).abs() <= 0.5,
        "竖直 pip 命中区高 12.0，实测 {}",
        rect.height()
    );
}

/// A4 视口长轴 = 12 × 显示数：9 页 max_visible 5（溢出载体，显示数 5）
/// pip 首尾跨度 = 60.0；5 页无溢出载体同值（5×12）。
#[test]
fn a4_viewport_length_is_12x_visible() {
    // 9 页 selected=0（无滚动——视口内 Page 1..5）
    let mut h9 = build_thin(Some(9), 0, false);
    h9.run();
    let first = h9.get_by_label("Page 1").rect();
    let fifth = h9.get_by_label("Page 5").rect();
    assert!(
        (fifth.right() - first.left() - 60.0).abs() <= 0.5,
        "9 页 max 5 载体 pip 首尾跨度 = 60.0（12×5），实测 {}",
        fifth.right() - first.left()
    );
    // 5 页无溢出载体同值
    let mut h5 = build_thin(Some(5), 0, false);
    h5.run();
    let f5 = h5.get_by_label("Page 1").rect();
    let l5 = h5.get_by_label("Page 5").rect();
    assert!(
        (l5.right() - f5.left() - 60.0).abs() <= 0.5,
        "5 页无溢出载体 pip 首尾跨度 = 60.0，实测 {}",
        l5.right() - f5.left()
    );
}

/// A6 空态零渲染：`Some(0)` / `max_visible_pips(0)` 两载体无 "Page 1"
/// 节点（absence）且 `*selected` 值不动（r2-I3(b)）。
#[test]
fn a6_empty_state_zero_pips_selected_untouched() {
    // 载体 1：pages = Some(0)
    let mut h = build_thin(Some(0), 2, false);
    h.run();
    assert!(
        h.query_by_label("Page 1").is_none(),
        "Some(0) 空态 → 无 pip 节点"
    );
    assert_eq!(h.state().selected, 2, "空态 selected 值不动");
    // 载体 2：max_visible_pips(0)
    let mut h0 = build_pager(Some(5), 2, 0, false);
    h0.run();
    assert!(
        h0.query_by_label("Page 1").is_none(),
        "max_visible_pips(0) 空态 → 无 pip 节点"
    );
    assert_eq!(h0.state().selected, 2, "空态 selected 值不动");
}

/// A7 pip 间距 0：Page 1 rect 右缘 == Page 2 rect 左缘（贴邻无缝——
/// [PG-X] L85-87 StackLayout 无 spacing 直译）。
#[test]
fn a7_zero_pip_spacing() {
    let mut harness = build_thin(Some(5), 0, false);
    harness.run();
    let p1 = harness.get_by_label("Page 1").rect();
    let p2 = harness.get_by_label("Page 2").rect();
    assert!(
        (p2.left() - p1.right()).abs() <= 0.5,
        "pip 间距 0：Page 1 右缘 == Page 2 左缘，差 {}",
        p2.left() - p1.right()
    );
}

// ---------------------------------------------------------------------------
// B 组：常量与色槽（值前置——50-plan §3 块逐字；B4 模块内在役锚随 T2 落位）
// ---------------------------------------------------------------------------

/// B1 八组件常量逐字（50-plan §3 值前置块照抄——T2 落地前「常量不存在
/// 级」红）。
#[test]
fn b1_eight_component_constants() {
    assert_eq!(egui_fluent2::PIPS_PAGER_PIP_HIT_SIZE, 12.0);
    assert_eq!(egui_fluent2::PIPS_PAGER_PIP_CROSS_SIZE, 24.0);
    assert_eq!(egui_fluent2::PIPS_PAGER_PIP_DIAMETER, 4.0);
    assert_eq!(egui_fluent2::PIPS_PAGER_PIP_DIAMETER_SELECTED, 6.0);
    assert_eq!(egui_fluent2::PIPS_PAGER_NAV_BUTTON_SIZE, 24.0);
    assert_eq!(egui_fluent2::PIPS_PAGER_NAV_GLYPH_SIZE, 8.0);
    assert_eq!(egui_fluent2::PIPS_PAGER_NAV_PRESSED_SCALE, 0.875);
    assert_eq!(egui_fluent2::PIPS_PAGER_SCROLL_ANIM_SECS, 0.25);
}

/// B2 三槽六值逐字（palette.rs——T2 落地前「字段不存在级」红）。
#[test]
fn b2_palette_three_slots_six_values() {
    assert_eq!(
        egui_fluent2::DARK.pips_pager_fg,
        Color32::from_rgb(0x98, 0x99, 0x9A),
    );
    assert_eq!(
        egui_fluent2::DARK.pips_pager_fg_active,
        Color32::from_rgb(0xCB, 0xCC, 0xCC),
    );
    assert_eq!(
        egui_fluent2::DARK.pips_pager_fg_disabled,
        Color32::from_rgb(0x54, 0x56, 0x58),
    );
    assert_eq!(
        egui_fluent2::LIGHT.pips_pager_fg,
        Color32::from_rgb(0x8D, 0x8D, 0x8D),
    );
    assert_eq!(
        egui_fluent2::LIGHT.pips_pager_fg_active,
        Color32::from_rgb(0x61, 0x61, 0x61),
    );
    assert_eq!(
        egui_fluent2::LIGHT.pips_pager_fg_disabled,
        Color32::from_rgb(0xAE, 0xAE, 0xAE),
    );
}

/// B3 icons 四码位（icons.rs）。
#[test]
fn b3_icon_four_codepoints() {
    assert_eq!(egui_fluent2::icon::PIPS_CHEVRON_UP as u32, 0xEDDB);
    assert_eq!(egui_fluent2::icon::PIPS_CHEVRON_DOWN as u32, 0xEDDC);
    assert_eq!(egui_fluent2::icon::PIPS_CHEVRON_LEFT as u32, 0xE96F);
    assert_eq!(egui_fluent2::icon::PIPS_CHEVRON_RIGHT as u32, 0xE970);
}

// ---------------------------------------------------------------------------
// C 组：选择不变量与 clamp
// ---------------------------------------------------------------------------

/// C1 恒有选中：5 页载体初始 selected=0 → "Page 1" selected 标注在
/// （toggled 通道）。
#[test]
fn c1_always_selected_initial() {
    let mut harness = build_thin(Some(5), 0, false);
    harness.run();
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Button, "Page 1")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True),
        "初始 selected=0 → Page 1 selected 标注在（toggled 通道）"
    );
}

/// C2 点击换选：点击 "Page 3" → `*selected` 写回 2（0 基）且 "Page 3"
/// selected 标注迁移。
#[test]
fn c2_click_selects_and_moves_toggled() {
    let mut harness = build_thin(Some(5), 0, false);
    harness.run();
    harness.get_by_label("Page 3").click();
    harness.step();
    harness.step(); // a11y 树刷新帧（toggled 读数前提）
    assert_eq!(
        harness.state().selected,
        2,
        "点击 Page 3 → selected 写回 2（0 基）"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Button, "Page 3")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True),
        "selected 标注迁移到 Page 3"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Button, "Page 1")
            .accesskit_node()
            .toggled(),
        Some(Toggled::False),
        "原选中 Page 1 标注退出"
    );
}

/// C3 程序置越界 clamp：selected=9、pages=5 → 收敛 4（每帧 clamp 到
/// pages−1——10-ui T11）。
#[test]
fn c3_programmatic_out_of_range_clamps() {
    let mut harness = build_thin(Some(5), 9, false);
    harness.run();
    assert_eq!(
        harness.state().selected,
        4,
        "selected=9 → 每帧 clamp 到 pages−1 = 4"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Button, "Page 5")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True),
        "clamp 收敛 4 → 选中事实落 Page 5"
    );
}

/// C4 空态不动 selected：`Some(0)` 载体程序置 selected=3 → 值保持 3
/// 不写 0 不 panic（空集不渲染不动）。
#[test]
fn c4_empty_state_keeps_selected() {
    let mut harness = build_thin(Some(0), 3, false);
    harness.run();
    assert_eq!(
        harness.state().selected,
        3,
        "空态 selected=3 保持（不写 0 不 clamp）"
    );
}

/// C5 Enter/Space 激活（载体具值钉死——r4-M-T）：5 页 selected=2，Tab
/// 落 "Page 1" 后按 Enter → `*selected` 写 0 且 selected 标注迁移
/// "Page 3"→"Page 1"。
#[test]
fn c5_enter_activates_focused_pip() {
    let mut harness = build_thin(Some(5), 2, false);
    harness.run();
    harness.key_press(Key::Tab);
    harness.run(); // 焦点落定（焦点链自然序——G1 同款）
    assert!(
        harness.get_by_label("Page 1").is_focused(),
        "前置：Tab 落 Page 1（r4-M-T 载体具值钉死）"
    );
    harness.key_press(Key::Enter);
    harness.run();
    harness.step(); // a11y 树刷新帧
    assert_eq!(
        harness.state().selected,
        0,
        "Enter 激活聚焦 pip → selected 写 0"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Button, "Page 1")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True),
        "selected 标注迁移到 Page 1"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Button, "Page 3")
            .accesskit_node()
            .toggled(),
        Some(Toggled::False),
        "原选中 Page 3 标注退出"
    );
}

// ---------------------------------------------------------------------------
// G 组：键盘（G1 归 T1；G2-G6 归 T4——键盘移焦 T5 实现）
// ---------------------------------------------------------------------------

/// G1 Tab 落首个 pip（载体钉 selected≠0——r3-M-K）：5 页载体 selected=2，
/// Tab 进容器 → 焦点在 "Page 1"（非 "Page 3"——焦点链自然序、GettingFocus
/// 定向缺位的负向锚）。双锚：Page 1 有焦 ∧ Page 3 无焦。
#[test]
fn g1_tab_lands_first_pip_not_selected() {
    let mut harness = build_thin(Some(5), 2, false);
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert!(
        harness.get_by_label("Page 1").is_focused(),
        "Tab 进容器 → 焦点链自然序落首个 pip（Page 1）"
    );
    assert!(
        !harness.get_by_label("Page 3").is_focused(),
        "负向锚：焦点不落选中 pip（官方 GettingFocus 定向不复刻——PG-Tab 焦点）"
    );
}

// ---------------------------------------------------------------------------
// H 组：a11y（H1/H3a 归 T1；H2/H3b 随钮件归 T4——r3-I4'）
// ---------------------------------------------------------------------------

/// H1 pip 节点：role=Button + label="Page N"（1 基）+ selected 标注
/// （toggled 通道，选中项 true 其余 false）。
#[test]
fn h1_pip_node_role_label_selected() {
    let mut harness = build_thin(Some(5), 2, false);
    harness.run();
    // get_by_role_and_label 命中即 role=Button ∧ label 双锚（查无即红）
    let selected = harness
        .get_by_role_and_label(Role::Button, "Page 3")
        .accesskit_node();
    assert_eq!(
        selected.toggled(),
        Some(Toggled::True),
        "选中 pip selected 标注 true"
    );
    let unselected = harness
        .get_by_role_and_label(Role::Button, "Page 1")
        .accesskit_node();
    assert_eq!(
        unselected.toggled(),
        Some(Toggled::False),
        "未选中 pip selected 标注 false"
    );
    // 1 基顶界正锚：5 页 → "Page 5" 存在（t1-r1 M3 措辞收紧）
    assert!(
        harness.query_by_label("Page 5").is_some(),
        "label 1 基：顶界 Page 5 在"
    );
}

/// H3a disabled 透传 pip 半边（拆半执行——r1-M3）：容器 disabled → pip
/// WidgetInfo enabled=false。
#[test]
fn h3a_disabled_container_pips_disabled() {
    let mut harness = build_thin(Some(5), 2, true);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Page 1")
            .accesskit_node()
            .is_disabled(),
        "容器 disabled → pip WidgetInfo enabled=false（透传）"
    );
}

// ---------------------------------------------------------------------------
// I 组：色档像素采样（判定序 disabled → pressed → hovered → rest；I5
// light 归 T7 尾部 light 节；I6 探针三分支随 T2 模块内落位）
// ---------------------------------------------------------------------------

/// I1 dark pip rest：选中 pip 圆心采样 = #98999A（`pips_pager_fg`——选中
/// 同色锚，官方 A.3.2 矩阵纯尺寸差）；未选中 rest 同值。
#[test]
fn i1_dark_pip_rest_color() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_thin(Some(5), 2, false);
    harness.run();
    assert_eq!(
        pip_pixel(&mut harness, "Page 3"),
        [0x98, 0x99, 0x9A, 255],
        "选中 pip 圆心 = pips_pager_fg #98999A（选中同色——径差 6 由 J7 锁）"
    );
    assert_eq!(
        pip_pixel(&mut harness, "Page 1"),
        [0x98, 0x99, 0x9A, 255],
        "未选中 rest 同值 #98999A"
    );
}

/// I2 dark pip hover：hover 未选中 pip → 采样 = #CBCCCC（
/// `pips_pager_fg_active`；瞬切直拍——单 run 即终态）。
#[test]
fn i2_dark_pip_hover_color() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_thin(Some(5), 2, false);
    harness.run();
    let pos = harness.get_by_label("Page 4").rect().center();
    harness.hover_at(pos);
    harness.run();
    assert_eq!(
        pip_pixel(&mut harness, "Page 4"),
        [0xCB, 0xCC, 0xCC, 255],
        "hover 未选中 pip → pips_pager_fg_active #CBCCCC"
    );
}

/// I3 dark pip pressed：按住未选中 pip → 采样 = #CBCCCC（同 active 槽；
/// 径缩回 4——径归 J7 探针格）。按住构造 = hover_at + drag_at 不释放。
#[test]
fn i3_dark_pip_pressed_color() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_thin(Some(5), 2, false);
    harness.run();
    let pos = harness.get_by_label("Page 1").rect().center();
    harness.hover_at(pos);
    harness.drag_at(pos); // 按住不释放（无 drop_at——segmented 家族手法）
    harness.run();
    assert_eq!(
        pip_pixel(&mut harness, "Page 1"),
        [0xCB, 0xCC, 0xCC, 255],
        "按住未选中 pip → pips_pager_fg_active #CBCCCC"
    );
}

/// I4 dark pip disabled（导出式断言——PG-disabled 采样锚，r4-I-B 案 a）：
/// 容器 disabled → 圆心采样 α ≈ 128（255×0.5，框架 disabled_alpha 0.5
/// 单重弱化 gamma_multiply round-half-up 精确值）∧ 反预乘
/// （RGB_byte ÷ (α/255)）还原槽值 == `pips_pager_fg_disabled` #545658
/// （±1）。直采 #545658 不可达（框架弱化恒定行为非缺陷）；换算实测锚定
/// 于 T2 转绿首跑并留档测量来源（50-plan 风险 #11——r5-M-AB 时点订正；
/// 换算不符走降档预案「圆心非透明 ∧ α ≈ rest 半值」，色值锁归 S8/R8）。
#[test]
fn i4_dark_pip_disabled_exported() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_thin(Some(5), 2, true);
    harness.run();
    let [r, g, b, a] = pip_pixel(&mut harness, "Page 1");
    assert!(
        (a as i32 - 128).abs() <= 1,
        "disabled 圆心 α ≈ 128（框架 disabled_alpha 0.5 单重弱化先验），实测 {a}"
    );
    assert!(a > 0, "圆心有绘制（非透明前提）");
    // 反预乘还原：显示值 = RGB_byte × 255 / α（bare 透明底 dst=src——
    // 四舍五入整除），比对槽值 #545658 ±1
    let de = |c: u8| ((c as u32 * 255 + a as u32 / 2) / a as u32) as i32;
    assert!(
        (de(r) - 0x54).abs() <= 1,
        "反预乘 R == 0x54 ±1，实测 {}",
        de(r)
    );
    assert!(
        (de(g) - 0x56).abs() <= 1,
        "反预乘 G == 0x56 ±1，实测 {}",
        de(g)
    );
    assert!(
        (de(b) - 0x58).abs() <= 1,
        "反预乘 B == 0x58 ±1，实测 {}",
        de(b)
    );
}

// ---------------------------------------------------------------------------
// J 组：滚动偏移（J1 探针四锚 / J7 径四格随 T2 模块内落位；J2-J5 集成面；
// J6 动画 settled 归 T4）
// ---------------------------------------------------------------------------

/// J2 无溢出 offset 恒 0：total ≤ visible（5 页 ≤ 显示数 5）任意 selected
/// ——首（selected=0）与末（selected=4）两态 Page 1 rect 左缘同值
/// （无滚动位移；探针恒 0 的集成对位）。
#[test]
fn j2_no_overflow_offset_zero() {
    let mut h_first = build_thin(Some(5), 0, false);
    h_first.run();
    let left_first = h_first.get_by_label("Page 1").rect().left();
    let mut h_last = build_thin(Some(5), 4, false);
    h_last.run();
    let left_last = h_last.get_by_label("Page 1").rect().left();
    assert!(
        (left_last - left_first).abs() <= 0.5,
        "无溢出任意 selected → Page 1 左缘不动（offset 恒 0），差 {}",
        left_last - left_first
    );
}

/// J3 集成首端：9 页 selected=0 → "Page 1" rect 左缘 == 视口左缘
/// （±0.5）。夹具锚（T2 转绿首跑实测订正）：kittest build_ui 闭包外包
/// CentralPanel outer_margin 8（egui_kittest app_kind.rs run_ui——见文件
/// 头）→ 视口左缘 = 8.0。
#[test]
fn j3_scroll_first_edge() {
    let mut harness = build_thin(Some(9), 0, false);
    harness.run();
    let left = harness.get_by_label("Page 1").rect().left();
    assert!(
        (left - 8.0).abs() <= 0.5,
        "首端：Page 1 左缘 == 视口左缘 8.0（offset 0 + 夹具 margin 8），实测 {left}"
    );
}

/// J4 集成尾端：9 页 selected=8 → "Page 9" rect 右缘 == 视口右缘
/// （±0.5）。offset 钳 max 12×(9−5)=48 → Page 9 内容位 96..108 平移后
/// 48..60 → 右缘 8 + 60 = 68.0 = 视口左缘 8 + 视口长 60。
#[test]
fn j4_scroll_last_edge() {
    let mut harness = build_thin(Some(9), 8, false);
    harness.run();
    let right = harness.get_by_label("Page 9").rect().right();
    assert!(
        (right - 68.0).abs() <= 0.5,
        "尾端：Page 9 右缘 == 视口右缘 68.0（offset 钳 max 48 + 夹具 margin 8），实测 {right}"
    );
}

/// J5 集成居中：9 页 selected=4 → "Page 5" rect 中心 x == 视口中心 x
/// （±0.5）。offset 24 → Page 5 内容位 48..60 平移后 24..36 → 中心
/// 8 + 30 = 38.0 = 视口中心（选中居中对齐比 0.5 直译）。
#[test]
fn j5_scroll_center() {
    let mut harness = build_thin(Some(9), 4, false);
    harness.run();
    let center = harness.get_by_label("Page 5").rect().center().x;
    assert!(
        (center - 38.0).abs() <= 0.5,
        "居中：Page 5 中心 x == 视口中心 38.0（offset 24 + 夹具 margin 8），实测 {center}"
    );
}

// ---------------------------------------------------------------------------
// 回归锚（t2-r1 I-T2-1 修复批新增——非 40 §一枚举面，红档 red-t2-fix.log）
// ---------------------------------------------------------------------------

/// 溢出态焦点环回归载体（reg1 专用独建——现役 build_thin / build_pager
/// 零改动）：夹具还原与锚定同 build_thin（合成光标关停 + 透明底）；
/// 几何 = 前置 100px 空白横排把 pager 推到容器左缘 116（夹具 outer
/// margin 8 + 空白 100 + item_spacing 8——spec.rs ITEM_SPACING_X）+
/// 9 页 selected=8 溢出态（offset 钳 max 48——J4 同款）→ 视口
/// [116,176]、裁外 pip Page 1 rect [68,80]。
fn build_overflow_focus() -> egui_kittest::Harness<'static, PagerState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(320.0, 320.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原（同 build_thin——I-T2-1 扫描区零绘制前提）
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut PagerState| {
                ui.horizontal(|ui| {
                    // 前置空白横排（PoC 几何——容器左缘 116，见上）
                    ui.allocate_exact_size(Vec2::new(100.0, 24.0), Sense::hover());
                    let mut selected = state.selected;
                    pips_pager(ui, &mut selected, state.pages);
                    state.selected = selected;
                });
            },
            PagerState {
                pages: Some(9),
                selected: 8,
                ..Default::default()
            },
        )
}

/// reg1 溢出态焦点环视口外零绘制（t2-r1 I-T2-1 回归锚——评审 PoC 场景
/// 转正）：溢出态（9 页 selected=8，offset 48）+ 前置 100px 空白横排，
/// Tab 焦点链自然序落裁外 pip Page 1（rect [68,80]，视口 [116,176] 之
/// 外、面板 clip 之内）后，视口外区域零非透明像素——缺陷态 176（accent
/// 环外溢 + 抗锯齿边，评审首例 (70,7)）。修复 = 环循环相交短路 + 环
/// 绘制走视口 painter（与绘制循环同门）。裁外 pip 可聚焦的注册面不变
/// （M-T2-2 行为真空面 T5 裁量，本锚只钉视口外零绘制）。
#[test]
fn reg1_overflow_focus_ring_no_viewport_bleed() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_overflow_focus();
    harness.run();
    // 夹具前提锚（PoC 几何保真——防夹具漂移静默错扫）
    let p1 = harness.get_by_label("Page 1").rect();
    let p5 = harness.get_by_label("Page 5").rect();
    let p9 = harness.get_by_label("Page 9").rect();
    assert!(
        (p1.left() - 68.0).abs() <= 0.5 && (p1.right() - 80.0).abs() <= 0.5,
        "裁外 pip Page 1 rect [68,80]，实测 [{}, {}]",
        p1.left(),
        p1.right()
    );
    assert!(
        (p5.left() - 116.0).abs() <= 0.5,
        "视口左缘 116（首可见 pip Page 5 贴视口左缘——offset 48 + 容器左缘 116），实测 {}",
        p5.left()
    );
    assert!(
        (p9.right() - 176.0).abs() <= 0.5,
        "视口右缘 176（末可见 pip Page 9 贴视口右缘），实测 {}",
        p9.right()
    );
    // Tab 焦点落裁外 pip（焦点链自然序——G1 同款）
    harness.key_press(Key::Tab);
    harness.run();
    assert!(
        harness.get_by_label("Page 1").is_focused(),
        "前置：Tab 焦点落裁外 pip Page 1（缺陷态前提）"
    );
    // 视口左侧全区域扫描（x ∈ [0, 116)，全高）：缺陷态 176 非透明像素 →
    // 修复态 0（透明底 + 合成光标关停，该区域唯一可能绘制即外溢焦点环）
    let viewport_left = p5.left() as u32;
    let img = harness.render().expect("渲染成功");
    let mut count = 0u32;
    for y in 0..img.height() {
        for x in 0..viewport_left.min(img.width()) {
            if img.get_pixel(x, y).0[3] > 0 {
                count += 1;
            }
        }
    }
    assert_eq!(
        count, 0,
        "视口外（x < {viewport_left}）零非透明环像素（I-T2-1 缺陷态实测 176），实测 {count}"
    );
}

// ---------------------------------------------------------------------------
// T4 行为域断言（40 §一 A3/A5/H2/D 组全量/E 组全量/F 组全量/G2-G6/H3b/
// I7/J6——50-plan §4 T4：断言先行跑红存证，T5 实现后转绿）。
//
// 预期红 = 行为缺失级五类（钮不渲染 / 点击无效 / 键盘不移焦 / 尺寸态
// 不镜像 / 动画不收敛——每条红的失败原因必须落在此级）；**预期绿 2 条**
// （d1_infinite_jump_anchor_stays_7 + d3_pages_change_falls_back_to_5
// ——T2 interim 闭式直落恰同期望值，注记见各测试 doc；机制差分随 T5
// 沿触发镜像落地复核，r4-M-V / r2-I3(e)）。
//
// 夹具：build_behavior（钮点击驱动主力载体——双钮 Visible）+
// build_behavior_full（全参数——VOnPO / wrap / 竖直 / disabled）；
// D1-D3/D6 程序化逐帧驱动走现役 build_pager（无钮依赖——r2-M-I）。
//
// 键盘组实况注记：egui 0.38 内建空间导航（Focus::end_pass
// find_widget_in_direction，无焦点锁时方向键即活）——同排/同列相邻移焦
// 与端部无候选 no-op 在 T4 可能「白得」与本件目标同向的绿（G2/G4/E4、
// G6 的 ↓ 半边）；T5 双轴恒锁接管后语义不变。白得绿按实跑逐条申报交付
// 报告，不预写死结论。
// ---------------------------------------------------------------------------

/// 行为域主力载体（水平 + max_visible 5 + 双钮 Visible + 无 wrap——钮
/// 点击驱动的 D4/D5/E3/E5/F 组主力载体）。夹具还原与锚定同 build_thin
/// （合成光标关停 + 透明底还原 + margin 8 锚——见文件头）。
fn build_behavior(
    pages: Option<usize>,
    selected: usize,
) -> egui_kittest::Harness<'static, PagerState> {
    build_behavior_full(PagerState {
        pages,
        selected,
        max_visible: 5,
        prev_vis: Some(PipsPagerButtonVisibility::Visible),
        next_vis: Some(PipsPagerButtonVisibility::Visible),
        ..Default::default()
    })
}

/// 全参数行为载体（PagerState 直传——VOnPO / wrap / 竖直 / disabled /
/// max_visible 变体；注意 max_visible 需显式给值，Default = 0 空态）。
fn build_behavior_full(state: PagerState) -> egui_kittest::Harness<'static, PagerState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(320.0, 320.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原（同 build_thin——F6/F7/I7 alpha 扫描语义前提）
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut PagerState| {
                // 容器 disabled 走框架通道（同 build_thin——PG-disabled）
                if state.disabled {
                    ui.disable();
                }
                let mut selected = state.selected;
                PipsPager::new(state.pages)
                    .max_visible_pips(state.max_visible)
                    .orientation(if state.vertical {
                        PipsPagerOrientation::Vertical
                    } else {
                        PipsPagerOrientation::Horizontal
                    })
                    .previous_button_visibility(nav_vis(state.prev_vis))
                    .next_button_visibility(nav_vis(state.next_vis))
                    .wrap_mode(state.wrap)
                    .show(ui, &mut selected);
                state.selected = selected;
            },
            state,
        )
}

/// 节点集精确断言（D 组通道——"Page i" label 逐页 presence：1..=n 全在
/// ∧ Page n+1 缺席；pips 由页序合成无跳号，扫描即精确——40 §一 D 组
/// 转写「节点集精确」）。
fn assert_page_nodes(harness: &egui_kittest::Harness<'static, PagerState>, n: usize, what: &str) {
    for i in 1..=n {
        assert!(
            harness.query_by_label(&format!("Page {i}")).is_some(),
            "{what}：Page {i} 节点应在"
        );
    }
    assert!(
        harness.query_by_label(&format!("Page {}", n + 1)).is_none(),
        "{what}：Page {} 节点应缺席（节点集恰 {n} 个）",
        n + 1
    );
}

/// 钮 rect 区域扫描（F6/F7/I7 通道——r2 §8 核实：区域内非透明像素计数
/// = 绘制出现、0 = 隐藏，与字形形状无关；rect 坐标即像素坐标，夹具
/// pixels_per_point 1）。调用方须持 RENDER_LOCK（render 是渲染）。
fn region_non_transparent(img: &image::RgbaImage, rect: Rect) -> u32 {
    let x0 = rect.left().max(0.0) as u32;
    let y0 = rect.top().max(0.0) as u32;
    let x1 = (rect.right() as u32).min(img.width());
    let y1 = (rect.bottom() as u32).min(img.height());
    let mut count = 0u32;
    for y in y0..y1 {
        for x in x0..x1 {
            if img.get_pixel(x, y).0[3] > 0 {
                count += 1;
            }
        }
    }
    count
}

/// A3 导航钮 24×24（±0.5）——Visible 档载体（40 §一 A3；红随钮补，
/// r2-I4：钮件 T5 才渲染/注册）。红类型 = 钮不渲染。
#[test]
fn a3_nav_button_size_24() {
    let mut harness = build_behavior(Some(5), 2);
    harness.run();
    assert!(
        harness.query_by_label("Previous Page").is_some(),
        "Previous Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    let rect = harness.get_by_label("Previous Page").rect();
    assert!(
        (rect.width() - 24.0).abs() <= 0.5,
        "导航钮宽 24.0（PIPS_PAGER_NAV_BUTTON_SIZE），实测 {}",
        rect.width()
    );
    assert!(
        (rect.height() - 24.0).abs() <= 0.5,
        "导航钮高 24.0（PIPS_PAGER_NAV_BUTTON_SIZE），实测 {}",
        rect.height()
    );
}

/// A5 交叉轴对齐（40 §一 A5——归 T4 r2-I4：Visible 档载体钮 rect 中心
/// y == pip 行中心 y，±0.5——隐含容器交叉轴 24 对齐）。红类型 = 钮不渲染。
#[test]
fn a5_nav_button_cross_axis_align() {
    let mut harness = build_behavior(Some(5), 2);
    harness.run();
    assert!(
        harness.query_by_label("Previous Page").is_some(),
        "Previous Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    let button_center_y = harness.get_by_label("Previous Page").rect().center().y;
    let pip_row_center_y = harness.get_by_label("Page 1").rect().center().y;
    assert!(
        (button_center_y - pip_row_center_y).abs() <= 0.5,
        "钮 rect 中心 y == pip 行中心 y（交叉轴 24 对齐），钮 {} vs 行 {}",
        button_center_y,
        pip_row_center_y
    );
}

/// H2 导航钮节点（40 §一 H2——role=Button + label="Previous Page"/
/// "Next Page"；归 T4——r3-I4'：载体 = 钮渲染/注册，T5 才实现，
/// T1 写入会卡 T2 全绿阶段门）。红类型 = 钮不渲染。
#[test]
fn h2_nav_button_a11y_nodes() {
    let mut harness = build_behavior(Some(5), 2);
    harness.run();
    // get_by_role_and_label 命中即 role=Button ∧ label 双锚（查无即红）
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Previous Page")
            .is_some(),
        "Previous Page 钮节点未注册（Role::Button + label 双锚查无）"
    );
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Next Page")
            .is_some(),
        "Next Page 钮节点未注册（Role::Button + label 双锚查无）"
    );
}

/// H3b disabled 透传钮半边（40 §一 H3 拆半执行——r1-M3：容器 disabled →
/// 钮 WidgetInfo enabled=false；载体 = 双钮 Visible + 容器 disable）。
/// 红类型 = 钮不渲染。
#[test]
fn h3b_disabled_container_nav_buttons_disabled() {
    let mut harness = build_behavior_full(PagerState {
        pages: Some(5),
        selected: 2,
        max_visible: 5,
        disabled: true,
        prev_vis: Some(PipsPagerButtonVisibility::Visible),
        next_vis: Some(PipsPagerButtonVisibility::Visible),
        ..Default::default()
    });
    harness.run();
    for label in ["Previous Page", "Next Page"] {
        assert!(
            harness.query_by_label(label).is_some(),
            "{label} 钮节点未注册（钮渲染/a11y 注册行为缺失）"
        );
        assert!(
            harness.get_by_label(label).accesskit_node().is_disabled(),
            "容器 disabled → {label} WidgetInfo enabled=false（透传）"
        );
    }
}

/// D1 无限 pips 增长——逐次推进口径（40 §一 D1 前半；r2-M-I 双驱动的
/// 逐次通道：程序化逐帧写，每步一帧 = 每步一变化沿）。红类型 = 尺寸态
/// 不镜像（T2 interim 闭式直落 max(selected+1, maxVis) 无「落末位追加」
/// 分支——selected=4 帧期望追加到 6、闭式给 5）。
#[test]
fn d1_infinite_incremental_growth_to_8() {
    let mut harness = build_pager(None, 2, 5, false);
    harness.run();
    // 初态：selected=2 → min 补齐 Page 1..5
    assert_page_nodes(&harness, 5, "初始 selected=2 → min 补齐节点集 Page 1..5");
    // selected=3 帧：min=max(4,5)=5 恰等、3≠size−1(4) 不追加 → 恒 5
    harness.state_mut().selected = 3;
    harness.step();
    assert_page_nodes(&harness, 5, "selected=3 → 恒 5（min 补齐恰等、未落末位）");
    // selected=4 帧：selected==size−1 → 落末位追加分支 → 6
    harness.state_mut().selected = 4;
    harness.step();
    assert_page_nodes(&harness, 6, "selected=4 落末位（==size−1）→ 追加一项 6");
    // selected=5 帧 → 7
    harness.state_mut().selected = 5;
    harness.step();
    assert_page_nodes(&harness, 7, "selected=5 落末位 → 追加 7");
    // selected=6 帧 → 8（节点集 Page 1..8——与跳置半边的 7 对照）
    harness.state_mut().selected = 6;
    harness.step();
    assert_page_nodes(
        &harness,
        8,
        "selected=6 落末位 → 追加 8（逐次口径节点集 Page 1..8）",
    );
}

/// D1 跳置负向锚（40 §一 D1 后半——路径依赖锚，r3-I1''：同参载体一帧
/// 跳置 0→6 → 节点集 Page 1..7 恰 7 个、足步多帧后仍 7——与逐次半边
/// （d1_infinite_incremental_growth_to_8）的 8 对照即路径依赖负向锚）。
///
/// **T4 预期绿注记（r4-M-V）**：T2 interim 无尺寸态 temp、total 为
/// selected 的闭式直落——跳置帧 total = max(7,5) = 7 恰同期望值，本半边
/// T4 写入即绿；差分对手「按帧镜像 +1」T4 时尚不存在——机制差分（跳置
/// 7 vs 逐次 8 的分叉保持）随 T5 沿触发镜像落地后由本测试复核。
#[test]
fn d1_infinite_jump_anchor_stays_7() {
    let mut harness = build_pager(None, 0, 5, false);
    harness.run(); // 首帧：min 补齐 Page 1..5
    assert_page_nodes(&harness, 5, "首帧 selected=0 → min 补齐 Page 1..5");
    // 一帧跳置 0→6（唯一变化帧——min 补齐到 7、追加分支不经过）
    harness.state_mut().selected = 6;
    harness.step();
    assert_page_nodes(
        &harness,
        7,
        "一帧跳置 0→6 → 节点集 Page 1..7（min 补齐到 7、追加分支不经过）",
    );
    // 足步多帧后仍 7（沿触发 = 官方逐行等价——无变化沿不再变形）
    harness.run();
    harness.run();
    assert_page_nodes(
        &harness,
        7,
        "足步多帧后仍 7（负向锚——不向逐次口径的 8 漂移）",
    );
}

/// D2 不收缩（40 §一 D2——逐次推进 6 后回置 1 → 节点集仍到 Page 8
/// （8 个，不回落——无限帧无收缩路径，PG-高水位）。红类型 = 尺寸态
/// 不镜像（interim 闭式回置帧给 max(2,5)=5）。
#[test]
fn d2_infinite_no_shrink() {
    let mut harness = build_pager(None, 2, 5, false);
    harness.run();
    for s in 3..=6 {
        harness.state_mut().selected = s;
        harness.step();
    }
    // 回置 selected=1 → 节点集仍 Page 1..8（不收缩）
    harness.state_mut().selected = 1;
    harness.step();
    assert_page_nodes(
        &harness,
        8,
        "回置 selected=1 → 节点集仍到 Page 8（不收缩——PG-高水位）",
    );
}

/// D3 pages 参数变化帧回落（40 §一 D3——逐次推进回置后改 `Some(5)`
/// （有限帧覆写 size=5）再改回 `None` → 节点集 Page 1..5（min=max(2,5)=5
/// 恰等、selected(1)≠size−1(4) 不追加——镜像推演）。
///
/// **T4 预期绿注记（r2-I3(e)）**：T2 interim 无尺寸态 temp、total 恒 =
/// 期望值 5，差分对手「保持旧峰」在无 temp 时不可构造——机制差分随 T5
/// 沿触发镜像落地后由本测试复核。
#[test]
fn d3_pages_change_falls_back_to_5() {
    let mut harness = build_pager(None, 2, 5, false);
    harness.run();
    for s in 3..=6 {
        harness.state_mut().selected = s;
        harness.step();
    }
    harness.state_mut().selected = 1;
    harness.step();
    // 有限帧覆写：pages Some(5) → 节点集 Page 1..5
    harness.state_mut().pages = Some(5);
    harness.step();
    assert_page_nodes(&harness, 5, "pages=Some(5) → 有限帧覆写节点集 Page 1..5");
    // 改回 None：min=max(2,5)=5 恰等、selected(1)≠4 不追加 → 5
    harness.state_mut().pages = None;
    harness.step();
    assert_page_nodes(
        &harness,
        5,
        "改回 None → 节点集 Page 1..5（覆写回落不回弹旧峰）",
    );
}

/// D4 无限边界（40 §一 D4——next 点击连按到 selected=10 无上界；previous
/// 在 selected=0 点击 no-op（饱和 0）。驱动 = 导航钮点击——40 §一 D 组
/// 驱动注记：T5 实现后转绿，红类型 = 钮不渲染，正当）。
#[test]
fn d4_infinite_next_unbounded_prev_saturates() {
    let mut harness = build_behavior(None, 0);
    harness.run();
    assert!(
        harness.query_by_label("Next Page").is_some(),
        "Next Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    for i in 0..10 {
        harness.get_by_label("Next Page").click();
        harness.step();
        assert_eq!(
            harness.state().selected,
            i + 1,
            "无限模式第 {} 次 Next → selected {}（无上界）",
            i + 1,
            i + 1
        );
    }
    // previous 在 selected=0：饱和 0 no-op（独立载体）
    let mut h0 = build_behavior(None, 0);
    h0.run();
    assert!(
        h0.query_by_label("Previous Page").is_some(),
        "Previous Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    h0.get_by_label("Previous Page").click();
    h0.step();
    assert_eq!(
        h0.state().selected,
        0,
        "无限模式 selected=0 点 Previous 饱和 no-op（max(0, −1) → 0）"
    );
}

/// D5 无限 next 无端隐（40 §一 D5——selected=10 时 next 钮仍 enabled
/// （hidden_on_edge 恒 false——WidgetInfo enabled=true）。红类型 =
/// 钮不渲染）。
#[test]
fn d5_infinite_next_enabled_at_high_selected() {
    let mut harness = build_behavior(None, 0);
    harness.run();
    assert!(
        harness.query_by_label("Next Page").is_some(),
        "Next Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    harness.state_mut().selected = 10;
    harness.run();
    assert!(
        !harness
            .get_by_label("Next Page")
            .accesskit_node()
            .is_disabled(),
        "无限模式 selected=10 → next 钮仍 enabled（hidden_on_edge 恒 false——无末页）"
    );
}

/// D6 max_visible 变化不触发收缩 + 选中居中不变量（40 §一 D6——无限
/// max_visible=9 程序化推进 selected 到 6（每步一帧，size 恒 9）；降
/// max_visible=5 → 节点集仍 9 个（变化沿 min=max(7,5)=7<9 不补、6≠8
/// 不追加——不回落）；回置 selected=4 → Page 5 rect 中心 x == 视口中心
/// x（±0.5——J5 式几何断言：size 9、V 60、offset=clamp(54−30,0,48)=24、
/// Page 5 屏幕中心 54−24+8=38=视口中心，夹具 margin 8 锚）。红类型 =
/// 尺寸态不镜像（T2 interim 闭式随 maxVis 联动回落，节点半边先行红）。
#[test]
fn d6_max_visible_drop_no_shrink_center_invariant() {
    let mut harness = build_pager(None, 0, 9, false);
    harness.run();
    assert_page_nodes(&harness, 9, "无限 max_visible=9 首帧 → min 补齐 Page 1..9");
    for s in 1..=6 {
        harness.state_mut().selected = s;
        harness.step();
    }
    assert_page_nodes(
        &harness,
        9,
        "逐帧推进 selected=6 → size 恒 9（min=max(7,9)≤9 不补、6≠8 不追加）",
    );
    // 降 max_visible=5 → 节点集仍 9 个（变化沿 min=max(7,5)=7<9 不补、
    // 6≠8 不追加——不回落）
    harness.state_mut().max_visible = 5;
    harness.step();
    assert_page_nodes(
        &harness,
        9,
        "降 max_visible=5 → 节点集仍 9 个（max_visible 变化不触发收缩）",
    );
    // 回置 selected=4 → Page 5 rect 中心 x == 视口中心 x（±0.5）
    harness.state_mut().selected = 4;
    harness.run(); // 足步至 settled（T5 起滚动为动画面——run 收敛语义）
    let center = harness.get_by_label("Page 5").rect().center().x;
    assert!(
        (center - 38.0).abs() <= 0.5,
        "Page 5 中心 x == 视口中心 38.0（选中居中不变量不破），实测 {center}"
    );
}

/// E1 wrap 首→尾（40 §一 E1——wrap_mode(true) 5 页 selected=0 点
/// Previous → selected=4）。红类型 = 钮不渲染。
#[test]
fn e1_wrap_previous_at_start_wraps_to_last() {
    let mut harness = build_behavior_full(PagerState {
        pages: Some(5),
        selected: 0,
        max_visible: 5,
        prev_vis: Some(PipsPagerButtonVisibility::Visible),
        next_vis: Some(PipsPagerButtonVisibility::Visible),
        wrap: true,
        ..Default::default()
    });
    harness.run();
    assert!(
        harness.query_by_label("Previous Page").is_some(),
        "Previous Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    harness.get_by_label("Previous Page").click();
    harness.step();
    assert_eq!(
        harness.state().selected,
        4,
        "wrap 首→尾：selected=0 点 Previous → 4（pages−1）"
    );
}

/// E2 wrap 尾→首（40 §一 E2——selected=4 点 Next → selected=0）。
/// 红类型 = 钮不渲染。
#[test]
fn e2_wrap_next_at_end_wraps_to_first() {
    let mut harness = build_behavior_full(PagerState {
        pages: Some(5),
        selected: 4,
        max_visible: 5,
        prev_vis: Some(PipsPagerButtonVisibility::Visible),
        next_vis: Some(PipsPagerButtonVisibility::Visible),
        wrap: true,
        ..Default::default()
    });
    harness.run();
    assert!(
        harness.query_by_label("Next Page").is_some(),
        "Next Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    harness.get_by_label("Next Page").click();
    harness.step();
    assert_eq!(
        harness.state().selected,
        0,
        "wrap 尾→首：selected=4 点 Next → 0"
    );
}

/// E3 非 wrap 端停（40 §一 E3——wrap=false（默认）载体 selected=0 点
/// Previous no-op（值不动；到端钮 Hidden+Disabled 点击不写回））。
/// 红类型 = 钮不渲染。
#[test]
fn e3_non_wrap_previous_at_start_noop() {
    let mut harness = build_behavior(Some(5), 0);
    harness.run();
    assert!(
        harness.query_by_label("Previous Page").is_some(),
        "Previous Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    harness.get_by_label("Previous Page").click();
    harness.step();
    assert_eq!(
        harness.state().selected,
        0,
        "非 wrap 端停：selected=0 点 Previous no-op（值不动）"
    );
}

/// E4 键盘不回绕（40 §一 E4——焦点在 "Page 1" 按 ← 焦点不动（wrap=true
/// 也不移——wrap 只作用钮点击路径，键盘无 wrap 通道））。载体钉 wrap=true
/// ——非 wrap 端停已由端部语义白得，本条判别力在「wrap 开启也不回绕」。
#[test]
fn e4_keyboard_no_wrap_even_with_wrap_mode() {
    let mut harness = build_behavior_full(PagerState {
        pages: Some(5),
        selected: 0,
        max_visible: 5,
        wrap: true,
        ..Default::default()
    });
    harness.run();
    harness.key_press(Key::Tab);
    harness.run(); // 焦点落定（焦点链自然序——G1 同款）
    assert!(
        harness.get_by_label("Page 1").is_focused(),
        "前置：Tab 落 Page 1（焦点链自然序）"
    );
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert!(
        harness.get_by_label("Page 1").is_focused(),
        "← 在 Page 1 焦点不动（键盘不回绕——wrap=true 也不移）"
    );
}

/// E5 wrap 端部钮恒启恒显（40 §一 E5——wrap=true selected=0 → Previous
/// 钮 enabled=true（is_generally_visible 经 wrap 分支恒真）；非 wrap
/// 载体同位 = Hidden+Disabled 对照）。红类型 = 钮不渲染。
#[test]
fn e5_wrap_edge_button_enabled_non_wrap_disabled() {
    // wrap=true：端部 Previous 恒启
    let mut wrap_on = build_behavior_full(PagerState {
        pages: Some(5),
        selected: 0,
        max_visible: 5,
        prev_vis: Some(PipsPagerButtonVisibility::Visible),
        next_vis: Some(PipsPagerButtonVisibility::Visible),
        wrap: true,
        ..Default::default()
    });
    wrap_on.run();
    assert!(
        wrap_on.query_by_label("Previous Page").is_some(),
        "Previous Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    assert!(
        !wrap_on
            .get_by_label("Previous Page")
            .accesskit_node()
            .is_disabled(),
        "wrap=true selected=0 → Previous 钮 enabled=true（端部恒启恒显）"
    );
    // 对照：非 wrap 同位 → Hidden+Disabled
    let mut wrap_off = build_behavior(Some(5), 0);
    wrap_off.run();
    assert!(
        wrap_off.query_by_label("Previous Page").is_some(),
        "Previous Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    assert!(
        wrap_off
            .get_by_label("Previous Page")
            .accesskit_node()
            .is_disabled(),
        "非 wrap 载体同位 Previous = Hidden+Disabled（对照锚）"
    );
}

/// F1 next 步进与端停（40 §一 F1——5 页 selected=2 点 Next → 3；再点 →
/// 4；再点 no-op（min(pages−1) 端停））。红类型 = 钮不渲染。
#[test]
fn f1_next_steps_and_stops_at_last() {
    let mut harness = build_behavior(Some(5), 2);
    harness.run();
    assert!(
        harness.query_by_label("Next Page").is_some(),
        "Next Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    harness.get_by_label("Next Page").click();
    harness.step();
    assert_eq!(harness.state().selected, 3, "点 Next → 3");
    harness.get_by_label("Next Page").click();
    harness.step();
    assert_eq!(harness.state().selected, 4, "再点 Next → 4");
    harness.get_by_label("Next Page").click();
    harness.step();
    assert_eq!(
        harness.state().selected,
        4,
        "端部再点 no-op（min(pages−1) 端停）"
    );
}

/// F2 页数 0/1 no-op（40 §一 F2——`Some(1)` 载体点两钮 → selected 恒 0
/// （官方 L528-531 防重模板死钮直译））。红类型 = 钮不渲染。
#[test]
fn f2_single_page_both_buttons_noop() {
    let mut harness = build_behavior(Some(1), 0);
    harness.run();
    assert!(
        harness.query_by_label("Previous Page").is_some(),
        "Previous Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    assert!(
        harness.query_by_label("Next Page").is_some(),
        "Next Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    harness.get_by_label("Previous Page").click();
    harness.step();
    assert_eq!(harness.state().selected, 0, "单页点 Previous no-op");
    harness.get_by_label("Next Page").click();
    harness.step();
    assert_eq!(harness.state().selected, 0, "单页点 Next no-op");
}

/// F3 Visible 档到端 Hidden 占位（40 §一 F3——9 页 selected=8：Next 钮
/// rect 仍在（占位——A3 同通道可定位）且 disabled（WidgetInfo
/// enabled=false——非 wrap 连 disabled）；无绘制采样归 I7）。红类型 =
/// 钮不渲染。
#[test]
fn f3_visible_at_end_hidden_placeholder() {
    let mut harness = build_behavior(Some(9), 8);
    harness.run();
    assert!(
        harness.query_by_label("Next Page").is_some(),
        "Next Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    let rect = harness.get_by_label("Next Page").rect();
    assert!(
        (rect.width() - 24.0).abs() <= 0.5 && (rect.height() - 24.0).abs() <= 0.5,
        "Hidden 占位尺寸 24×24（占布局空间不绘制），实测 {}×{}",
        rect.width(),
        rect.height()
    );
    assert!(
        harness
            .get_by_label("Next Page")
            .accesskit_node()
            .is_disabled(),
        "到端 Hidden 非 wrap 连 disabled（WidgetInfo enabled=false）"
    );
}

/// F4 Collapsed 档不占布局 + Visible 钮落 pips 行左侧 24px（40 §一 F4
/// ——默认载体（钮 Collapsed）容器宽（pip 首尾跨度）= 12×visible 无钮
/// 位；同参载体 previous_button_visibility(Visible) 后 Previous 钮 rect
/// 紧贴 pips 行左侧 24px）。红类型 = 钮不渲染（前半 Collapsed 面绿）。
#[test]
fn f4_collapsed_no_layout_visible_button_left_of_pips() {
    // 默认载体（钮 Collapsed）：pip 首尾跨度 = 60（12×5）无钮位
    let mut collapsed = build_thin(Some(5), 2, false);
    collapsed.run();
    let p1 = collapsed.get_by_label("Page 1").rect();
    let p5 = collapsed.get_by_label("Page 5").rect();
    assert!(
        (p5.right() - p1.left() - 60.0).abs() <= 0.5,
        "Collapsed 容器 pip 首尾跨度 60.0（12×5 无钮位），实测 {}",
        p5.right() - p1.left()
    );
    assert!(
        collapsed.query_by_label("Previous Page").is_none(),
        "Collapsed 档无钮节点（不注册不占布局）"
    );
    // 同参载体 prev Visible：Previous 钮 rect 在 pips 行左侧 24px
    let mut visible = build_behavior_full(PagerState {
        pages: Some(5),
        selected: 2,
        max_visible: 5,
        prev_vis: Some(PipsPagerButtonVisibility::Visible),
        ..Default::default()
    });
    visible.run();
    assert!(
        visible.query_by_label("Previous Page").is_some(),
        "Previous Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    let btn = visible.get_by_label("Previous Page").rect();
    let vp1 = visible.get_by_label("Page 1").rect();
    assert!(
        (btn.width() - 24.0).abs() <= 0.5,
        "Previous 钮宽 24.0（pips 行左侧 24px 位），实测 {}",
        btn.width()
    );
    assert!(
        (vp1.left() - btn.right()).abs() <= 0.5,
        "Previous 钮 rect 紧贴 pips 行左侧（右缘 == Page 1 左缘），间距 {}",
        vp1.left() - btn.right()
    );
}

/// F5 VisibleOnPointerOver 默认隐但可交互（40 §一 F5——未悬停 → 钮
/// Hidden（无绘制——I7 采样）但可交互（具值钉死 r3-M-L：5 页 selected=2
/// 点 Next 钮 rect → selected 写 3——防恒 no-op 组合假红；官方 opacity 0
/// 可点击直译）。红类型 = 钮不渲染。
#[test]
fn f5_vonpo_hidden_but_clickable() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_behavior_full(PagerState {
        pages: Some(5),
        selected: 2,
        max_visible: 5,
        prev_vis: Some(PipsPagerButtonVisibility::VisibleOnPointerOver),
        next_vis: Some(PipsPagerButtonVisibility::VisibleOnPointerOver),
        ..Default::default()
    });
    harness.run();
    assert!(
        harness.query_by_label("Previous Page").is_some()
            && harness.query_by_label("Next Page").is_some(),
        "VOnPO 钮节点未注册（钮渲染/a11y 注册行为缺失——Hidden 档占布局仍注册）"
    );
    // 未悬停 Hidden：钮 rect 中心透明（无绘制——I7 同源采样）
    assert_eq!(
        pip_pixel(&mut harness, "Next Page")[3],
        0,
        "未悬停 Next 钮 rect 中心透明（Hidden 无绘制短路）"
    );
    // 点 Next 钮 rect（节点 rect 中心）→ selected 写 3
    harness.get_by_label("Next Page").click();
    harness.step();
    assert_eq!(
        harness.state().selected,
        3,
        "Hidden 态 Next 钮可交互：点击 → selected 3（官方 opacity 0 可点击直译）"
    );
}

/// F6 VisibleOnPointerOver 悬停显 / 出隐（40 §一 F6——指针入容器 → 钮
/// rect 区域扫描出现非透明像素（绘制出现——r2-I3(a) 通道改区域扫描，钮
/// 色档归 I6 探针/R9 读图）；指针出 → 扫描复归全透明（复隐））。红类型
/// = 钮不渲染。
#[test]
fn f6_vonpo_hover_show_and_leave_hide() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_behavior_full(PagerState {
        pages: Some(5),
        selected: 2,
        max_visible: 5,
        prev_vis: Some(PipsPagerButtonVisibility::VisibleOnPointerOver),
        next_vis: Some(PipsPagerButtonVisibility::VisibleOnPointerOver),
        ..Default::default()
    });
    harness.run();
    assert!(
        harness.query_by_label("Next Page").is_some(),
        "Next Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    let next_rect = harness.get_by_label("Next Page").rect();
    // 前置：未悬停 Hidden——扫描全透明
    let img = harness.render().expect("渲染成功");
    assert_eq!(
        region_non_transparent(&img, next_rect),
        0,
        "未悬停：VOnPO Next 钮 Hidden 无绘制（区域扫描全透明）"
    );
    // 指针入容器（pip 命中区非钮位）→ 扫描出现非透明像素（显）
    let in_container = harness.get_by_label("Page 3").rect().center();
    harness.hover_at(in_container);
    harness.run();
    let img = harness.render().expect("渲染成功");
    assert!(
        region_non_transparent(&img, next_rect) > 0,
        "指针入容器：Next 钮绘制出现（区域扫描非透明像素 > 0）"
    );
    // 指针出容器 → 扫描复归全透明（复隐）
    harness.hover_at(pos2(300.0, 300.0));
    harness.run();
    let img = harness.render().expect("渲染成功");
    assert_eq!(
        region_non_transparent(&img, next_rect),
        0,
        "指针出容器：Next 钮复隐（扫描复归全透明）"
    );
}

/// F7 键盘焦点显钮（40 §一 F7——焦点在任一 pip（Tab）→ 钮 rect 区域
/// 扫描出现非透明像素——m_isFocused 通道）。红类型 = 钮不渲染。
#[test]
fn f7_keyboard_focus_shows_buttons() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_behavior_full(PagerState {
        pages: Some(5),
        selected: 2,
        max_visible: 5,
        prev_vis: Some(PipsPagerButtonVisibility::VisibleOnPointerOver),
        next_vis: Some(PipsPagerButtonVisibility::VisibleOnPointerOver),
        ..Default::default()
    });
    harness.run();
    assert!(
        harness.query_by_label("Next Page").is_some(),
        "Next Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    let next_rect = harness.get_by_label("Next Page").rect();
    harness.key_press(Key::Tab); // 焦点落首个 pip（焦点链自然序——G1 同款）
    harness.run();
    assert!(
        harness.get_by_label("Page 1").is_focused(),
        "前置：Tab 焦点落 pip（焦点链自然序）"
    );
    let img = harness.render().expect("渲染成功");
    assert!(
        region_non_transparent(&img, next_rect) > 0,
        "键盘焦点在容器：VOnPO 钮显（m_isFocused 通道——区域扫描非透明像素 > 0）"
    );
}

/// F8 空态钮 disabled（40 §一 F8——`Some(0)` + 双钮 Visible → 两钮
/// WidgetInfo enabled=false（is_generally_visible=false 连 disabled））。
/// 红类型 = 钮不渲染。
#[test]
fn f8_empty_state_buttons_disabled() {
    let mut harness = build_behavior(Some(0), 0);
    harness.run();
    for label in ["Previous Page", "Next Page"] {
        assert!(
            harness.query_by_label(label).is_some(),
            "{label} 钮节点未注册（钮渲染/a11y 注册行为缺失——空态钮仍注册连 disabled）"
        );
        assert!(
            harness.get_by_label(label).accesskit_node().is_disabled(),
            "空态 {label} WidgetInfo enabled=false（is_generally_visible=false 连 disabled）"
        );
    }
}

/// G2 移焦不换选（40 §一 G2——焦点在 "Page 2" 按 → → 焦点到 "Page 3"
/// 且 selected 不变（5 页载体 selected=0，状态双锚）。白得面注记：无焦点
/// 锁时 egui 内建空间导航对同排相邻 pip 同向白得——红绿实况以本跑为准）。
#[test]
fn g2_arrow_moves_focus_not_selection() {
    let mut harness = build_thin(Some(5), 0, false);
    harness.run();
    harness.get_by_label("Page 2").focus();
    harness.run(); // 聚焦落定（焦点锁次帧生效——segmented 家规手法）
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness.get_by_label("Page 3").is_focused(),
        "→ 移焦到右邻（Page 3 focused）"
    );
    assert_eq!(harness.state().selected, 0, "移焦不换选（selected 保持 0）");
}

/// G3 双键同收——水平档（40 §一 G3——焦点在 "Page 2" 按 ↑ → 焦点到
/// "Page 1"（↑ ≡ ←）；按 ↓ → "Page 3"。白得面注记：水平单行内建空间
/// 导航对 ↑/↓ 无候选（同排 y 区间重叠、锥形搜索排除）——不移焦面 T4
/// 预期红（键盘不移焦级）。红类型 = 键盘不移焦。
#[test]
fn g3_horizontal_dual_key_up_down() {
    let mut harness = build_thin(Some(5), 0, false);
    harness.run();
    // ↑ ≡ ←：Page 2 按 ↑ → Page 1
    harness.get_by_label("Page 2").focus();
    harness.run();
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert!(
        harness.get_by_label("Page 1").is_focused(),
        "水平档 ↑ ≡ ←：Page 2 按 ↑ → Page 1"
    );
    // ↓ ≡ →：Page 2 按 ↓ → Page 3
    harness.get_by_label("Page 2").focus();
    harness.run();
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert!(
        harness.get_by_label("Page 3").is_focused(),
        "水平档 ↓ ≡ →：Page 2 按 ↓ → Page 3"
    );
}

/// G4 到端停（40 §一 G4——焦点在 "Page 5" 按 → no-op；焦点在 "Page 1"
/// 按 ← no-op（不回绕）。白得面注记：端部无候选时内建导航亦 no-op——
/// 红绿实况以本跑为准，逐条申报）。
#[test]
fn g4_arrow_stops_at_ends() {
    let mut harness = build_thin(Some(5), 0, false);
    harness.run();
    // 末端：Page 5 按 → no-op
    harness.get_by_label("Page 5").focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness.get_by_label("Page 5").is_focused(),
        "→ 在 Page 5 端停（焦点不动不回绕）"
    );
    // 首端：Page 1 按 ← no-op
    harness.get_by_label("Page 1").focus();
    harness.run();
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert!(
        harness.get_by_label("Page 1").is_focused(),
        "← 在 Page 1 端停（焦点不动不回绕）"
    );
}

/// G5 方向键不出容器（40 §一 G5——焦点在端部 pip 按同向键 → 焦点仍在
/// 该 pip（双轴锁——不逃逸到外部控件）。载体带同排右邻外部可聚焦控件
/// （command_bar outside_probe 先例）——无锁时内建空间导航存在逃逸靶，
/// 判别力落位：红类型 = 键盘不移焦（双轴锁缺失逃逸变体）。
#[test]
fn g5_arrow_at_end_does_not_escape_container() {
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(320.0, 320.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原（同 build_thin 夹具——见文件头）
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut PagerState| {
                ui.horizontal(|ui| {
                    let mut selected = state.selected;
                    pips_pager(ui, &mut selected, state.pages);
                    state.selected = selected;
                    // 同排右邻外部可聚焦控件（逃逸靶——双轴锁缺失时内建
                    // 空间导航 ←/→ 可逃逸的目标）
                    let _ = ui.button("外部按钮");
                });
            },
            PagerState {
                pages: Some(5),
                selected: 4,
                max_visible: 5,
                ..Default::default()
            },
        );
    harness.run();
    harness.get_by_label("Page 5").focus();
    harness.run(); // 聚焦落定（焦点锁次帧生效——segmented 家规手法）
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness.get_by_label("Page 5").is_focused(),
        "端部 pip 同向键焦点不离开该 pip（双轴恒锁——不逃逸到外部控件）"
    );
}

/// G6 竖直档方向轴（40 §一 G6——竖直载体焦点在 "Page 2" 按 ↓ →
/// "Page 3"、按 → → "Page 3"（方向轴随 Orientation、双键同收对偶）。
/// 白得面注记：竖直列内建空间导航对 ↓ 同列白得、→ 无候选——→ 半边
/// 预期红。红类型 = 键盘不移焦（→ 半边）。
#[test]
fn g6_vertical_orientation_axis_dual_key() {
    let mut harness = build_pager(Some(5), 0, 5, true);
    harness.run();
    // ↓ = next：Page 2 按 ↓ → Page 3
    harness.get_by_label("Page 2").focus();
    harness.run();
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert!(
        harness.get_by_label("Page 3").is_focused(),
        "竖直档 ↓ = next：Page 2 按 ↓ → Page 3"
    );
    // → 同收 next（方向轴随 Orientation 的双键同收对偶）：Page 2 按 → → Page 3
    harness.get_by_label("Page 2").focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(
        harness.get_by_label("Page 3").is_focused(),
        "竖直档 → 同收 next：Page 2 按 → → Page 3"
    );
}

/// I7 Hidden 无绘制（40 §一 I7——F3/F5 载体钮 rect 采样 = 容器底色
/// （透明——无绘制短路）。红类型 = 钮不渲染（注册锚先行红）。
#[test]
fn i7_hidden_button_no_drawing() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    // F3 载体：Visible 档到端 Hidden（9 页 selected=8 → Next 到端）
    let mut at_end = build_behavior(Some(9), 8);
    at_end.run();
    assert!(
        at_end.query_by_label("Next Page").is_some(),
        "Next Page 导航钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    assert_eq!(
        pip_pixel(&mut at_end, "Next Page")[3],
        0,
        "到端 Hidden Next 钮 rect 中心透明（无绘制短路）"
    );
    // F5 载体：VOnPO 未悬停（5 页 selected=2，指针不入容器）
    let mut unhovered = build_behavior_full(PagerState {
        pages: Some(5),
        selected: 2,
        max_visible: 5,
        prev_vis: Some(PipsPagerButtonVisibility::VisibleOnPointerOver),
        next_vis: Some(PipsPagerButtonVisibility::VisibleOnPointerOver),
        ..Default::default()
    });
    unhovered.run();
    assert!(
        unhovered.query_by_label("Previous Page").is_some()
            && unhovered.query_by_label("Next Page").is_some(),
        "VOnPO 钮节点未注册（钮渲染/a11y 注册行为缺失）"
    );
    assert_eq!(
        pip_pixel(&mut unhovered, "Previous Page")[3],
        0,
        "未悬停 VOnPO Previous 钮 rect 中心透明（Hidden 无绘制短路）"
    );
    assert_eq!(
        pip_pixel(&mut unhovered, "Next Page")[3],
        0,
        "未悬停 VOnPO Next 钮 rect 中心透明（Hidden 无绘制短路）"
    );
}

/// J6 动画 settled 收敛（40 §一 J6——换选后足步推进至 pip rect 终位 ==
/// J1 公式目标位（±0.5 集成几何态——r3-M-Q 措辞：判据 = 几何终位非探针
/// 值），settled 判据即断言本身。红类型 = 动画不收敛：T2 settled 直落下
/// 换选首帧已在终位，滚动逐帧动画面缺失——首帧中途态断言先行红；T5 接
/// `animate_value_with_time` 后首帧中途态 + settled 收敛双锚转绿。载体
/// 9 页 selected 0→4：目标 offset 24 → Page 5 屏幕中心 54−24+8 = 38.0
/// （J5 同式，夹具 margin 8 锚）。
#[test]
fn j6_scroll_animation_settles_to_target() {
    let mut harness = build_pager(Some(9), 0, 5, false);
    harness.run(); // 建树 + 偏移 settled（offset 0）
    harness.state_mut().selected = 4;
    harness.step(); // 换选帧（滚动动画首帧——逐帧推进面）
    let first_frame = harness.get_by_label("Page 5").rect().center().x;
    assert!(
        (first_frame - 38.0).abs() > 0.5,
        "换选首帧视口未达目标位（滚动偏移是唯一动画面，10-ui §11——逐帧推进中）；\
         实测 {first_frame} == 38.0 即 settled 直落，动画过渡面缺失"
    );
    harness.run(); // 足步至 settled（kittest run 收敛语义——动画完成即停）
    let settled = harness.get_by_label("Page 5").rect().center().x;
    assert!(
        (settled - 38.0).abs() <= 0.5,
        "settled 终位 == J1 公式目标位 38.0（选中居中收敛），实测 {settled}"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40 §二 10 张齐——T3 阶段一 3 张：S1/S2/S8 + T6 阶段二 5 张：
// S3/S4/S5/S6/S7 + T7 阶段三 light 2 张：S9/S10（尾部 light 小节）；
// 命名 pp-{theme}-{构造}）。多快照 RENDER_LOCK 串行家规（wgpu 头less 设备
// 并行创建驱动级崩溃——同上锁）；基线兜底内置字体链入库 tests/snapshots
// （默认模式——快照字体纪律；基线路由经 common::snapshot_opts 唯一取数
// 点，行为断言 harness 不换装、不取数——10-mechanics §6，快照载体故独立
// 建）。取景注意（t2-r2 观察项对位 + T6/T7 同法）：全部十张均无焦点态构
// 造（无 Tab / 无 focus()——S5 按住与 S7 悬停均不产生键盘焦点），焦点环
// 不入图——R3「环完整可见」的贴边裁剪取景约束不涉本件。
// ---------------------------------------------------------------------------

/// 快照载体（S1 基座逐字——40 §二表行：水平 5 页 selected=2、钮默认
/// Collapsed；disabled 参数承载 S8 容器 `ui.disable()` 通道；theme 参数
/// 承载 S9 light 换装——T7 起参数化，家族先例 button `filled_snap` /
/// pivot `build_snap` 同款，dark 调用点显式传 `Theme::Dark` 行为零变化）。
/// 与断言夹具 build_thin 同构（bare 直绘 + 合成光标关停 + 透明底还原 +
/// margin 8 锚——见文件头），唯一差异 = 快照管线换装 `with_options(common::
/// snapshot_opts())`（基线路由唯一取数点：兜底模式比入库 tests/snapshots，
/// 系统模式装系统字体比本地 tests/snapshots-local——基线跟实际装载的
/// 字体源走，两套基线永不混比；context_setup 走 common::context_setup，
/// 兜底模式即 install_styles 同义，像素与断言夹具零差）。
fn build_snapshot(theme: Theme, disabled: bool) -> egui_kittest::Harness<'static, PagerState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规——白三角不入图）
        .with_theme(theme)
        .with_size(Vec2::new(320.0, 320.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(move |ctx| {
            common::context_setup(ctx);
            // 透明底还原（当前主题档——S 系快照透明底夹具自洽）
            ctx.style_mut_of(theme, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut PagerState| {
                if state.disabled {
                    ui.disable();
                }
                let mut selected = state.selected;
                pips_pager(ui, &mut selected, state.pages);
                state.selected = selected;
            },
            PagerState {
                pages: Some(5),
                selected: 2,
                disabled,
                ..Default::default()
            },
        )
}

/// S1 `pp-dark-h5-selected`（40 §二表逐字）：水平 5 页 selected=2、钮默认
/// Collapsed；run 1 帧直拍。覆盖面：选中径 6 / rest 径 4 / 纯 pip 列 /
/// Collapsed 无钮（径差语义读图 R1、中性色面 R7——像素面归本快照回归）。
#[test]
fn snapshot_pp_dark_h5_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(Theme::Dark, false);
    harness.run();
    harness.snapshot("pp-dark-h5-selected");
}

/// S2 `pp-dark-h5-hover`（40 §二表逐字）：S1 载体 hover "Page 4"（未
/// 选中）；单 run 直拍（瞬切纪律——色档与径变单 run 即终态，I2 同规）。
/// 覆盖面：hover 径 6 + 色变双特征（读图 R2——与选中态径同色异区分）。
#[test]
fn snapshot_pp_dark_h5_hover() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(Theme::Dark, false);
    harness.run();
    let pos = harness.get_by_label("Page 4").rect().center();
    harness.hover_at(pos);
    harness.run();
    harness.snapshot("pp-dark-h5-hover");
}

/// S8 `pp-dark-disabled`（40 §二表逐字）：水平 5 页 selected=2 容器
/// disabled；run 1 帧。覆盖面：disabled 灰化 / 钮 disabled（读图 R8/R9
/// ——单重弱化观感；α/色值锁归 I4 导出式断言，本张归观感与像素漂移面）。
#[test]
fn snapshot_pp_dark_disabled() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(Theme::Dark, true);
    harness.run();
    harness.snapshot("pp-dark-disabled");
}

/// 行为域快照载体（T6——S3~S7 全参载体：钮面参数 / 竖直换装 / max_visible
/// 溢出；theme 参数承载 S10 light 换装——T7 起参数化，dark 调用点显式传
/// `Theme::Dark` 行为零变化，同 build_snapshot）。与断言夹具
/// build_behavior_full 同构（全 builder 链 + disabled 分支 + 透明底还原 +
/// 合成光标关停 + margin 8 锚——见文件头），差异恰两项（t3-r1 §3 口径）=
/// 快照管线换装：`with_options(common::snapshot_opts().clone())` +
/// context_setup 走 common::context_setup（兜底模式与 install_styles 同义
/// ——像素与断言夹具零差）。注意 max_visible 需显式给值（Default = 0 空
/// 态——build_behavior_full 同款陷阱注记）。
fn build_snapshot_pager(
    theme: Theme,
    state: PagerState,
) -> egui_kittest::Harness<'static, PagerState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规——白三角不入图）
        .with_theme(theme)
        .with_size(Vec2::new(320.0, 320.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(move |ctx| {
            common::context_setup(ctx);
            // 透明底还原（当前主题档——S 系快照透明底夹具自洽）
            ctx.style_mut_of(theme, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut PagerState| {
                if state.disabled {
                    ui.disable();
                }
                let mut selected = state.selected;
                PipsPager::new(state.pages)
                    .max_visible_pips(state.max_visible)
                    .orientation(if state.vertical {
                        PipsPagerOrientation::Vertical
                    } else {
                        PipsPagerOrientation::Horizontal
                    })
                    .previous_button_visibility(nav_vis(state.prev_vis))
                    .next_button_visibility(nav_vis(state.next_vis))
                    .wrap_mode(state.wrap)
                    .show(ui, &mut selected);
                state.selected = selected;
            },
            state,
        )
}

/// S3 `pp-dark-h9-center`（40 §二表逐字）：水平 9 页 selected=4 + 双钮
/// Visible；足步至滚动 settled 直拍。覆盖面：溢出居中 / 两钮活性态 /
/// chevron 左右朝向（读图 R4/R5/R9——像素面归本快照回归）。
/// 足步操作化（申报）：载体起态 selected=0（首端 offset 0 settled 基态）
/// → 程序跳换 selected=4 → `run()` 足步至收敛——kittest run 收敛语义
/// （动画 request_repaint 停即退，j6 同款；t4-r1 §5：step_dt 0.25s、
/// toggle 帧返回 from 侧值，足步数由收敛判定非定数）；settled 判据
/// （40 §0 / t5-r1 移交②）= Page 5 中心 x == 视口中心 62.0——Visible
/// 钮载体视口 [32, 92)（夹具 margin 8 + prev 钮 24，J3 式绝对锚；
/// offset 24 → 32 + 48 + 6 − 24 = 62）。
#[test]
fn snapshot_pp_dark_h9_center() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot_pager(
        Theme::Dark,
        PagerState {
            pages: Some(9),
            selected: 0,
            max_visible: 5,
            prev_vis: Some(PipsPagerButtonVisibility::Visible),
            next_vis: Some(PipsPagerButtonVisibility::Visible),
            ..Default::default()
        },
    );
    harness.run(); // 建树 + 首端 settled（offset 0）
    harness.state_mut().selected = 4; // 跳换 → 滚动动画（offset 0→24）
    harness.run(); // 足步至 settled（run 收敛语义——动画完成即停）
    let center = harness.get_by_label("Page 5").rect().center().x;
    assert!(
        (center - 62.0).abs() <= 0.5,
        "settled 判据：Page 5 中心 x == 视口中心 62.0（溢出居中），实测 {center}"
    );
    harness.snapshot("pp-dark-h9-center");
}

/// S4 `pp-dark-h9-end`（40 §二表逐字）：S3 载体 selected=8；足步 settled。
/// 覆盖面：尾端 clamp / next Hidden 占位 / prev 活性（读图 R5 尾端贴边
/// ——next 到端 Hidden 占位不绘即 F3 同款载体形态）。足步操作化（申报）：
/// S3 载体同参起态 selected=4（S3 settled 态延续）→ 跳换 selected=8 →
/// `run()` 足步至收敛（动画 24→48）；settled 判据 = Page 9 右缘 == 视口
/// 右缘 92.0（offset 钳 max 12×(9−5)=48 → 32 + 96 + 12 − 48 = 92——J4 式
/// 绝对锚）。
#[test]
fn snapshot_pp_dark_h9_end() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot_pager(
        Theme::Dark,
        PagerState {
            pages: Some(9),
            selected: 4,
            max_visible: 5,
            prev_vis: Some(PipsPagerButtonVisibility::Visible),
            next_vis: Some(PipsPagerButtonVisibility::Visible),
            ..Default::default()
        },
    );
    harness.run(); // 建树 + selected=4 settled（offset 24——S3 终态同款）
    harness.state_mut().selected = 8; // 跳换 → 滚动动画（offset 24→48）
    harness.run(); // 足步至 settled
    let right = harness.get_by_label("Page 9").rect().right();
    assert!(
        (right - 92.0).abs() <= 0.5,
        "settled 判据：Page 9 右缘 == 视口右缘 92.0（尾端 clamp），实测 {right}"
    );
    harness.snapshot("pp-dark-h9-end");
}

/// S5 `pp-dark-nav-pressed`（40 §二表逐字）：水平 5 页 selected=2 + 双钮
/// Visible；按住 Next；直拍。覆盖面：按压缩放 0.875 / active 色档
/// （读图 R6/R9——字形字号 8×0.875 直绘瞬切，10-ui §5/§11）。
/// pressed 构造 = hover_at + drag_at 不释放（40 §0 / i3 家族手法），
/// 按住帧直拍（瞬切纪律）；按住不产生点击（无 release 不写 selected
/// ——转移表 T6 消费 clicked）也不产生键盘焦点（egui 无 click→focus
/// 自动链）——焦点环与 tooltip 均不入图（tooltip 另经 egui
/// should_show_tooltip 的 click-vs-move 抑制链：click 与指针移动同帧、
/// 0.1s 余量恒 suppressed）。
#[test]
fn snapshot_pp_dark_nav_pressed() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot_pager(
        Theme::Dark,
        PagerState {
            pages: Some(5),
            selected: 2,
            max_visible: 5,
            prev_vis: Some(PipsPagerButtonVisibility::Visible),
            next_vis: Some(PipsPagerButtonVisibility::Visible),
            ..Default::default()
        },
    );
    harness.run(); // 建树
    let pos = harness.get_by_label("Next Page").rect().center();
    harness.hover_at(pos);
    harness.drag_at(pos); // 按住不释放（无 drop_at——i3 同款）
    harness.run(); // 按住帧直拍（瞬切——按住即 0.875 / active 档）
    harness.snapshot("pp-dark-nav-pressed");
}

/// S6 `pp-dark-v5-visible`（40 §二表逐字）：竖直 5 页 selected=1 + 双钮
/// Visible；run 1 帧。覆盖面：竖直换装 24×12 / chevron 上下朝向（读图
/// R4 竖直半边——竖直钮载体形态首证：prev 上 / next 下、容器 24 宽 ×
/// 纵向 108（24+60+24）；命中区两轴互换 A2 断言已锁）。无溢出（5 页 =
/// 显示数 5）→ offset 恒 0 无动画面涉足，run 1 帧即终态。
#[test]
fn snapshot_pp_dark_v5_visible() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot_pager(
        Theme::Dark,
        PagerState {
            pages: Some(5),
            selected: 1,
            max_visible: 5,
            vertical: true,
            prev_vis: Some(PipsPagerButtonVisibility::Visible),
            next_vis: Some(PipsPagerButtonVisibility::Visible),
            ..Default::default()
        },
    );
    harness.run(); // run 1 帧（瞬切纪律——无溢出无动画面）
    harness.snapshot("pp-dark-v5-visible");
}

/// S7 `pp-dark-h-vonpo-hover`（40 §二表逐字）：水平 5 页 selected=2 + 双钮
/// VisibleOnPointerOver；指针悬停容器内（非钮上）；直拍。覆盖面：VOnPO
/// 显钮 / 钮 rest 色（读图 R9 rest 档半边——两钮 enabled 活性位）。悬停
/// 构造 = Page 3 rect 中心（F6 同款——pip 命中区非钮位）；显钮瞬切
/// （10-ui §6 指针在容器判定式）直拍。
#[test]
fn snapshot_pp_dark_h_vonpo_hover() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot_pager(
        Theme::Dark,
        PagerState {
            pages: Some(5),
            selected: 2,
            max_visible: 5,
            prev_vis: Some(PipsPagerButtonVisibility::VisibleOnPointerOver),
            next_vis: Some(PipsPagerButtonVisibility::VisibleOnPointerOver),
            ..Default::default()
        },
    );
    harness.run(); // 建树（未悬停——钮 Hidden 无绘制）
    let pos = harness.get_by_label("Page 3").rect().center();
    harness.hover_at(pos); // 指针入容器（非钮位）
    harness.run(); // 显钮帧直拍（瞬切）
    harness.snapshot("pp-dark-h-vonpo-hover");
}

// ---------------------------------------------------------------------------
// T7 light 快照 2 张（S9/S10——40 §二表 S9/S10 行逐字）+ I5 light 两档断
// 言（40 §一 I5——40 §五分工表 T7 行 1 条）。light 换装 = 夹具 theme 参
// 数（家族先例 button `filled_snap` / pivot `build_snap` 同款——dark 调
// 用点显式传 `Theme::Dark` 行为零变化）；I5 断言走行为夹具（build_thin_
// light——「行为断言 harness 不换装、不取数」家规与 I1-I4 通道同构面；
// 本节函数放文件尾：中段零插入守 T4 断言节红锚位）。
// ---------------------------------------------------------------------------

/// light 行为夹具（I5 载体——与 build_thin 逐行同构仅 theme 换装：
/// `Theme::Light` + `style_mut_of(Theme::Light, …)` 透明底还原；行为断言
/// harness 不换装、不取数——setup 即 install_styles，无 with_options）。
fn build_thin_light(
    pages: Option<usize>,
    selected: usize,
    disabled: bool,
) -> egui_kittest::Harness<'static, PagerState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规——白三角盖 hover 采样圆心）
        .with_theme(Theme::Light)
        .with_size(Vec2::new(320.0, 320.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原：CentralPanel 外壳 fill 清零（渲染底回落
            // LoadOp::Clear(TRANSPARENT)——40 §0 透明底前提，light 档同法）
            ctx.style_mut_of(Theme::Light, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut PagerState| {
                // 容器 disabled 走框架通道（`ui.disable()` → painter
                // multiply_opacity(disabled_alpha) 单重弱化——PG-disabled）
                if state.disabled {
                    ui.disable();
                }
                let mut selected = state.selected;
                pips_pager(ui, &mut selected, state.pages);
                state.selected = selected;
            },
            PagerState {
                pages,
                selected,
                disabled,
                ..Default::default()
            },
        )
}

/// I5 light 两档（40 §一 I5 行逐字——「light harness 复跑」）：rest =
/// #8D8D8D（`pips_pager_fg` light 槽——选中同色锚，I1 light 对位：选中
/// 与未选中同值）/ hover = #616161（`pips_pager_fg_active` light 槽——
/// I2 light 对位）。值前置来源 = 40 §一 I5 行 == 10-ui §2 三槽表 light
/// 列 == src/palette.rs LIGHT（B2 六值模块内已锁常量面，本条锁像素采样
/// 面）。通道同 I1/I2（pip 圆心采样 + hover 瞬切直拍——单 run 即终态），
/// 仅 theme 换装。
#[test]
fn i5_light_pip_rest_hover_colors() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_thin_light(Some(5), 2, false);
    harness.run();
    assert_eq!(
        pip_pixel(&mut harness, "Page 3"),
        [0x8D, 0x8D, 0x8D, 255],
        "light 选中 pip 圆心 = pips_pager_fg #8D8D8D（选中同色——I1 light 对位）"
    );
    assert_eq!(
        pip_pixel(&mut harness, "Page 1"),
        [0x8D, 0x8D, 0x8D, 255],
        "light 未选中 rest 同值 #8D8D8D"
    );
    let pos = harness.get_by_label("Page 4").rect().center();
    harness.hover_at(pos);
    harness.run();
    assert_eq!(
        pip_pixel(&mut harness, "Page 4"),
        [0x61, 0x61, 0x61, 255],
        "light hover 未选中 pip → pips_pager_fg_active #616161"
    );
}

/// S9 `pp-light-h5-selected`（40 §二表逐字）：S1 构造 light harness——
/// 水平 5 页 selected=2、钮默认 Collapsed；run 1 帧直拍。覆盖面：light
/// 三槽值 / 径差（读图 R1 选中径差可辨与 R7 色面恒中性的 light 半边——
/// 像素面归本快照回归）。
#[test]
fn snapshot_pp_light_h5_selected() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(Theme::Light, false);
    harness.run();
    harness.snapshot("pp-light-h5-selected");
}

/// S10 `pp-light-h9-center`（40 §二表逐字）：S3 构造 light harness——
/// 水平 9 页 selected=4 + 双钮 Visible；足步 settled 直拍。覆盖面：light
/// 溢出居中（读图 R5 light 半边）。足步操作化照 S3 两阶段先例（t6-r1 §1
/// 申报①——直构造起态经 egui animation_manager None 臂首调即吸终值、足
/// 步空转；基态 run → 跳换 → run 足步是动画真实发生且终态与表行同形的唯
/// 一落法）。settled 判据 = Page 5 中心 x == 视口中心 62.0——几何与主题
/// 无关（Visible 载体视口 [32, 92)：夹具 margin 8 + prev 钮 24；offset 24
/// → 32 + 12×4 + 6 − 24 = 62，t6-r1 申报②独立复算同式）。
#[test]
fn snapshot_pp_light_h9_center() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot_pager(
        Theme::Light,
        PagerState {
            pages: Some(9),
            selected: 0,
            max_visible: 5,
            prev_vis: Some(PipsPagerButtonVisibility::Visible),
            next_vis: Some(PipsPagerButtonVisibility::Visible),
            ..Default::default()
        },
    );
    harness.run(); // 建树 + 首端 settled（offset 0）
    harness.state_mut().selected = 4; // 跳换 → 滚动动画（offset 0→24）
    harness.run(); // 足步至 settled（run 收敛语义——动画完成即停）
    let center = harness.get_by_label("Page 5").rect().center().x;
    assert!(
        (center - 62.0).abs() <= 0.5,
        "settled 判据：Page 5 中心 x == 视口中心 62.0（light 溢出居中——几何与 dark 同构），实测 {center}"
    );
    harness.snapshot("pp-light-h9-center");
}
