//! CommandBar / CommandBarView 断言与快照（迭代㉚——规格权威
//! .temp/changes/2026-11-20-commandbar/10-command-bar.md +
//! 20-command-bar-view.md，值前置照两分文档测试面逐字转写）。
//!
//! 确定性来源与 split_button.rs 相同（内置字体 / allow_missing_glyphs /
//! with_context_setup / 快照段 RENDER_LOCK 串行——随快照落地）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui_kittest::kittest::Queryable;

/// 快照串行锁（split_button.rs 先例——渲染管线并发不保稳定）
static RENDER_LOCK: Mutex<()> = Mutex::new(());

// ---------------------------------------------------------------------------
// 常量断言（层 1——值前置，10-command-bar 测试面「断言·常量」组）
// ---------------------------------------------------------------------------

/// icon::MORE 码位逐字（T1——官方 MoreButton 字形 E712，res §839
/// `Glyph="&#xE712;"`；Segoe Fluent Icons 字形表 More 条目锚）
#[test]
fn more_glyph_constant() {
    assert_eq!(
        egui_fluent2::icons::icon::MORE,
        '\u{E712}',
        "MORE = 官方 MoreButton 三点省略号字形 E712（res §839）"
    );
}

/// 组成件四常量逐字（T2 值前置——abb-res 正源直译：AppBarButtonLabelFontSize
/// 12（abb-res §105）/ 图标槽 16×16（CB-10） / InnerBorderMargin 2,6,2,6 +
/// InnerBorderCompactMargin 2,6,2,22（abb-res §119-120；XAML 序 left,top,right,
/// bottom）
#[test]
fn command_button_constants_match_spec() {
    assert_eq!(
        egui_fluent2::LABEL_FONT_SIZE,
        12.0,
        "LABEL_FONT_SIZE = 官方 AppBarButtonLabelFontSize 12（abb-res §105）"
    );
    assert_eq!(
        egui_fluent2::ICON_SIZE,
        16.0,
        "ICON_SIZE = 图标槽 16×16（CB-10——库内图标体系统一；Learn primary 20 无正源锚留档坑注）"
    );
    let m = egui_fluent2::INNER_BORDER_MARGIN;
    assert_eq!(
        (m.left as f32, m.top as f32, m.right as f32, m.bottom as f32),
        (2.0, 6.0, 2.0, 6.0),
        "INNER_BORDER_MARGIN = 官方 AppBarButtonInnerBorderMargin 2,6,2,6（abb-res §120）"
    );
    let cm = egui_fluent2::INNER_BORDER_COMPACT_MARGIN;
    assert_eq!(
        (
            cm.left as f32,
            cm.top as f32,
            cm.right as f32,
            cm.bottom as f32
        ),
        (2.0, 6.0, 2.0, 22.0),
        "INNER_BORDER_COMPACT_MARGIN = 官方 AppBarButtonInnerBorderCompactMargin 2,6,2,22（abb-res §121）"
    );
}

// ---------------------------------------------------------------------------
// 组成件独立件（T2——10-command-bar 测试面「断言·组成件」行的独立件子集；
// 独立使用默认 = Bottom 档常显，CB-3）
// ---------------------------------------------------------------------------

/// 独立件 harness：一枚 command_button + 点击旗标
#[derive(Default)]
struct CbState {
    clicked: bool,
}

fn standalone_harness(
    disabled: bool,
    theme: egui::Theme,
) -> egui_kittest::Harness<'static, CbState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(theme) // 主题手段（tests/check_box.rs 家规）
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut CbState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let r = egui_fluent2::command_button(
                        ui,
                        egui_fluent2::CommandButton::new(egui_fluent2::icons::icon::ADD, "新增")
                            .disabled(disabled),
                    );
                    if r.clicked() {
                        state.clicked = true;
                    }
                });
            },
            CbState::default(),
        )
}

/// 独立件 rect 宽 == 68（abb-res 默认 Setter Width=68——状态无关直译
/// r3-M19：Bottom/Collapsed 两档闭合展开皆 68，无 Compact Width 覆写）
#[test]
fn command_button_standalone_rect_width_68() {
    let mut h = standalone_harness(false, egui::Theme::Dark);
    h.run();
    h.run();
    let rect = h.get_by_label("新增").rect();
    assert_eq!(
        rect.width(),
        68.0,
        "独立件 rect 宽 = abb-res 默认 Setter Width 68（状态无关——r3-M19）"
    );
}

/// disabled 项点击恒 false（abb26 Disabled 档直译——disabled 非交互）
#[test]
fn command_button_disabled_click_is_false() {
    let mut h = standalone_harness(true, egui::Theme::Dark);
    h.run();
    h.get_by_label("新增").click();
    h.run();
    h.run();
    assert!(
        !h.state().clicked,
        "disabled 项点击恒 false（abb26 Disabled 档——非交互）"
    );
}

// ---------------------------------------------------------------------------
// bar 本体（T3——10-command-bar 测试面全量：常量 / MoreButton 链 / 点击语义 /
// light dismiss / 三档 / LabelPosition / 动态溢出 / 动作通道 / content /
// a11y·tooltip）
// ---------------------------------------------------------------------------

use egui::{Ui, vec2};
use egui_fluent2::icons::icon;
use egui_fluent2::{
    ClosedDisplayMode, CommandBarUi, CommandButton, CommandButtonId, LabelPosition, command_bar,
};

/// 主命令项（Sep = 主区分隔符）
#[derive(Clone, Copy, PartialEq)]
enum Pri {
    Btn(&'static str),
    BtnDis(&'static str),
    Sep,
}
/// 溢出显式项（Sep = secondary_separator——r2-M12 入面）
#[derive(Clone, Copy, PartialEq)]
enum Sec {
    Btn(&'static str),
    BtnDis(&'static str),
    Sep,
}

#[derive(Clone)]
struct BarCfg {
    pos: LabelPosition,
    cdm: ClosedDisplayMode,
    primary: Vec<Pri>,
    secondary: Vec<Sec>,
    /// content 槽演示块 (宽, 高)；None = 不占槽
    content: Option<(f32, f32)>,
    /// bar 容器宽（0 = 默认全宽 608；窄容器驱动动态溢出）
    bar_width: f32,
    /// 快照主题（默认 Dark——行为断言不随主题变，快照矩阵用）
    theme: egui::Theme,
}

impl Default for BarCfg {
    fn default() -> Self {
        Self {
            pos: LabelPosition::Bottom,
            cdm: ClosedDisplayMode::Compact,
            primary: Vec::new(),
            secondary: Vec::new(),
            content: None,
            bar_width: 0.0,
            theme: egui::Theme::Dark,
        }
    }
}

struct BarState {
    open: bool,
    /// 每帧采样 bar 本体 rect（CommandBarResponse::inner().rect()）
    bar_rect: egui::Rect,
    /// 本帧收集序登记（id, label）
    ids: Vec<(CommandButtonId, &'static str)>,
    /// 本帧逐项动作信号（点击项 label 序列）
    clicked: Vec<&'static str>,
}

impl Default for BarState {
    fn default() -> Self {
        Self {
            open: false,
            bar_rect: egui::Rect::ZERO,
            ids: Vec::new(),
            clicked: Vec::new(),
        }
    }
}

/// bar 通用 harness：config 驱动一套 command_bar 装配 + 点外探针钮
/// （light dismiss 断言目标）+ content 探针节点（"content_probe"）。
fn bar_harness(cfg: BarCfg) -> egui_kittest::Harness<'static, BarState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(640.0, 480.0))
        .with_theme(cfg.theme) // 主题手段（tests/check_box.rs 家规）
        // 主区分隔符 Role::Splitter 无名是设计态（官方 AppBarSeparator 无
        // 自动化名）——可访问性名检查豁免（slider 先例同款）
        .with_accessibility_check(false)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut BarState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let run = |ui: &mut Ui, state: &mut BarState| {
                        state.ids.clear(); // 本帧收集序重记（id 跨帧重发）
                        let resp = command_bar(
                            ui,
                            &mut state.open,
                            cfg.pos,
                            cfg.cdm,
                            |bar: &mut CommandBarUi<'_>| {
                                for item in &cfg.primary {
                                    match item {
                                        Pri::Btn(l) => {
                                            let id = bar.button(CommandButton::new(icon::ADD, *l));
                                            state.ids.push((id, *l));
                                        }
                                        Pri::BtnDis(l) => {
                                            let id = bar.button(
                                                CommandButton::new(icon::ADD, *l).disabled(true),
                                            );
                                            state.ids.push((id, *l));
                                        }
                                        Pri::Sep => bar.separator(),
                                    }
                                }
                                for item in &cfg.secondary {
                                    match item {
                                        Sec::Btn(l) => {
                                            let id =
                                                bar.secondary(CommandButton::new(icon::DELETE, *l));
                                            state.ids.push((id, *l));
                                        }
                                        Sec::BtnDis(l) => {
                                            let id = bar.secondary(
                                                CommandButton::new(icon::DELETE, *l).disabled(true),
                                            );
                                            state.ids.push((id, *l));
                                        }
                                        Sec::Sep => bar.secondary_separator(),
                                    }
                                }
                                if let Some((w, h)) = cfg.content {
                                    bar.content(move |ui: &mut Ui| {
                                        let (rect, r) = ui
                                            .allocate_exact_size(vec2(w, h), egui::Sense::hover());
                                        r.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::Role::Button,
                                                true,
                                                "content_probe",
                                            )
                                        });
                                        // 演示块可见化（快照 content 生长态载体）
                                        if ui.is_rect_visible(rect) {
                                            ui.painter().rect_filled(
                                                rect,
                                                4,
                                                egui::Color32::from_rgb(0x76, 0xB9, 0xED),
                                            );
                                            ui.painter().text(
                                                rect.center(),
                                                egui::Align2::CENTER_CENTER,
                                                "内容区",
                                                egui::FontId::proportional(12.0),
                                                egui::Color32::from_rgb(0x1B, 0x1B, 0x1B),
                                            );
                                        }
                                    });
                                }
                            },
                        );
                        state.bar_rect = resp.inner().rect;
                        // 逐项动作信号**闩存**（split_button SbState 先例——
                        // clicked 只在点击当帧为真，测试在 run();run() 后断言，
                        // 每帧重建会读空；union 语义 = 历史帧任一次点击均记账）
                        for (id, label) in &state.ids {
                            if resp.clicked(*id) && !state.clicked.contains(label) {
                                state.clicked.push(label);
                            }
                        }
                    };
                    if cfg.bar_width > 0.0 {
                        ui.allocate_ui_with_layout(
                            vec2(cfg.bar_width, 240.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| run(ui, state),
                        );
                    } else {
                        run(ui, state);
                    }
                    // 点外探针（light dismiss「点 bar 外」断言目标）
                    let _ = ui.button("outside_probe");
                });
            },
            BarState::default(),
        )
}

/// Right 档自然宽探针：state = 标签 galley 宽（Small 12 同源实量——与库内
/// 标签 galley 同字体同字号，供 52+宽 公式核对）
fn right_width_probe_harness(label: &'static str) -> egui_kittest::Harness<'static, f32> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(640.0, 240.0))
        .with_context_setup(egui_fluent2::install_styles)
        .build_ui_state(
            move |ui, state: &mut f32| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let gal = ui.painter().layout_no_wrap(
                        label.to_owned(),
                        egui::FontId::proportional(12.0),
                        egui::Color32::WHITE,
                    );
                    *state = gal.size().x;
                    let mut open = false;
                    let _ = command_bar(
                        ui,
                        &mut open,
                        LabelPosition::Right,
                        ClosedDisplayMode::Compact,
                        |bar: &mut CommandBarUi<'_>| {
                            bar.button(CommandButton::new(icon::ADD, label));
                        },
                    );
                });
            },
            0.0,
        )
}

/// bar 常量逐字（10-command-bar 测试面「断言·常量」行 bar 组——COMPACT 48 /
/// EXPANDED_MIN 64 / MoreButton 字形 20 / 列最小宽 6 / 分隔符宽 1）
#[test]
fn bar_constants_match_spec() {
    assert_eq!(
        egui_fluent2::COMPACT_HEIGHT,
        48.0,
        "COMPACT_HEIGHT = 官方 AppBarThemeCompactHeight 48（res §72）"
    );
    assert_eq!(
        egui_fluent2::EXPANDED_MIN_HEIGHT,
        64.0,
        "EXPANDED_MIN_HEIGHT = 官方 AppBarThemeMinHeight 64（res §71；v2 链正源——老链 40/56 不取）"
    );
    assert_eq!(
        egui_fluent2::MORE_BUTTON_GLYPH_SIZE,
        20.0,
        "MORE_BUTTON_GLYPH_SIZE = 官方 MoreButton FontSize 20（res §839）"
    );
    assert_eq!(
        egui_fluent2::MORE_BUTTON_COLUMN_MIN_WIDTH,
        6.0,
        "MORE_BUTTON_COLUMN_MIN_WIDTH = 官方 AppBarMoreButtonColumnMinWidth 6（res §74）"
    );
    assert_eq!(
        egui_fluent2::SEPARATOR_WIDTH,
        1.0,
        "SEPARATOR_WIDTH = 官方 AppBarSeparator SeparatorRectangle Width 1（sep-res §49）"
    );
}

/// bar 驱动组成件宽 68 双态（Compact 闭合 / 展开同宽——r3-M19 默认 Setter
/// 状态无关直译）+ 闭合 48 / 展开 64
#[test]
fn bar_drives_button_width_68_closed_and_open() {
    let cfg = BarCfg {
        primary: vec![Pri::Btn("编辑"), Pri::Btn("保存")],
        ..BarCfg::default()
    };
    // 闭合：按钮 68 宽、bar 48 高
    let mut h = bar_harness(cfg.clone());
    h.run();
    h.run();
    let bar_rect = h.state().bar_rect;
    assert_eq!(bar_rect.height(), 48.0, "闭合态 bar rect 高恒 48");
    assert_eq!(
        h.get_by_label("编辑").rect().width(),
        68.0,
        "Compact 闭合态钮 rect 宽 68（默认 Setter——状态无关 r3-M19）"
    );
    // 展开（open 注入）：钮仍 68、bar 64（标签行出现）
    let mut h = bar_harness(cfg);
    h.state_mut().open = true;
    h.run();
    h.run();
    let bar_rect = h.state().bar_rect;
    assert_eq!(bar_rect.height(), 64.0, "展开态 bar rect 高 = 下限 64");
    assert_eq!(
        h.get_by_label("编辑").rect().width(),
        68.0,
        "展开态钮 rect 宽 68（Bottom 档官方 Width 恒定）"
    );
}

/// Right 档经 bar 驱动：钮宽 = 52 + 标签宽（横排自然宽——官方 LabelOnRight
/// 无 Width 覆写直译；52 = icon 左 14 + icon 16 + 隙 8 + 标签右 12 + 内边右 2）
#[test]
fn bar_right_mode_natural_width() {
    let probe = right_width_probe_harness("长标签命令");
    let mut probe = probe;
    probe.run();
    let label_w = *probe.state();

    let cfg = BarCfg {
        pos: LabelPosition::Right,
        primary: vec![Pri::Btn("长标签命令")],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.run();
    let w = h.get_by_label("长标签命令").rect().width();
    assert!(
        (w - (52.0 + label_w)).abs() <= 0.5,
        "Right 档钮宽 = 52 + 标签宽（横排；标签 rect 在 icon rect 右侧的布局
         证据——实测 {}，标签宽 {}）",
        w,
        label_w
    );
    // 闭合态标签照显（官方卖点「labels on the right are visible even when
    // command bar is closed」——布局证据：闭合即自然宽非 68 定宽）
    assert!(
        w > 68.0,
        "Right 档闭合自然宽 > 68 定宽（标签参与横排——闭合展开同态）"
    );
}

/// MoreButton 可见性四条件链（CB.cpp §2312-2379 直译）：
/// ① 负例 / ② secondary 非空 / ③ Bottom 标签主命令 / ④ Right 档不触发 /
/// ⑤ content 超高 / ⑥ 窄容器动态收进
#[test]
fn more_button_visibility_chain() {
    // ① Compact + 无 secondary + 无标签主命令（Collapsed 档）+ 无 content →
    //    MoreButton 无节点（负例）
    // 注：Bottom 档带标签主命令触发条件④——负例须用 Collapsed 档去标签
    let cfg_neg = BarCfg {
        pos: LabelPosition::Collapsed,
        primary: vec![Pri::Btn("甲")],
        ..BarCfg::default()
    };
    let h = bar_harness(cfg_neg);
    let mut h = h;
    h.run();
    assert!(
        h.query_by_label("More").is_none(),
        "① 无 secondary/非 Compact/超高 content/Bottom 标签四者皆无 → MoreButton 隐藏"
    );

    // ② Compact + secondary 非空 → MoreButton 有节点
    let cfg = BarCfg {
        primary: vec![Pri::Btn("甲")],
        secondary: vec![Sec::Btn("删")],
        ..BarCfg::default()
    };
    let h = bar_harness(cfg);
    let mut h = h;
    h.run();
    assert!(
        h.query_by_label("More").is_some(),
        "② secondary 非空 → MoreButton 显示（条件①）"
    );

    // ③ Compact + Bottom 档带标签主命令（无 secondary）→ 有节点
    let cfg = BarCfg {
        primary: vec![Pri::Btn("编辑")],
        ..BarCfg::default()
    };
    let h = bar_harness(cfg);
    let mut h = h;
    h.run();
    assert!(
        h.query_by_label("More").is_some(),
        "③ Bottom 档带标签主命令 → MoreButton 显示（条件④——闭合标签被藏须给展开入口）"
    );

    // ④ Compact + Right 档带标签命令（无 secondary）→ 无节点（条件④只查 Bottom）
    let cfg = BarCfg {
        pos: LabelPosition::Right,
        primary: vec![Pri::Btn("编辑")],
        ..BarCfg::default()
    };
    let h = bar_harness(cfg);
    let mut h = h;
    h.run();
    assert!(
        h.query_by_label("More").is_none(),
        "④ Right 档标签恒显不触发条件④（CB-4 闭合语义自洽）"
    );

    // ⑤ content 自然高 > 48 → 有节点（条件③——闭合被裁须给展开入口）
    let cfg = BarCfg {
        content: Some((200.0, 56.0)),
        ..BarCfg::default()
    };
    let h = bar_harness(cfg);
    let mut h = h;
    h.run();
    assert!(
        h.query_by_label("More").is_some(),
        "⑤ content 自然高 56 > 48 → MoreButton 显示（条件③）"
    );

    // ⑥ 窄容器动态收进（无显式 secondary）→ 有节点（条件①——收进项入集合）
    let cfg = BarCfg {
        pos: LabelPosition::Collapsed,
        primary: vec![
            Pri::Btn("甲"),
            Pri::Btn("乙"),
            Pri::Btn("丙"),
            Pri::Btn("丁"),
        ],
        bar_width: 200.0,
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.run();
    assert!(
        h.query_by_label("More").is_some(),
        "⑥ 窄容器动态收进 → MoreButton 显示（条件①——溢出集合非空）"
    );
}

/// 点击语义（CB-2）：MoreButton 点击 = IsOpen 翻转显标签（48→64）；
/// 溢出弹层仅溢出项集合非空时开
#[test]
fn more_button_click_toggles_open_and_opens_overflow() {
    // 有溢出项：点击 → bar 展开（64）+ 溢出菜单开（secondary 项节点在）
    let cfg = BarCfg {
        primary: vec![Pri::Btn("编辑")],
        secondary: vec![Sec::Btn("删")],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    assert_eq!(
        h.state().bar_rect.height(),
        64.0,
        "MoreButton 点击 → IsOpen 翻转显标签（48→64）"
    );
    assert!(
        h.query_by_label("删").is_some(),
        "溢出项集合非空 → 溢出弹层开（Learn「opens the overflow menu if there
         are secondary commands」直译）"
    );
    assert!(h.state().open, "open 写回 true（消费方持态）");

    // 无溢出项（仅条件④ 触发）：点击 → 只展开标签、无弹层
    let cfg = BarCfg {
        primary: vec![Pri::Btn("编辑")],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    assert_eq!(
        h.state().bar_rect.height(),
        64.0,
        "无溢出项：点击仍展开显标签"
    );
    assert!(
        h.query_by_label("删").is_none(),
        "无溢出项：点击后无溢出弹层（「only … if there are secondary commands」——
         空弹层不开的节点面证据；空弹层背景无 a11y 节点，视觉归快照/读图核对）"
    );
}

/// light dismiss 三通道 + Escape 逐层（CB-15——r3-I6）五断言
#[test]
fn light_dismiss_channels() {
    // ① bar 展开态点 bar rect 外 → open 写回 false + 次帧 bar 闭合
    let cfg = BarCfg {
        primary: vec![Pri::Btn("编辑")],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg.clone());
    h.state_mut().open = true;
    h.run();
    h.run();
    assert_eq!(h.state().bar_rect.height(), 64.0, "前置：展开态");
    h.get_by_label("outside_probe").click();
    h.run();
    h.run();
    assert!(
        !h.state().open,
        "① 点 bar 外 → open 写回 false（light dismiss 直译）"
    );
    assert_eq!(
        h.state().bar_rect.height(),
        48.0,
        "① 次帧 bar 闭合（标签行消失）"
    );

    // ② 溢出菜单开态点溢出项 → 菜单+bar 两层齐关 + 动作信号在。
    // 开启路径：从闭合态点 More（IsOpen 翻转开 + 溢出项非空同帧开弹层——
    // 预置 open=true 再点 More 会翻转关闭，与本案语义相悖）
    let cfg = BarCfg {
        primary: vec![Pri::Btn("编辑")],
        secondary: vec![Sec::Btn("删")],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg.clone());
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    assert!(h.query_by_label("删").is_some(), "前置：菜单开");
    h.get_by_label("删").click();
    h.run();
    h.run();
    assert!(
        !h.state().open,
        "② 选溢出项 → bar 收（sticky 原文反译——非 sticky 档选溢出项必关）"
    );
    assert!(
        h.query_by_label("删").is_none(),
        "② 菜单层关闭（CloseOnClick 自关）"
    );
    assert_eq!(h.state().bar_rect.height(), 48.0, "② bar 层闭合");
    assert!(
        h.state().clicked.contains(&"删"),
        "② 动作信号同帧可达（clicked(id)==true）"
    );

    // ③ 主区命令点击不关：clicked 信号在 + open 仍 true
    let mut h = bar_harness(cfg.clone());
    h.state_mut().open = true;
    h.run();
    h.run();
    h.get_by_label("编辑").click();
    h.run();
    h.run();
    assert!(
        h.state().clicked.contains(&"编辑"),
        "③ 主区命令点击 → clicked(id)==true"
    );
    assert!(
        h.state().bar_rect.height() == 64.0 && h.state().open,
        "③ 主区点击不关 bar（sticky 原文反证——关闭途径仅 MoreButton 与选溢出项）"
    );

    // ④ 溢出菜单开态按 Escape → 只关菜单、bar 保持展开（开启路径同②——
    // 从闭合态点 More）
    let mut h = bar_harness(cfg.clone());
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    assert!(h.query_by_label("删").is_some(), "前置：菜单开");
    h.key_press(egui::Key::Escape);
    h.run();
    h.run();
    assert!(h.query_by_label("删").is_none(), "④ Escape → 菜单层关闭");
    assert!(
        h.state().bar_rect.height() == 64.0 && h.state().open,
        "④ bar 保持展开（逐层裁定——菜单开期 Escape 不连带关 bar）"
    );

    // ⑤ 菜单关 + bar 展开态按 Escape → open 写回 false + 次帧 bar 闭合
    let mut h = bar_harness(cfg);
    h.state_mut().open = true;
    h.run();
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    h.run();
    assert!(
        !h.state().open && h.state().bar_rect.height() == 48.0,
        "⑤ 菜单关 + 展开：Escape 收 bar（逐层第二段）"
    );
}

/// 溢出菜单内部态清档（阶段评审 r1 M-1 随修——消费方经三关闭通道之外的
/// 外部写入置 open=false 时，溢出菜单不得在闭合 bar 上残留自开；复开亦
/// 不得无点击自开——内部态随闭合清档）
#[test]
fn external_close_clears_overflow_state() {
    let cfg = BarCfg {
        primary: vec![Pri::Btn("编辑")],
        secondary: vec![Sec::Btn("删")],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    assert!(h.query_by_label("删").is_some(), "前置：溢出菜单开");
    // 消费方外部置 open=false（非 MoreButton/点外/选溢出项三通道的外部关闭）
    h.state_mut().open = false;
    h.run();
    h.run();
    assert!(
        h.query_by_label("删").is_none(),
        "外部关闭后闭合 bar 上溢出菜单不残留（内部态随闭合清档——r1 M-1）"
    );
    assert!(
        !h.state().open,
        "open 保持外部写入的 false（不被内部态顶回）"
    );
    // 复开：菜单不残留自开（点击 More 前弹层不得出现）
    h.state_mut().open = true;
    h.run();
    h.run();
    assert!(
        h.query_by_label("删").is_none(),
        "复开展开态菜单不自开（内部态已清——MoreButton 点击前无弹层）"
    );
}

/// ClosedDisplayMode 三档（CB-5）
#[test]
fn closed_display_mode_hidden() {
    // Hidden 闭合：整条零绘制零命中 + 布局槽保留 48
    let cfg = BarCfg {
        cdm: ClosedDisplayMode::Hidden,
        primary: vec![Pri::Btn("编辑")],
        secondary: vec![Sec::Btn("删")],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg.clone());
    h.run();
    h.run();
    assert_eq!(
        h.state().bar_rect.height(),
        48.0,
        "Hidden 闭合：布局槽保留 48（官方 clip 不改测量直译——r1-M4 占位裁定）"
    );
    assert!(
        h.query_by_label("编辑").is_none() && h.query_by_label("More").is_none(),
        "Hidden 闭合：整条无交互命中节点（零绘制零命中——含 MoreButton）"
    );
    // Hidden + open=true 注入 → 整条可见可交互（官方 IsOpen 编程翻转）
    let mut h = bar_harness(cfg);
    h.state_mut().open = true;
    h.run();
    h.run();
    assert!(
        h.query_by_label("编辑").is_some() && h.query_by_label("More").is_some(),
        "Hidden+open=true：整条可见可交互（重开=消费方置 open）"
    );
}

#[test]
fn closed_display_mode_minimal() {
    // Minimal 闭合：content/主命令无命中节点 + 整条 rect 任意点点击 → 展开
    let cfg = BarCfg {
        cdm: ClosedDisplayMode::Minimal,
        primary: vec![Pri::Btn("编辑")],
        content: Some((120.0, 24.0)),
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg.clone());
    h.run();
    h.run();
    assert_eq!(
        h.state().bar_rect.height(),
        48.0,
        "Minimal 闭合条高 48（AppBarThemeMinimalHeight 取值与 Compact 同高——坑注）"
    );
    assert!(
        h.query_by_label("编辑").is_none() && h.query_by_label("content_probe").is_none(),
        "Minimal 闭合：content/主命令不渲染不命中（官方 MinimalClosed Opacity 0 +
         IsHitTestVisible=False 直译）"
    );
    // 整条 rect 任意点（取左缘内 8px——非 MoreButton 位）点击 → 展开
    let bar_rect = h.state().bar_rect;
    let tap = egui::pos2(bar_rect.left() + 8.0, bar_rect.center().y);
    h.drag_at(tap);
    h.drop_at(tap);
    h.run();
    h.run();
    assert!(
        h.query_by_label("编辑").is_some(),
        "Minimal 闭合：整条可点开（Learn「The user can press anywhere on the bar
         to open it」直译——r1-M5）"
    );
    // Minimal 展开：content/主命令恢复命中
    assert!(
        h.query_by_label("content_probe").is_some(),
        "Minimal 展开：content 恢复在场"
    );
}

/// LabelPosition 三档 × 开合（CB-4——经 bar 驱动，r2-M17）
#[test]
fn label_position_three_modes() {
    // Bottom：闭合 48（标签藏——bar 无标签行）/ 展开 64（标签行出现）。
    // 标签用 ASCII（内置字体有真字形、宽度确定——CJK 在测试内为替换形，
    // 宽度窄至使 Right 档自然宽 ≤ 68 误判，故本测试全用「Edit」）
    let cfg = |pos| BarCfg {
        pos,
        primary: vec![Pri::Btn("Edit")],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg(LabelPosition::Bottom));
    h.run();
    assert_eq!(
        h.state().bar_rect.height(),
        48.0,
        "Bottom 闭合：标签藏（Compact——IsCompact 覆写直译）"
    );
    let mut h = bar_harness(cfg(LabelPosition::Bottom));
    h.state_mut().open = true;
    h.run();
    assert_eq!(
        h.state().bar_rect.height(),
        64.0,
        "Bottom 展开：标签行出现（布局证据——48→64 差 = 标签行占位）"
    );
    // Right：闭合展开同态（两态钮均自然宽 > 68——标签恒在横排）
    for open in [false, true] {
        let mut h = bar_harness(cfg(LabelPosition::Right));
        h.state_mut().open = open;
        h.run();
        h.run();
        let w = h.get_by_label("Edit").rect().width();
        assert!(
            w > 68.0,
            "Right open={open}：标签恒显（自然宽横排——「labels on the right are
             visible even when command bar is closed」直译）"
        );
    }
    // Collapsed：两态均无标签（钮恒 68 定宽——图标 only）
    for open in [false, true] {
        let mut h = bar_harness(cfg(LabelPosition::Collapsed));
        h.state_mut().open = open;
        h.run();
        h.run();
        assert_eq!(
            h.get_by_label("Edit").rect().width(),
            68.0,
            "Collapsed open={open}：恒无标签（LabelCollapsed——68 定宽图标钮）"
        );
    }
}

/// 动态溢出七断言（CB-6/CB-12——r1-M3 + r2-M12 口径）
#[test]
fn dynamic_overflow_moves_and_restores() {
    // 窄容器：后位命令收溢出（主区该项 rect 消失 + 溢出菜单含该项节点）
    let cfg = BarCfg {
        pos: LabelPosition::Collapsed,
        primary: vec![
            Pri::Btn("甲"),
            Pri::Btn("乙"),
            Pri::Btn("丙"),
            Pri::Btn("丁"),
        ],
        bar_width: 240.0,
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg.clone());
    h.run();
    h.run();
    assert!(
        h.query_by_label("丁").is_none(),
        "窄容器：后位命令收溢出（主区无该钮节点）"
    );
    assert!(
        h.query_by_label("甲").is_some(),
        "窄容器：前缀仍驻主区（前缀装到放不下——qfw 预算法直译）"
    );
    // MoreButton 点击开菜单 → 收进项节点在菜单内
    h.get_by_label("More").click();
    h.run();
    h.run();
    assert!(h.query_by_label("丁").is_some(), "溢出菜单含收进项节点");
    // 收进序 = 原序前插（两收进项 rect.top 递增 = 原序）
    let (a, b) = (h.get_by_label("丙").rect(), h.get_by_label("丁").rect());
    assert!(
        a.top() < b.top(),
        "收进项按原序呈现（官方 MoveTransitionPrimaryCommandsIntoOverflow 直译）"
    );

    // 宽度恢复：同集合宽容器全驻主区（恢复态——官方 ResetDynamicCommands
    // 重灌直译；恒开无参数，宽度恢复按帧重算）
    let cfg_wide = BarCfg {
        pos: LabelPosition::Collapsed,
        primary: vec![
            Pri::Btn("甲"),
            Pri::Btn("乙"),
            Pri::Btn("丙"),
            Pri::Btn("丁"),
        ],
        ..BarCfg::default()
    };
    let h = bar_harness(cfg_wide);
    let mut h = h;
    h.run();
    assert!(
        h.query_by_label("丁").is_some(),
        "宽度恢复：全部项回主区（四钮 68×4 在 608 宽内全 fit）"
    );
}

#[test]
fn dynamic_overflow_separators() {
    // 收进割界场景：[甲, Sep, 乙, 丙] 窄容器 → 甲+Sep 驻主区、乙丙收进，
    // 移动边界悬空界分隔符随块剔除（主区 = [甲] 零 Splitter）；溢出菜单 =
    // 乙丙（原序前插）+ 自动界分隔符 + 显式 secondary。开启路径：从闭合态
    // 点 More（IsOpen 翻转 + 溢出项非空同帧开——预置 open=true 再点 More
    // 是翻转关闭，与本案相悖）。预算稳健性：150 宽 − 左内距 4 − More 列
    // （字形 + 2×14 ∈ [28,105]）≈ 41~118，覆盖「甲 68 + Sep 5 = 73 fit、
    // +乙 141 超」的割界区间
    let cfg = BarCfg {
        pos: LabelPosition::Collapsed,
        primary: vec![Pri::Btn("甲"), Pri::Sep, Pri::Btn("乙"), Pri::Btn("丙")],
        secondary: vec![Sec::Btn("删"), Sec::Btn("设置")],
        bar_width: 150.0,
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    let splitters: Vec<_> = h.get_all_by_role(egui::accesskit::Role::Splitter).collect();
    assert_eq!(
        splitters.len(),
        1,
        "溢出菜单内恰一枚 Splitter（自动界分隔符；主区界分隔符随块剔除）"
    );
    // 主区末项非分隔符：bar 区零 Splitter（割界 Sep 被修剪——若无修剪，
    // 主区 = [甲, Sep] 尾部即 Splitter，此断言必炸——trim 可观察证据）
    let bar = h.state().bar_rect;
    assert!(
        splitters.iter().all(|s| !bar.contains(s.rect().center())),
        "主区收进后主区末项永非分隔符（割界界分隔符不作主区尾——库合成口径 r2-M12）"
    );
    // 自动界分隔符居中（收进块之后、显式 secondary 之前）；收进项原序前插
    let mid = splitters[0].rect().center().y;
    assert!(
        h.get_by_label("乙").rect().top() < h.get_by_label("丙").rect().top(),
        "收进项按原序前插"
    );
    assert!(
        h.get_by_label("丙").rect().top() < mid && mid < h.get_by_label("删").rect().top(),
        "自动界分隔符永居收进块与显式 secondary 之间"
    );

    // 全 fit 不修剪守卫（官方 Trim 只在移动过渡中执行——CB.cpp §498-530
    // 溢出段；无收进时消费方自排分隔符原样保留，含尾分隔符）
    let cfg = BarCfg {
        pos: LabelPosition::Collapsed,
        primary: vec![Pri::Btn("甲"), Pri::Sep],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.run();
    assert_eq!(
        h.get_all_by_role(egui::accesskit::Role::Splitter).count(),
        1,
        "全 fit 无收进：消费方自排分隔符保留（Trim 不出溢出场景）"
    );

    // secondary_separator：溢出菜单内显式分组线（横线档）
    let cfg = BarCfg {
        pos: LabelPosition::Collapsed,
        primary: vec![Pri::Btn("甲")],
        secondary: vec![Sec::Btn("删"), Sec::Sep, Sec::Btn("设置")],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    let splitters: Vec<_> = h.get_all_by_role(egui::accesskit::Role::Splitter).collect();
    assert_eq!(
        splitters.len(),
        1,
        "secondary_separator → 溢出菜单内分隔符节点恰一枚（无收进 → 无自动界线）"
    );
    assert!(
        h.get_by_label("删").rect().top() < splitters[0].rect().top()
            && splitters[0].rect().top() < h.get_by_label("设置").rect().top(),
        "显式 secondary 分隔符按收集序呈现（r2-M12）"
    );

    // 显式尾分隔符不修剪：溢出末项为分隔符节点
    let cfg = BarCfg {
        pos: LabelPosition::Collapsed,
        primary: vec![Pri::Btn("甲")],
        secondary: vec![Sec::Btn("删"), Sec::Sep],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    let splitters: Vec<_> = h.get_all_by_role(egui::accesskit::Role::Splitter).collect();
    assert_eq!(
        splitters.len(),
        1,
        "显式尾分隔符存在（官方 Trim 只作用于移动块内与移动边界——§3721 口径）"
    );
    assert!(
        splitters[0].rect().top() > h.get_by_label("删").rect().top(),
        "尾分隔符居末项之后原样呈现（消费方自管悬空形态——不修剪）"
    );

    // 溢出菜单首/末项非分隔符（库合成口径——本用例输入不含显式首尾分隔符
    // r2-M12）：纯收进无显式 secondary → 溢出内零 Splitter
    let cfg = BarCfg {
        pos: LabelPosition::Collapsed,
        primary: vec![
            Pri::Btn("甲"),
            Pri::Btn("乙"),
            Pri::Btn("丙"),
            Pri::Btn("丁"),
        ],
        bar_width: 240.0,
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    assert_eq!(
        h.query_all_by_role(egui::accesskit::Role::Splitter).count(),
        0,
        "溢出菜单首/末项非分隔符（收进块内分隔符剔除 + 无显式线 → 零 Splitter）"
    );
}

/// 动作通道三断言（CB-12——主区态/溢出态同轨 + disabled 两态 false）
#[test]
fn action_channel_same_track() {
    // 主区态点击 → clicked(id)==true
    let cfg = BarCfg {
        primary: vec![Pri::Btn("编辑")],
        secondary: vec![Sec::Btn("删")],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg.clone());
    h.run();
    h.get_by_label("编辑").click();
    h.run();
    h.run();
    assert!(
        h.state().clicked.contains(&"编辑"),
        "主区态 clicked(id)==true（令牌通道）"
    );

    // 溢出态（菜单内）点击 → clicked(id)==true（同轨）
    let mut h = bar_harness(cfg.clone());
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    h.get_by_label("删").click();
    h.run();
    h.run();
    assert!(
        h.state().clicked.contains(&"删"),
        "溢出态 clicked(id)==true（溢出项 Response 消费方不可达——令牌通道承接）"
    );

    // disabled 两态点击均 false
    let cfg = BarCfg {
        primary: vec![Pri::BtnDis("编辑")],
        secondary: vec![Sec::BtnDis("删")],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    h.get_by_label("删").click();
    h.run();
    h.run();
    h.get_by_label("编辑").click();
    h.run();
    h.run();
    assert!(
        h.state().clicked.is_empty(),
        "disabled 项两态点击均 false（disabled 非交互）"
    );
}

/// content 五断言（CB-9——r1-M8 预算 + r2-M13 高度语义 + r3-M20 拆档）
#[test]
fn content_slot_layout_and_height() {
    // ① content 项入布局且 rect 左对齐（x == bar 内容区左缘 = bar 左 + 内距 4）
    let cfg = BarCfg {
        primary: vec![Pri::Btn("编辑")],
        content: Some((160.0, 24.0)),
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg.clone());
    h.run();
    h.run();
    let bar = h.state().bar_rect;
    let probe = h.get_by_label("content_probe").rect();
    assert!(
        (probe.left() - (bar.left() + 4.0)).abs() <= 0.5,
        "content 左对齐 bar 内容区左缘（官方 CommandBar Padding 4,0,0,0 左距直译
         ——实测 {} vs {}）",
        probe.left(),
        bar.left() + 4.0
    );

    // ② 窄容器：content 保留、主命令全收溢出
    let cfg = BarCfg {
        pos: LabelPosition::Collapsed,
        primary: vec![
            Pri::Btn("甲"),
            Pri::Btn("乙"),
            Pri::Btn("丙"),
            Pri::Btn("丁"),
        ],
        content: Some((160.0, 24.0)),
        bar_width: 300.0,
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.run();
    assert!(
        h.query_by_label("content_probe").is_some(),
        "窄容器 content 保留（content 先按自然宽预算——r1-M8）"
    );
    assert!(
        h.query_by_label("丁").is_none(),
        "窄容器主命令全收溢出（content 全保留不收缩不裁剪）"
    );

    // ③④⑤ 高度拆档（r3-M20）：
    // 闭合态 bar 高恒 48（content 56 超高被裁 + MoreButton 条件③ 在场）
    let cfg = BarCfg {
        content: Some((200.0, 56.0)),
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg.clone());
    h.run();
    assert_eq!(
        h.state().bar_rect.height(),
        48.0,
        "闭合态 bar rect 高恒 48（content 超高裁剪不显示——ClosedTemplate Clip 直译）"
    );
    assert!(
        h.query_by_label("More").is_some(),
        "闭合超高 content → MoreButton 在场（条件③——裁剪须给展开入口）"
    );
    // 展开 48<h<64 → bar 高 64（下限兜底——content 56 例）
    let mut h = bar_harness(cfg.clone());
    h.state_mut().open = true;
    h.run();
    h.run();
    assert_eq!(
        h.state().bar_rect.height(),
        64.0,
        "展开 48<h<64 → bar 高 ==64（EXPANDED_MIN_HEIGHT 下限兜底——content 56 例）"
    );
    // 展开 h≥64 → bar 高 == content 自然高（80 例——条高生长）
    let cfg = BarCfg {
        content: Some((200.0, 80.0)),
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.state_mut().open = true;
    h.run();
    h.run();
    assert_eq!(
        h.state().bar_rect.height(),
        80.0,
        "展开 h≥64 → bar 高 == content 自然高（ContentRoot MinHeight 直译——条高随
         content 生长，r2-M13）"
    );
}

/// a11y/tooltip 两断言（r1-M7）：Compact 闭合 hover → tooltip 含 label 文本；
/// 展开 hover → 无 tooltip
#[test]
fn a11y_tooltip_label_visibility_rule() {
    use egui::accesskit::Role;
    // Compact 闭合：hover 主命令钮 → tooltip 节点含 label 文本
    let cfg = BarCfg {
        primary: vec![Pri::Btn("编辑")],
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg.clone());
    h.run();
    let center = h.get_by_label("编辑").rect().center();
    h.hover_at(center);
    // tooltip 延迟链收敛需数帧推进（探针实测 3 帧——0.8s delay + 淡入；
    // run() 单次不满足，4 次推进钉死确定性）
    for _ in 0..4 {
        h.run();
    }
    assert!(
        h.query_by_role(Role::Tooltip).is_some(),
        "Compact 闭合态 hover → tooltip 节点在（标签不可见态 tooltip 自动挂
         ——icon_button「tooltip 兼 a11y」惯例对齐）"
    );
    assert!(
        h.query_by_role_and_label(Role::Button, "编辑").is_some(),
        "label 兼 a11y 名（标签不可见态仍可查——widget_info labeled 恒挂；
         tooltip 节点同带 label 文本，role+label 联合锁定按钮节点）"
    );
    // 展开态 hover → 无 tooltip 节点（标签可见态不挂——官方 tooltip=独立
    // ToolTip 控件非自动）
    let mut h = bar_harness(cfg);
    h.state_mut().open = true;
    h.run();
    h.run();
    let center = h.get_by_label("编辑").rect().center();
    h.hover_at(center);
    for _ in 0..4 {
        h.run();
    }
    assert!(
        h.query_by_role(Role::Tooltip).is_none(),
        "展开态 hover → 无 tooltip 节点（标签可见态不自动挂 tooltip）"
    );
}

// ---------------------------------------------------------------------------
// view 浮层档（T4——20-command-bar-view 测试面全量：常量 / 开合 / 动作通道 /
// 双层编排 / content 高度 / MoreButton 链）
// ---------------------------------------------------------------------------

use egui_fluent2::{
    VIEW_BUTTON_HEIGHT, VIEW_BUTTON_WIDTH, VIEW_ICON_SIZE, VIEW_MARGIN, VIEW_MORE_BUTTON_WIDTH,
    command_bar_view,
};

/// view 通用 harness：消费方自绘入口钮（惯用法「点击 toggle」接线——消费方
/// 翻转先于容器调用，popup.rs PopupState 同款）+ `command_bar_view` 装配 +
/// 点外探针钮（右侧安全位——弹层锚下展开，不与探针矩形相交）。
#[derive(Clone)]
struct ViewState {
    open: bool,
    /// 当帧 command_bar_view 返回 Some（弹层可见档）
    some: bool,
    /// Some 档 bar 本体 rect（CommandBarResponse::inner().rect）
    bar_rect: egui::Rect,
    /// 本帧收集序登记（id, label）
    ids: Vec<(CommandButtonId, &'static str)>,
    /// 逐项动作信号（闩存——BarState 同款）
    clicked: Vec<&'static str>,
}

impl Default for ViewState {
    fn default() -> Self {
        Self {
            open: false,
            some: false,
            bar_rect: egui::Rect::ZERO,
            ids: Vec::new(),
            clicked: Vec::new(),
        }
    }
}

#[derive(Clone)]
struct ViewCfg {
    primary: Vec<Pri>,
    secondary: Vec<Sec>,
    /// content 槽演示块 (宽, 高)；None = 不占槽
    content: Option<(f32, f32)>,
    /// 快照主题（默认 Dark——行为断言不随主题变，快照矩阵用）
    theme: egui::Theme,
}

impl Default for ViewCfg {
    fn default() -> Self {
        Self {
            primary: Vec::new(),
            secondary: Vec::new(),
            content: None,
            theme: egui::Theme::Dark,
        }
    }
}

fn view_harness(cfg: ViewCfg) -> egui_kittest::Harness<'static, ViewState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(640.0, 480.0))
        .with_theme(cfg.theme) // 主题手段（tests/check_box.rs 家规）
        .with_accessibility_check(false)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut ViewState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    state.ids.clear(); // 本帧收集序重记
                    let anchor = ui.button("entry");
                    if anchor.clicked() {
                        state.open = !state.open;
                    }
                    // 点外探针（light dismiss 断言目标——同行右端，弹层锚下
                    // 展开区外）
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        let _ = ui.button("outside_probe");
                    });
                    let resp = command_bar_view(
                        ui,
                        &anchor,
                        &mut state.open,
                        |bar: &mut CommandBarUi<'_>| {
                            for item in &cfg.primary {
                                match item {
                                    Pri::Btn(l) => {
                                        let id = bar.button(CommandButton::new(icon::ADD, *l));
                                        state.ids.push((id, *l));
                                    }
                                    Pri::BtnDis(l) => {
                                        let id = bar.button(
                                            CommandButton::new(icon::ADD, *l).disabled(true),
                                        );
                                        state.ids.push((id, *l));
                                    }
                                    Pri::Sep => bar.separator(),
                                }
                            }
                            for item in &cfg.secondary {
                                match item {
                                    Sec::Btn(l) => {
                                        let id =
                                            bar.secondary(CommandButton::new(icon::DELETE, *l));
                                        state.ids.push((id, *l));
                                    }
                                    Sec::BtnDis(l) => {
                                        let id = bar.secondary(
                                            CommandButton::new(icon::DELETE, *l).disabled(true),
                                        );
                                        state.ids.push((id, *l));
                                    }
                                    Sec::Sep => bar.secondary_separator(),
                                }
                            }
                            if let Some((w, h)) = cfg.content {
                                bar.content(move |ui: &mut Ui| {
                                    let (rect, r) =
                                        ui.allocate_exact_size(vec2(w, h), egui::Sense::hover());
                                    r.widget_info(|| {
                                        egui::WidgetInfo::labeled(
                                            egui::Role::Button,
                                            true,
                                            "content_probe",
                                        )
                                    });
                                    // 演示块可见化（快照 content 槽行载体——
                                    // 行为断言只查 rect/节点，绘制零影响）
                                    if ui.is_rect_visible(rect) {
                                        ui.painter().rect_filled(
                                            rect,
                                            4,
                                            egui::Color32::from_rgb(0x76, 0xB9, 0xED),
                                        );
                                        ui.painter().text(
                                            rect.center(),
                                            egui::Align2::CENTER_CENTER,
                                            "内容区",
                                            egui::FontId::proportional(12.0),
                                            egui::Color32::from_rgb(0x1B, 0x1B, 0x1B),
                                        );
                                    }
                                });
                            }
                        },
                    );
                    state.some = resp.is_some();
                    if let Some(r) = resp {
                        state.bar_rect = r.inner().rect;
                        for (id, label) in &state.ids {
                            if r.clicked(*id) && !state.clicked.contains(label) {
                                state.clicked.push(label);
                            }
                        }
                    }
                });
            },
            ViewState::default(),
        )
}

/// view 常量逐字（20 分文档测试面「断言·常量」行——qfw B.4 直译）
#[test]
fn view_constants_match_spec() {
    assert_eq!(
        VIEW_BUTTON_WIDTH, 36.0,
        "VIEW_BUTTON_WIDTH = qfw 紧凑钮宽 36（research B.4 §43-56 sizeHint）"
    );
    assert_eq!(
        VIEW_BUTTON_HEIGHT, 34.0,
        "VIEW_BUTTON_HEIGHT = qfw 紧凑钮高 34（research B.4 §43-56）"
    );
    assert_eq!(
        VIEW_MORE_BUTTON_WIDTH, 40.0,
        "VIEW_MORE_BUTTON_WIDTH = qfw MoreActionsButton 40（research B.4 §144-157）"
    );
    assert_eq!(
        VIEW_ICON_SIZE, 14.0,
        "VIEW_ICON_SIZE = qfw setIconSize(14)（research B.4 §608-609）"
    );
    assert_eq!(
        VIEW_MARGIN, 6.0,
        "VIEW_MARGIN = qfw 浮层内边距四向 6（research B.4 §599-606）"
    );
}

/// 开合四断言（r2-I5/M16）：None 档 / 入口钮惯用法开 / light dismiss 写回
/// open==false / 次帧节点消失
#[test]
fn view_open_close_and_light_dismiss() {
    let cfg = ViewCfg {
        primary: vec![Pri::Btn("编辑")],
        ..ViewCfg::default()
    };
    // ① open=false → None + 无 bar 节点
    let mut h = view_harness(cfg.clone());
    h.run();
    h.run();
    assert!(
        !h.state().some,
        "弹层关着 → 返回 None（r2-M16——bar 不渲染无实体）"
    );
    assert!(
        h.query_by_label("编辑").is_none(),
        "弹层关着 → 无 bar 节点（icon-only 标签兼 a11y 名也不存在）"
    );

    // ② 入口钮惯用法：点击 entry → 消费方翻转 open → 次帧弹层开
    h.get_by_label("entry").click();
    h.run();
    h.run();
    assert!(
        h.state().open && h.state().some,
        "入口钮点击 → 消费方翻转 open → 弹层开（Some + open==true）"
    );
    assert!(
        h.query_by_label("编辑").is_some(),
        "弹层开 → bar 节点在（icon-only 恒挂 label 兼 a11y 名）"
    );
    assert_eq!(
        h.state().bar_rect.height(),
        34.0,
        "恒紧凑档 bar 高 34（无开合态——r1-I3；VIEW_BUTTON_HEIGHT 下限）"
    );

    // ③ light dismiss：点弹层外 → open 写回 false + 次帧节点消失
    h.get_by_label("outside_probe").click();
    h.run();
    h.run();
    assert!(
        !h.state().open,
        "点弹层外 → light dismiss 写回 open==false（CloseOnClickOutside 默认档——
         消费方持态可注入可断言）"
    );
    assert!(h.query_by_label("编辑").is_none(), "关闭次帧 bar 节点消失");
    assert!(!h.state().some, "关闭次帧返回 None（家族边角语义——次帧起）");
}

/// 动作通道两断言（r2-M16）：Some 档 clicked(id) 同轨；None 档无通道
#[test]
fn view_action_channel() {
    let cfg = ViewCfg {
        primary: vec![Pri::Btn("编辑")],
        ..ViewCfg::default()
    };
    // None 档：无通道可查（返回 None 即断言）
    let mut h = view_harness(cfg.clone());
    h.run();
    h.run();
    assert!(!h.state().some, "None 档无通道（弹层未开）");

    // Some 档：view 内主区态点击 → clicked(id)==true
    let mut h = view_harness(cfg);
    h.run();
    h.get_by_label("entry").click();
    h.run();
    h.run();
    h.get_by_label("编辑").click();
    h.run();
    h.run();
    assert!(
        h.state().clicked.contains(&"编辑"),
        "Some 档 clicked(id)==true（与内嵌档令牌通道同轨——r2-M16）"
    );
}

/// 双层弹层关闭编排五断言（r2-M15 取 qfw 档——菜单选完外层留 / 层外只关菜单 /
/// Escape 逐层）
#[test]
fn view_double_layer_orchestration() {
    let cfg = ViewCfg {
        primary: vec![Pri::Btn("编辑")],
        secondary: vec![Sec::Btn("删")],
        ..ViewCfg::default()
    };
    let mut h = view_harness(cfg.clone());
    h.run();
    h.get_by_label("entry").click();
    h.run();
    h.run();
    assert!(h.state().some, "前置：弹层开");
    assert!(
        h.query_by_label("More").is_some(),
        "前置：MoreButton 在（secondary 非空——view 链）"
    );

    // ① MoreButton 点击 → 溢出菜单开（纯开——不触 open）
    h.get_by_label("More").click();
    h.run();
    h.run();
    assert!(
        h.query_by_label("删").is_some(),
        "① MoreButton 点击 → 溢出菜单开（菜单项节点在）"
    );
    assert!(
        h.state().open,
        "① 外层 open 仍 true（view 档 More=纯开菜单——不触 IsOpen，与内嵌档分档差异）"
    );

    // ② 点菜单内一项 → 菜单关 + 外层留 + open 仍 true + 动作信号
    h.get_by_label("删").click();
    h.run();
    h.run();
    assert!(
        h.query_by_label("删").is_none(),
        "② 菜单项节点消失（菜单层 CloseOnClick 自关）"
    );
    assert!(
        h.query_by_label("编辑").is_some(),
        "② 外层 bar 节点仍在（qfw 档——CommandMenu.exec 选完 flyout 仍在）"
    );
    assert!(h.state().open, "② open 仍 true（外层弹层留）");
    assert!(
        h.state().clicked.contains(&"删"),
        "② 动作信号同轨（溢出态 clicked(id)==true）"
    );

    // ③ 菜单开期点弹层外 → 只关菜单、外层 open 仍 true
    h.get_by_label("More").click();
    h.run();
    h.run();
    assert!(h.query_by_label("删").is_some(), "前置：菜单再开");
    h.get_by_label("outside_probe").click();
    h.run();
    h.run();
    assert!(
        h.query_by_label("删").is_none(),
        "③ 菜单关（层外点击被菜单 CloseOnClick 吸收）"
    );
    assert!(
        h.state().open && h.state().some,
        "③ 外层弹层仍开（IgnoreClicks 期层外点击不连带——qfw RoundMenu 模态吸收等价）"
    );

    // ④ 菜单开时按 Escape → 只关菜单、外层留
    h.get_by_label("More").click();
    h.run();
    h.run();
    assert!(h.query_by_label("删").is_some(), "前置：菜单开");
    h.key_press(egui::Key::Escape);
    h.run();
    h.run();
    assert!(h.query_by_label("删").is_none(), "④ Escape → 菜单层关闭");
    assert!(
        h.query_by_label("编辑").is_some() && h.state().open,
        "④ 外层留（consume_key 仲裁——一次 Escape 只关最深层）"
    );

    // ⑤ 再按 Escape → 外层关（open 写回 false）
    h.key_press(egui::Key::Escape);
    h.run();
    h.run();
    assert!(!h.state().open, "⑤ 再按 Escape → 外层关（open 写回 false）");
    assert!(h.query_by_label("编辑").is_none(), "⑤ 外层 bar 节点消失");
}

/// view 档溢出内部态可见性翻假清档（overall r1——r1 M-1 同族边缘的 view
/// 档对称面：菜单开期动态溢出复原使 MoreButton 可见性翻假时清档，MoreButton
/// 复现帧菜单不得无点击自开）
#[test]
fn view_overflow_state_cleared_on_more_visibility_flip() {
    // 窄视口 180：四主命令（36×4=144）中「丁」收进溢出（预算 180−More 列
    // 40=140，装三枚；无显式 secondary——MoreButton 可见性完全绑动态收进
    // 集合，复原即翻假）
    let cfg = ViewCfg {
        primary: vec![
            Pri::Btn("甲"),
            Pri::Btn("乙"),
            Pri::Btn("丙"),
            Pri::Btn("丁"),
        ],
        ..ViewCfg::default()
    };
    let mut h = view_harness(cfg);
    h.set_size(egui::vec2(180.0, 480.0));
    h.run();
    h.get_by_label("entry").click();
    h.run();
    h.run();
    assert!(
        h.query_by_label("More").is_some(),
        "前置：窄视口 MoreButton 在"
    );
    h.get_by_label("More").click();
    h.run();
    h.run();
    assert!(
        h.query_by_label("丁").is_some(),
        "前置：溢出菜单开（收进项在菜单）"
    );
    // 拉宽视口：动态溢出复原（全部回主区）→ MoreButton 可见性翻假 → 菜单关
    h.set_size(egui::vec2(640.0, 480.0));
    h.run();
    h.run();
    assert!(
        h.query_by_label("More").is_none(),
        "拉宽后 MoreButton 消失（可见性翻假——收进集合空且无显式 secondary）"
    );
    // 「丁」判据用计数：拉宽后回主区恒 1 枚；若菜单残留自开则主区+菜单
    // 共 2 枚（同 label 双节点）
    assert_eq!(
        h.query_all_by_label("丁").count(),
        1,
        "可见性翻假帧菜单关（丁仅主区一枚——menu_flyout 不再调用）"
    );
    // 缩回窄视口：MoreButton 复现——菜单不得残留自开（内部态已随翻假清档）
    h.set_size(egui::vec2(180.0, 480.0));
    h.run();
    h.run();
    assert!(
        h.query_by_label("More").is_some(),
        "缩回后 MoreButton 复现（收进集合重新非空）"
    );
    assert!(
        h.query_by_label("丁").is_none(),
        "MoreButton 复现帧菜单不自开（内部态已清——r1 M-1 view 档对称）"
    );
}

/// content 高度两例（r3-M18）：content<34 → bar 高 34（钮撑底）；≥34 →
/// bar 高==content 自然高（浮层生长——无裁剪档）
#[test]
fn view_content_height_growth() {
    // content 20 高 < 34 → bar rect 高 34（条高下限）
    let cfg = ViewCfg {
        content: Some((60.0, 20.0)),
        ..ViewCfg::default()
    };
    let mut h = view_harness(cfg.clone());
    h.run();
    h.get_by_label("entry").click();
    h.run();
    h.run();
    assert_eq!(
        h.state().bar_rect.height(),
        34.0,
        "content<34 → bar rect 高 34（条高下限，钮撑底——r3-M18）"
    );

    // content 60 高 ≥ 34 → bar rect 高 60（浮层随 content 生长）
    let cfg = ViewCfg {
        content: Some((100.0, 60.0)),
        ..ViewCfg::default()
    };
    let mut h = view_harness(cfg);
    h.run();
    h.get_by_label("entry").click();
    h.run();
    h.run();
    assert_eq!(
        h.state().bar_rect.height(),
        60.0,
        "content≥34 → bar rect 高==content 自然高（60 例——浮层生长无裁剪档，r3-M18）"
    );
}

/// MoreButton 链两断言（view 档计算链=溢出项集合非空——恒紧凑档下官方四
/// 条件 ②③④ 无意义）
#[test]
fn view_more_button_chain() {
    // secondary 非空 → MoreButton 节点在
    let cfg = ViewCfg {
        primary: vec![Pri::Btn("编辑")],
        secondary: vec![Sec::Btn("删")],
        ..ViewCfg::default()
    };
    let mut h = view_harness(cfg.clone());
    h.run();
    h.get_by_label("entry").click();
    h.run();
    h.run();
    assert!(
        h.query_by_label("More").is_some(),
        "secondary 非空 → MoreButton 在（view 链=溢出项集合非空）"
    );

    // 无 secondary 且无动态收进 → 无节点
    let cfg = ViewCfg {
        primary: vec![Pri::Btn("编辑")],
        ..ViewCfg::default()
    };
    let mut h = view_harness(cfg);
    h.run();
    h.get_by_label("entry").click();
    h.run();
    h.run();
    assert!(
        h.query_by_label("More").is_none(),
        "无 secondary → 无 MoreButton（qfw hiddenActions 非空才显同构）"
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（T6——10-command-bar 测试面「快照」行 + 20-command-bar-view 测试面
// 「快照」行：内嵌档 dark/light 全状态档 + view 档 5 张；命名随 split_button
// 先例 `command-bar-*` / `command-bar-view-*`）
// ---------------------------------------------------------------------------

/// 快照统一出口（RENDER_LOCK 串行 + 隐渲染指针 + 收敛帧）
fn snap(mut harness: egui_kittest::Harness<'static, BarState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

/// view 快照出口（ViewState 版——RENDER_LOCK 同锁）
fn snap_view(mut harness: egui_kittest::Harness<'static, ViewState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

/// bar 快照共用装配（编辑/保存/复制 + 删除/设置——溢出项非空，MoreButton
/// 在场； Compact 闭合为默认帧）
fn snap_bar_cfg(theme: egui::Theme) -> BarCfg {
    BarCfg {
        theme,
        primary: vec![Pri::Btn("编辑"), Pri::Btn("保存"), Pri::Btn("复制")],
        secondary: vec![Sec::Btn("删"), Sec::Btn("设置")],
        ..BarCfg::default()
    }
}

/// Compact 闭合 dark（48 高、标签藏、MoreButton 在场）
#[test]
fn snapshot_command_bar_dark_compact_closed() {
    snap(
        bar_harness(snap_bar_cfg(egui::Theme::Dark)),
        "command-bar-dark-compact-closed",
    );
}

/// Compact 闭合 light（深浅对照）
#[test]
fn snapshot_command_bar_light_compact_closed() {
    snap(
        bar_harness(snap_bar_cfg(egui::Theme::Light)),
        "command-bar-light-compact-closed",
    );
}

/// 展开态 dark（open 注入——48→64 标签行显）
#[test]
fn snapshot_command_bar_dark_expanded() {
    let mut h = bar_harness(snap_bar_cfg(egui::Theme::Dark));
    h.state_mut().open = true;
    h.run();
    h.run();
    snap(h, "command-bar-dark-expanded");
}

/// 溢出菜单开态 dark（MoreButton 点击——菜单项 + 分隔符视觉）
#[test]
fn snapshot_command_bar_dark_overflow_open() {
    let mut h = bar_harness(snap_bar_cfg(egui::Theme::Dark));
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    snap(h, "command-bar-dark-overflow-open");
}

/// 溢出菜单开态 light（菜单弹层深浅对照）
#[test]
fn snapshot_command_bar_light_overflow_open() {
    let mut h = bar_harness(snap_bar_cfg(egui::Theme::Light));
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    snap(h, "command-bar-light-overflow-open");
}

/// Minimal 闭合（细条整条可点、content/主命令不渲染）
#[test]
fn snapshot_command_bar_dark_minimal_closed() {
    let cfg = BarCfg {
        cdm: ClosedDisplayMode::Minimal,
        ..snap_bar_cfg(egui::Theme::Dark)
    };
    snap(bar_harness(cfg), "command-bar-dark-minimal-closed");
}

/// Minimal 展开（open 注入恢复全内容）
#[test]
fn snapshot_command_bar_dark_minimal_expanded() {
    let cfg = BarCfg {
        cdm: ClosedDisplayMode::Minimal,
        ..snap_bar_cfg(egui::Theme::Dark)
    };
    let mut h = bar_harness(cfg);
    h.state_mut().open = true;
    h.run();
    h.run();
    snap(h, "command-bar-dark-minimal-expanded");
}

/// Hidden open 注入态（闭合裁出 → 重开全内容恢复）
#[test]
fn snapshot_command_bar_dark_hidden_open() {
    let cfg = BarCfg {
        cdm: ClosedDisplayMode::Hidden,
        ..snap_bar_cfg(egui::Theme::Dark)
    };
    let mut h = bar_harness(cfg);
    h.state_mut().open = true;
    h.run();
    h.run();
    snap(h, "command-bar-dark-hidden-open");
}

/// LabelPosition Right 档展开（横排标签恒显——三档抽验之一）
#[test]
fn snapshot_command_bar_dark_right_open() {
    let cfg = BarCfg {
        pos: LabelPosition::Right,
        ..snap_bar_cfg(egui::Theme::Dark)
    };
    let mut h = bar_harness(cfg);
    h.state_mut().open = true;
    h.run();
    h.run();
    snap(h, "command-bar-dark-right-open");
}

/// LabelPosition Collapsed 闭合（恒 icon-only——三档抽验之二）
#[test]
fn snapshot_command_bar_dark_collapsed_closed() {
    let cfg = BarCfg {
        pos: LabelPosition::Collapsed,
        ..snap_bar_cfg(egui::Theme::Dark)
    };
    snap(bar_harness(cfg), "command-bar-dark-collapsed-closed");
}

/// MoreButton 隐藏负例（四条件全不触发——无 secondary + Collapsed 去标签
/// 单钮全 fit）
#[test]
fn snapshot_command_bar_dark_more_hidden() {
    let cfg = BarCfg {
        pos: LabelPosition::Collapsed,
        primary: vec![Pri::Btn("甲")],
        ..BarCfg::default()
    };
    snap(bar_harness(cfg), "command-bar-dark-more-hidden");
}

/// content 槽演示（展开态 content 左置 + 主命令右对齐——CB-9 四区形态）
#[test]
fn snapshot_command_bar_dark_content_slot() {
    let cfg = BarCfg {
        content: Some((160.0, 24.0)),
        ..snap_bar_cfg(egui::Theme::Dark)
    };
    let mut h = bar_harness(cfg);
    h.state_mut().open = true;
    h.run();
    h.run();
    snap(h, "command-bar-dark-content-slot");
}

/// content 超高闭合裁剪（56 高 content 闭合被裁 48——r2-M13）
#[test]
fn snapshot_command_bar_dark_content_tall_closed() {
    let cfg = BarCfg {
        content: Some((200.0, 56.0)),
        ..BarCfg::default()
    };
    snap(bar_harness(cfg), "command-bar-dark-content-tall-closed");
}

/// content 超高展开全显（80 高 content 展开条高生长 80）
#[test]
fn snapshot_command_bar_dark_content_tall_open() {
    let cfg = BarCfg {
        content: Some((200.0, 80.0)),
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.state_mut().open = true;
    h.run();
    h.run();
    snap(h, "command-bar-dark-content-tall-open");
}

/// 溢出排序混合（窄容器动态收进 + 自动界分隔符 + 显式 secondary 分组线
/// ——r2-M12 口径实况）
#[test]
fn snapshot_command_bar_dark_overflow_mixed() {
    let cfg = BarCfg {
        pos: LabelPosition::Collapsed,
        primary: vec![Pri::Btn("甲"), Pri::Sep, Pri::Btn("乙"), Pri::Btn("丙")],
        secondary: vec![Sec::Btn("删"), Sec::Sep, Sec::Btn("设置")],
        bar_width: 200.0,
        ..BarCfg::default()
    };
    let mut h = bar_harness(cfg);
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    snap(h, "command-bar-dark-overflow-mixed");
}

/// 组成件 hover（control_fill_hover 底淡入——独立件 Bottom 档）
#[test]
fn snapshot_command_bar_button_dark_hover() {
    let h = standalone_harness(false, egui::Theme::Dark);
    let center = h.get_by_label("新增").rect().center();
    h.hover_at(center);
    snap_standalone(h, "command-bar-button-dark-hover");
}

/// 组成件 pressed（control_fill_pressed + 前景降档 text_secondary）
#[test]
fn snapshot_command_bar_button_dark_pressed() {
    let h = standalone_harness(false, egui::Theme::Dark);
    let center = h.get_by_label("新增").rect().center();
    h.hover_at(center);
    h.drag_at(center); // 按下不释放：无对应 drop_at（split_button 先例）
    snap_standalone(h, "command-bar-button-dark-pressed");
}

/// 组成件 disabled（无底色 + 前景 text_muted）
#[test]
fn snapshot_command_bar_button_dark_disabled() {
    snap_standalone(
        standalone_harness(true, egui::Theme::Dark),
        "command-bar-button-dark-disabled",
    );
}

/// 组成件快照出口（CbState 版——RENDER_LOCK 同锁）
fn snap_standalone(mut harness: egui_kittest::Harness<'static, CbState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

// ---- view 浮层档快照（20-command-bar-view 测试面「快照」行——5 张口径）----

/// view 快照共用装配（搜索/编辑 + 删除/设置）
fn snap_view_cfg(theme: egui::Theme) -> ViewCfg {
    ViewCfg {
        theme,
        primary: vec![Pri::Btn("搜索"), Pri::Btn("编辑")],
        secondary: vec![Sec::Btn("删"), Sec::Btn("设置")],
        ..ViewCfg::default()
    }
}

/// 入口钮闭合态 dark（弹层关——恒紧凑档零绘制）
#[test]
fn snapshot_command_bar_view_dark_closed() {
    snap_view(
        view_harness(snap_view_cfg(egui::Theme::Dark)),
        "command-bar-view-dark-closed",
    );
}

/// 弹层开态 dark（入口钮点击——恒紧凑档 36×34 + 图标 14 + MoreButton）
#[test]
fn snapshot_command_bar_view_dark_open() {
    let mut h = view_harness(snap_view_cfg(egui::Theme::Dark));
    h.run();
    h.get_by_label("entry").click();
    h.run();
    h.run();
    snap_view(h, "command-bar-view-dark-open");
}

/// 弹层开态 light（浮层深浅对照）
#[test]
fn snapshot_command_bar_view_light_open() {
    let mut h = view_harness(snap_view_cfg(egui::Theme::Light));
    h.run();
    h.get_by_label("entry").click();
    h.run();
    h.run();
    snap_view(h, "command-bar-view-light-open");
}

/// 溢出菜单开态（双层并存态——外层浮层 + 菜单弹层同帧）
#[test]
fn snapshot_command_bar_view_dark_overflow_open() {
    let mut h = view_harness(snap_view_cfg(egui::Theme::Dark));
    h.run();
    h.get_by_label("entry").click();
    h.run();
    h.run();
    h.get_by_label("More").click();
    h.run();
    h.run();
    snap_view(h, "command-bar-view-dark-overflow-open");
}

/// 超高 content 生长态（r3-M18——浮层随 content 60 高生长、钮撑底）
#[test]
fn snapshot_command_bar_view_dark_content_tall() {
    let cfg = ViewCfg {
        content: Some((100.0, 60.0)),
        ..snap_view_cfg(egui::Theme::Dark)
    };
    let mut h = view_harness(cfg);
    h.run();
    h.get_by_label("entry").click();
    h.run();
    h.run();
    snap_view(h, "command-bar-view-dark-content-tall");
}

// ---------------------------------------------------------------------------
// BarState 辅助注记：open 持态经 h.state().open / h.state_mut().open 直接
// 读写（kittest build_ui_state 契约——split_button.rs SbState 同款）
// ---------------------------------------------------------------------------
