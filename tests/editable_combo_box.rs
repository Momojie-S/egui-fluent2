//! editable_combo_box 断言（迭代㊳——50-plan 任务书载体：T1-T4 关闭域
//! 已交付转绿，T5-T7 弹层域断言与实现已交付转绿，T8 light 面（I8-I10
//! 断言 + light 快照 2 张）交付转绿——T1-T9 全量绿，本文件无在飞红；
//! T9 交付面（gallery 演示节 / smoke / 窗高）不在本文件）。
//!
//! T1 范围（50-plan T1 逐项）：40 §一 A1-A3 / B（B1/B2 值前置逐字 +
//! B3 现役在役锚）/ C1-C6 / D1-D6 + D8（D3-D5 按 T2 结论前先写**正案面**
//! ——后缀选区 + raw_text_selection 直读通道 r2-I-6；降档改写归 T2 任务，
//! r1-M-7）/ E1-E5 + E10 + E10b / F1 + F1b（E1b 子条）+ F3 + F4 /
//! H1-H2 / I1-I3b + I5 + I6 + I4（构造可达性探针已实测，结论见交付
//! 报告）。D9 申报不测（last-seen 通道结构承载——40 头注，勿判漏测）。
//!
//! **T5 追加**（50-plan T5——50-plan §0「T5 依赖阶段一收口」）：40 §一
//! A4 / D7 / E6-E9 / F1b 的 E6 子条 / F2 / F4b / F4c / G 组全量
//! （G1-G12）/ H3-H4 / I7——S2/弹层依赖面；跑红 = S2 功能缺失级（开层
//! 不发生 / 层不关 / nav 不动 / 项点击无效果），关闭域 42 断言不被打破。
//! 多实例定位守则按 40 夹具约定扩展：ComboBox 探针走 role+label
//! （get_by_role_and_label），双 TextInput 歧义走 value 通道**加 role
//! 过滤**（get_by 谓词 TextInput ∧ value 精确——accesskit TextInput 携
//! TextRun 子节点两者同 value，裸 get_by_value 双匹配假红，red-t5 实测
//! 勘正）；弹层项 label 与本体探针 label 同名碰撞走 role+label 辨析
//! （H3/E6）。
//!
//! 确定性来源与 combo_box.rs 家族相同（内置字体 / allow_missing_glyphs /
//! common::context_setup / 钉死主题）；另加两件家族必带项：
//! - `text_cursor.blink = false`（text_edit / number_box 家规——内嵌
//!   TextEdit 的 caret 闪烁会令 run() 永不收敛 + 快照相位漂移）；
//! - `with_step_dt(1/60)`（40 I 组头注——hover/pressed 淡入足步收敛的
//!   时间轴钉死，全文件统一）。
//!
//! **帧纪律**（ASB 家规同源 + 本件锁存扩展）：kittest `step()` 取走全部
//! 排队事件、逐事件一帧——`click()` 三事件一次 `run_steps(1)` 跑完落
//! 释放帧；`key_press` 的 down+up 同入队占两帧。**信号锁存**（State 注）：
//! `selected_changed` / `submitted` 为「真值锁存」而非逐帧末值——blur 提交
//! 信号帧后多帧推进仍可断言（down+up 合并推进不冲信号）；断 false 的
//! 测试全数无前置真信号（逐测试核对过：C2/C4/E1/E2b/E4/E5/F1/F3——
//! 锁存语义使「同测早帧真信号残留」不可能误判，E10 复测前置显式清零）。
//!
//! 夹具（40 头注）：基座 4 项 `[("Red"), ("Green"), ("Blue"), (" Saffron")]`
//! （末项带前导空格——去前导空格匹配断言载体），英文词（内置字体链家规）；
//! 枚举 5 变体——前 4 个绑定基座项集、第 5 个不入集（C3 无命中载体，
//! r4 §五「枚举变体数 ≥ 5」裁定）；placeholder 英文词。多实例定位守则
//! （ComboBox 探针 role+label）T1 单实例面未触，G9 落地（T5）。
//!
//! **T4 追加**（50-plan T4——50-plan §0「T4 依赖 T3 绿」）：文件尾快照节
//! ——40 §二表关闭域 dark 6 张（open / open-nav 归 T7、light 2 张归 T8），
//! 构造与驱动口径见该节头注。
//!
//! **T7 追加**（50-plan T7——50-plan §0「T7 依赖 T6 绿」）：快照节
//! ——40 §二表弹层域 dark 2 张（`ecb-dark-open` / `ecb-dark-open-nav`，
//! remove_cursor 规程；open-nav 键入 `"Bl"` 后拍），构造见各测试注。
//!
//! **T8 追加**（50-plan T8——「T8/T9 依赖阶段二收口」）：40 §二表 light
//! 2 张（`ecb-light-closed-rest` = light S0 选中 Green / `ecb-light-open`
//! = light S2 开层——构造与 dark 对应张同规程）+ I8/I9/I10 三档 light
//! 断言（light harness 复跑——I8 本体底 #FFFFFF / I9 带未聚焦 hover
//! #ECEEF0 / I10 带聚焦 pressed #E7E7E7 新槽 light 值；构造同 dark 对应
//! 条仅主题换 Light）。
mod common;

use std::sync::{Mutex, PoisonError};

use egui::Color32;
use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（STATUS_ACCESS_VIOLATION，
/// RDP 会话对并发 GPU 实例敏感）——I 组像素渲染经此锁全局串行（combo_box.rs
/// 家规）；断言测试不渲染、不受影响。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

// ---------------------------------------------------------------------------
// 夹具
// ---------------------------------------------------------------------------

/// 基座枚举：前 4 变体绑定基座项集，第 5 变体不入集（C3 帧间程序置
/// 无效值载体——r4 §五裁定枚举变体数 ≥ 5）。
#[derive(Clone, Copy, PartialEq, Debug)]
enum Color {
    Red,
    Green,
    Blue,
    Saffron,
    /// 不入基座项集（C3 无命中载体）。
    Unbound,
}

/// 基座项集（40 头注逐字）：末项带前导空格——去前导空格匹配断言载体。
const ITEMS: [(Color, &str); 4] = [
    (Color::Red, "Red"),
    (Color::Green, "Green"),
    (Color::Blue, "Blue"),
    (Color::Saffron, " Saffron"),
];

/// placeholder（英文词——快照内置字体链家规，断言随同）。
const PLACEHOLDER: &str = "Select an item";

/// 调用方状态袋：双轨入参（selected / text——20-api §1 逐字）+ 双信号
/// **真值锁存**（selected_changed / submitted——模块注「帧纪律」节）：
/// 锁存 = 置 true / Some 后保留，直至下一个真值覆盖或调用方显式清零
/// （state_mut）——blur 提交信号帧后多帧推进仍可断言；断 false 的测试
/// 全数无前置真信号，无「早帧残留」误判面。
#[derive(Default)]
struct State {
    selected: Option<Color>,
    text: String,
    selected_changed: bool,
    submitted: Option<String>,
}

/// 基座 harness：320×240 dark，控件单实例纵排首位（T1 无多实例面）。
fn build_with(selected: Option<Color>, text: &str) -> egui_kittest::Harness<'static, State> {
    build_with_placeholder(selected, text, PLACEHOLDER, egui::Theme::Dark)
}

/// 占位串可换变体（T5 A4 窄向载体——窄本体要求占位串短于撑宽下限，
/// 基座 "Select an item" 自然宽 ≈136 会盖过窄向构造面；'static 约束 =
/// 闭包 move 进 builder 需常量生命周期）。主题参数贯穿单一构造源
/// （combo_box.rs build_with_theme 家族先例同法——T8 light 面复用，
/// dark 调用点行为零变化）。
fn build_with_placeholder(
    selected: Option<Color>,
    text: &str,
    placeholder: &'static str,
    theme: egui::Theme,
) -> egui_kittest::Harness<'static, State> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        // hover/pressed 淡入 0.083s 在 with_step_dt(1/60) 下需 ~7 步收敛
        // （button.rs 快照家规同款——run() 默认 max_steps 4 不够，超步即
        // panic；足步推进收敛）
        .with_max_steps(16)
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(theme)
        .with_step_dt(1.0 / 60.0)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            // egui 0.37 无 Context::style_mut，双主题同改走 all_styles_mut
            // （text_edit / number_box 家规——caret 闪烁关）
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, state: &mut State| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = egui_fluent2::editable_combo_box(
                        ui,
                        &mut state.selected,
                        &mut state.text,
                        placeholder,
                        ITEMS,
                    );
                    // 信号锁存（模块注「帧纪律」——真值保留至下个真值/显式清零）
                    if resp.selected_changed {
                        state.selected_changed = true;
                    }
                    if let Some(submit) = resp.submitted {
                        state.submitted = Some(submit.text);
                    }
                });
            },
            State {
                selected,
                text: text.to_owned(),
                ..State::default()
            },
        )
}

/// 基座夹具（40 头注）：4 项 + 选中 Green（text = "Green"——双轨一致态）。
fn build() -> egui_kittest::Harness<'static, State> {
    build_with(Some(Color::Green), "Green")
}

/// light harness（T8 light 面——I8/I9/I10 断言 + 快照 2 张载体）：基座
/// 夹具同构（4 项 + 选中 Green）仅主题换 Light（40 §二表 light 行——
/// `ecb-light-closed-rest` = light S0 选中 Green 逐字）。
fn build_light() -> egui_kittest::Harness<'static, State> {
    build_with_placeholder(Some(Color::Green), "Green", PLACEHOLDER, egui::Theme::Light)
}

/// 窄本体专用短项集（T5 A4 窄向——隔离撑宽预算链：基座 " Saffron" 项
/// galley 预算 ≈82 会顶穿 `COMBO_POPUP_MIN_WIDTH` 80 下限断言面；短项
/// 预算 ≈42 < 80 保断言精确。枚举值仅作 T 载体、label 与色名解耦）。
const SHORT_ITEMS: [(Color, &str); 4] = [
    (Color::Red, "A"),
    (Color::Green, "B"),
    (Color::Blue, "C"),
    (Color::Saffron, "D"),
];

/// 窄本体 harness（A4 窄向）：占位 "a"（自然宽 ≈58 被 `COMBO_MIN_WIDTH`
/// 钳到 64——占位串非空保 a11y 命名检查在位）+ SHORT_ITEMS；`None` + 空。
fn build_narrow() -> egui_kittest::Harness<'static, State> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_max_steps(16)
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(egui::Theme::Dark)
        .with_step_dt(1.0 / 60.0)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            |ui, state: &mut State| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::editable_combo_box(
                        ui,
                        &mut state.selected,
                        &mut state.text,
                        "a",
                        SHORT_ITEMS,
                    );
                });
            },
            State::default(),
        )
}

/// G8 二十项载体状态（40 头注 `Item 01..Item 20`——T = usize 序号）。
#[derive(Default)]
struct IndexState {
    selected: Option<usize>,
    text: String,
}

/// 二十项 harness（G8 搜索命中滚入载体）：项集 `Item 01..Item 20`，
/// `None` + 空；基座同构（snapshot_opts / blink 关 / step_dt 1/60）。
fn build_20() -> egui_kittest::Harness<'static, IndexState> {
    let items: Vec<(usize, String)> = (0..20).map(|i| (i, format!("Item {:02}", i + 1))).collect();
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_max_steps(16)
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(egui::Theme::Dark)
        .with_step_dt(1.0 / 60.0)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            move |ui, state: &mut IndexState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    egui_fluent2::editable_combo_box(
                        ui,
                        &mut state.selected,
                        &mut state.text,
                        PLACEHOLDER,
                        items.iter().map(|(v, l)| (*v, l.as_str())),
                    );
                });
            },
            IndexState::default(),
        )
}

/// G9 双实例载体状态（甲乙各一套 State——信号锁存各自独立）。
#[derive(Default)]
struct DualState {
    a: State,
    b: State,
}

/// 双实例 harness（G9 互斥载体）：**横排**（甲弹层与乙本体错位——纵排
/// 下甲弹层会盖住乙带区，点击乙带落甲弹层内 = 层外点击不成立，t2-r1
/// 几何预警同源）；甲 Green / 乙 Blue（探针 role+label 唯一定位载体）。
fn build_dual() -> egui_kittest::Harness<'static, DualState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_max_steps(16)
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(egui::Theme::Dark)
        .with_step_dt(1.0 / 60.0)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            |ui, state: &mut DualState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let ra = egui_fluent2::editable_combo_box(
                            ui,
                            &mut state.a.selected,
                            &mut state.a.text,
                            PLACEHOLDER,
                            ITEMS,
                        );
                        if ra.selected_changed {
                            state.a.selected_changed = true;
                        }
                        if let Some(submit) = ra.submitted {
                            state.a.submitted = Some(submit.text);
                        }
                        let rb = egui_fluent2::editable_combo_box(
                            ui,
                            &mut state.b.selected,
                            &mut state.b.text,
                            PLACEHOLDER,
                            ITEMS,
                        );
                        if rb.selected_changed {
                            state.b.selected_changed = true;
                        }
                        if let Some(submit) = rb.submitted {
                            state.b.submitted = Some(submit.text);
                        }
                    });
                });
            },
            DualState {
                a: State {
                    selected: Some(Color::Green),
                    text: "Green".to_owned(),
                    ..State::default()
                },
                b: State {
                    selected: Some(Color::Blue),
                    text: "Blue".to_owned(),
                    ..State::default()
                },
            },
        )
}

// ---------------------------------------------------------------------------
// 驱动 helpers（40 §二写法后置面——家族手法）
// ---------------------------------------------------------------------------

/// click 授焦（点击文本区 = U1 通道）：click 三事件 + run() 收敛——
/// press 帧授焦（20-api 难点表 #2），gained_focus 分支同帧承接。
fn focus_by_click(harness: &mut egui_kittest::Harness<'static, State>) {
    harness.get_by_role(Role::TextInput).click();
    harness.run();
}

/// 键入（40 D 组头注：type_text 整串注入——Event::Text 单帧批量语义
/// r3 实勘，勿拆逐字分帧）。泛型于 harness 状态袋（单实例载体共用
/// ——多实例走节点句柄直键入，见 G9）。
fn type_text<S>(harness: &mut egui_kittest::Harness<'static, S>, text: &str) {
    harness.get_by_role(Role::TextInput).type_text(text);
    harness.run_steps(1); // 键入帧
}

/// 框外点击失焦（text_edit / number_box 家族 blur_outside 同款帧序：
/// hover → press → release → 两帧收敛）。
fn blur_outside(harness: &mut egui_kittest::Harness<'static, State>) {
    let outside = egui::pos2(160.0, 220.0); // 320×240 窗口底部空白（框外层外）
    harness.hover_at(outside);
    harness.drag_at(outside); // press
    harness.drop_at(outside); // release → 点击语义 → 失焦（egui SurrenderFocusOn::Clicks——release 帧清焦）
    harness.run();
    harness.run();
}

/// ComboBox 探针 label（呈现值通道——a11y label，combo_box.rs 同法）。
fn probe_label(harness: &egui_kittest::Harness<'static, State>) -> Option<String> {
    harness.get_by_role(Role::ComboBox).accesskit_node().label()
}

/// 程序化选区直读（D3 通道——r2-I-6）：TextInput 节点 accesskit
/// raw_text_selection。anchor/focus 序归一化 (min, max)——accesskit
/// TextSelection 的 anchor = CCursorRange.secondary、focus = primary
/// （egui accesskit_text.rs L48-53），选区范围语义无向。
fn selection_range(harness: &egui_kittest::Harness<'static, State>) -> (usize, usize) {
    let node = harness.get_by_role(Role::TextInput);
    let accesskit = node.accesskit_node();
    let sel = accesskit
        .raw_text_selection()
        .expect("程序化选区应写入 accesskit 树（egui set_text_selection 通道——r2-I-6）");
    let anchor = sel.anchor.character_index;
    let focus = sel.focus.character_index;
    (anchor.min(focus), anchor.max(focus))
}

/// 带心（40 I 组头注：rect.right()−19——带几何中心，r1-M-8 标注统一，
/// 仍在带区 [right−34, right−4] 内）。y 取 center.y−9：**采样避让箭头
/// glyph 替换形**——兜底字体下 E70D 缺失字形的替换形在 center.y 行
/// （占 center−5..+3 行）与带心采样碰撞（实测像素为 glyph 混色非带底
/// 色，2026-11-24 探针实证）；center−9 行为带底色净空（带视觉区
/// [top+4, bottom−4] = center±12 内、距替换形上缘 4px），x 语义不变。
fn band_center(rect: egui::Rect) -> egui::Pos2 {
    egui::pos2(rect.right() - 19.0, rect.center().y - 9.0)
}

/// 本体采样点（40 I 组头注：left+3——描边内侧、文本区外侧）。
fn body_point(rect: egui::Rect) -> egui::Pos2 {
    egui::pos2(rect.left() + 3.0, rect.center().y)
}

/// I 组渲染（合成光标不入图 + wgpu 串行锁——combo_box.rs 家规）。
/// 调用前 harness 须已 run() 收敛（hover/pressed 淡入终态）。
fn render(harness: &mut egui_kittest::Harness<'static, State>) -> image::RgbaImage {
    harness.set_render_cursor(false);
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.render().expect("渲染成功")
}

/// 像素采样（float 坐标四舍五入——family 手法）。
fn px(img: &image::RgbaImage, x: f32, y: f32) -> [u8; 3] {
    let p = img.get_pixel(x.round() as u32, y.round() as u32);
    [p.0[0], p.0[1], p.0[2]]
}

/// 采样断言（对照色 = palette 槽位直引，不写字面值双份）。
fn assert_px(img: &image::RgbaImage, x: f32, y: f32, want: Color32, what: &str) {
    assert_eq!(px(img, x, y), [want.r(), want.g(), want.b()], "{what}");
}

// ---- T5 弹层域驱动 helpers（40 G 组头注约定落地）----

/// MenuItem 计数（层开合探针——items 在场/退场通道；G9 双实例下计数判
/// 「恰一套在场」非双开）。泛型于 harness 状态袋（基座/20 项/双实例
/// 三载体共用）。
fn item_count<S>(harness: &egui_kittest::Harness<'static, S>) -> usize {
    harness.query_all_by_role(Role::MenuItem).count()
}

/// 键按下（down+up 两事件——run_steps(1) 两帧跑完，down 帧为处理帧；
/// T1 键序列同法收敛成 helper）。
fn press_key<S>(harness: &mut egui_kittest::Harness<'static, S>, key: egui::Key) {
    harness.key_press(key);
    harness.run_steps(1);
}

/// 带心点击点（40 G 组头注：x = right−19、y = center.y——点击定位；与
/// I 组采样点 [`band_center`]（y 避让替换形 center.y−9）语义分工，
/// t2-r1/r2 裁定：点击落带判定不看采样避让）。
fn band_click_point(rect: egui::Rect) -> egui::Pos2 {
    egui::pos2(rect.right() - 19.0, rect.center().y)
}

/// 任意坐标点击（hover→press→release 四事件——带 / 弹层非项区等非节点
/// 定位面；坐标在排队时已定死，t2-r1 几何预警：调用前 harness 须已
/// run() 收敛、布局无在途变化）。
fn click_at<S>(harness: &mut egui_kittest::Harness<'static, S>, pos: egui::Pos2) {
    harness.hover_at(pos);
    harness.drag_at(pos);
    harness.drop_at(pos);
    harness.run();
}

/// F4 开层 + 层开门断言（40 G 组头注：键通道 case 先聚焦——调用前置；
/// 门 = MenuItem 计数，S2 功能缺失级红的第一落点）。
fn open_by_f4<S>(harness: &mut egui_kittest::Harness<'static, S>) {
    press_key(harness, egui::Key::F4);
    harness.run(); // 开层帧收敛（popup sizing pass）
    assert_eq!(
        item_count(harness),
        4,
        "S2 层开门：F4 开层后 4 项在场（开层不发生 = S2 功能缺失）"
    );
}

// ---------------------------------------------------------------------------
// A 组：几何（40 §一 A1-A3）
// ---------------------------------------------------------------------------

/// A1 本体 rect 高 == 32.0（COMBO_HEIGHT；TextInput 载体节点 rect——载体
/// 即本体，容差 0.5）。
#[test]
fn a1_body_height_is_combo_height() {
    let mut harness = build();
    harness.run();
    let rect = harness.get_by_role(Role::TextInput).rect();
    assert!(
        (rect.height() - egui_fluent2::COMBO_HEIGHT).abs() <= 0.5,
        "本体高 = COMBO_HEIGHT（实测 {}）",
        rect.height()
    );
}

/// A2 本体 rect 宽 ≥ 64.0（COMBO_MIN_WIDTH sanity 下限）；选中长 label
/// （Saffron）帧宽 > 64（自然宽公式非钉死下限）。
#[test]
fn a2_body_width_min_and_long_label() {
    let mut harness = build();
    harness.run();
    assert!(
        harness.get_by_role(Role::TextInput).rect().width() >= egui_fluent2::COMBO_MIN_WIDTH,
        "sanity 下限 = COMBO_MIN_WIDTH"
    );
    let mut harness = build_with(Some(Color::Saffron), " Saffron");
    harness.run();
    assert!(
        harness.get_by_role(Role::TextInput).rect().width() > 64.0,
        "选中长 label（Saffron）帧宽 > 64（自然宽公式生效）"
    );
}

/// A3 会话冻结宽（width_basis）：选中 Green 聚焦后键入长文本
/// `Customized Entry Text`——编辑会话期（S1）rect 宽 == 聚焦前宽（冻结）；
/// 失焦提交后（层关 + 未聚焦）rect 宽 > 冻结值（随 custom 呈现重算）。
#[test]
fn a3_session_width_frozen_then_recomputed() {
    let mut harness = build();
    harness.run();
    let frozen = harness.get_by_role(Role::TextInput).rect().width();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Customized Entry Text");
    let editing = harness.get_by_role(Role::TextInput).rect().width();
    assert!(
        (editing - frozen).abs() <= 0.5,
        "编辑会话期宽冻结（width_basis）：编辑 {editing} vs 聚焦前 {frozen}"
    );
    blur_outside(&mut harness);
    let recomputed = harness.get_by_role(Role::TextInput).rect().width();
    assert!(
        recomputed > frozen,
        "失焦提交后随 custom 呈现重算：{recomputed} vs 冻结值 {frozen}"
    );
}

/// A4 弹层宽两向：窄本体（宽 64）开层 → 弹层外宽 == `80.0`
/// （`COMBO_POPUP_MIN_WIDTH` 下限）；宽本体（Saffron 选中 >80）开层 →
/// 弹层外宽 == 本体宽（均容差 0.5；弹层外宽 = item rect 宽 + 沟 10 +
/// stroke 2 反推——combo 先例同法）。
///
/// 窄向专用夹具（build_narrow——占位 "a" + 短项集）：本体自然宽被
/// `COMBO_MIN_WIDTH` 钳到 64、短项撑宽预算 < 80——两向精确断言的载体
/// 隔离（基座 " Saffron" 项预算会顶穿 80 下限，见该夹具注）。
#[test]
fn a4_popup_width_clamp_and_match_body() {
    // 窄向：本体 64 → 弹层外宽钳到 80
    let mut harness = build_narrow();
    harness.run();
    let body = harness.get_by_role(Role::TextInput).rect();
    click_at(&mut harness, band_click_point(body)); // U3 开层
    assert_eq!(
        item_count(&harness),
        4,
        "前置：窄本体带点击开层（S2 功能缺失级）"
    );
    let item = harness.get_by_role_and_label(Role::MenuItem, "A").rect();
    assert!(
        (item.width() + 12.0 - egui_fluent2::COMBO_POPUP_MIN_WIDTH).abs() <= 0.5,
        "窄本体弹层外宽 == COMBO_POPUP_MIN_WIDTH 80（item {} + 12；下限钳制）",
        item.width()
    );

    // 宽向：Saffron 选中（本体 >80）→ 弹层外宽 == 本体宽
    let mut harness = build_with(Some(Color::Saffron), " Saffron");
    harness.run();
    let body = harness.get_by_role(Role::TextInput).rect();
    assert!(
        body.width() > egui_fluent2::COMBO_POPUP_MIN_WIDTH,
        "前置：宽本体 {} > 80（下限不触发）",
        body.width()
    );
    click_at(&mut harness, band_click_point(body)); // U3 开层
    assert_eq!(
        item_count(&harness),
        4,
        "前置：宽本体带点击开层（S2 功能缺失级）"
    );
    let item = harness
        .get_by_role_and_label(Role::MenuItem, " Saffron")
        .rect();
    assert!(
        (item.width() + 12.0 - body.width()).abs() <= 0.5,
        "宽本体弹层外宽 == 本体宽（item {} + 12 vs 本体 {}）",
        item.width(),
        body.width()
    );
}

// ---------------------------------------------------------------------------
// B 组：常量与新槽值（值前置逐字——50-plan §2 照抄块）
// ---------------------------------------------------------------------------

/// B1 新槽 + B2 组件常量（50-plan §2 值前置块逐字——值是决策，照抄防抄错；
/// 落地前「字段/常量不存在级」编译红）。
#[test]
fn b1_b2_new_slot_and_component_constants() {
    // ==== 权威值逐字（截断口径 tokens.md；B 组断言 + I 组采样比对源）====

    // B1 新槽（palette.rs——T3 落地前「字段不存在级」红）
    assert_eq!(
        egui_fluent2::DARK.combo_overlay_focused_pressed_bg,
        Color32::from_rgb(0x2D, 0x2F, 0x32),
    );
    assert_eq!(
        egui_fluent2::LIGHT.combo_overlay_focused_pressed_bg,
        Color32::from_rgb(0xE7, 0xE7, 0xE7),
    );

    // B2 组件常量（T3 落地前「常量不存在级」红）
    assert_eq!(egui_fluent2::EDITABLE_COMBO_OVERLAY_WIDTH, 30.0);
    assert_eq!(egui_fluent2::EDITABLE_COMBO_OVERLAY_MARGIN, 4.0);
    assert_eq!(egui_fluent2::EDITABLE_COMBO_OVERLAY_CORNER, 4.0);
    let m = egui_fluent2::EDITABLE_COMBO_TEXT_MARGIN;
    assert_eq!((m.left, m.right, m.top, m.bottom), (11, 38, 5, 6));
}

/// B3 消费现役常量在役锚（50-plan §2 逐字——防漂移，现役符号恒绿）。
#[test]
fn b3_consumed_combo_constants_in_service() {
    // B3 消费现役常量在役锚（防漂移——现役符号恒绿，随新件断言批入库）
    assert_eq!(egui_fluent2::COMBO_HEIGHT, 32.0);
    assert_eq!(egui_fluent2::COMBO_MIN_WIDTH, 64.0);
    assert_eq!(egui_fluent2::COMBO_POPUP_MIN_WIDTH, 80.0);
    assert_eq!(egui_fluent2::COMBO_MAX_DROPDOWN_HEIGHT, 504.0);
    assert_eq!(egui_fluent2::COMBO_ARROW_GLYPH_SIZE, 12.0);
    assert_eq!(egui_fluent2::COMBO_ARROW_MARGIN_RIGHT, 14.0);
}

// ---------------------------------------------------------------------------
// C 组：值模型（双轨不变式）
// ---------------------------------------------------------------------------

/// C1 初始一致态呈现：`selected = Some(Green)` + `text = "Green"` →
/// ComboBox 探针 label == "Green"。
#[test]
fn c1_initial_consistent_state_presentation() {
    let mut harness = build();
    harness.run();
    assert_eq!(probe_label(&harness).as_deref(), Some("Green"));
}

/// C2 T20 正向同步：帧间改 `selected = Some(Red)`（text 未动）→ 次帧
/// `text == "Red"` + 探针 label == "Red" + `selected_changed == false`
/// （caller 自改不回声——last-seen 同步不置信号，转写钉死）。
#[test]
fn c2_caller_selected_write_syncs_text_no_echo() {
    let mut harness = build();
    harness.run(); // settle（last-seen 初始同步）
    harness.state_mut().selected = Some(Color::Red);
    harness.run_steps(1); // T20 同步帧
    assert_eq!(harness.state().text, "Red", "T20 联动写 text");
    assert_eq!(
        probe_label(&harness).as_deref(),
        Some("Red"),
        "探针 label 同步"
    );
    assert!(!harness.state().selected_changed, "caller 自改不回声");
}

/// C3 T20 无命中不动作：帧间改 `selected = Some(第 5 变体)`（不入项集）
/// → `text` 不变、探针 label 不变（r4 §五：变体数 ≥ 5 承载）。
#[test]
fn c3_caller_unbound_selected_no_action() {
    let mut harness = build();
    harness.run();
    harness.state_mut().selected = Some(Color::Unbound);
    harness.run_steps(1);
    assert_eq!(harness.state().text, "Green", "无命中不动作（text 不变）");
    assert_eq!(
        probe_label(&harness).as_deref(),
        Some("Green"),
        "探针 label 不变"
    );
}

/// C4 改 text 不联动：帧间改 `text = "Custom"` → `selected` 仍
/// `Some(Green)` + `selected_changed == false`。
#[test]
fn c4_caller_text_write_keeps_selected() {
    let mut harness = build();
    harness.run();
    harness.state_mut().text = "Custom".to_owned();
    harness.run_steps(1);
    assert_eq!(
        harness.state().selected,
        Some(Color::Green),
        "改 text 不联动 selected"
    );
    assert!(!harness.state().selected_changed);
}

/// C5 自定义值判定式呈现：`selected = None` + `text = "Custom"` → 探针
/// label == "Custom"（非 hint）。
#[test]
fn c5_custom_value_presentation() {
    let mut harness = build_with(None, "Custom");
    harness.run();
    assert_eq!(probe_label(&harness).as_deref(), Some("Custom"));
}

/// C6 空态 hint：`None` + `""` → 探针 label == placeholder 文本。
#[test]
fn c6_empty_state_shows_placeholder() {
    let mut harness = build_with(None, "");
    harness.run();
    assert_eq!(probe_label(&harness).as_deref(), Some(PLACEHOLDER));
}

// ---------------------------------------------------------------------------
// D 组：编辑链（帧批量语义——40 D 组头注：type_text 整串单帧注入）
// ---------------------------------------------------------------------------

/// D1 U1 点击进编辑（r3-I-8 采官方——**无文本覆盖**）：`text = "junk"`
/// （S0 呈现乱值）+ 选中 Green → click TextInput → `has_focus == true` +
/// `text == "junk"`（**原样保留**——全选高亮；搜索未命中 nav 清；官方
/// OnGotFocus = SelectAll + ProcessSearch，无覆盖动作）。
#[test]
fn d1_click_focus_preserves_unmatched_text() {
    let mut harness = build_with(Some(Color::Green), "junk");
    focus_by_click(&mut harness);
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "click 即授焦（U1——press 帧授焦）"
    );
    assert_eq!(
        harness.state().text,
        "junk",
        "未命中文本原样保留（无文本覆盖——官方 OnGotFocus = SelectAll + ProcessSearch，r3-I-8）"
    );
}

/// D1b Tab 聚焦入（U2 通道——r1-M-4 补载体）：基座夹具新建 harness 起手
/// （r4-M-31③ 勘正措辞）key Tab → TextInput `has_focus == true` +
/// `text == "Green"`（与 D1 同分支的独立通道验证——focus 搜索命中等值
/// 早退，文本保持）。
#[test]
fn d1b_tab_focus_equal_value_early_exit() {
    let mut harness = build();
    harness.key_press(egui::Key::Tab);
    harness.run_steps(1); // 聚焦帧
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "Tab 聚焦入（U2 通道）"
    );
    assert_eq!(
        harness.state().text,
        "Green",
        "focus 搜索命中等值早退，文本保持"
    );
}

/// D1c 跨项搜索登记（r3-I-8 官方链）：`text = "Red"` + 选中 Green →
/// 聚焦（focus 搜索命中 → nav 登记 Red——写回等值早退 text 保持）→
/// click 层外失焦 → `selected == Some(Red)` + `selected_changed == true`
/// （提交走 nav 分支——官方 focus 登记、blur 提交换选直译）+
/// `submitted == None` + `text == "Red"`。
#[test]
fn d1c_cross_item_search_registers_on_focus_commits_on_blur() {
    let mut harness = build_with(Some(Color::Green), "Red");
    focus_by_click(&mut harness);
    assert_eq!(
        harness.state().text,
        "Red",
        "前置：等值早退 text 保持（nav 登记 Red）"
    );
    blur_outside(&mut harness);
    assert_eq!(
        harness.state().selected,
        Some(Color::Red),
        "blur 提交走 nav 分支换选（官方 focus 登记、blur 提交换选直译）"
    );
    assert!(harness.state().selected_changed, "选中轨变化信号");
    assert_eq!(harness.state().submitted, None, "nav 分支不发 submitted");
    assert_eq!(harness.state().text, "Red");
}

/// D2 全选同步：D1 后键入 `"X"` → `text == "X"`（整串替换 = SelectAll
/// 可观察证明）。
#[test]
fn d2_typing_replaces_select_all() {
    let mut harness = build_with(Some(Color::Green), "junk");
    focus_by_click(&mut harness);
    type_text(&mut harness, "X");
    assert_eq!(harness.state().text, "X", "整串替换 = SelectAll 可观察证明");
}

/// D3 前缀补全写回与选区（**正案面**——T2 探针结论前先写；降档时 T2
/// 任务内改写，r1-M-7）：聚焦全选后键入 `"Bl"` → `text == "Blue"` +
/// `selected` 仍 `Some(Green)`（补全不提交）+ 程序化选区 == [2, 4)
/// （读通道 = raw_text_selection 直读——r2-I-6）。
#[test]
fn d3_prefix_completion_writes_suffix_selection() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Bl");
    assert_eq!(harness.state().text, "Blue", "前缀命中整串写回");
    assert_eq!(harness.state().selected, Some(Color::Green), "补全不提交");
    assert_eq!(
        selection_range(&harness),
        (2, 4),
        "后缀选区 [2, 4)（raw_text_selection 直读——r2-I-6）"
    );
}

/// D4 续键入整段替换（**正案面**）：D3 后键入 `"a"` → `text == "Bla"`
/// （选区段替换——非 `"Bluea"` 追加；降档时 == `"Bluea"` 勘正申报）。
#[test]
fn d4_continued_typing_replaces_selection() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Bl");
    assert_eq!(harness.state().text, "Blue", "前置：D3 补全在档");
    type_text(&mut harness, "a");
    assert_eq!(harness.state().text, "Bla", "选区段替换（非 Bluea 追加）");
}

/// D5 Backspace 精确匹配（防卡住，**正案面**）：键入 `"Gre"`（补全
/// `"Green"`）→ Backspace → `text == "Gre"`（正案选区删除；**不回写
/// `"Green"`**——精确匹配无命中不补全；降档时 == `"Gree"` 勘正申报）。
#[test]
fn d5_backspace_exact_match_no_recompletion() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Gre");
    assert_eq!(harness.state().text, "Green", "前置：补全 Green 在档");
    harness.key_press(egui::Key::Backspace);
    harness.run_steps(1);
    assert_eq!(
        harness.state().text,
        "Gre",
        "精确匹配无命中不补全（防补全卡住——官方 L4098-4107 直译）"
    );
}

/// D6 S1 键入不开层：聚焦键入 `"Gr"` → MenuItem 节点零在场（层关）+
/// `text == "Green"`。
#[test]
fn d6_typing_does_not_open_layer() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Gr");
    assert!(
        harness.query_by_role(Role::MenuItem).is_none(),
        "MenuItem 节点零在场（层关——键入不开层，官方 ProcessSearch 层开门直译）"
    );
    assert_eq!(harness.state().text, "Green");
}

/// D7 S2 键入不收缩：开层键入 `"Bl"` → 四项全在场（a11y 计数 == 4）+
/// `text == "Blue"`（弹层恒全量——键入只做原位补全 + 命中高亮，官方
/// `if (isDropDownOpen)` 层开门直译，非 ASB 过滤形态）。
#[test]
fn d7_open_layer_typing_does_not_collapse() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    type_text(&mut harness, "Bl");
    assert_eq!(
        item_count(&harness),
        4,
        "S2 键入不收缩：四项全在场（恒全量弹层——键入不开过滤）"
    );
    assert_eq!(harness.state().text, "Blue", "前缀补全写回照常");
}

/// D8 匹配规范化：键入 `"sa"` → `text == " Saffron"`（前导空格项命中、
/// 整串写回）；键入 `"BL"` → `text == "Blue"`（大小写不敏感）。
#[test]
fn d8_match_normalization_trim_start_case_insensitive() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "sa");
    assert_eq!(
        harness.state().text,
        " Saffron",
        "前导空格项命中、整串写回（去前导空格匹配、写回取未截断串）"
    );
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "BL");
    assert_eq!(harness.state().text, "Blue", "大小写不敏感");
}

// ---------------------------------------------------------------------------
// E 组：提交链（E6-E9 归 T5）
// ---------------------------------------------------------------------------

/// E1 同项提交无信号：选中 Green → 聚焦键入 `"Gre"`（补全 nav 登记）→
/// Enter → `selected` 仍 `Some(Green)` + `selected_changed == false` +
/// `submitted == None` + `has_focus == true`（重聚焦）。
#[test]
fn e1_same_value_commit_silent_and_refocused() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Gre");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(1); // down 帧 = 提交信号帧（锁存保 up 帧不冲）
    assert_eq!(
        harness.state().selected,
        Some(Color::Green),
        "同项提交选中不变"
    );
    assert!(!harness.state().selected_changed, "同值提交无选中轨信号");
    assert_eq!(
        harness.state().submitted,
        None,
        "nav 命中分支不发 submitted"
    );
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "Enter 重聚焦（提交后保持编辑态——ECB-Enter 语义，官方 commit 不收拢直译）"
    );
}

/// E1b 换项提交：聚焦键入 `"Bl"` → Enter → `selected == Some(Blue)` +
/// `selected_changed == true` + `submitted == None` + `text == "Blue"`。
#[test]
fn e1b_switch_commit_reports_selected_changed() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Bl");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(1);
    assert_eq!(harness.state().selected, Some(Color::Blue));
    assert!(harness.state().selected_changed, "换项提交置选中轨信号");
    assert_eq!(harness.state().submitted, None);
    assert_eq!(harness.state().text, "Blue");
}

/// E2 自定义值提交（从选中出发——双信号并存）：选中 Green → 聚焦键入
/// `"Custom"`（无命中）→ Enter → `selected == None` + `text ==
/// "Custom"` + `submitted == Some{text: "Custom"}` + `selected_changed
/// == true`（Some→None 清选与 submitted 并存——官方双事件直译）。
#[test]
fn e2_custom_value_commit_from_selected_dual_signal() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Custom");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(1);
    assert_eq!(harness.state().selected, None, "Some→None 清选");
    assert_eq!(harness.state().text, "Custom", "未命中 text 保留（权威）");
    assert_eq!(
        harness.state().submitted.as_deref(),
        Some("Custom"),
        "submitted = Some（载荷 text）"
    );
    assert!(
        harness.state().selected_changed,
        "双信号并存（官方 put_SelectedItem + TextSubmitted 双事件直译）"
    );
}

/// E2b 自定义值提交（从空出发）：`None` + `""` → 聚焦键入 `"Custom"`
/// → Enter → `submitted == Some` + `selected_changed == false`。
#[test]
fn e2b_custom_value_commit_from_empty() {
    let mut harness = build_with(None, "");
    focus_by_click(&mut harness);
    type_text(&mut harness, "Custom");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(1);
    assert_eq!(harness.state().submitted.as_deref(), Some("Custom"));
    assert!(
        !harness.state().selected_changed,
        "从空出发：selected 恒 None 无选中轨变化"
    );
}

/// E3 失焦提交：聚焦键入 `"Custom"` → click 层外空白 → `submitted ==
/// Some` + `selected == None` + `has_focus == false`（与 E2 同例程
/// 双通道同值）。
#[test]
fn e3_blur_commit_same_routine() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Custom");
    blur_outside(&mut harness);
    assert_eq!(
        harness.state().submitted.as_deref(),
        Some("Custom"),
        "blur 提交与 E2 同例程（信号锁存——信号帧后多帧推进仍可断言）"
    );
    assert_eq!(harness.state().selected, None);
    assert!(
        !harness.get_by_role(Role::TextInput).is_focused(),
        "失焦落 S0"
    );
}

/// E4 未编辑不误报（防误报门）：选中 Green → 聚焦（无键入）→ click
/// 层外 → `submitted == None` + `selected_changed == false` +
/// `text == "Green"`（官方对位 = focus 搜索同串早退 + nav 登记使提交
/// 走选中分支亦无信号——两机制殊途同归，r3-I-8；session_text 门为二道
/// 保险，断言值不变）。
#[test]
fn e4_no_edit_no_false_submit() {
    let mut harness = build();
    focus_by_click(&mut harness);
    blur_outside(&mut harness);
    assert_eq!(harness.state().submitted, None, "未编辑不误报（防误报门）");
    assert!(!harness.state().selected_changed);
    assert_eq!(harness.state().text, "Green");
}

/// E5 空白提交门：聚焦后全选替换为 `" "`（空格）→ 失焦 → `submitted
/// == None` + `text == "Green"`（回填呈现值）+ `selected` 仍
/// `Some(Green)`。
#[test]
fn e5_blank_submit_gate_refills_presentation() {
    let mut harness = build();
    focus_by_click(&mut harness); // 全选在场
    type_text(&mut harness, " "); // 全选替换为空格
    blur_outside(&mut harness);
    assert_eq!(
        harness.state().submitted,
        None,
        "空白提交门：不发 submitted"
    );
    assert_eq!(harness.state().text, "Green", "回填呈现值");
    assert_eq!(harness.state().selected, Some(Color::Green), "选中保持");
}

/// E6 点弹层项（选择即提交）：聚焦开层 → click `"Blue"` MenuItem →
/// `selected == Some(Blue)` + `text == "Blue"` + `submitted == None` +
/// `selected_changed == true` + 层关（MenuItem 退场）+ `has_focus ==
/// true`（重聚焦抑制位）。构造聚焦前置随 G 组头注约定（U1/U2 通道
/// ——t2-r1 Minor-6④ / r4 M-31② 承接）。
#[test]
fn e6_item_click_selects_commits_and_closes() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    harness
        .get_by_role_and_label(Role::MenuItem, "Blue")
        .click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(Color::Blue),
        "点项选择即提交"
    );
    assert_eq!(harness.state().text, "Blue", "label 写回");
    assert_eq!(
        harness.state().submitted,
        None,
        "选择即提交不发 submitted（官方 L1339 选中路径直译）"
    );
    assert!(harness.state().selected_changed, "选中轨变化信号");
    assert_eq!(item_count(&harness), 0, "层关（MenuItem 退场）");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "重聚焦抑制位（U13 refocus——ASB 点项先例同法）"
    );
}

/// E7 导航后提交走选中路径：空态聚焦 → F4 开层 → ↓（`text == "Red"`）→
/// Enter → `selected == Some(Red)` + `submitted == None`（官方「导航后
/// 提交不发 TextSubmitted」直译）。聚焦前置 = S0 裸态 F4 不可达（G 组
/// 头注——t2-r1 Minor-6④ / r4 M-31② 承接）。
#[test]
fn e7_nav_then_enter_commits_selected_path() {
    let mut harness = build_with(None, "");
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    press_key(&mut harness, egui::Key::ArrowDown);
    assert_eq!(harness.state().text, "Red", "nav 高亮项写回（-1+1 落 0）");
    press_key(&mut harness, egui::Key::Enter);
    assert_eq!(
        harness.state().selected,
        Some(Color::Red),
        "导航后提交走选中路径"
    );
    assert_eq!(
        harness.state().submitted,
        None,
        "导航提交不发 TextSubmitted（官方直译）"
    );
}

/// E8 层开 Enter 关层提交：聚焦开层 → 键入 `"Custom"` → Enter →
/// `submitted == Some` + 层关 + `has_focus == true`（U10——egui 单行
/// Enter 丢焦内建 + lost_focus 同帧分支承接）。聚焦前置随 G 组头注
/// （t2-r1 Minor-6④ / r4 M-31② 承接）。
#[test]
fn e8_open_layer_enter_submits_and_closes() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    type_text(&mut harness, "Custom");
    press_key(&mut harness, egui::Key::Enter);
    assert_eq!(
        harness.state().submitted.as_deref(),
        Some("Custom"),
        "层开 Enter 提交（U10——关层同帧）"
    );
    assert_eq!(item_count(&harness), 0, "层关");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "Enter 重聚焦编辑面（ECB-Enter 语义）"
    );
}

/// E9 收尾全选统一（官方尾段恒全选直译——r1-I-3）：E1b / E6 / F2 三
/// 路径收尾后各键入 `"X"` → `text == "X"`（全选整段替换证明——与 D2
/// 同法，规避选区读通道依赖；官方 L2585 提交尾段 + L1339 点项路径）。
#[test]
fn e9_tail_select_all_across_three_commit_paths() {
    // 路径一 E1b（换项提交——关闭域绿基线面）
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Bl");
    press_key(&mut harness, egui::Key::Enter);
    assert_eq!(
        harness.state().selected,
        Some(Color::Blue),
        "前置：E1b 在档"
    );
    type_text(&mut harness, "X");
    assert_eq!(
        harness.state().text,
        "X",
        "E9: E1b 路径收尾全选（整段替换）"
    );

    // 路径二 E6（点弹层项提交）
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    harness
        .get_by_role_and_label(Role::MenuItem, "Blue")
        .click();
    harness.run();
    assert_eq!(harness.state().selected, Some(Color::Blue), "前置：E6 在档");
    type_text(&mut harness, "X");
    assert_eq!(
        harness.state().text,
        "X",
        "E9: E6 路径收尾全选（官方 L1339 选中变化路径恒全选）"
    );

    // 路径三 F2（S2 Escape 还原——refocus + 尾段全选）
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    type_text(&mut harness, "Custom");
    press_key(&mut harness, egui::Key::Escape);
    assert_eq!(harness.state().text, "Green", "前置：F2 还原在档");
    type_text(&mut harness, "X");
    assert_eq!(
        harness.state().text,
        "X",
        "E9: F2 路径收尾全选（restore 尾段全选）"
    );
}

/// E10 custom 重发抑制（引用等值门——r2-I-7）：E2 之后 → click 层外
/// （无编辑失焦）→ `submitted == None`（text == custom 引用 → 门命中
/// 抑制——官方 L2495-2503 直译；v2 的 session_text 门盖不住该路径）+
/// `selected == None` 保持。
#[test]
fn e10_custom_resubmit_suppressed_by_ref_gate() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Custom");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(1);
    assert_eq!(
        harness.state().submitted.as_deref(),
        Some("Custom"),
        "前置：E2 提交在档"
    );
    harness.state_mut().submitted = None; // 锁存显式清零（复测前置——模块注「帧纪律」）
    blur_outside(&mut harness);
    assert_eq!(
        harness.state().submitted,
        None,
        "ref 等值门命中抑制（官方 L2495-2503 直译——无编辑再失焦不重发）"
    );
    assert_eq!(harness.state().selected, None, "selected 保持 None");
}

/// E10b nav 提交后无编辑失焦重发（官方 quirk 钉死——r2-I-7 两态同构，
/// 勿当 bug 修）：E1b 之后 → click 层外（无编辑失焦）→ `submitted ==
/// Some{text: "Blue"}`（官方导航索引未设 + 搜索串持存去重 + 引用空三
/// 条件叠加重发；设计 session_text 门同构重发——两态一致）。
#[test]
fn e10b_nav_commit_resubmit_quirk_pinned() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Bl");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(1);
    assert_eq!(
        harness.state().selected,
        Some(Color::Blue),
        "前置：E1b 换项提交在档"
    );
    assert_eq!(
        harness.state().submitted,
        None,
        "前置：nav 提交不发 submitted（锁存空——失焦重发无早值残留）"
    );
    blur_outside(&mut harness);
    assert_eq!(
        harness.state().submitted.as_deref(),
        Some("Blue"),
        "nav 提交后无编辑失焦官方重发（quirk 钉死——设计 session_text 门同构，勿当 bug 修）"
    );
}

// ---------------------------------------------------------------------------
// F 组：还原链（r1-C-1 门模型 + r2-C-2 尾段勘正——门只盖选中轨回退，
// 尾段文本回写/全选/锚重置无条件照跑；F2/F4b/F4c 归 T5）
// ---------------------------------------------------------------------------

/// F1 门关尾段回写（官方 F1 场景直译——r2-C-2 翻正，构造同 v2 仅断言
/// 值替换）：初始 `selected = Some(Green)` + `text = "Green"`（无事件态
/// ——门关）→ 聚焦键入 `"Custom"` → Escape → **选中轨不还原**（门关），
/// 尾段照跑：`text == "Green"`（回写选中项呈现值——键入值丢弃，官方
/// get_SelectedItem → put_Text）+ `selected == Some(Green)` + 双信号
/// false + `has_focus == false`（egui 清焦落 S0——载体差异申报）。
#[test]
fn f1_gate_closed_escape_tail_rewrites_presentation() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Custom");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(1); // down 帧 = restore 帧
    assert_eq!(
        harness.state().text,
        "Green",
        "尾段回写选中项呈现值（键入值丢弃——官方 get_SelectedItem → put_Text）"
    );
    assert_eq!(
        harness.state().selected,
        Some(Color::Green),
        "门关：选中轨不还原（r2-C-2——门只盖选中轨回退）"
    );
    assert!(!harness.state().selected_changed, "双信号 false");
    assert_eq!(harness.state().submitted, None, "双信号 false");
    assert!(
        !harness.get_by_role(Role::TextInput).is_focused(),
        "egui 清焦落 S0（S1 Escape 不回置——载体差异申报）"
    );
}

/// F1b 提交后接 Escape 尾段回写（E1b 子条——E6 子条归 T5）：E1b（换项
/// 提交——提交即重置锚）→ 继续键入 `"Custom"` → Escape →
/// `text == "Blue"`（回写当帧选中呈现值——选中轨不还原）。
#[test]
fn f1b_post_commit_escape_tail_rewrites() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Bl");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(1);
    assert_eq!(
        harness.state().selected,
        Some(Color::Blue),
        "前置：E1b 提交即重置还原锚（门关）"
    );
    type_text(&mut harness, "Custom"); // 提交后保持编辑态——全选整段替换
    harness.key_press(egui::Key::Escape);
    harness.run_steps(1);
    assert_eq!(
        harness.state().text,
        "Blue",
        "尾段回写当帧选中呈现值（提交后锚已重置——门关不还原选中轨，r2-C-2）"
    );
    assert_eq!(harness.state().selected, Some(Color::Blue), "选中轨不还原");
}

/// F1b 提交后接 Escape 尾段回写（**E6 子条**——U13/U15 后接 Escape 双
/// 路径覆盖之二）：E6（点项提交，selected Blue——提交即重置锚）→ 继续
/// 键入 `"Custom"` → Escape → `text == "Blue"`（回写当帧选中呈现值——
/// 选中轨不还原）。
#[test]
fn f1b_e6_item_commit_then_escape_tail_rewrites() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    harness
        .get_by_role_and_label(Role::MenuItem, "Blue")
        .click();
    harness.run();
    assert_eq!(
        harness.state().selected,
        Some(Color::Blue),
        "前置：E6 点项提交在档（提交即重置还原锚——门关）"
    );
    type_text(&mut harness, "Custom"); // 点项收尾全选——整段替换
    press_key(&mut harness, egui::Key::Escape);
    assert_eq!(
        harness.state().text,
        "Blue",
        "尾段回写当帧选中呈现值（门关不还原选中轨——r2-C-2）"
    );
    assert_eq!(harness.state().selected, Some(Color::Blue), "选中轨不还原");
}

/// F2 S2 Escape 门开还原（观察面不变——r2 已核）：选中 Green → 聚焦 →
/// F4 开层（门关时登记锚 = Green——U4 开层帧门卫登记）→ 键入
/// `"Custom"` → Escape → 层关 + `text == "Green"`（选中轨还原 + 尾段
/// 回写目标一致）+ `selected == Some(Green)` + `has_focus == true`
/// （refocus + 抑制位）+ `submitted == None`。
#[test]
fn f2_open_layer_escape_restores_anchor() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    type_text(&mut harness, "Custom");
    press_key(&mut harness, egui::Key::Escape);
    assert_eq!(item_count(&harness), 0, "层关（U11 关层）");
    assert_eq!(
        harness.state().text,
        "Green",
        "选中轨还原 + 尾段回写目标一致（门开——开层帧登记锚 Green）"
    );
    assert_eq!(harness.state().selected, Some(Color::Green), "还原到锚值");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "refocus + 抑制位（U11——egui 清焦后显式回置，ASB esc_now 先例同构）"
    );
    assert_eq!(harness.state().submitted, None, "restore 全程不发信号");
}

/// F3 关态程序置有效索引——补 commit 重置门（r2-I-4 官方实走 + r3-I-9
/// 补 nav 链）：初始 Some(Green)（门关）→ 帧间 caller 改
/// `selected = Some(Red)`（T20：text 同步 "Red" + nav 槽登记 Red + 门关
/// 登记旧值 Green 门开 + 关态补 commit = §5.2 全例程——尾段重置、门终态
/// 关锚清，官方 L1336/L1352-1357）→ 聚焦键入 junk → Escape →
/// **不还原**（门关）+ 尾段：`text == "Red"`（回写当帧选中呈现值）+
/// `selected == Some(Red)` + 双信号 false。
#[test]
fn f3_closed_programmatic_commit_resets_gate() {
    let mut harness = build();
    harness.run(); // settle（last-seen 初始同步）
    harness.state_mut().selected = Some(Color::Red);
    harness.run_steps(1); // T20 全例程帧
    assert_eq!(
        harness.state().text,
        "Red",
        "前置：T20 同步 text（nav 槽登记 + 补 commit 门终态关——r3-I-9）"
    );
    focus_by_click(&mut harness);
    type_text(&mut harness, "junk");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(1);
    assert_eq!(
        harness.state().text,
        "Red",
        "尾段回写当帧选中呈现值（门关——T20 补 commit 已无条件重置锚）"
    );
    assert_eq!(
        harness.state().selected,
        Some(Color::Red),
        "不还原（门关——关态补 commit 重置门，L1352-1357）"
    );
    assert!(!harness.state().selected_changed, "双信号 false");
    assert_eq!(harness.state().submitted, None, "双信号 false");
}

/// F4 门关尾段清空（r2-C-2 翻正）：`None` + `text = "Custom0"` → 聚焦
/// 键入 `"zzz"` → Escape → 尾段：`text == ""`（SelectedItem 空 →
/// put_Text(null) 清空——官方 L2587-2592 路径，键入值与原文本均丢弃）+
/// `selected == None`。
#[test]
fn f4_gate_closed_tail_clears_without_selection() {
    let mut harness = build_with(None, "Custom0");
    focus_by_click(&mut harness);
    type_text(&mut harness, "zzz");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(1);
    assert_eq!(
        harness.state().text,
        "",
        "尾段清空（SelectedItem 空 → put_Text(null)——官方 L2587-2592，键入值与原文本均丢弃）"
    );
    assert_eq!(harness.state().selected, None);
}

/// F4b custom 引用回退（观察面不变——r2 已核）：E2 之后（custom 提交已
/// 登记引用 `"Custom"`）→ F4 开层（锚 = 无选中；E2 尾已重聚焦——聚焦
/// 步 moot）→ 键入 junk → Escape → `text == "Custom"`（选中轨无回退 +
/// 尾段回写引用文本——官方 L2452-2468 路径）+ `selected == None` +
/// `has_focus == true`。
#[test]
fn f4b_custom_ref_fallback_on_open_escape() {
    let mut harness = build();
    focus_by_click(&mut harness);
    type_text(&mut harness, "Custom");
    press_key(&mut harness, egui::Key::Enter);
    assert_eq!(
        harness.state().submitted.as_deref(),
        Some("Custom"),
        "前置：E2 custom 提交在档（引用登记，锚重置不清——持久）"
    );
    assert_eq!(harness.state().selected, None, "前置：E2 清选在档");
    open_by_f4(&mut harness);
    type_text(&mut harness, "junk");
    press_key(&mut harness, egui::Key::Escape);
    assert_eq!(
        harness.state().text,
        "Custom",
        "门开 + 锚为无选中 → 回退 custom 引用文本（官方 L2452-2468）"
    );
    assert_eq!(harness.state().selected, None, "选中轨无回退");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "refocus + 抑制位（U11）"
    );
}

/// F4c 空态还原清空（观察面不变——r2 已核）：`None` + `""`（引用无）→
/// 聚焦 → F4 开层 → 键入 junk → Escape → `text == ""`（清空——官方
/// SelectedItem 空清文本路径 L2587-2592）+ `selected == None` +
/// `has_focus == true`。
#[test]
fn f4c_empty_state_escape_clears_text() {
    let mut harness = build_with(None, "");
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    type_text(&mut harness, "junk");
    press_key(&mut harness, egui::Key::Escape);
    assert_eq!(
        harness.state().text,
        "",
        "门开 + 锚为无选中 + 引用无 → 清空（官方 L2587-2592）"
    );
    assert_eq!(harness.state().selected, None);
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "refocus + 抑制位（U11）"
    );
}

// ---------------------------------------------------------------------------
// G 组：S2 域（40 §一 G1-G12 全量）
//
// 开层构造前置（40 G 组头注——r1-M-5）：键通道 case 先聚焦（click 文本区
// / Tab——U1/U2 通道），S0 裸态键通道不可达（U4/U5 只列 S1/S2）；带心
// 点击点 = 本体 (right−19, center.y)（带几何中心——仍在带区
// [right−34, right−4] 内；与 I 组采样点 y 偏让语义分工，见
// band_click_point 注）。t2-r1 几何预警承接：kittest click 以排队时旧
// rect 中心取点——本组逐测试核对点击坐标与控件宽，带外/弹层缘点击一律
// 显式坐标定位（click_at），不依赖节点中心惯性。
// ---------------------------------------------------------------------------

/// G1 四开层通道（各独立 case，均断言 items 在场 + `has_focus == true`）：
/// (a) S0 click 带；(b) S1 ↓；(c) S1 ↑；(d) S1 F4；Alt 变体抽测一条
/// （Alt+↓——官方 ↑↓ × Alt 四组合全开层，r1-M-6）。
#[test]
fn g1_four_open_channels_and_alt_variant() {
    // (a) S0 click 带（hover_at + click 带心）
    let mut harness = build();
    harness.run();
    let band = band_click_point(harness.get_by_role(Role::TextInput).rect());
    click_at(&mut harness, band);
    assert_eq!(item_count(&harness), 4, "G1(a): 带点击开层");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "G1(a): 开层授焦（点击 TextEdit 载体白得——官方开层焦点入文本框）"
    );

    // (b) S1 ↓
    let mut harness = build();
    focus_by_click(&mut harness);
    press_key(&mut harness, egui::Key::ArrowDown);
    harness.run();
    assert_eq!(item_count(&harness), 4, "G1(b): S1 ↓ 开层");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "G1(b): 焦点恒在编辑面"
    );

    // (c) S1 ↑
    let mut harness = build();
    focus_by_click(&mut harness);
    press_key(&mut harness, egui::Key::ArrowUp);
    harness.run();
    assert_eq!(item_count(&harness), 4, "G1(c): S1 ↑ 开层");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "G1(c): 焦点恒在编辑面"
    );

    // (d) S1 F4
    let mut harness = build();
    focus_by_click(&mut harness);
    press_key(&mut harness, egui::Key::F4);
    harness.run();
    assert_eq!(item_count(&harness), 4, "G1(d): S1 F4 开层");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "G1(d): 焦点恒在编辑面"
    );

    // Alt 变体抽测：S1 Alt+↓ 开层（键事件带修饰、消费加 ALT 档同构官方
    // L2842-2849——r3-M-19 裁定采；kittest key_press_modifiers 注入）
    let mut harness = build();
    focus_by_click(&mut harness);
    harness.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
    harness.run_steps(1);
    harness.run();
    assert_eq!(item_count(&harness), 4, "G1: Alt+↓ 开层（ALT 修饰档）");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "G1(Alt): 焦点恒在编辑面"
    );
}

/// G2 F4 关向提交（U5 开合切换）：开层键入 `"Custom"` → F4 → 层关 +
/// `submitted == Some`（关向与 overlay 带同规——提交不还原）。
#[test]
fn g2_f4_close_direction_commits() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    type_text(&mut harness, "Custom");
    press_key(&mut harness, egui::Key::F4);
    assert_eq!(item_count(&harness), 0, "层关（F4 开合切换关向）");
    assert_eq!(
        harness.state().submitted.as_deref(),
        Some("Custom"),
        "关向提交（与 overlay 带同规——提交不还原）"
    );
    assert_eq!(harness.state().selected, None, "custom 值提交清选");
}

/// G3 nav clamp：空态开层 → ↓×5 → `text == " Saffron"`（尾）→ 再 ↓ →
/// 仍 `" Saffron"`；↑×5 → `text == "Red"`（0）→ 再 ↑ → 仍 `"Red"`
/// （不循环不回落——官方 clamp，与 ASB 边界回落两正源勿互推）。
#[test]
fn g3_nav_clamps_at_both_ends() {
    let mut harness = build_with(None, "");
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    for _ in 0..5 {
        press_key(&mut harness, egui::Key::ArrowDown);
    }
    assert_eq!(harness.state().text, " Saffron", "↓×5 落尾项（不循环）");
    press_key(&mut harness, egui::Key::ArrowDown);
    assert_eq!(harness.state().text, " Saffron", "尾处 ↓ 不动（clamp）");
    for _ in 0..5 {
        press_key(&mut harness, egui::Key::ArrowUp);
    }
    assert_eq!(harness.state().text, "Red", "↑×5 落首项（不回落）");
    press_key(&mut harness, egui::Key::ArrowUp);
    assert_eq!(harness.state().text, "Red", "0 处 ↑ 不动（clamp）");
}

/// G4 nav 起点（r1-I-1 勘正口径——无选中/custom 起点两向均钳 0）：
/// 选中 Green 开层 → ↓ → `"Blue"`（选中下一项）、↑ → `"Red"`（上一项）；
/// custom 态开层 → ↓ → `"Red"`（-1+1 落 0）、↑ → `"Red"`（-2 钳 0——
/// 官方 L2882 直译）；Alt 修饰档抽测一条：层开 Alt+↓ → `"Blue"`（与无
/// 修饰 ↓ 同步进位——r3-M-19 裁定采）。
#[test]
fn g4_nav_starting_points_and_alt_nav() {
    // 选中 Green 起点：↓ → Blue / ↑ → Red（两独立 case——nav 起点 = 选中项）
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    press_key(&mut harness, egui::Key::ArrowDown);
    assert_eq!(
        harness.state().text,
        "Blue",
        "选中下一项（起点 = Green 索引 1）"
    );
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    press_key(&mut harness, egui::Key::ArrowUp);
    assert_eq!(harness.state().text, "Red", "选中上一项");

    // custom 态起点：↓ / ↑ 均落首项（-1 起算经钳制——r1-I-1 勘正：
    // 原「↑ 进尾」系 ASB 语义混入作废）
    let mut harness = build_with(None, "Custom");
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    press_key(&mut harness, egui::Key::ArrowDown);
    assert_eq!(harness.state().text, "Red", "custom 态 ↓ → -1+1 落 0");
    let mut harness = build_with(None, "Custom");
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    press_key(&mut harness, egui::Key::ArrowUp);
    assert_eq!(
        harness.state().text,
        "Red",
        "custom 态 ↑ → -2 钳 0（官方 L2882）"
    );

    // Alt 修饰档 nav 消费抽测（层开 Alt+↓ 与无修饰 ↓ 同步进位）
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    harness.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
    harness.run_steps(1);
    assert_eq!(
        harness.state().text,
        "Blue",
        "层开 Alt+↓ nav ±1（ALT 修饰档——官方 L2842-2849 editable 分支不查修饰同构）"
    );
}

/// G5 overlay 带关层提交（U9）：开层键入 `"Custom"` → click 带 → 层关 +
/// `submitted == Some` + `has_focus == true`。
#[test]
fn g5_band_click_while_open_closes_and_commits() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    type_text(&mut harness, "Custom");
    let band = band_click_point(harness.get_by_role(Role::TextInput).rect());
    click_at(&mut harness, band);
    assert_eq!(item_count(&harness), 0, "层关（U9 带点击）");
    assert_eq!(
        harness.state().submitted.as_deref(),
        Some("Custom"),
        "带点击关层提交（cancel 标记未置 → commit 不 restore）"
    );
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "本体点击焦点不移失（收尾全选留 S1）"
    );
}

/// G6 Tab 关层提交（U12 不拦）：开层键入 `"Bl"` → Tab → 层关 +
/// `selected == Some(Blue)` + `has_focus == false`（焦点照走）。
///
/// **T6 绿期勘正（red-t5 红档未达此断言、绿后首验发现）**：基座 harness
/// 单实例下 TextInput 是唯一可聚焦件——egui Tab 的 give_to_next 在无后续
/// interested 件时不清算，次帧由唯一 interested 件回绕消费（memory.rs
/// interested_in_focus 首分支）→ 焦点回到自身，「焦点照走」不可观察。
/// 构造补 ASB `tab_restores_closes_and_focus_moves_on` 同款「后续钮」对照
/// 件（横排层外安全位）作焦点落点；断言面原样（TextEdit 失焦 + 落点钮
/// 聚焦——U12 不拦的完整观察面）。实现面 U12 未拦 Tab、无消费——红为
/// 构造缺陷非功能缺失（AGENTS §4.4 假红先修测试）。
#[test]
fn g6_tab_closes_and_commits_focus_moves_on() {
    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_max_steps(16)
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(egui::Theme::Dark)
        .with_step_dt(1.0 / 60.0)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            |ui, state: &mut State| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let resp = egui_fluent2::editable_combo_box(
                            ui,
                            &mut state.selected,
                            &mut state.text,
                            PLACEHOLDER,
                            ITEMS,
                        );
                        if resp.selected_changed {
                            state.selected_changed = true;
                        }
                        if let Some(submit) = resp.submitted {
                            state.submitted = Some(submit.text);
                        }
                        // 焦点落点对照件（ASB「后续钮」同款——Tab 照走的
                        // 落点；横排层外安全位，弹层不覆盖）
                        if ui.button("Tab stop").clicked() { /* 对照件 */ }
                    });
                });
            },
            State {
                selected: Some(Color::Green),
                text: "Green".to_owned(),
                ..State::default()
            },
        );
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    type_text(&mut harness, "Bl");
    press_key(&mut harness, egui::Key::Tab);
    assert_eq!(item_count(&harness), 0, "层关（U12 commit 尾段）");
    assert_eq!(
        harness.state().selected,
        Some(Color::Blue),
        "Tab 提交走 nav 命中分支"
    );
    assert!(
        !harness.get_by_role(Role::TextInput).is_focused(),
        "焦点照走（不拦——官方 T15 直译）"
    );
    assert!(
        harness.get_by_label("Tab stop").is_focused(),
        "焦点落对照件（U12 焦点照走的正观察面——T6 绿期勘正）"
    );
}

/// G7 点层外 light dismiss（U14）：开层键入 `"Custom"` → click 层外 →
/// 层关 + `submitted == Some` + `has_focus == false`（S0）。
#[test]
fn g7_click_outside_light_dismiss_commits() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    type_text(&mut harness, "Custom");
    blur_outside(&mut harness);
    assert_eq!(item_count(&harness), 0, "层关（light dismiss）");
    assert_eq!(
        harness.state().submitted.as_deref(),
        Some("Custom"),
        "层外失焦 commit（pressing_in_popup 不豁免——层外点击）"
    );
    assert!(
        !harness.get_by_role(Role::TextInput).is_focused(),
        "失焦落 S0"
    );
}

/// G8 搜索命中滚入：20 项夹具开层 → 键入 `"Item 2"` → `text ==
/// "Item 20"` + 该项节点 selected 档 True；滚入实效（scroll_to_rect）
/// 归读图 R4 附判 + 结构申报（ScrollArea offset 无黑盒通道）。
#[test]
fn g8_search_hit_registers_and_highlights() {
    let mut harness = build_20();
    harness.run();
    harness.get_by_role(Role::TextInput).click();
    harness.run();
    press_key(&mut harness, egui::Key::F4);
    harness.run();
    assert_eq!(
        harness.query_all_by_role(Role::MenuItem).count(),
        20,
        "前置：20 项全量弹层（S2 功能缺失级红第一落点）"
    );
    type_text(&mut harness, "Item 2");
    assert_eq!(
        harness.state().text,
        "Item 20",
        "前缀命中整串写回（Item 20——唯一 Item 2* 项）"
    );
    assert_eq!(
        harness.query_all_by_role(Role::MenuItem).count(),
        20,
        "S2 键入不收缩：20 项恒全量（D7 同规于 20 项夹具）"
    );
    let toggled = harness
        .get_by_role_and_label(Role::MenuItem, "Item 20")
        .accesskit_node()
        .toggled();
    assert_eq!(
        toggled,
        Some(Toggled::True),
        "搜索命中项高亮（nav 登记 = Item 20——selected 通道随 nav 高亮）"
    );
}

/// G9 多实例互斥：甲开层并键入 `"Custom"` → click 乙带（乙探针 rect
/// 定位）→ 甲层关（甲 items 退场）+ 甲 `submitted == Some`（失焦
/// commit）+ 乙 items 在场。
///
/// 定位守则（40 夹具约定扩展）：ComboBox 探针走 role+label
/// （get_by_role_and_label——甲 "Green" / 乙 "Blue" 唯一）；双 TextInput
/// 歧义走 value 通道**加 role 过滤**（accesskit TextInput 携 TextRun 子
/// 节点、两者 value 同串——裸 get_by_value 双匹配假红，red-t5 实测勘正；
/// 谓词 = TextInput ∧ value 精确）；乙 items 与甲 items 标签同集，甲退场
/// +乙在场以计数恰 4 判（双开为 8）。
#[test]
fn g9_dual_instance_mutual_exclusion() {
    let mut harness = build_dual();
    harness.run();
    // 甲聚焦（探针 role+label 定位 + 显式带外坐标——t2-r1 几何预警承接）
    let a_rect = harness
        .get_by_role_and_label(Role::ComboBox, "Green")
        .rect();
    click_at(
        &mut harness,
        egui::pos2(a_rect.left() + 10.0, a_rect.center().y),
    );
    assert!(
        harness
            .get_by(|n| n.role() == Role::TextInput && n.value().as_deref() == Some("Green"))
            .is_focused(),
        "前置：甲聚焦"
    );
    press_key(&mut harness, egui::Key::F4);
    harness.run();
    assert_eq!(item_count(&harness), 4, "前置：甲开层（S2 功能缺失级红）");
    harness
        .get_by(|n| n.role() == Role::TextInput && n.value().as_deref() == Some("Green"))
        .type_text("Custom");
    harness.run_steps(1);
    assert_eq!(harness.state().a.text, "Custom", "前置：甲键入在档");
    // 点乙带（横排错位——甲弹层不盖乙带区，点击坐标见 build_dual 注）
    let b_rect = harness.get_by_role_and_label(Role::ComboBox, "Blue").rect();
    click_at(&mut harness, band_click_point(b_rect));
    assert_eq!(
        item_count(&harness),
        4,
        "甲层关（items 退场）+ 乙 items 在场——计数恰 4 非双开 8"
    );
    assert_eq!(
        harness.state().a.submitted.as_deref(),
        Some("Custom"),
        "甲失焦 commit（乙带非甲弹层——pressing_in_popup 不豁免）"
    );
    assert_eq!(harness.state().a.selected, None, "甲 custom 提交清选");
    assert!(
        !harness
            .get_by(|n| n.role() == Role::TextInput && n.value().as_deref() == Some("Custom"))
            .is_focused(),
        "甲失焦落 S0"
    );
    assert!(
        harness
            .get_by(|n| n.role() == Role::TextInput && n.value().as_deref() == Some("Blue"))
            .is_focused(),
        "乙带点击授焦（U1）"
    );
}

/// G10 带外点击关层提交（U19——r1-I-2 贴官方接管）：开层键入
/// `"Custom"` → click 文本区（带外）→ 层关（items 退场）+ `submitted ==
/// Some` + `selected == None` + `has_focus == true`（焦点未移失——留 S1
/// 提交后呈现值全选；egui 涌现「关层不提交」被显式接管，裁定 overview
/// ECB-本体带外点击）。点击坐标显式带外定位（left+10 < right−34 对一切
/// 宽 ≥64 成立——t2-r1 几何预警承接，不依赖节点中心惯性）。
#[test]
fn g10_body_click_out_of_band_closes_and_commits() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    type_text(&mut harness, "Custom");
    let rect = harness.get_by_role(Role::TextInput).rect();
    click_at(
        &mut harness,
        egui::pos2(rect.left() + 10.0, rect.center().y),
    );
    assert_eq!(
        item_count(&harness),
        0,
        "层关（U19 显式接管——非 clicked_elsewhere 涌现）"
    );
    assert_eq!(
        harness.state().submitted.as_deref(),
        Some("Custom"),
        "带外点击关层提交（贴官方 light dismiss→commit）"
    );
    assert_eq!(harness.state().selected, None, "custom 提交清选");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "焦点未移失（留 S1 提交后呈现值全选）"
    );
}

/// G11 弹层非项区 refocus 接管（U20——r2-I-5 贴官方裁定）：开层键入
/// `"Custom"` → click 弹层顶缘 margin 带（首项 rect 上方内容 margin 区
/// ——y = 首项 rect.top − 4，40 原值 top−6 含边界可驱动 + r3 非阻断建议
/// 内缩 2px 取稳）→ 层仍开（items 在场）+ `has_focus == true`（豁免帧
/// 显式 refocus——「层开+焦点失+键盘死」悬置态消除）+ `text ==
/// "Custom"`（键入保持）+ `submitted == None`（不提交）；接 Escape →
/// 层关 + `text == "Green"`（尾段回写呈现值——通道恢复正常验证）。
#[test]
fn g11_popup_non_item_area_refocus_takeover() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    type_text(&mut harness, "Custom");
    let first_item = harness.get_by_role_and_label(Role::MenuItem, "Red").rect();
    click_at(
        &mut harness,
        egui::pos2(first_item.center().x, first_item.top() - 4.0),
    );
    assert_eq!(item_count(&harness), 4, "层仍开（弹层内点击不关层）");
    assert!(
        harness.get_by_role(Role::TextInput).is_focused(),
        "豁免帧显式 refocus（U20——悬置态消除）"
    );
    assert_eq!(harness.state().text, "Custom", "键入保持");
    assert_eq!(harness.state().submitted, None, "弹层内点击不提交");
    press_key(&mut harness, egui::Key::Escape);
    assert_eq!(item_count(&harness), 0, "接 Escape 层关（通道恢复）");
    assert_eq!(
        harness.state().text,
        "Green",
        "尾段回写呈现值（门开还原——通道恢复正常验证）"
    );
}

/// G12 T20 nav 槽同步可观察（r3-I-9——S2 错项提交防回归）：开层 →
/// ↓×2（nav 至尾项，`text == " Saffron"`）→ 帧间 caller 改
/// `selected = Some(Red)`（T20：text 同步 "Red" + nav 槽重登记 Red——
/// 非滞留尾项）→ Enter → `selected == Some(Red)` + `submitted == None` +
/// `text == "Red"`（官方 L1336 无条件登记直译——nav 滞留则提交错项
/// Saffron）。
#[test]
fn g12_t20_nav_slot_sync_observable() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    press_key(&mut harness, egui::Key::ArrowDown);
    press_key(&mut harness, egui::Key::ArrowDown);
    assert_eq!(harness.state().text, " Saffron", "前置：nav 至尾项");
    harness.state_mut().selected = Some(Color::Red);
    harness.run_steps(1); // T20 同步帧（层开——无补 commit、nav 槽重登记）
    assert_eq!(harness.state().text, "Red", "T20 text 同步（层开帧）");
    press_key(&mut harness, egui::Key::Enter);
    assert_eq!(
        harness.state().selected,
        Some(Color::Red),
        "提交走重登记 nav（非滞留尾项 Saffron——L1336 无条件登记）"
    );
    assert_eq!(harness.state().submitted, None, "nav 分支不发 submitted");
    assert_eq!(harness.state().text, "Red");
}

// ---------------------------------------------------------------------------
// H 组：a11y 三节点（H3/H4 归 T5）
// ---------------------------------------------------------------------------

/// H1 探针 role + label 三态：(a) 选中态 `get_by_role(Role::ComboBox)`
/// role == ComboBox + label == `"Green"`；(b) custom 态 label ==
/// `"Custom"`；(c) 空态 label == placeholder 文本。
#[test]
fn h1_probe_role_and_label_three_states() {
    // (a) 选中态
    let mut harness = build();
    harness.run();
    let probe = harness.get_by_role(Role::ComboBox);
    assert_eq!(probe.accesskit_node().role(), Role::ComboBox);
    assert_eq!(probe.accesskit_node().label().as_deref(), Some("Green"));
    // (b) custom 态
    let mut harness = build_with(None, "Custom");
    harness.run();
    assert_eq!(
        probe_label(&harness).as_deref(),
        Some("Custom"),
        "custom 态 label = 自定义文本（非 hint）"
    );
    // (c) 空态
    let mut harness = build_with(None, "");
    harness.run();
    assert_eq!(
        probe_label(&harness).as_deref(),
        Some(PLACEHOLDER),
        "空态 label = placeholder 文本"
    );
}

/// H2 编辑面：单实例 `get_by_role(Role::TextInput)` 在场且 role ==
/// TextInput（**在场即 editable 标识位**——官方内嵌 TextBox 可见性对位）。
#[test]
fn h2_text_input_role_present() {
    let mut harness = build();
    harness.run();
    let node = harness.get_by_role(Role::TextInput);
    assert_eq!(
        node.accesskit_node().role(),
        Role::TextInput,
        "编辑面 role = TextInput（TextEdit 载体自带）"
    );
}

/// H3 弹层项 role：开层 → MenuItem `"Green"` role == MenuItem + toggled
/// == True（真实选中）、`"Red"` / `"Blue"` toggled == False。查询走
/// role+label 辨析（本体探针 label 与项 label 同名——get_by_label 双
/// 匹配歧义，40 夹具约定 role 分辨）。
#[test]
fn h3_popup_item_role_and_real_selection_toggled() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    let green = harness.get_by_role_and_label(Role::MenuItem, "Green");
    assert_eq!(
        green.accesskit_node().role(),
        Role::MenuItem,
        "弹层项 role = MenuItem"
    );
    assert_eq!(
        green.accesskit_node().toggled(),
        Some(Toggled::True),
        "真实选中项 toggled True（combo_item 先例同款）"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::MenuItem, "Red")
            .accesskit_node()
            .toggled(),
        Some(Toggled::False),
        "未选项 toggled False"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::MenuItem, "Blue")
            .accesskit_node()
            .toggled(),
        Some(Toggled::False),
        "未选项 toggled False"
    );
}

/// H4 selected 随 nav 高亮：开层键入 `"Bl"` → `"Blue"` toggled == True +
/// `"Green"` toggled == False（真实选中让位——单高亮，
/// OverrideSelectedIndexForVisualStates 对位）。
#[test]
fn h4_selected_follows_nav_highlight_single_highlight() {
    let mut harness = build();
    focus_by_click(&mut harness);
    open_by_f4(&mut harness);
    type_text(&mut harness, "Bl");
    assert_eq!(
        harness
            .get_by_role_and_label(Role::MenuItem, "Blue")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True),
        "nav 高亮项 toggled True（键入命中登记）"
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::MenuItem, "Green")
            .accesskit_node()
            .toggled(),
        Some(Toggled::False),
        "真实选中项让位（单高亮）"
    );
}

// ---------------------------------------------------------------------------
// I 组：色档像素采样（dark 七档 + light 三档——I1-I6 归 T1、I7 归 T5、
// I8-I10 归 T8）
//
// 手法随 tests/button.rs（填充区中心行像素）/ tests/text_edit.rs（描边
// 边缘带扫描）；hover/pressed 档先 with_step_dt(1/60) 足步收敛淡入终态
// 再采样。本体采样点 = (rect.left()+3, rect.center().y)（描边内侧、
// 文本区外侧）；带心 = (rect.right()−19, rect.center().y−9)（x 带几何
// 中心 r1-M-8 同法；y 避让箭头 glyph 替换形——兜底字体缺失字形占
// center−5..+3 行，主控裁定①批准（t2-r1 复核——t2-r2 勘注），与
// band_center helper 同源）；下划线点 = (rect.left()+3, rect.bottom()−1)。
//
// 采样比对源（50-plan §2 注释锚——采样断言逐字比对，不设独立变量面）：
// dark 七档：I1 #131416(input_bg) / I2 #2C2F33(border_default) /
//   I3·I3b #26282C(hover_bg·双构) / I4 #2C2F33(pressed_bg) /
//   I5 #2D2F32(新槽) / I6 #0078D4(accent) / I7 #212223(layer_bg)
// light 三档：I8 #FFFFFF / I9 #ECEEF0 / I10 #E7E7E7（T8——light harness）
// ---------------------------------------------------------------------------

/// I1 dark 本体底：S0 rest 采样点 == `#131416`（`input_bg`）。
#[test]
fn i1_dark_body_bg_rest() {
    let mut harness = build();
    harness.run();
    let rect = harness.get_by_role(Role::TextInput).rect();
    let p = body_point(rect);
    let img = render(&mut harness);
    assert_px(
        &img,
        p.x,
        p.y,
        egui_fluent2::DARK.input_bg,
        "I1: S0 本体底 == input_bg #131416",
    );
}

/// I2 dark 描边：S0 顶缘第 0 行扫描 == `#2C2F33`（`border_default`）——
/// 行扫描存在性断言（圆角带外取中段；窗口内 border_default 唯一来源是
/// 本体描边，button.rs sb_stroke 同法）。
#[test]
fn i2_dark_border_top_row_scan() {
    let mut harness = build();
    harness.run();
    let rect = harness.get_by_role(Role::TextInput).rect();
    let img = render(&mut harness);
    let top_row = rect.top().round() as u32;
    let x0 = (rect.left().round() as u32) + 6; // 圆角带内缩
    let x1 = (rect.right().round() as u32).saturating_sub(6);
    let found = (x0..x1).any(|x| {
        px(&img, x as f32, top_row as f32)
            == [
                egui_fluent2::DARK.border_default.r(),
                egui_fluent2::DARK.border_default.g(),
                egui_fluent2::DARK.border_default.b(),
            ]
    });
    assert!(
        found,
        "I2: 顶缘第 0 行应存在 border_default 描边像素 #2C2F33"
    );
}

/// I3 dark 带未聚焦 hover：hover_at 带心收敛 → 带心 == `#26282C`
/// （`hover_bg`）**且**本体采样点仍 `#131416`（本体无 hover 档双锚）。
#[test]
fn i3_dark_band_hover_unfocused_body_unchanged() {
    let mut harness = build();
    harness.run();
    let rect = harness.get_by_role(Role::TextInput).rect();
    let band = band_center(rect);
    let body = body_point(rect);
    harness.hover_at(band);
    harness.run(); // 淡入收敛（with_step_dt 钉 1/60）
    let img = render(&mut harness);
    assert_px(
        &img,
        band.x,
        band.y,
        egui_fluent2::DARK.hover_bg,
        "I3: 带心 == hover_bg #26282C",
    );
    assert_px(
        &img,
        body.x,
        body.y,
        egui_fluent2::DARK.input_bg,
        "I3: 本体采样点仍 input_bg（本体无 hover 档双锚）",
    );
}

/// I3b dark 带聚焦 hover：聚焦后 hover_at 带心收敛 → 带心 == `#26282C`
/// （与 I3 同值——两 hover 档同槽断言，10-ui §2.2「数值归断言」承载）。
#[test]
fn i3b_dark_band_hover_focused_same_slot() {
    let mut harness = build();
    focus_by_click(&mut harness); // 聚焦（指针落文本区——带外）
    let rect = harness.get_by_role(Role::TextInput).rect();
    let band = band_center(rect);
    harness.hover_at(band);
    harness.run(); // 淡入收敛
    let img = render(&mut harness);
    assert_px(
        &img,
        band.x,
        band.y,
        egui_fluent2::DARK.hover_bg,
        "I3b: 聚焦带 hover 与未聚焦同槽 == hover_bg #26282C",
    );
}

/// I4 dark 带未聚焦 pressed：hover_at 带心 + 按下不释放（drag_at）→
/// run → Escape 键事件（清焦保持按住）→ run → 带心 == `#2C2F33`
/// （`pressed_bg`）。构造可达性已实测（kittest 通道探针——按住跨
/// Escape 清焦保按住可达，结论见交付报告；press 帧授焦但 clicked() 未
/// 完成不开层——U3 走 clicked，50-plan T3）。
#[test]
fn i4_dark_band_pressed_unfocused() {
    let mut harness = build();
    let rect = harness.get_by_role(Role::TextInput).rect();
    let band = band_center(rect);
    harness.hover_at(band);
    harness.drag_at(band); // 按下不释放（press 帧授焦）
    harness.run();
    harness.key_press(egui::Key::Escape); // 清焦保持按住
    harness.run();
    let img = render(&mut harness);
    assert_px(
        &img,
        band.x,
        band.y,
        egui_fluent2::DARK.pressed_bg,
        "I4: 带心 == pressed_bg #2C2F33（未聚焦 pressed——与 I5 聚焦档有别）",
    );
}

/// I5 dark 带聚焦 pressed：聚焦后按住带 → 收敛 → 带心 == `#2D2F32`
/// （`combo_overlay_focused_pressed_bg` 新槽消费直证）。
#[test]
fn i5_dark_band_focused_pressed_new_slot() {
    let mut harness = build();
    focus_by_click(&mut harness); // 聚焦（指针落文本区）
    let rect = harness.get_by_role(Role::TextInput).rect();
    let band = band_center(rect);
    harness.hover_at(band);
    harness.drag_at(band); // 按住带（clicked() 未完成不开层）
    harness.run(); // 收敛
    let img = render(&mut harness);
    assert_px(
        &img,
        band.x,
        band.y,
        egui_fluent2::DARK.combo_overlay_focused_pressed_bg,
        "I5: 带心 == combo_overlay_focused_pressed_bg #2D2F32（新槽消费直证）",
    );
}

/// I6 dark 聚焦下划线：聚焦收敛 → 下划线点 == `#0078D4`（`accent`）。
#[test]
fn i6_dark_focus_underline_accent() {
    let mut harness = build();
    focus_by_click(&mut harness);
    harness.run(); // 收敛
    let rect = harness.get_by_role(Role::TextInput).rect();
    let underline = egui::pos2(rect.left() + 3.0, rect.bottom() - 1.0);
    let img = render(&mut harness);
    assert_px(
        &img,
        underline.x,
        underline.y,
        egui_fluent2::DARK.accent,
        "I6: 下划线点 == accent #0078D4",
    );
}

/// I7 dark 弹层底：开层 → 弹层顶缘内 6px 处（内容 margin + 首项前沟
/// ——无内容覆盖带）== `#212223`（`layer_bg`）。
///
/// 采样点几何反推（combo 弹层同构）：首项 rect.top = 弹层外缘、加
/// stroke 1、加内容 margin 上 4、加首项前沟 2 → 弹层顶缘内 6px =
/// 首项 top − 1（前沟净空带）；x 取首项左缘 −2（左沟 5 净空带内）——
/// 双净空交点零内容覆盖。
#[test]
fn i7_dark_popup_layer_bg() {
    let mut harness = build();
    harness.run();
    let band = band_click_point(harness.get_by_role(Role::TextInput).rect());
    click_at(&mut harness, band); // U3 开层
    assert_eq!(
        item_count(&harness),
        4,
        "前置：带点击开层（S2 功能缺失级红第一落点）"
    );
    let first_item = harness.get_by_role_and_label(Role::MenuItem, "Red").rect();
    let sample = egui::pos2(first_item.left() - 2.0, first_item.top() - 1.0);
    let img = render(&mut harness);
    assert_px(
        &img,
        sample.x,
        sample.y,
        egui_fluent2::DARK.layer_bg,
        "I7: 弹层顶缘内 6px == layer_bg #212223",
    );
}

/// I8 light 本体底：light S0 rest 采样点 == `#FFFFFF`（`input_bg` light
/// 值）——light harness 复跑（50-plan T8），构造同 I1 仅主题换 Light。
#[test]
fn i8_light_body_bg_rest() {
    let mut harness = build_light();
    harness.run();
    let rect = harness.get_by_role(Role::TextInput).rect();
    let p = body_point(rect);
    let img = render(&mut harness);
    assert_px(
        &img,
        p.x,
        p.y,
        egui_fluent2::LIGHT.input_bg,
        "I8: light S0 本体底 == input_bg #FFFFFF",
    );
}

/// I9 light 带未聚焦 hover：light hover_at 带心收敛 == `#ECEEF0`
/// （`hover_bg` light 值）——构造同 I3（单锚，40 I9 无双锚面）。
#[test]
fn i9_light_band_hover_unfocused() {
    let mut harness = build_light();
    harness.run();
    let rect = harness.get_by_role(Role::TextInput).rect();
    let band = band_center(rect);
    harness.hover_at(band);
    harness.run(); // 淡入收敛（with_step_dt 钉 1/60）
    let img = render(&mut harness);
    assert_px(
        &img,
        band.x,
        band.y,
        egui_fluent2::LIGHT.hover_bg,
        "I9: light 带心 == hover_bg #ECEEF0",
    );
}

/// I10 light 带聚焦 pressed：light 聚焦按住带收敛 == `#E7E7E7`（新槽
/// `combo_overlay_focused_pressed_bg` light 值消费直证）——构造同 I5。
#[test]
fn i10_light_band_focused_pressed_new_slot() {
    let mut harness = build_light();
    focus_by_click(&mut harness); // 聚焦（指针落文本区）
    let rect = harness.get_by_role(Role::TextInput).rect();
    let band = band_center(rect);
    harness.hover_at(band);
    harness.drag_at(band); // 按住带（clicked() 未完成不开层）
    harness.run(); // 收敛
    let img = render(&mut harness);
    assert_px(
        &img,
        band.x,
        band.y,
        egui_fluent2::LIGHT.combo_overlay_focused_pressed_bg,
        "I10: light 带心 == combo_overlay_focused_pressed_bg #E7E7E7（新槽 light 值）",
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（40-acceptance §二表）：T4 关闭域 dark 6 张（50-plan T4 面）
// + T7 弹层域 dark 2 张（open / open-nav——50-plan T7 面）+ T8 light
// 2 张（closed-rest / open——50-plan T8 面）。名 `ecb-<主题>-<态>`；
// 基座夹具 = 4 项 + 选中 Green（§二总则）。
//
// 驱动口径（随 toggle_button.rs tb_snap 系列家族手法 + §二总则）：
// - 快照驱动面 harness 取数 common::snapshot_opts()（基线路由随字体源
//   resolved 双路由——内置默认 tests/snapshots，与断言面 build_with 同源）
// - RENDER_LOCK 串行（I 组同锁——wgpu 头less 设备并行创建驱动级崩溃家规）
//   + set_render_cursor(false)（合成光标不入图）
// - hover/pressed 态拍终态：with_step_dt(1/60) + max_steps(16) 足步收敛
//   （带淡入 0.083s——动画中态不拍，snap 内 run 收敛）
// - editing 张 caret 相位确定性钉死：text_cursor.blink = false（基座
//   harness 家规）+ 聚焦后固定步数拍（click → run → snap 内 run——帧序
//   恒定，无相位漂移）
// - 夹具英文词（内置字体链——CJK/图标字形替换形口径，读图层知晓，
//   R10 替换形判位置不判字形）
// ---------------------------------------------------------------------------

/// 快照落盘（§二总则——tb_snap 同构）：渲染（含 LazyRenderer 首次建
/// wgpu 设备）全程持锁串行 + 光标不画 + run 足步收敛（hover/pressed 淡入
/// 终态）后比对/生成基线。
fn snap(mut harness: egui_kittest::Harness<'static, State>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    harness.set_render_cursor(false);
    harness.run();
    harness.snapshot(name);
}

/// disabled 变体 harness（combo_box.rs build_disabled 家规——外层
/// `add_enabled_ui(false)` 包裹，单实例）：40 §二表 `ecb-dark-disabled`
/// 载体（文字/glyph text_muted、底描边维持 rest——R7）。
fn build_disabled() -> egui_kittest::Harness<'static, State> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_max_steps(16)
        .with_size(egui::vec2(320.0, 240.0))
        .with_theme(egui::Theme::Dark)
        .with_step_dt(1.0 / 60.0)
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            // 与基座 build_with 同规（caret 闪烁关——disabled 无焦点本不受
            // 影响，全文件上下文构造单一口径）
            ctx.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
        })
        .build_ui_state(
            |ui, state: &mut State| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        egui_fluent2::editable_combo_box(
                            ui,
                            &mut state.selected,
                            &mut state.text,
                            PLACEHOLDER,
                            ITEMS,
                        );
                    });
                });
            },
            State {
                selected: Some(Color::Green),
                text: "Green".to_owned(),
                ..State::default()
            },
        )
}

/// S0 选中 Green：无指针注入、直接快照（combo closed-rest 家规）。
#[test]
fn snapshot_ecb_dark_closed_rest() {
    snap(build(), "ecb-dark-closed-rest");
}

/// S0 None + 空（hint 呈现——R6 weak 通道载体）。
#[test]
fn snapshot_ecb_dark_closed_placeholder() {
    snap(build_with(None, ""), "ecb-dark-closed-placeholder");
}

/// S0 + hover_at 带心 → 收敛拍：本体无 hover 档 + 带淡底（40 §二表；
/// 带心 y 同 I 组勘正口径——band_center helper 避让箭头 glyph 替换形）。
#[test]
fn snapshot_ecb_dark_closed_overlay_hover() {
    let mut harness = build();
    harness.run(); // 首帧布出（取 rect）
    let band = band_center(harness.get_by_role(Role::TextInput).rect());
    harness.hover_at(band);
    // snap 内 run 收敛带淡入（hover 须在——拍 hover 底色档本身）
    snap(harness, "ecb-dark-closed-overlay-hover");
}

/// S1 聚焦：全选呈现 + accent 下划线；caret 相位确定性钉死（blink 家规
/// + 固定步数拍——click → run → snap 内 run 帧序恒定）。
#[test]
fn snapshot_ecb_dark_editing() {
    let mut harness = build();
    focus_by_click(&mut harness);
    snap(harness, "ecb-dark-editing");
}

/// S1 + 按住带（drag_at 不释放——clicked() 未完成不开层，层恒关）：
/// 带聚焦 pressed 新槽载体（40 §二表；I5 同构序列）。
#[test]
fn snapshot_ecb_dark_editing_overlay_pressed() {
    let mut harness = build();
    focus_by_click(&mut harness);
    let band = band_center(harness.get_by_role(Role::TextInput).rect());
    harness.hover_at(band);
    harness.drag_at(band); // 按下不释放：无对应 drop_at
    snap(harness, "ecb-dark-editing-overlay-pressed");
}

/// disabled：外层 add_enabled_ui(false) 包裹（40 §二表；R7 载体）。
#[test]
fn snapshot_ecb_dark_disabled() {
    snap(build_disabled(), "ecb-dark-disabled");
}

/// S2 开层（40 §二表规程：点带 → run 收敛 → remove_cursor → run——连体
/// 直角 + 选中 pill，R3 载体）：带点击 = G1(a) 同款 click_at 带心（层关
/// 布局已收敛，点击坐标无在途变化）；remove_cursor 清合成光标 + hover
/// 残留（combo_box.rs opened 家规——弹层/带区不染 hover 档）；caret 相位
/// 确定性钉死（blink 家规 + click → run → remove_cursor → run → snap 内
/// run 帧序恒定）。
#[test]
fn snapshot_ecb_dark_open() {
    let mut harness = build();
    harness.run(); // 首帧布出（取 rect——t2-r1 几何预警：点击前布局收敛）
    let band = band_click_point(harness.get_by_role(Role::TextInput).rect());
    click_at(&mut harness, band); // 点带开层（click_at 内 run 收敛 sizing pass）
    harness.remove_cursor();
    snap(harness, "ecb-dark-open");
}

/// S2 开层 + 键入 `"Bl"`（40 §二表；R4 载体——命中高亮：Blue 呈选中
/// 视觉、Green 让位单高亮；键入补全串与选区呈现可辨——T2 正案后缀选区
/// [2, 4) 高亮入图）：开层构造同 [`snapshot_ecb_dark_open`]（remove_cursor
/// 规程在前——键入走 TextInput 节点句柄不依赖指针位），type_text 单帧
/// 批量注入后 snap 内 run 收敛拍。
#[test]
fn snapshot_ecb_dark_open_nav() {
    let mut harness = build();
    harness.run(); // 首帧布出（取 rect）
    let band = band_click_point(harness.get_by_role(Role::TextInput).rect());
    click_at(&mut harness, band); // 点带开层
    harness.remove_cursor();
    type_text(&mut harness, "Bl"); // S2 键入：整串写回 Blue + nav 命中高亮
    snap(harness, "ecb-dark-open-nav");
}

// ---- light 2 张（T8——combo_box.rs light 节先例同位）----

/// light S0 选中 Green（40 §二表 light 行逐字；R8 深浅对比载体）：构造
/// 同 [`snapshot_ecb_dark_closed_rest`] 仅主题换 Light（`build_light`）。
#[test]
fn snapshot_ecb_light_closed_rest() {
    snap(build_light(), "ecb-light-closed-rest");
}

/// light S2 开层（40 §二表 light 行逐字；R8 深浅对比载体）：构造同
/// [`snapshot_ecb_dark_open`] 仅主题换 Light（点带 → run 收敛 →
/// remove_cursor → snap 内 run——连体直角 + 选中 pill 规程不变）。
#[test]
fn snapshot_ecb_light_open() {
    let mut harness = build_light();
    harness.run(); // 首帧布出（取 rect）
    let band = band_click_point(harness.get_by_role(Role::TextInput).rect());
    click_at(&mut harness, band); // 点带开层（click_at 内 run 收敛 sizing pass）
    harness.remove_cursor();
    snap(harness, "ecb-light-open");
}
