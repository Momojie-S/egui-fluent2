//! tooltip / tooltip_bottom 断言测试（A1–A9——40-acceptance 逐条转写）。
//!
//! 数值真源：TOOLTIP_MAX_WIDTH/FADE 见 lib.rs re-export（tooltip.rs 旁具名
//! 常量）；tooltip_delay 0.8 见 install_styles（style.rs）。测试手法定稿
//! 见 change 50-plan 探针节（P1 a″ 组合条件 / P3 delay=0 首显第二帧起 /
//! P4 淡入分支 C）。
mod common;

use std::cell::RefCell;

use egui::{Button, CentralPanel, Context, Key, Rect, Role, vec2};
use egui_kittest::kittest::Queryable;

// ---- A6（TOOLTIP_FADE_SECS = 0.083，家族精确档）——常量 import 即断言面 ----
use egui_fluent2::{
    TOOLTIP_FADE_SECS, icon_button, tooltip, tooltip_bottom, tooltip_bottom_on_disabled,
    tooltip_on_disabled,
};

/// 几何捕获（A2/A3/A4）：锚件 rect + 弹层 Area rect。
///
/// 弹层 Area id = `Tooltip::tooltip_id(resp.id, 0)`——pass_state 每帧新建、
/// tooltip_count 恒 0（本函数路径单 tooltip/frame），id 稳定。
#[derive(Clone, Copy)]
struct Geom {
    anchor: Rect,
    popup: Option<Rect>,
}

/// 测试配置：锚钮文案 / tip 文本 / 方向档 / 空间留量 / 窗口尺寸。
struct TipCfg {
    anchor_label: &'static str,
    tip: &'static str,
    bottom: bool,
    /// 锚钮上方的纵向留量（Top 档弹层需在锚上方放得下，防屏缘钳制）
    top_space: f32,
    /// 锚钮左侧的横向留量（A3 居中断言需弹层两侧放得下）
    left_space: f32,
    size: egui::Vec2,
    /// P3 定稿：逐测试 scope 置零 tooltip_delay（直拍必要条件）；
    /// false 仅 A8(b) 负对照用（0.8 安装态原样）
    zero_delay: bool,
    /// 主题档（快照矩阵双主题用；断言测试恒 dark 缺省）
    light: bool,
}

impl TipCfg {
    fn top(anchor_label: &'static str, tip: &'static str) -> Self {
        Self {
            anchor_label,
            tip,
            bottom: false,
            top_space: 140.0,
            left_space: 120.0,
            size: vec2(320.0, 240.0),
            zero_delay: true,
            light: false,
        }
    }
}

/// harness 构建：install_styles + delay scope + 单锚钮 + tooltip 注入 +
/// 几何捕获（A2/A3/A4 与 A1/A8 共用）。
fn build(cfg: TipCfg) -> egui_kittest::Harness<'static, RefCell<Option<Geom>>> {
    let light = cfg.light;
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(cfg.size)
        .with_max_steps(64)
        .with_step_dt(1.0 / 60.0)
        .with_theme(if light {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        })
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(move |ctx| {
            common::context_setup(ctx);
            if cfg.zero_delay {
                // egui 0.38 无 Context::style_mut，双主题同改走 all_styles_mut
                ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 0.0);
            }
        })
        .build_ui_state(
            move |ui, state: &mut RefCell<Option<Geom>>| {
                CentralPanel::default().show(ui, |ui| {
                    // add_space 加的是布局主轴空间——默认横向布局下不产生纵向
                    // 留量；vertical 套 horizontal 让 top/left 各归其位
                    // （实测踩坑：横向布局下 top_space 会把锚钮推出窗右缘，
                    // hover 落空成假红）
                    ui.vertical(|ui| {
                        if cfg.top_space > 0.0 {
                            ui.add_space(cfg.top_space);
                        }
                        ui.horizontal(|ui| {
                            if cfg.left_space > 0.0 {
                                ui.add_space(cfg.left_space);
                            }
                            let resp = ui.add(Button::new(cfg.anchor_label));
                            if cfg.bottom {
                                tooltip_bottom(&resp, cfg.tip);
                            } else {
                                tooltip(&resp, cfg.tip);
                            }
                            let popup = ui
                                .ctx()
                                .memory(|m| m.area_rect(egui::Tooltip::tooltip_id(resp.id, 0)));
                            *state.borrow_mut() = Some(Geom {
                                anchor: resp.rect,
                                popup,
                            });
                        });
                    });
                });
            },
            RefCell::new(None),
        )
}

/// 锚钮中心（hover 驱动入口）。
fn anchor_center(h: &egui_kittest::Harness<'_, RefCell<Option<Geom>>>) -> egui::Pos2 {
    let g = h.state().borrow().expect("UI 首帧后应有几何捕获");
    g.anchor.center()
}

/// A1：tooltip() 调用后悬停达时弹层节点在场（文本可查）。
#[test]
fn a1_hover_shows_tooltip_text() {
    let mut h = build(TipCfg::top("Anchor A", "This is the anchor tip"));
    h.hover_at(anchor_center(&h));
    h.run();
    // 弹层内容 Label 以值具名（P2 探针：Role::Label 按 value 匹配）
    h.get_by_label("This is the anchor tip");
    // 弹层 Area 节点 role = Tooltip（P2 探针：PopupKind::Tooltip 白得链）
    assert!(
        h.query_by_role(Role::Tooltip).is_some(),
        "悬停后应有 role=Tooltip 的弹层节点在场"
    );
}

/// A2：长文本换行生效——弹层外框宽 ∈ (320, 340]。
///
/// 值前置块照 50-plan 逐字：
/// TOOLTIP_MAX_WIDTH = 320.0（官方 res §77）；外框 = 内容 + padding 横向
/// 9+9 + stroke 1+1；set_max_width 生效时内容顶满 320 → 外框 ∈ (320, 340]。
/// 测试串钉长文本使最长换行行近 320，harness 宽 ≥ 500 + 锚件置左半区
/// （漏 set_max_width 时 Label 按可用宽换行外框 > 340 必炸——双侧断言消
/// 假通过窗口）。
#[test]
fn a2_long_text_wraps_at_max_width() {
    // 60 连字 X：自然宽 ≈ 420 > 320——set_max_width(320) 生效时 egui 逐字
    // 断行、内容顶满 320、外框 = 320 + 18 + 2 = 340（窗口中点双侧皆验）
    const LONG_TIP: &str = "XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX";
    let cfg = TipCfg {
        anchor_label: "Anchor L",
        tip: LONG_TIP,
        bottom: false,
        top_space: 150.0,
        left_space: 40.0,
        size: vec2(520.0, 300.0),
        zero_delay: true,
        light: false,
    };
    let mut h = build(cfg);
    h.hover_at(anchor_center(&h));
    h.run();
    let g = h.state().borrow().expect("UI 首帧后应有几何捕获");
    let popup_rect = g.popup.expect("悬停后弹层应在场");
    assert!(
        popup_rect.width() > 320.0 && popup_rect.width() <= 340.0,
        "外框宽应在 (320, 340]，实测 {}",
        popup_rect.width()
    );
}

/// A3：Top 档弹层在锚件上方（弹层底 ≤ 锚顶）且水平居中（中心 x 容差 1px）。
#[test]
fn a3_top_alignment() {
    let mut h = build(TipCfg::top("Anchor T", "Short tip"));
    h.hover_at(anchor_center(&h));
    h.run();
    let g = h.state().borrow().expect("UI 首帧后应有几何捕获");
    let popup = g.popup.expect("悬停后弹层应在场");
    assert!(
        popup.bottom() <= g.anchor.top(),
        "Top 档弹层底应 ≤ 锚顶（弹层 {popup:?} / 锚 {:?}）",
        g.anchor
    );
    let dx = (popup.center().x - g.anchor.center().x).abs();
    assert!(
        dx <= 1.0,
        "弹层应水平居中于锚件，中心 x 偏移 {dx}px（弹层 {popup:?} / 锚 {:?}）",
        g.anchor
    );
}

/// A4：Bottom 档弹层在锚件下方（弹层 top ≥ 锚 bottom）。
#[test]
fn a4_bottom_placement() {
    let cfg = TipCfg {
        anchor_label: "Anchor B",
        tip: "Bottom tip",
        bottom: true,
        top_space: 200.0,
        left_space: 120.0,
        size: vec2(320.0, 320.0),
        zero_delay: true,
        light: false,
    };
    let mut h = build(cfg);
    h.hover_at(anchor_center(&h));
    h.run();
    let g = h.state().borrow().expect("UI 首帧后应有几何捕获");
    let popup = g.popup.expect("悬停后弹层应在场");
    assert!(
        popup.top() >= g.anchor.bottom(),
        "Bottom 档弹层顶应 ≥ 锚底（弹层 {popup:?} / 锚 {:?}）",
        g.anchor
    );
}

/// A5：icon_button tip 通道切换后仍显且 a11y label 链不断。
///
/// 锚件 Button 的 label 与弹层 Label 同名同串——`get_by_label` 单节点查询
/// 必 panic（双节点），走 query_all 计数 + role 过滤。
#[test]
fn a5_icon_button_tip_channel() {
    const TIP: &str = "Refresh the list";
    let mut h = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(240.0, 160.0))
        .with_max_steps(64)
        .with_step_dt(1.0 / 60.0)
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 0.0);
        })
        .build_ui_state(
            |ui, state: &mut RefCell<Option<Rect>>| {
                CentralPanel::default().show(ui, |ui| {
                    ui.add_space(60.0);
                    ui.add_space(60.0);
                    let resp = icon_button(ui, '\u{E72C}', 16.0, TIP);
                    *state.borrow_mut() = Some(resp.rect);
                });
            },
            RefCell::new(None),
        );
    let center = h.state().borrow().expect("UI 首帧后应有几何捕获").center();
    h.hover_at(center);
    h.run();
    // 锚件读法链：Role::Button + label == tip（icon_button 自置 labeled 档）
    let anchors = h.query_all_by_role_and_label(Role::Button, TIP);
    assert_eq!(
        anchors.count(),
        1,
        "锚件 Button 节点应以 tip 具名（读法链不断）"
    );
    // 弹层文本在场：Role::Label + 值 = tip（P2 探针：Label 按 value 具名）
    let labels = h.query_all_by_role_and_label(Role::Label, TIP);
    assert!(labels.count() >= 1, "悬停后弹层内容节点（tip 同串）应在场");
    // 换肤结构证据：弹层走 PopupKind::Tooltip 链（role=Tooltip 在场）
    assert!(
        h.query_by_role(Role::Tooltip).is_some(),
        "icon_button tip 应走 Fluent 弹层档（role=Tooltip 在场）"
    );
}

/// A6：淡入常量 = 0.083（家族精确档）。
#[test]
fn a6_fade_secs_constant() {
    // A6（TOOLTIP_FADE_SECS = 0.083，家族精确档）
    assert_eq!(TOOLTIP_FADE_SECS, 0.083);
}

/// A7：install_styles 后 tooltip_delay = 0.8（官方默认系统档直译）。
#[test]
fn a7_install_styles_sets_delay() {
    let ctx = Context::default();
    egui_fluent2::install_styles(&ctx);
    // A7（install_styles 后官方默认系统档直译）
    assert_eq!(ctx.global_style().interaction.tooltip_delay, 0.8);
}

/// A8：delay=0 scope 手法生效（测试基建自证）。
///
/// (a) 置零后 hover 即显（run 收敛在场——不断言单帧，P3 探针实测首显
/// 第二帧起）；(b) 负对照：不置零（0.8 安装态）→ 不在场——置零是直拍
/// 必要条件。
#[test]
fn a8_delay_zero_scope_load_bearing() {
    // (a) 置零直拍
    let mut h = build(TipCfg::top("Anchor Z", "Zero delay tip"));
    h.hover_at(anchor_center(&h));
    h.run();
    h.get_by_label("Zero delay tip");

    // (b) 负对照：安装态 0.8s 原样
    let cfg = TipCfg {
        zero_delay: false,
        ..TipCfg::top("Anchor Z", "Zero delay tip")
    };
    let mut h2 = build(cfg);
    h2.hover_at(anchor_center(&h2));
    h2.run();
    assert!(
        h2.query_by_role(Role::Tooltip).is_none(),
        "0.8s 安装态下短拍不得显弹层（scope 置零手法必须 load-bearing）"
    );
}

/// A9：键盘聚焦显 / 失焦关（自实现开条件——交互边 (c) 即时显口径）。
///
/// 测试 UI 需第二焦点件承接走焦（单锚件 Tab 环绕不落焦）；纯键盘路径
/// 无指针注入。
#[test]
fn a9_keyboard_focus_show_and_unfocus_hide() {
    let mut h = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(320.0, 300.0))
        .with_max_steps(64)
        .with_step_dt(1.0 / 60.0)
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 0.0);
        })
        .build_ui(|ui| {
            CentralPanel::default().show(ui, |ui| {
                ui.add(Button::new("First"));
                let resp = ui.add(Button::new("Anchor"));
                tooltip(&resp, "Focused tip");
            });
        });
    // Tab 第一按：落焦 First（无指针、无 tooltip）
    h.key_press(Key::Tab);
    h.step();
    assert!(
        h.query_by_role(Role::Tooltip).is_none(),
        "非锚件聚焦不得显弹层"
    );
    // Tab 第二按：锚件聚焦 → 即时显（交互边 (c)：focus 分支不吃 delay）
    h.key_press(Key::Tab);
    h.step();
    h.step();
    assert!(
        h.query_by_role(Role::Tooltip).is_some(),
        "键盘聚焦锚件应即时显弹层"
    );
    h.get_by_label("Focused tip");
    // Tab 第三按：锚件失焦（环绕回 First）→ 下一帧不在场（open 条件逐帧重估）
    h.key_press(Key::Tab);
    h.step();
    assert!(
        h.query_by_role(Role::Tooltip).is_none(),
        "失焦下一帧弹层应不在场"
    );
}

// ---- 快照回归（6 张——10-ui 权威矩阵；家规：RENDER_LOCK 串行、
// set_render_cursor(false)、内置字体 allow_missing_glyphs（无 CJK 字形
// 拍替换形）、delay=0 scope 直拍、run() 收敛淡入终态（with_step_dt
// 1/60 推进、不钉 time——淡入需要时间流动且逐帧推进确定））----

// ===========================================================================
// ② tooltip disabled opt-in 变体（迭代㉙——消费方反馈批；断言面：
// 10-feedback.md 测试面②行逐条。disabled 控件构造照 ui.add_enabled_ui(false, …)
// 先例——tests/text_edit.rs search disabled helper 同款；zero_delay scope
// 手法同 A 组）
// ===========================================================================

/// ② 组合 harness：enabled/disabled 锚钮 × 现役/变体 × Top/Bottom。
/// tooltip 注入与几何捕获在 enabled scope 闭包内（Response 不出 scope）。
fn build_combo(
    anchor_enabled: bool,
    on_disabled: bool,
    bottom: bool,
) -> egui_kittest::Harness<'static, RefCell<Option<Geom>>> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(320.0, 240.0))
        .with_max_steps(64)
        .with_step_dt(1.0 / 60.0)
        .with_theme(egui::Theme::Dark)
        .with_context_setup(|ctx| {
            egui_fluent2::install_styles(ctx);
            ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 0.0);
        })
        .build_ui_state(
            move |ui, state: &mut RefCell<Option<Geom>>| {
                CentralPanel::default().show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.add_space(140.0);
                        ui.horizontal(|ui| {
                            ui.add_space(120.0);
                            let mut resp = None;
                            ui.add_enabled_ui(anchor_enabled, |ui| {
                                resp = Some(ui.add(Button::new("Anchor D")));
                            });
                            let resp = resp.expect("enabled scope 必执行");
                            match (on_disabled, bottom) {
                                (true, false) => tooltip_on_disabled(&resp, "Disabled tip"),
                                (true, true) => tooltip_bottom_on_disabled(&resp, "Disabled tip"),
                                (false, false) => tooltip(&resp, "Disabled tip"),
                                (false, true) => tooltip_bottom(&resp, "Disabled tip"),
                            }
                            let popup = ui
                                .ctx()
                                .memory(|m| m.area_rect(egui::Tooltip::tooltip_id(resp.id, 0)));
                            *state.borrow_mut() = Some(Geom {
                                anchor: resp.rect,
                                popup,
                            });
                        });
                    });
                });
            },
            RefCell::new(None),
        )
}

/// ② disabled 控件 + `tooltip_on_disabled` → hover 后 tooltip 节点出现
/// （label 文本可寻）。
#[test]
fn b1_disabled_shows_with_on_disabled_variant() {
    let mut h = build_combo(false, true, false);
    h.hover_at(anchor_center(&h));
    h.run();
    h.get_by_label("Disabled tip");
    assert!(
        h.query_by_role(Role::Tooltip).is_some(),
        "disabled 锚件悬停后应弹（opt-in 变体专属分叉）"
    );
}

/// ② disabled 控件 + 现役 `tooltip()` → 不弹（**现状回归锁定**——默认
/// 路径零扰动的负对照）。
#[test]
fn b2_disabled_stays_hidden_with_plain_tooltip() {
    let mut h = build_combo(false, false, false);
    h.hover_at(anchor_center(&h));
    h.run();
    assert!(
        h.query_by_role(Role::Tooltip).is_none(),
        "现役 tooltip 对 disabled 锚件不弹（默认路径零扰动）"
    );
    assert!(h.query_by_label("Disabled tip").is_none());
}

/// ② enabled 控件 + 两变体 → 行为同现役（弹；Bottom 变体连方位档一并
/// 同现役对照）。
#[test]
fn b3_enabled_anchor_variants_behave_like_plain() {
    // Top 变体：enabled 锚悬停弹
    let mut h = build_combo(true, true, false);
    h.hover_at(anchor_center(&h));
    h.run();
    h.get_by_label("Disabled tip");
    assert!(h.query_by_role(Role::Tooltip).is_some());
    // Bottom 变体：enabled 锚悬停弹 + 弹层在锚件下方（同现役 tooltip_bottom）
    let mut hb = build_combo(true, true, true);
    hb.hover_at(anchor_center(&hb));
    hb.run();
    hb.get_by_label("Disabled tip");
    let g = hb.state().borrow().expect("UI 首帧后应有几何捕获");
    let popup = g.popup.expect("enabled 锚 Bottom 变体应弹");
    assert!(
        popup.top() >= g.anchor.bottom(),
        "enabled 锚 Bottom 变体方位应同现役（弹层顶 ≥ 锚底）"
    );
}

/// ② `tooltip_bottom_on_disabled` 方位档同现役 `tooltip_bottom`：disabled
/// 锚下弹层在锚件下方（分叉只改 open 门禁、不改定位）。
#[test]
fn b4_disabled_bottom_variant_places_below_anchor() {
    let mut h = build_combo(false, true, true);
    h.hover_at(anchor_center(&h));
    h.run();
    h.get_by_label("Disabled tip");
    let g = h.state().borrow().expect("UI 首帧后应有几何捕获");
    let popup = g.popup.expect("disabled 锚 Bottom 变体应弹");
    assert!(
        popup.top() >= g.anchor.bottom(),
        "disabled 锚 Bottom 变体弹层顶应 ≥ 锚底（方位档同现役）"
    );
}

// ---- 快照回归（6 张——10-ui 权威矩阵；家规：RENDER_LOCK 串行、
// set_render_cursor(false)、内置字体 allow_missing_glyphs（无 CJK 字形
// 拍替换形）、delay=0 scope 直拍、run() 收敛淡入终态（with_step_dt
// 1/60 推进、不钉 time——淡入需要时间流动且逐帧推进确定））----

use std::sync::{Mutex, PoisonError};

/// wgpu headless 设备并行创建本机触发驱动级崩溃——快照渲染全程持锁串行
/// （家规，同 tests/number_box.rs）。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 快照规程：渲染串行锁 + 合成光标不入图 + run() 收敛（淡入拍终态）。
fn snap(mut harness: egui_kittest::Harness<'static, RefCell<Option<Geom>>>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

/// 换行快照钉长串（85 字 × 替换字形 ≈6px ≈ 510px > 320 → 顶满上限两行；
/// 首版 46 字在替换字形宽下单行仅 ~296px 未触发换行——V3 读图抓出后加长）
const WRAP_TIP: &str = "两步验证开启后，登录时除密码外还需要输入手机上生成的动态验证码；\
     丢失手机或更换号码时，可以使用预先保存的恢复代码登录账户，\
     请将恢复代码保存在安全的位置，避免账户被他人盗用";

/// 短文本 open（Top 档）——dark/light 两张。
#[test]
fn snapshot_open_dark() {
    let h = build(TipCfg::top("设置", "同步设置将立即生效"));
    h.hover_at(anchor_center(&h));
    snap(h, "tooltip-open-dark");
}

#[test]
fn snapshot_open_light() {
    let h = build(TipCfg {
        light: true,
        ..TipCfg::top("设置", "同步设置将立即生效")
    });
    h.hover_at(anchor_center(&h));
    snap(h, "tooltip-open-light");
}

/// 换行长文本（MaxWidth 320 生效）——dark/light 两张；harness 宽 ≥ 500、
/// 锚件左半区（set_max_width 生效前提，与 A2 手法同口径）。串长按内置
/// 字体替换字形宽（≈6px/字）钉：85 字 × 6 ≈ 510px > 320 必两行。
#[test]
fn snapshot_wrap_dark() {
    let cfg = TipCfg {
        anchor_label: "账户",
        tip: WRAP_TIP,
        bottom: false,
        top_space: 150.0,
        left_space: 40.0,
        size: vec2(520.0, 300.0),
        zero_delay: true,
        light: false,
    };
    let h = build(cfg);
    h.hover_at(anchor_center(&h));
    snap(h, "tooltip-wrap-dark");
}

#[test]
fn snapshot_wrap_light() {
    let cfg = TipCfg {
        anchor_label: "账户",
        tip: WRAP_TIP,
        bottom: false,
        top_space: 150.0,
        left_space: 40.0,
        size: vec2(520.0, 300.0),
        zero_delay: true,
        light: true,
    };
    let h = build(cfg);
    h.hover_at(anchor_center(&h));
    snap(h, "tooltip-wrap-light");
}

/// Bottom 档——dark/light 两张。
#[test]
fn snapshot_bottom_dark() {
    let cfg = TipCfg {
        anchor_label: "刷新",
        tip: "重新加载列表",
        bottom: true,
        top_space: 200.0,
        left_space: 120.0,
        size: vec2(320.0, 320.0),
        zero_delay: true,
        light: false,
    };
    let h = build(cfg);
    h.hover_at(anchor_center(&h));
    snap(h, "tooltip-bottom-dark");
}

#[test]
fn snapshot_bottom_light() {
    let cfg = TipCfg {
        anchor_label: "刷新",
        tip: "重新加载列表",
        bottom: true,
        top_space: 200.0,
        left_space: 120.0,
        size: vec2(320.0, 320.0),
        zero_delay: true,
        light: true,
    };
    let h = build(cfg);
    h.hover_at(anchor_center(&h));
    snap(h, "tooltip-bottom-light");
}
