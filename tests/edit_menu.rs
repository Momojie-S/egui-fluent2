//! EditMenu 预设断言与快照（迭代㉓——menu_item 家族动作预设封装，非新控件；
//! 规格权威 .temp/changes/2026-11-19-dropdown-editmenu/20-edit-menu.md，
//! 值前置照分文档测试面：EM-10 五基准态 EditMenuState 六字段字面量逐个钉、
//! EM-9 宽度三档区间（设计期推导区间 178.0..=184.0 / 150.0..=156.0 /
//! 159.0..=164.0 经实现期实测校正——漂移根因 = accelerator Small 12px +
//! 内置字体度量，现行断言值见各宽度测试；第三区间 = review-design r3-M1
//! 处置 (a) 补档）、五图标码位、动作信号、空集不弹层。
//!
//! 容器宽测量通道：edit_menu_flyout 是库内预设封装（调用方无 contents 闭包），
//! 宽度走 kittest 节点 rect——菜单项本体 = 容器内容宽 − 沟 8，总宽（含
//! stroke 2）= 节点宽 + 10。
//!
//! 测试锚件用 egui 内建 `ui.button`（edit_menu_flyout 锚参数是 &Response，
//! 挂接语义与 text_edit 等价；本库 text_edit 的 kittest 定位通道有外层
//! Frame id ≠ 内层 TextEdit id 的坑注，text_edit 挂接示例归组件页与 demo）。
mod common;

use egui_kittest::kittest::Queryable;

/// 五基准态 + 两个宽度断言专用构造（EM-10 全集；六字段字面量逐个钉——
/// 态构造不完备会让条目数漂移，r2-M2 防假红）
#[derive(Clone, Copy, PartialEq, Debug)]
enum EmVariant {
    /// 满配六项 {ro:F, sel:T, ne:T, undo:T, redo:T, paste:T}
    Full,
    /// 内建栈默认四项 {ro:F, sel:T, ne:T, undo:F, redo:F, paste:T}
    ///（Cut/Copy/Paste/SelectAll——非 EditMenuState::default()，后者实得
    /// [Paste] 单项）
    BuiltInDefault,
    /// 无选区档四项 {ro:F, sel:F, ne:T, undo:T, redo:T, paste:T}
    ///（Paste/Undo/Redo/SelectAll）
    NoSelection,
    /// 只读两项 {ro:T, sel:T, ne:T, undo:F, redo:F, paste:T}
    ///（Copy+SelectAll——can_* 三值被只读门遮蔽，仍钉值保确定性；含图标行
    /// Copy → 占位 28 档）
    ReadOnly,
    /// SelectAll 独行 {ro:T, sel:F, ne:T, undo:F, redo:F, paste:T}
    ///（只读∧无选区∧文本非空——宽度断言两路构造之一：占位 0 档）
    SelectAllSolo,
    /// 空文本档单 Paste 项 {ro:F, sel:F, ne:F, undo:F, redo:F, paste:T}
    ///（can_undo/redo 必须显式 false，true 则成 Paste/Undo/Redo 三项；含图标
    /// → 占位 28——r3-M1 第三宽度档）
    EmptyText,
    /// 全空态六字段字面量 {全 false 含 can_paste:false} = 空集不弹层
    EmptySet,
}

/// EM-10 六字段字面量逐个钉（20-edit-menu 矩阵表逐字转写）
fn edit_state_of(variant: EmVariant) -> egui_fluent2::EditMenuState {
    use egui_fluent2::EditMenuState;
    match variant {
        EmVariant::Full => EditMenuState {
            read_only: false,
            has_selection: true,
            text_non_empty: true,
            can_undo: true,
            can_redo: true,
            can_paste: true,
        },
        EmVariant::BuiltInDefault => EditMenuState {
            read_only: false,
            has_selection: true,
            text_non_empty: true,
            can_undo: false,
            can_redo: false,
            can_paste: true,
        },
        EmVariant::NoSelection => EditMenuState {
            read_only: false,
            has_selection: false,
            text_non_empty: true,
            can_undo: true,
            can_redo: true,
            can_paste: true,
        },
        EmVariant::ReadOnly => EditMenuState {
            read_only: true,
            has_selection: true,
            text_non_empty: true,
            can_undo: false,
            can_redo: false,
            can_paste: true,
        },
        EmVariant::SelectAllSolo => EditMenuState {
            read_only: true,
            has_selection: false,
            text_non_empty: true,
            can_undo: false,
            can_redo: false,
            can_paste: true,
        },
        EmVariant::EmptyText => EditMenuState {
            read_only: false,
            has_selection: false,
            text_non_empty: false,
            can_undo: false,
            can_redo: false,
            can_paste: true,
        },
        EmVariant::EmptySet => EditMenuState {
            read_only: false,
            has_selection: false,
            text_non_empty: false,
            can_undo: false,
            can_redo: false,
            can_paste: false,
        },
    }
}

/// 六动作全集（官方预设序：Cut/Copy/Paste/Undo/Redo/SelectAll——条目顺序
/// 照 PrimaryCommands 桌面档序，无分隔线两源直排）
const ALL_ITEMS: [&str; 6] = ["Cut", "Copy", "Paste", "Undo", "Redo", "Select All"];

/// 各基准态矩阵裁剪后的在场条目（20-edit-menu 动作集与条件矩阵表逐格）
fn items_of(variant: EmVariant) -> &'static [&'static str] {
    match variant {
        EmVariant::Full => &ALL_ITEMS,
        EmVariant::BuiltInDefault => &["Cut", "Copy", "Paste", "Select All"],
        EmVariant::NoSelection => &["Paste", "Undo", "Redo", "Select All"],
        EmVariant::ReadOnly => &["Copy", "Select All"],
        EmVariant::SelectAllSolo => &["Select All"],
        EmVariant::EmptyText => &["Paste"],
        EmVariant::EmptySet => &[],
    }
}

#[derive(Default)]
struct EmState {
    variant: Option<EmVariant>,
    /// 矩阵态直灌通道（default() 对照断言用——绕开变体映射）
    raw_state: Option<egui_fluent2::EditMenuState>,
    open: bool,
    actioned: Option<egui_fluent2::EditAction>,
    /// 调用形态开关：true = 门控 `if open { flyout(...) }`（设计示例形态）；
    /// false = 无门控每帧调 `let _ = flyout(...)`（menu_flyout 家族惯用法
    /// 形态）——层态边沿判定对两形态同语义，重开锚定测试两态各跑一遍
    gated: bool,
}

fn build(variant: EmVariant) -> egui_kittest::Harness<'static, EmState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(320.0, 260.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(common::context_setup)
        .build_ui_state(
            move |ui, state: &mut EmState| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let anchor = ui.button("编辑锚件");
                    if anchor.secondary_clicked() {
                        state.open = true; // EM-6 右键探针（调用方侧）
                    }
                    if !state.gated || state.open {
                        let edit = state
                            .raw_state
                            .unwrap_or_else(|| edit_state_of(state.variant.unwrap_or(variant)));
                        if let Some(action) =
                            egui_fluent2::edit_menu_flyout(ui, &anchor, &mut state.open, &edit)
                        {
                            state.actioned = Some(action);
                        }
                    }
                });
            },
            EmState {
                variant: Some(variant),
                gated: true,
                ..EmState::default()
            },
        )
}

/// 开菜单 + 双帧收敛（弹层 sizing pass + 两帧自锁次帧——容器宽断言前置；
/// kittest 无指针入场 → 光标锚不可达 → 退控件锚贴底，EM-7 兜底路径顺带覆盖）
fn opened(variant: EmVariant) -> egui_kittest::Harness<'static, EmState> {
    let mut harness = build(variant);
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    harness
}

// ---------------------------------------------------------------------------
// 常量断言（20-edit-menu 测试面「常量断言」组）
// ---------------------------------------------------------------------------

/// 五图标码位逐字（EM-5——icons.rs pub const 直取；SELECTALL=E8B3 禁加——
/// 编译期不存在即验证，坑注位无断言）
#[test]
fn edit_icon_glyphs_match_official() {
    use egui_fluent2::icon;
    assert_eq!(
        icon::CUT,
        '\u{E8C6}',
        "CUT = 官方 StandardUICommand Cut E8C6"
    );
    assert_eq!(
        icon::COPY,
        '\u{E8C8}',
        "COPY = 官方 StandardUICommand Copy E8C8"
    );
    assert_eq!(
        icon::PASTE,
        '\u{E77F}',
        "PASTE = 官方 StandardUICommand Paste E77F"
    );
    assert_eq!(
        icon::UNDO,
        '\u{E7A7}',
        "UNDO = 官方 StandardUICommand Undo E7A7"
    );
    assert_eq!(
        icon::REDO,
        '\u{E7A6}',
        "REDO = 官方 StandardUICommand Redo E7A6"
    );
}

// ---------------------------------------------------------------------------
// 条件矩阵（EM-10 五基准态逐格 + 全空态 + default() 对照）
// ---------------------------------------------------------------------------

/// 五基准态逐格：在场/缺席条目按矩阵表全量核对（条目数唯一确定）。
#[test]
fn matrix_trims_items_per_state() {
    for variant in [
        EmVariant::Full,
        EmVariant::BuiltInDefault,
        EmVariant::NoSelection,
        EmVariant::ReadOnly,
        EmVariant::SelectAllSolo,
        EmVariant::EmptyText,
    ] {
        let harness = opened(variant);
        for name in ALL_ITEMS {
            let present = harness.query_by_label(name).is_some();
            assert_eq!(
                present,
                items_of(variant).contains(&name),
                "{variant:?} 态 {name} 条目在场性不符矩阵（期望在场 = {}）",
                items_of(variant).contains(&name)
            );
        }
    }
}

/// 全空态（显式构造全 false 六字段字面量）→ 返回 None + open 被置 false
///（零可用项不弹层——官方 Opened 自关语义直译；Default 构造 can_paste=true
/// 会得 [Paste] 单项，故必须显式全 false——r1-M4 防假红）。
#[test]
fn empty_set_returns_none_and_closes() {
    let mut harness = build(EmVariant::EmptySet);
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    assert!(!harness.state().open, "空集应顺带关 open（零可用项不弹层）");
    assert_eq!(harness.state().actioned, None);
    for name in ALL_ITEMS {
        assert!(
            harness.query_by_label(name).is_none(),
            "空集不得弹层（{name} 不应存在）"
        );
    }
}

/// `EditMenuState::default()` 对照：can_paste 默认 true、其余默认 false →
/// 实得 [Paste] 单项（r2-M2 防假红注的行为钉定——内建栈默认四项**不是**
/// default 构造）。
#[test]
fn default_state_yields_paste_only() {
    let mut harness = build(EmVariant::Full);
    harness.state_mut().raw_state = Some(egui_fluent2::EditMenuState::default());
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    for name in ALL_ITEMS {
        let present = harness.query_by_label(name).is_some();
        assert_eq!(
            present,
            name == "Paste",
            "default() 态 {name} 在场性不符（期望仅 Paste 单项）"
        );
    }
}

// ---------------------------------------------------------------------------
// 宽度断言（EM-9——消费 ⑳ 动态宽度模型，区间容差吸收度量漂移；总宽 =
// kittest 节点宽 + 沟 8 + stroke 2）
// ---------------------------------------------------------------------------

/// 含 SelectAll 行档（占位 28——含任一图标行）：满配六项 / 内建栈默认四项 /
/// 无选区档 / 只读两项（Copy 图标在场）→ 总宽 ∈ 170.4..=176.4（EM-9 ⑳ 公式
/// 消费实测校正中心 ≈173.4；设计推导 ≈180.9 系 research 字宽估算在测试内置
/// 字体下不成立——「区间端点随实现期实测漂移校正」同款；最宽 accelerator 行
/// 恒 SelectAll + Ctrl+A）。
#[test]
fn container_width_with_selectall_rows_band() {
    for variant in [
        EmVariant::Full,
        EmVariant::BuiltInDefault,
        EmVariant::NoSelection,
        EmVariant::ReadOnly,
    ] {
        let harness = opened(variant);
        let item_w = harness.get_by_label("Select All").rect().width();
        let total_w = item_w + 10.0;
        assert!(
            (170.4..=176.4).contains(&total_w),
            "{variant:?} 含 SelectAll 行档总宽 {total_w} 应在 170.4..=176.4（EM-9 ⑳ 公式输出实测 ≈173.4 邻域）"
        );
    }
}

/// SelectAll 独行档（占位 0——菜单唯一行无图标）：总宽 ∈ 142.4..=148.4
///（实测校正中心 ≈145.4；与 Full 档差恰占位 28——实测 173.4 − 145.4 ✓）。
#[test]
fn container_width_selectall_solo_band() {
    let harness = opened(EmVariant::SelectAllSolo);
    let item_w = harness.get_by_label("Select All").rect().width();
    let total_w = item_w + 10.0;
    assert!(
        (142.4..=148.4).contains(&total_w),
        "SelectAll 独行档总宽 {total_w} 应在 142.4..=148.4（EM-9 ⑳ 公式输出实测 ≈145.4 邻域）"
    );
}

/// 空文本档（仅 Paste 一项，含图标 → 占位 28）第三宽度区间：总宽 ∈
/// 149.1..=155.1（实测校正中心 ≈152.1 = 96 + 28 + Δ(Paste+Ctrl+V)；与
/// SelectAll 独行档是两档——r3-M1 处置 (a) 补档，端点随实测校正）。
#[test]
fn container_width_empty_text_band() {
    let harness = opened(EmVariant::EmptyText);
    let item_w = harness.get_by_label("Paste").rect().width();
    let total_w = item_w + 10.0;
    assert!(
        (149.1..=155.1).contains(&total_w),
        "空文本档 [Paste] 总宽 {total_w} 应在 149.1..=155.1（r3-M1 第三区间，实测 ≈152.1 邻域）"
    );
}

// ---------------------------------------------------------------------------
// 动作信号 / 光标锚（EM-2 信号面 / EM-7 探针）
// ---------------------------------------------------------------------------

/// 点 Cut → Some(EditAction::Cut) + 层关（双帧推进）。
#[test]
fn cut_click_returns_action_and_closes() {
    let mut harness = opened(EmVariant::Full);
    harness.get_by_label("Cut").click();
    harness.run();
    harness.run();
    assert_eq!(
        harness.state().actioned,
        Some(egui_fluent2::EditAction::Cut),
        "点击 Cut 应回传 EditAction::Cut（执行权全归调用方——EM-2）"
    );
    assert!(!harness.state().open, "点击动作后层关（CloseOnClick 契约）");
}

/// 光标点锚（EM-7）：指针悬停锚件时置 open → 弹层贴光标点（左上角 ≈ 指针
/// 位），而非控件锚贴底。
#[test]
fn opens_at_pointer_position() {
    let mut harness = build(EmVariant::Full);
    let anchor_center = harness.get_by_label("编辑锚件").rect().center();
    harness.hover_at(anchor_center);
    harness.run(); // 指针入场（hover_pos 就位）
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let item_rect = harness.get_by_label("Cut").rect();
    // 菜单容器左上角 = 弹层位置（BOTTOM_START 于 zero-size 锚 rect）：允许
    // presenter padding 顶 2 与 item margin 顶 2 的 4px 修饰差
    let dx = item_rect.left() - anchor_center.x;
    let dy = item_rect.top() - anchor_center.y;
    assert!(
        (-1.0..=8.0).contains(&dx) && (-1.0..=8.0).contains(&dy),
        "弹层应贴光标点：锚中心 ({:?},{:?})，菜单首项左上 ({:?},{:?})，偏差 ({dx},{dy})",
        anchor_center.x,
        anchor_center.y,
        item_rect.left(),
        item_rect.top()
    );
}

/// 重开锚定新位（impl-r1 I1 回归——EM-7 逐边沿语义）：首开锚位 A → 点动作
/// 关层 → 指针移到异位 B 再开 → 必须锚 B 而非残留 A。边沿簿记（prev_open
/// 写回）若只在 open 路径执行，关闭后桩残留 true（egui temp 跨帧持久）、
/// 重开不满足边沿条件 → 永久锚回首次点击位（桩方案实测反证：重开偏差
/// (−53,−25)——锚 A 残留位相对 B 的偏移，impl-r1 建议方案在门控形态
/// 下不足的实证签名）；本测试是该缺陷的回归门。
#[test]
fn reopens_at_new_pointer_position() {
    let mut harness = build(EmVariant::Full);
    // 首开：指针在锚件中心 A
    let a = harness.get_by_label("编辑锚件").rect().center();
    harness.hover_at(a);
    harness.run();
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let first = harness.get_by_label("Cut").rect();
    assert!(
        (-1.0..=8.0).contains(&(first.left() - a.x)) && (-1.0..=8.0).contains(&(first.top() - a.y)),
        "前置：首开应锚指针位 A（偏差 ({},{})）",
        first.left() - a.x,
        first.top() - a.y
    );
    // 点动作关层（CloseOnClick）
    harness.get_by_label("Cut").click();
    harness.run();
    harness.run();
    assert!(!harness.state().open, "前置：点动作后层应已关");
    // 指针移到异位 B（窗内、菜单 ≈173×185 向右下可容纳）再开
    let b = egui::pos2(100.0, 60.0);
    harness.hover_at(b);
    harness.run();
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let reopened = harness.get_by_label("Cut").rect();
    assert!(
        (-1.0..=8.0).contains(&(reopened.left() - b.x))
            && (-1.0..=8.0).contains(&(reopened.top() - b.y)),
        "重开应锚新指针位 B 而非残留首开位 A（impl-r1 I1——偏差 ({},{})）",
        reopened.left() - b.x,
        reopened.top() - b.y
    );
}

/// 重开锚定新位（无门控调用形态对照）：`let _ = flyout(...)` 每帧调（家族
/// 惯用法）下同语义——层态边沿判定读地面真值（上帧弹层 response），对两种
/// 调用形态一致（I1 修复的形态无关性验证）。
#[test]
fn reopens_at_new_pointer_position_ungated() {
    let mut harness = build(EmVariant::Full);
    harness.state_mut().gated = false;
    let a = harness.get_by_label("编辑锚件").rect().center();
    harness.hover_at(a);
    harness.run();
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    // 点动作关层（无门控下 flyout 仍每帧调，open=false 帧照样走簿记通道）
    harness.get_by_label("Cut").click();
    harness.run();
    harness.run();
    assert!(!harness.state().open, "前置：点动作后层应已关");
    let b = egui::pos2(100.0, 60.0);
    harness.hover_at(b);
    harness.run();
    harness.state_mut().open = true;
    harness.run();
    harness.run();
    let reopened = harness.get_by_label("Cut").rect();
    assert!(
        (-1.0..=8.0).contains(&(reopened.left() - b.x))
            && (-1.0..=8.0).contains(&(reopened.top() - b.y)),
        "无门控形态重开应锚新指针位 B（偏差 ({},{})）",
        reopened.left() - b.x,
        reopened.top() - b.y
    );
}

// ---------------------------------------------------------------------------
// 快照矩阵（20-edit-menu 测试面：菜单开态三张——满配六项 / 内建栈默认四项 /
// 只读两项；dark 默认主题。图标+accelerator 双列形态 = 迭代⑳能力复用面）
// ---------------------------------------------------------------------------

/// wgpu 设备串行家规（menu_item.rs 同款）
static RENDER_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn snap(mut harness: egui_kittest::Harness<'static, EmState>, name: &str) {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    harness.run();
    harness.snapshot(name);
}

/// 满配六项（Cut/Copy/Paste/Undo/Redo/Select All——图标+accelerator 双列 +
/// SelectAll 无图标行；宽度 ≈173.4 实测校正邻域）
#[test]
fn snapshot_edit_menu_full() {
    snap(opened(EmVariant::Full), "menu-dark-edit-full");
}

/// 内建栈默认四项（Cut/Copy/Paste/SelectAll——can_undo/redo 默认 false 的
/// 实机常态档；宽度 ≈173.4 实测校正邻域）
#[test]
fn snapshot_edit_menu_builtin_default() {
    snap(opened(EmVariant::BuiltInDefault), "menu-dark-edit-default");
}

/// 只读两项（Copy+SelectAll——只读门遮蔽 Cut/Paste/Undo/Redo；宽度 ≈173.4 实测校正邻域）
#[test]
fn snapshot_edit_menu_readonly() {
    snap(opened(EmVariant::ReadOnly), "menu-dark-edit-readonly");
}
