//! Fluent 弹层基建（flyout / menu_flyout + menu_item 家族 + menu_separator；
//! 规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/popup.md 文档阶段）。
//!
//! 包装 egui 0.37 自带 [`egui::Popup`] 容器——锚件定位/自动翻屏/关闭语义/
//! Escape/层内方向键导航全链继承（不白手起家），叠 Fluent 视觉预设：
//! `layer_bg` 底、1px `border_default` 边、`CORNER_WINDOW`(8) 容器圆角、
//! 官方 padding 栅格（XAML "left,top,right,bottom" 逐项映射）、无阴影
//! （install_styles 已清零 popup_shadow——本库层级 = 色块差 + 1px 描边）。
//!
//! 坑注（设计 review + 探针实测的框架事实，随实现留档）：
//!
//! - **egui 无「层外点击吸收」**（WinUI tap absorption 在 egui hit-test 单目标
//!   模型下不可达）：flyout 开时点击层外控件 = 关层**且该控件照常触发**；只有
//!   被弹层覆盖的区域才吞击（不关层不落下层）
//! - **menu_flyout 显式构造，不走 [`egui::Popup::menu`] helper**——其
//!   `.style(menu_style)` 注入会污染内容 Style，与 Fluent 显式 palette 取色
//!   打架；Menu kind 的层内方向键导航两条路径等效（显式 kind 同样被接管）
//! - **menu presenter 布局非 justified**：egui sizing pass 首帧强制
//!   `cross_justify=false` + Area 尺寸逐帧自锁，「整行 allocate(available_width)」
//!   首帧顶满全窗宽 → 弹层全宽翻屏；`set_width` 固定宽（= min = max）+
//!   item allocate 固定宽与布局解耦，宽度彻底稳定
//! - **弹层至少两帧可见**（首帧 sizing pass 不可见）；**关闭当帧 show 先渲染
//!   后判关**（a11y 树仍含层内容）——测试统一「开 → run() 收敛 → 断言/快照」
//!   时序，关闭类断言统一双帧推进 `run(); run()`。占位档/容器宽/子菜单
//!   close_behavior 档的**两帧自锁**正是借用该框架事实：首帧 sizing pass
//!   扫描收集、次帧起统一应用——宽度与档位过渡落在不可见帧，用户无感
//! - **`FLYOUT_MIN_WIDTH`(96) 两容器共用同一官方数值、方向随容器**：flyout 作
//!   内容下限（`set_min_width`）、menu 作固定宽基值（`set_width`）——勿按名字
//!   误会方向
//! - **窄档 padding 11,4,11,5（迭代⑳ 翻案）**：官方 MenuFlyoutItemThemePadding
//!   默认档 "11,8,11,9" 是触摸输入档，鼠标/笔/键盘调用切 Narrow 档
//!   （ItemBase.GetShouldBeNarrow）——Win11 实机右键菜单形态即窄档；本库桌面
//!   定位切窄档，触摸档数值此处留档（无消费位，不设常量）
//! - **accelerator 菜单容器加宽（Δ 轴，迭代⑳）**：官方 presenter MinWidth 是
//!   下限、遇长加速键串自动加宽（两遍扫描统一下发列宽）；本库容器宽 =
//!   基宽 96 + 占位增量 + Δ 动态公式（[`accelerator_delta`]）——加速键列恒
//!   完整且文本列不再裁剪；无 accelerator 菜单 Δ=0 公式自门控、基宽档零变化
//! - **子菜单编排 = 路径乙（自管 open_item 状态机 + 显式 Popup 子层）**：
//!   egui `SubMenu` 路径甲的 MenuConfig style 污染（同上坑注同源）+ hover
//!   零延迟不符官方 + close_behavior 语义异，裁掉；子层显式
//!   `Popup::from_response` 构造（kind=Menu 白得 egui 层内键盘导航与
//!   `MenuState::mark_shown`——open_item 状态机借用 egui 公开 `MenuState`
//!   temp 槽位承载），400ms 双定时器/互斥/焦点转移/关链路由/Escape 仲裁
//!   全自写（官方 CascadingMenuHelper 时序直译，见 [`orchestrate_submenu`]）
//! - **Escape 无层间门控（逐层仲裁的机制前提）**：`Popup::show` 收尾的
//!   Escape 判定读全局输入（非消费式、无 kind 门控）——两层弹层同帧都判
//!   should_close，不仲裁则一次 Escape 关整链；仲裁 = 子层编排置已处理位 +
//!   根层收尾见位恢复（[`menu_chain_close_orchestration`]）。**子层轨道无
//!   代理需求**：`from_response` 默认 `OpenKind::Open`、写回分支对 Open 为
//!   空操作——子层生命周期纯编排独占（自身 show 的全局 Escape 项对子层是
//!   空操作），逐层仲裁对任意嵌套深度天然成立；嵌套链共享一比特链根标志
//!   （豁免位/Escape 位写链根键）+ Escape 由链中最深打开层消费（一次只关
//!   最深层，官方 KeyP 语义）
//! - **分隔线全宽通边**：官方 `Margin::symmetric(-4,1)` 负横向 padding 是 XAML
//!   「抵消 item margin」手段，egui 等价实现为直接 allocate 容器全宽——−4 在
//!   本布局下无操作，常量不设；纵向前后各 1px = 官方分隔线 padding 纵向半边的
//!   直译（项↔分隔线 3px = item margin 2 + sep padding 1）
//! - **弹层内容含 TextEdit 时按 Escape 关层**（TextEdit 不消费 Escape）——与
//!   WinUI light dismiss 行为一致
//!
//! 关闭判定当帧弹层仍渲染、容器函数仍返回 `Some`（内容闭包多跑一帧），`None`
//! 从下一帧起——调用方勿在内容闭包里做依赖开合态的副作用。

use std::time::Duration;

use egui::{
    Align, Color32, Context, CornerRadius, Frame, Id, Key, Layout, Margin, Popup, PopupAnchor,
    PopupCloseBehavior, PopupKind, Pos2, Rect, RectAlign, Response, Role, Sense, Stroke, TextStyle,
    TextWrapMode, Ui, WidgetInfo, WidgetText, containers::menu::MenuState, pos2, vec2,
};

use crate::palette::{Palette, palette};
use crate::spec::{CORNER_CONTROL, CORNER_WINDOW};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// flyout 内容 padding（官方 FlyoutContentPadding "16,15,16,17"）
const FLYOUT_PADDING: Margin = Margin {
    left: 16,
    right: 16,
    top: 15,
    bottom: 17,
};
/// 两容器共用的官方 MinWidth 数值（FlyoutThemeMinWidth）；方向随容器：
/// flyout 作内容下限、menu 作固定宽基值（见模块坑注）
const FLYOUT_MIN_WIDTH: f32 = 96.0;
/// menu presenter padding（官方 MenuFlyoutPresenterThemePadding "0,2,0,2"）
const MENU_PRESENTER_PADDING: Margin = Margin::symmetric(0, 2);
/// menu_item padding（官方窄档 MenuFlyoutItemThemePadding Narrow "11,4,11,5"——
/// 鼠标/笔/键盘调用档直译；默认档 "11,8,11,9" 是触摸档，坑注留档不设值）
const MENU_ITEM_PADDING: Margin = Margin {
    left: 11,
    right: 11,
    top: 4,
    bottom: 5,
};
/// menu_item 外边距（官方 MenuFlyoutItemMargin "4,2,4,2"；四向全有载体：
/// 左右 4 = 沟宽 inset——item 块浮于容器内的官方 gutter、上下 2 = 纵向间隙——
/// 项距 4px 的载体）
const MENU_ITEM_MARGIN: Margin = Margin::symmetric(4, 2);
/// accelerator 列 margin（官方 KeyboardAcceleratorTextBlock "24,4,0,0"：
/// 左=列间距 24、上=顶微调 4——手绘两列的列间距与纵移载体；官方 Item/Toggle
/// 两模板 4px 顶部分叉收敛单值——Toggle 版 24,0,0,0 不取，坑注留档）
const MENU_ACCELERATOR_MARGIN: Margin = Margin {
    left: 24,
    right: 0,
    top: 4,
    bottom: 0,
};
/// 分隔线高（官方 MenuFlyoutSeparatorHeight；全宽通边见模块坑注）
const MENU_SEPARATOR_HEIGHT: f32 = 1.0;
/// 弹层与锚件间距（官方无数值出处，取 egui menu 先例 0 紧贴）
/// `pub(crate)`：command_bar_view 浮层容器构造共用（r3-M21——同一条构造
/// 路径的两半同批提权，家族共享先例：button.rs pub(crate) 家族共享）
pub(crate) const POPUP_GAP: f32 = 0.0;
/// 勾选槽占位带宽（官方 CheckPlaceholder "28,0,0,0"：12px E73E 字形 + 右 16px
/// 隙；勾选列恒占位、Checked 只切 Opacity 0→1 几何不动——官方 Opacity 门控直译）
const MENU_CHECK_PLACEHOLDER: f32 = 28.0;
/// 图标占位带宽（官方 IconPlaceholder TextBlock margin 28 = 图标槽 16 + 隙 12；
/// 与勾选槽同宽——官方 Placeholder 常量单值直译）
const MENU_ICON_PLACEHOLDER: f32 = MENU_CHECK_PLACEHOLDER;
/// 图标槽边长 = 图标字号（官方 IconRoot Viewbox 16×16 容器 + FontIcon 默认
/// FontSize 16 满槽——char 通道同值承载槽位与字号双语义）
const MENU_ICON_SLOT: f32 = 16.0;
/// 勾选/子菜单 chevron 字形字号（官方 CheckGlyph/SubItemChevron FontSize 12）
const MENU_GLYPH_SIZE: f32 = 12.0;
/// 子层与父行右缘重叠（官方 CascadingMenuHelper m_subMenuOverlapPixels 4——
/// 子层左缘压父行右缘 4px、顶对齐）
const MENU_SUBMENU_OVERLAP: f32 = 4.0;
/// 子菜单 hover 开/关双定时器间隔（官方 MenuShowDelay 注册表缺省 400ms 直译；
/// request_repaint_after 驱动）
const MENU_SHOW_DELAY_SECS: f64 = 0.4;
/// 子菜单 chevron 与文本列的左隙（官方 MenuFlyoutItemChevronMargin 左 24——
/// 手绘 chevron 右贴边、该值作文本列裁剪预算的扣除项）
const MENU_CHEVRON_GAP: f32 = 24.0;
/// Δ 宽度公式固定开销（54 = 沟 8 + padding 左右 22 + 列距 24——Q11 推导；
/// Δ 本体是动态测量值无常量：`accelerator_delta`）
const MENU_WIDTH_FORMULA_FIXED: f32 = 54.0;

// ---- 两帧自锁扫描（官方 presenter 级预扫描的 egui 单 pass 等价物——Q6）----

/// 菜单级扫描结果：首帧（sizing pass 不可见）由 contents 闭包内 item 系累加、
/// 闭包尾存档，次帧起全菜单统一应用——同一扫描三个消费端：占位档（勾选/图标
/// 两布尔）+ 容器宽（占位档 + Δ）+ 根层 close_behavior 档（子菜单布尔，Q12）
#[derive(Clone, Copy, Default)]
struct MenuScan {
    /// 菜单含图标项（图标槽占位）
    has_icon: bool,
    /// 菜单含勾选项（勾选槽占位）
    has_check: bool,
    /// 菜单含子菜单行（根层 close_behavior 切 IgnoreClicks 档）
    has_submenu: bool,
    /// accelerator 行的 (文本 + 加速键) 自然宽 max（Δ 轴扫描——i 遍历
    /// accelerator 项取 max；无 accelerator 菜单恒 0 → Δ=0 自门控）
    max_accel_natural: f32,
    /// 首个可聚焦 item 的 widget id（按渲染顺序第一个 enabled item——开层
    /// 焦点入首项的落点；disabled 项与分隔线天然不上报，M7 兜底。
    /// egui focusable_widgets_in_layer 是 pub(crate) 不可用，扫描通道承载）
    first_focusable: Option<Id>,
}

/// 占位带宽（官方 CheckPlaceholderStates 四档直译：0 / 28 / 28 / 56——
/// 文本左缘按菜单内最宽占位统一右移，全菜单文本对齐）
fn placeholder_band(s: MenuScan) -> f32 {
    let mut band = 0.0;
    if s.has_check {
        band += MENU_CHECK_PLACEHOLDER;
    }
    if s.has_icon {
        band += MENU_ICON_PLACEHOLDER;
    }
    band
}

/// accelerator 宽轴 Δ = max(0, 54 + max_i(text_i + accel_i) − 96)（Q11）：
/// 含 accelerator 菜单容器加宽至加速键列恒完整且文本列不再裁剪；无
/// accelerator 菜单公式自门控 Δ=0、基宽档零变化。与占位增量无交叉项
/// （占位已入容器轴，两轴独立相加——r3 代数闭环核实）
fn accelerator_delta(s: MenuScan) -> f32 {
    (MENU_WIDTH_FORMULA_FIXED + s.max_accel_natural - FLYOUT_MIN_WIDTH).max(0.0)
}

/// 当帧扫描累加器（item 系调用；容器闭包开头清零、闭包尾取走存档）
fn scan_current_update(ctx: &Context, layer_id: Id, f: impl FnOnce(&mut MenuScan)) {
    ctx.data_mut(|d| {
        let key = layer_id.with("menu_scan_current");
        let mut s = d.get_temp::<MenuScan>(key).unwrap_or_default();
        f(&mut s);
        d.insert_temp(key, s);
    });
}

fn scan_current_reset(ctx: &Context, layer_id: Id) {
    ctx.data_mut(|d| d.insert_temp(layer_id.with("menu_scan_current"), MenuScan::default()));
}

fn scan_current_take(ctx: &Context, layer_id: Id) -> MenuScan {
    ctx.data(|d| d.get_temp::<MenuScan>(layer_id.with("menu_scan_current")))
        .unwrap_or_default()
}

fn scan_applied_load(ctx: &Context, layer_id: Id) -> Option<MenuScan> {
    ctx.data(|d| d.get_temp::<MenuScan>(layer_id.with("menu_scan_applied")))
}

fn scan_applied_store(ctx: &Context, layer_id: Id, s: MenuScan) {
    ctx.data_mut(|d| d.insert_temp(layer_id.with("menu_scan_applied"), s));
}

// ---- 链共享标志（Q14——豁免位 + Escape 已处理位，键=链根弹层 Id、帧级清零）----

#[derive(Clone, Copy, Default)]
struct MenuChainFlags {
    /// 帧级清零哨兵（跨帧残留作废）
    pass: u64,
    /// 本帧点击命中某层子菜单行 rect（该点击归行处理：开/保持开——根层本帧不关链）
    click_exempt: bool,
    /// 本帧 Escape 已被子层编排消费（关本层子层——根层 Bool 轨代理恢复保开）
    escape_handled: bool,
}

fn chain_flags_update(ctx: &Context, root_id: Id, f: impl FnOnce(&mut MenuChainFlags)) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        let key = root_id.with("menu_chain_flags");
        let mut flags = d.get_temp::<MenuChainFlags>(key).unwrap_or_default();
        if flags.pass != pass {
            flags = MenuChainFlags {
                pass,
                click_exempt: false,
                escape_handled: false,
            };
        }
        f(&mut flags);
        d.insert_temp(key, flags);
    });
}

fn chain_flags_get(ctx: &Context, root_id: Id) -> MenuChainFlags {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<MenuChainFlags>(root_id.with("menu_chain_flags")))
        .filter(|flags| flags.pass == pass)
        .unwrap_or(MenuChainFlags {
            pass,
            click_exempt: false,
            escape_handled: false,
        })
}

// ---- open_item 状态机载体（egui MenuState 公开 temp 槽位借用——B.5 追记 4）----
//
// 键 = 所在弹层 Area Id。子层显式构造 kind=Menu 时 egui show 收尾自动
// `MenuState::mark_shown`（隔帧自清判定的新鲜度来源），open_item 为公开字段
// 可直接读写；单槽即同层互斥（开新=置新）。焦点链（focus_first/arrow_focus）
// 字段私有不借用——焦点转移自写（子层 sizing pass 尾聚焦首项，Q16）。

fn submenu_open_item(ctx: &Context, layer_id: Id) -> Option<Id> {
    MenuState::from_id(ctx, layer_id, |state| state.open_item)
}

fn set_open_item(ctx: &Context, layer_id: Id, item: Option<Id>) {
    MenuState::from_id(ctx, layer_id, |state| state.open_item = item);
}

/// 本层是否为链上最深打开层的宿主：open_item 指向的子层未开更深的子层。
/// Escape 逐层消费的门控（嵌套链上只有最深打开层消费 Escape——egui
/// `MenuState::is_deepest_open_sub_menu` 同语义先例，自管 open_item 扫描）
fn is_deepest_open_layer(ctx: &Context, popup_id: Id) -> bool {
    submenu_open_item(ctx, popup_id).is_none()
}

// ---- 子菜单行 hover 双定时器（官方 CascadingMenuHelper 开/关定时器同构）----

#[derive(Clone, Copy, Default)]
struct SubmenuTiming {
    /// 指针入行时刻（开定时；400ms 到期开子层）
    hover_since: Option<f64>,
    /// 指针移出「父行 ∪ 子层」命中区后的计划关时刻（关定时；期间回链上取消）
    close_at: Option<f64>,
    /// 上帧指针是否在命中区（hover 开只在**进入边沿**启动——Escape/超时关后
    /// 指针驻留原地不得重开，需移出再移入）
    pointer_was_in: bool,
    /// 键盘开的子层挂起 hover 关定时（egui MenuState::ignore_hover 同语义——
    /// 停驻指针不得关键盘开的子层；指针移动/点击后解除）
    ignore_hover: bool,
    /// 开层焦点入首项待执行（编排开层置位、子层首个主 pass 帧落点后清——
    /// sizing pass 的 ui.is_enabled() 恒 false【egui 全局禁用交互】、首项
    /// 上报缺失，焦点落点必须等主 pass）
    focus_pending: bool,
}

fn timing_load(ctx: &Context, row_id: Id) -> SubmenuTiming {
    ctx.data(|d| d.get_temp::<SubmenuTiming>(row_id.with("submenu_timing")))
        .unwrap_or_default()
}

fn timing_store(ctx: &Context, row_id: Id, t: SubmenuTiming) {
    ctx.data_mut(|d| d.insert_temp(row_id.with("submenu_timing"), t));
}

/// Fluent flyout：任意内容弹层（FlyoutPresenter 预设：layer_bg 底、
/// 1px 边框、CORNER_WINDOW 圆角、官方 padding 栅格、无阴影）。
/// 点击弹层外 / Escape 关闭（light dismiss），层内点击不关、交互正常。
///
/// 注意：点击弹层外的**控件**会关层且该控件照常触发（egui 无层外点击
/// 吸收，与 WinUI tap absorption 不同）；锚件开合惯用法「点击锚件
/// toggle」不受影响（锚件在弹层覆盖区外）。
///
/// `open` 由调用方持态（多 flyout 并存语义）；返回层内容产出。
/// 关闭判定当帧弹层仍渲染、本函数仍返回 `Some`（内容闭包多跑一帧），
/// `None` 从下一帧起——调用方勿在内容闭包里做依赖开合态的副作用。
pub fn flyout<R>(
    ui: &mut Ui,
    anchor: &Response,
    open: &mut bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let frame = popup_frame(palette(ui.ctx().theme()), FLYOUT_PADDING);
    Popup::from_response(anchor)
        .open_bool(open)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .gap(POPUP_GAP)
        .frame(frame)
        .show(|ui| {
            // 内容最小宽 = 官方 presenter MinWidth（官方 96 为总宽含 padding，
            // 封装施加在内容层，实际总宽 ≥130 = 96 + padding 32 + stroke 2）；
            // 无 justify 无整行 allocate，min_width 自锁稳定
            ui.set_min_width(FLYOUT_MIN_WIDTH);
            add_contents(ui)
        })
        .map(|response| response.inner)
}

/// Fluent 菜单弹层（MenuFlyout 预设：同 [`flyout`] 视觉 + presenter padding
/// 0,2,0,2 + 项距 4px）。点击任意处关闭（项点执行即关）；
/// 链含子菜单行时关闭语义由编排接管（见 [`orchestrate_submenu`]）。
/// 边角语义同 [`flyout`]（层外控件照常触发、关闭当帧仍 Some）。
pub fn menu_flyout<R>(
    ui: &mut Ui,
    anchor: &Response,
    open: &mut bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let ctx = ui.ctx().clone();
    let popup_id = anchor.id.with("menu_flyout");
    // 两帧自锁应用值（上帧扫描）：容器宽与 close_behavior 档均次帧起生效——
    // 首帧（sizing pass 不可见）按基宽收集档位与 Δ，首个可见帧即终态
    let applied = scan_applied_load(&ctx, popup_id).unwrap_or_default();
    // 根层 close_behavior 分档（Q12）：链含子菜单行 → IgnoreClicks（关链由
    // 编排几何路由接管——本库无 MenuState 门控注册前的 CloseOnClick 会把
    // 「点子菜单行」误判关链）；不含 → CloseOnClick 现役原样（既有菜单零行为
    // 变化）。档位切换次帧生效（与占位档同语义）
    let close_behavior = if applied.has_submenu {
        PopupCloseBehavior::IgnoreClicks
    } else {
        PopupCloseBehavior::CloseOnClick
    };
    let was_open_last_frame = ctx.read_response(popup_id).is_some();

    // 显式构造（不走 Popup::menu：其 menu_style 注入污染内容 Style——模块坑注）；
    // 布局显式钉 top_down 非 justified（item 固定宽与布局解耦，首帧不顶满），
    // Menu kind 同时接管层内方向键导航与 Escape 消费（egui 内建）
    let result = menu_popup_shell(
        ui,
        Popup::from_response(anchor)
            .id(popup_id)
            .open_bool(open)
            .kind(PopupKind::Menu)
            .close_behavior(close_behavior)
            .layout(Layout::top_down(Align::LEFT))
            .gap(POPUP_GAP),
        add_contents,
    );

    // 链收尾编排（Q14 几何路由 + Escape 逐层仲裁）——仅链含子菜单行接管
    if applied.has_submenu {
        menu_chain_close_orchestration(&ctx, popup_id, open, was_open_last_frame);
    }
    result
}

/// menu 弹层壳（[`menu_flyout`] / [`edit_menu_flyout`] 共用）：Fluent frame
/// 壳、Menu kind、容器宽公式 = 基宽 96 + 占位增量 + Δ（Q11 两帧自锁——宽度
/// 过渡落在不可见首帧，用户无感；项距全由 item margin 上下 2+2 承担，勿叠
/// egui 默认 8px 项距）与链根登记。调用方预构造 Popup（id / open 通道 /
/// anchor 定位 / close_behavior / 布局 / gap 各自定），壳补 frame 与扫描。
/// 宽度模型真源在本组件（popup.md 宽度模型节）——消费方按公式共享本行代码，
/// 无独立常量（EM-9）。
fn menu_popup_shell<R>(
    ui: &mut Ui,
    popup: Popup<'_>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let ctx = ui.ctx().clone();
    let frame = popup_frame(palette(ui.ctx().theme()), MENU_PRESENTER_PADDING);
    popup
        .frame(frame)
        .show(|ui| {
            let layer_id = ui.layer_id().id;
            // 链根登记（本层即链根——子层豁免位/Escape 位写回此键）
            ctx.data_mut(|d| d.insert_temp(layer_id.with("menu_chain_root"), layer_id));
            // 容器固定宽 = min = max（窄条稳定；BOTTOM_START 左锚下宽度向右
            // 延展、锚定边不动）= 基宽 96 + 占位增量 + Δ（Q11——上帧扫描值，
            // 首帧按基宽收集、次帧起终态）；项距归零
            let applied = scan_applied_load(&ctx, layer_id).unwrap_or_default();
            ui.set_width(FLYOUT_MIN_WIDTH + placeholder_band(applied) + accelerator_delta(applied));
            ui.spacing_mut().item_spacing.y = 0.0;
            scan_current_reset(&ctx, layer_id);
            let r = add_contents(ui);
            scan_applied_store(&ctx, layer_id, scan_current_take(&ctx, layer_id));
            r
        })
        .map(|response| response.inner)
}

/// 菜单项：整行命中，hover/pressed Fluent 档；`clicked()` 为动作判定，
/// 层随关闭语义自动关。单能力便捷入口（全参数化用 [`MenuItem`] builder）。
pub fn menu_item(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    MenuItem::new(text).show(ui)
}

/// 菜单项 + 右列加速键文本（`text_secondary`、右对齐、margin 24,4,0,0）；
/// 不换行，accelerator 菜单容器按 Δ 加宽后文本列恒完整（无 accelerator 长文本
/// 走裁剪申报不变）。单能力便捷入口（全参数化用 [`MenuItem`] builder）。
pub fn menu_item_accelerator(
    ui: &mut Ui,
    text: impl Into<WidgetText>,
    accelerator: impl Into<WidgetText>,
) -> Response {
    MenuItem::new(text).accelerator(accelerator).show(ui)
}

/// 菜单项 builder（官方 MenuFlyoutItem 家族四能力全参数化——图标位 / 勾选
/// 标记 / 快捷键 / 子菜单，自由组合；函数组合爆炸故取 builder 形态，
/// [`menu_item`] / [`menu_item_accelerator`] 是单能力便捷入口）。
///
/// # 各能力
///
/// - `.icon(char)`：文本左 16×16 槽（官方 IconRoot Viewbox 等价——MDL2 码位
///   16px 字号满槽）；ImageIcon/BitmapIcon 无载体（字体链只承载 char 码位）
/// - `.checked(&mut bool)`：最左恒占位 28px 槽（12px E73E 对勾 + 右 16 隙），
///   勾选只切 Opacity 0→1 几何不动；点击翻转后**照常关层**（官方
///   ToggleMenuFlyoutItem 语义——不保开）
/// - `.accelerator(text)`：右列（列距 24、右对齐、`text_secondary`）；accelerator
///   菜单容器按 Δ 轴加宽
/// - `.submenu(闭包)`：行右缘 E974 chevron、hover 400ms 开/点击即开/键盘
///   Right 开——编排内置（详见 [`orchestrate_submenu`]）；子层行不显示
///   accelerator 列（官方 SubItem 模板无该 part——与 `.accelerator` 同用时
///   accelerator 忽略）
///
/// 占位对齐是菜单级语义（两帧自锁扫描全菜单统一档）；脱离 [`menu_flyout`]
/// 单独调用时按本项自身档（无跨项对齐需求）。
///
/// # 用法
///
/// ```text
/// MenuItem::new("文本").icon(icon::PAGE).show(ui);
/// MenuItem::new("文本").checked(&mut flag).show(ui);
/// MenuItem::new("文本").accelerator("Ctrl+P").show(ui);
/// MenuItem::new("文本").submenu(|ui| { ... }).show(ui);
/// ```
/// 子菜单内容闭包（builder 槽位——settings_card 动作区闭包先例）
pub type SubmenuContents<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

pub struct MenuItem<'a> {
    text: WidgetText,
    icon: Option<char>,
    checked: Option<&'a mut bool>,
    accelerator: Option<WidgetText>,
    submenu: Option<SubmenuContents<'a>>,
}

impl<'a> MenuItem<'a> {
    /// 新建菜单项（文本必填——官方 [contentproperty("Text")] 直译）
    pub fn new(text: impl Into<WidgetText>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            checked: None,
            accelerator: None,
            submenu: None,
        }
    }

    /// 图标位：文本左 16×16 槽、MDL2 码位（icons.rs 常量）
    pub fn icon(mut self, icon: char) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 勾选标记：调用方持态，点击翻转、照常关层（官方 Toggle 语义直译）
    pub fn checked(mut self, checked: &'a mut bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// 快捷键右列（子菜单行不显示——官方 SubItem 模板无该 part）
    pub fn accelerator(mut self, accelerator: impl Into<WidgetText>) -> Self {
        self.accelerator = Some(accelerator.into());
        self
    }

    /// 子菜单：内容闭包在子层弹层里渲染（视觉=顶层菜单同款；可嵌套）
    pub fn submenu(mut self, contents: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.submenu = Some(Box::new(contents));
        self
    }

    /// 渲染菜单项（返回行 Response——`clicked()` 为动作判定）
    pub fn show(self, ui: &mut Ui) -> Response {
        let MenuItem {
            text,
            icon,
            mut checked,
            accelerator,
            submenu,
        } = self;
        let enabled = ui.is_enabled();
        let p = palette(ui.ctx().theme());
        let ctx = ui.ctx().clone();
        let label = text.text().to_string();
        let layer_id = ui.layer_id().id;

        // no-wrap 手绘（官方 TextTrimming=Clip 单行模板；换行走 egui 会引入
        // 竖排折行——手绘 galley 是唯一对齐载体，现役先例）
        let text_gal = text.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        );
        let accel_gal = accelerator
            .filter(|_| submenu.is_none()) // 子菜单行不显示 accelerator 列
            .map(|a| {
                a.into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextStyle::Small, // 官方 KeyboardAcceleratorTextBlock Caption 阶直译（res §392，12px）——egui 0.37 无 Caption 档，本库 Small 档 12px 同值承载（style.rs 字阶 ramp：Body 14 / Small 12；impl-r1 F2 仲裁修正，初实现 Body 14 为漏译）
                )
            });

        // 占位档（弹层应用帧扫描；无容器调用=本项自身档——单 item 无对齐需求）
        let scan = scan_applied_load(&ctx, layer_id).unwrap_or(MenuScan {
            has_icon: icon.is_some(),
            has_check: checked.is_some(),
            has_submenu: submenu.is_some(),
            max_accel_natural: 0.0,
            first_focusable: None,
        });
        let check_band = if scan.has_check {
            MENU_CHECK_PLACEHOLDER
        } else {
            0.0
        };
        let band = check_band
            + if scan.has_icon {
                MENU_ICON_PLACEHOLDER
            } else {
                0.0
            };

        // 自然高 = item padding 纵和（窄档 4+5=9）+ 文本行高（≈16.7，实测总和
        // ≈26——官方窄档 24-28 区间口径）——不是常量（随文本行高走）；图标/
        // 对勾/chevron 在固定槽内、不参与行高（官方 Viewbox/固定字号直译）
        let text_h = text_gal
            .size()
            .y
            .max(accel_gal.as_ref().map_or(0.0, |g| g.size().y));
        let natural_height =
            MENU_ITEM_PADDING.top as f32 + MENU_ITEM_PADDING.bottom as f32 + text_h;

        // 纵向前后各 2px（XAML margin 上下不折叠：首项顶 2+presenter 2=4、相邻
        // 2+2=4、末项底 2+2=4——项距 4px 全由这里承担）
        ui.add_space(MENU_ITEM_MARGIN.top as f32);
        // 行布局必须显式 left_to_right(Align::TOP)——`ui.horizontal()`（=Center
        // 对齐）会 fill 弹层剩余可用高并把 widget rect 垂直居中：窄档行高 25 <
        // 可用高 32 时相邻项 rect 间距被撑到 7px（现役 33 高恰好盖过可用高从未
        // 暴露——实测踩坑，egui next_frame_ignore_wrap 的 Center fill 语义）
        let response = ui
            .with_layout(Layout::left_to_right(Align::TOP), |ui| {
                // 左沟（官方 gutter）：item 块浮于容器内，命中区不含沟
                // （点沟=点容器=关层，与纵向空档同构口径）
                ui.add_space(MENU_ITEM_MARGIN.left as f32);
                let (rect, response) = ui.allocate_exact_size(
                    vec2(
                        ui.available_width() - MENU_ITEM_MARGIN.right as f32,
                        natural_height,
                    ),
                    Sense::click(), // 自带 FOCUSABLE：可点 + 可被方向键聚焦
                );
                // AccessKit：role=MenuItem；勾选项带 Toggle 语义（accesskit
                // selected 态——WidgetInfo::selected 通道）。子菜单项
                // ExpandCollapse 语义 egui 无直接通道（坑注申报）
                response.widget_info(|| match &checked {
                    Some(flag) => {
                        WidgetInfo::selected(Role::MenuItem, enabled, **flag, label.clone())
                    }
                    None => WidgetInfo::labeled(Role::MenuItem, enabled, label.clone()),
                });

                // 每帧扫描上报（容器闭包已清零当帧累加器——item 累加、闭包尾
                // 取走；首项上报按渲染顺序首个 enabled item 胜出）
                scan_current_update(&ctx, layer_id, |s| {
                    s.has_icon |= icon.is_some();
                    s.has_check |= checked.is_some();
                    s.has_submenu |= submenu.is_some();
                    if let Some(ag) = &accel_gal {
                        s.max_accel_natural =
                            s.max_accel_natural.max(text_gal.size().x + ag.size().x);
                    }
                    if enabled && s.first_focusable.is_none() {
                        s.first_focusable = Some(response.id);
                    }
                });

                if ui.is_rect_visible(rect) {
                    let painter = ui.painter();
                    // 子菜单开态（展开态行底 = hover 档——官方 SubMenuOpened 直译）
                    let popup_id = response.id.with("submenu_popup");
                    let is_open =
                        submenu.is_some() && submenu_open_item(&ctx, layer_id) == Some(popup_id);
                    // hover/pressed 底（官方 Subtle Secondary/Tertiary 同源收敛；
                    // disabled 无底色）；子层开时恒 hover 底
                    let fill = if !enabled {
                        None
                    } else if response.is_pointer_button_down_on() {
                        Some(p.pressed_bg)
                    } else if response.hovered() || is_open {
                        Some(p.hover_bg)
                    } else {
                        None
                    };
                    if let Some(fill) = fill {
                        painter.rect_filled(rect, CornerRadius::same(CORNER_CONTROL), fill);
                    }
                    let text_color = if enabled {
                        p.text_primary
                    } else {
                        p.text_muted
                    };

                    let content_x = rect.left() + MENU_ITEM_PADDING.left as f32;
                    let text_y = rect.top() + MENU_ITEM_PADDING.top as f32;
                    let center_y = rect.center().y;
                    let text_x = content_x + band;

                    // 勾选列（槽首 12px E73E）：Checked 只切 Opacity 0→1——
                    // 未勾选画全透明（几何占位由 band 承担，行高不动）
                    if let Some(flag) = &checked {
                        let is_checked = **flag;
                        let check_gal = WidgetText::from(crate::icon_text(
                            crate::icon::CHECKMARK,
                            MENU_GLYPH_SIZE,
                        ))
                        .into_galley(
                            ui,
                            Some(TextWrapMode::Extend),
                            f32::INFINITY,
                            TextStyle::Body,
                        );
                        let check_color = if is_checked && enabled {
                            p.text_secondary // 官方 CheckGlyph Normal 档色链
                        } else if is_checked {
                            p.text_muted // disabled 勾选：Disabled 档可见弱化
                        } else {
                            Color32::TRANSPARENT // Opacity 0（几何不动）
                        };
                        painter.galley(
                            pos2(content_x, center_y - check_gal.size().y / 2.0),
                            check_gal,
                            check_color,
                        );
                    }

                    // 图标槽（16×16，文本左；勾选槽存在时图标画在其后——官方
                    // CheckAndIconPlaceholder IconRoot margin 28 直译）；色随
                    // 文字列（text_primary / disabled text_muted）
                    if let Some(glyph) = icon {
                        let icon_gal = WidgetText::from(crate::icon_text(glyph, MENU_ICON_SLOT))
                            .into_galley(
                                ui,
                                Some(TextWrapMode::Extend),
                                f32::INFINITY,
                                TextStyle::Body,
                            );
                        painter.galley(
                            pos2(content_x + check_band, center_y - icon_gal.size().y / 2.0),
                            icon_gal,
                            text_color,
                        );
                    }

                    // accelerator 行：两列手绘（列距 24、右对齐、文本列裁剪保
                    // 加速键完整——accelerator 菜单容器已按 Δ 加宽，行内预算
                    // 恒 ≥ 需求、文本列不再裁；无 accelerator 长文本裁剪申报
                    // 不变）
                    if let Some(ag) = &accel_gal {
                        let accel_color = if enabled {
                            p.text_secondary
                        } else {
                            p.text_muted
                        };
                        // 横向预算 = item 本体 − padding 左右 22
                        let budget = rect.width()
                            - MENU_ITEM_PADDING.left as f32
                            - MENU_ITEM_PADDING.right as f32;
                        let text_w =
                            (budget - MENU_ACCELERATOR_MARGIN.left as f32 - ag.size().x).max(0.0);
                        let accel_x = rect.right() - MENU_ITEM_PADDING.right as f32 - ag.size().x;
                        let accel_y = text_y + MENU_ACCELERATOR_MARGIN.top as f32;
                        // 预算精确为零时整列不画（TextTrimming=Clip 语义：
                        // 装不下任何东西=空）；预算为正时按列宽裁剪
                        if text_w > 0.0 {
                            painter
                                .with_clip_rect(Rect::from_min_size(
                                    pos2(text_x, rect.top()),
                                    vec2(text_w, rect.height()),
                                ))
                                .galley(pos2(text_x, text_y), text_gal.clone(), text_color);
                        }
                        painter.galley(pos2(accel_x, accel_y), ag.clone(), accel_color);
                    } else if submenu.is_some() {
                        // 子菜单行：右缘 E974 chevron + 文本裁剪保 chevron
                        let chev_gal = WidgetText::from(crate::icon_text(
                            crate::icon::CHEVRON_RIGHT_MED,
                            MENU_GLYPH_SIZE,
                        ))
                        .into_galley(
                            ui,
                            Some(TextWrapMode::Extend),
                            f32::INFINITY,
                            TextStyle::Body,
                        );
                        // chevron 色：text_secondary；pressed 时 text_muted
                        // （官方 SubItemChevron Pressed 档唯一变档——本库前景
                        // 官方 Tertiary『更弱』档语义收敛，number_box spin 钮
                        // pressed 同型先例）
                        let chev_color = if !enabled || response.is_pointer_button_down_on() {
                            p.text_muted
                        } else {
                            p.text_secondary
                        };
                        let chev_x =
                            rect.right() - MENU_ITEM_PADDING.right as f32 - chev_gal.size().x;
                        painter.galley(
                            pos2(chev_x, center_y - chev_gal.size().y / 2.0),
                            chev_gal,
                            chev_color,
                        );
                        // 文本列宽 = chevron 左缘 − 左隙 24 − 文本列起点（零宽
                        // 守卫同 accelerator 行）
                        let text_w = (chev_x - MENU_CHEVRON_GAP - text_x).max(0.0);
                        if text_w > 0.0 {
                            painter
                                .with_clip_rect(Rect::from_min_size(
                                    pos2(text_x, rect.top()),
                                    vec2(text_w, rect.height()),
                                ))
                                .galley(pos2(text_x, text_y), text_gal.clone(), text_color);
                        }
                    } else {
                        // 普通行：直画（现役无裁剪——长文本溢出为现役申报行为）
                        painter.galley(pos2(text_x, text_y), text_gal.clone(), text_color);
                    }

                    // 焦点环（Outside）：键盘方向键导航聚焦为必然运行态
                    if response.has_focus() {
                        crate::paint_focus_ring(ui, &response, rect, CORNER_CONTROL);
                    }
                }
                response
            })
            .inner;
        ui.add_space(MENU_ITEM_MARGIN.bottom as f32);

        // 勾选翻转（官方 Tgl.cpp 直译：先翻 IsChecked 再走关层链——不保开）
        if response.clicked()
            && let Some(flag) = &mut checked
        {
            **flag = !**flag;
        }

        // 子菜单编排（路径乙：open_item 状态机 + 显式 Popup 子层）
        if let Some(contents) = submenu {
            let popup_id = response.id.with("submenu_popup");
            orchestrate_submenu(&ctx, &response, popup_id, layer_id, contents);
        }

        response
    }
}

/// 子菜单编排（路径乙——官方 CascadingMenuHelper/MenuFlyoutSubItem 时序直译）：
///
/// - **hover 开**：指针入父行 400ms（[`MENU_SHOW_DELAY_SECS`]）后开（同层
///   互斥：open_item 单槽置新即关旧）；**点击行**：未开即开（跳 400ms——显式
///   意图优先，置豁免位）/ 已开保持开（置豁免位——无点击关闭语义）；**键盘开**：
///   焦点在父行 Right
/// - **hover 关**：指针移出「父行 ∪ 子层」命中区延迟 400ms 关、期间回链上
///   取消（双定时器同值）；**键盘关**：焦点在子层 Left；**Escape**：关本层
///   子层 + 置已处理位（逐层消费——根层收尾见位保开，Q14 仲裁。仅链中最深
///   打开层消费——嵌套时浅层放行，一次 Escape 只关最深层）
/// - **开层焦点**：开即焦点入子层首项（三通道同轨——Q16；子层 sizing pass
///   尾聚焦首个可聚焦 item，M7 兜底：disabled 项与分隔线天然不在
///   focusable 列表）；**关层焦点**：回父行
/// - **层序**：父行被点击/按压的帧子层 `move_to_top` 保居顶（Q15——egui
///   SubMenu 先例逐字同法）
/// - **子层**：显式 [`Popup`] 构造（kind=Menu 白得 egui 层内 Up/Down 循环与
///   mark_shown；close_behavior 恒 IgnoreClicks——点击关闭语义全由根层编排
///   几何路由接管，Q12）；位置 RIGHT_START + gap −4（item 右缘 −4px 重叠 +
///   顶对齐——官方重叠常数直译；负 gap 为纯线性算术 egui 无钳制）；容器宽
///   同基宽公式（子层自己的两帧扫描——子层行无 accelerator 列 → Δ 恒 0
///   自门控）；可嵌套（嵌套链共享一比特链根标志：豁免位/Escape 位按
///   [`chain_root_of`] 写链根键、根层收尾统一读根键；Escape 由链中最深
///   打开层消费——[`is_deepest_open_layer`]；open_item 状态按层键隔离）
///
/// disabled 子菜单行不编排（官方 disabled SubItem 不展开）。
fn orchestrate_submenu<'a>(
    ctx: &Context,
    row: &Response,
    popup_id: Id,
    parent_layer: Id,
    contents: Box<dyn FnOnce(&mut Ui) + 'a>,
) {
    if !row.enabled() {
        return;
    }
    let p = palette(ctx.theme());
    let now = ctx.time();
    let mut timing = timing_load(ctx, row.id);

    let is_open = submenu_open_item(ctx, parent_layer) == Some(popup_id);
    let hovered = row.hovered();
    // 子层命中区用上帧几何（本帧 show 尚未跑、read_response 读上帧 response——
    // 每帧面积微动可忽略）
    let sub_rect = ctx.read_response(popup_id).map(|r| r.rect);
    let pointer = ctx.pointer_hover_pos();
    // 命中区 = 「父行 ∪ 本层子层 ∪ 后代子层链」——指针在任一代弹层内都不算
    // 离链（官方 CascadingMenuHelper 链式 CancelCloseSubMenu 直译：仅查直接
    // 子层会在嵌套时误启浅层关定时——指针入孙层、A 层误关连带 B 层消亡，
    // 实测踩坑）
    let mut in_sub = pointer
        .zip(sub_rect)
        .is_some_and(|(pos, r)| r.contains(pos));
    let mut cursor_layer = submenu_open_item(ctx, popup_id);
    while let Some(layer) = cursor_layer {
        if let Some(pos) = pointer
            && let Some(r) = ctx.read_response(layer).map(|r| r.rect)
            && r.contains(pos)
        {
            in_sub = true;
            break;
        }
        cursor_layer = submenu_open_item(ctx, layer);
    }
    let in_hit = hovered || in_sub;

    let clicked = row.clicked();
    let mut should_open = false;
    let mut should_close = false;
    // 进入边沿：hover 开定时只在指针「从外进入命中区」的帧启动——Escape/超时
    // 关后驻留原地不重开（移出再移入才重新计时）
    let entered = in_hit && !timing.pointer_was_in;
    // 键盘开判定（Enter/Space 走 clicked 的键盘 click 同轨）
    let right_open = row.has_focus() && ctx.input(|i| i.key_pressed(Key::ArrowRight));
    if right_open {
        // 取消 egui 默认焦点导航（方向键挂起在 memory、end_pass 全局消费——
        // egui SubMenu 同款 move_focus(None) 手法）
        ctx.memory_mut(|mem| mem.move_focus(egui::FocusDirection::None));
    }

    // ---- 开通道（未开时判定）----
    if !is_open {
        if right_open || clicked {
            should_open = true; // 点击行 = 未开即开（跳 400ms）
        } else if entered {
            timing.hover_since = Some(now);
            ctx.request_repaint_after(Duration::from_secs_f64(MENU_SHOW_DELAY_SECS));
        } else if hovered && let Some(t0) = timing.hover_since {
            if now - t0 >= MENU_SHOW_DELAY_SECS {
                should_open = true;
            } else {
                ctx.request_repaint_after(Duration::from_secs_f64(
                    (t0 + MENU_SHOW_DELAY_SECS - now).max(0.0),
                ));
            }
        } else if !in_hit {
            timing.hover_since = None;
        }
    }

    if should_open {
        // 同层互斥：open_item 单槽置新即关旧
        set_open_item(ctx, parent_layer, Some(popup_id));
        timing.hover_since = None;
        timing.close_at = None;
        timing.ignore_hover = right_open && !clicked; // 键盘开挂起 hover 关
        timing.focus_pending = true; // 焦点入首项（子层首个主 pass 落点——Q16）
        if clicked {
            // 点击归行处理（豁免位写链根键——根层收尾统一读根键，嵌套层行
            // 点击同样豁免，Q14「键=链根弹层 Id」）
            chain_flags_update(ctx, chain_root_of(ctx, parent_layer), |f| {
                f.click_exempt = true
            });
        }
    } else if clicked {
        // 已开保持开（无点击关闭语义——egui 先例）+ 豁免位（链根键同上）
        chain_flags_update(ctx, chain_root_of(ctx, parent_layer), |f| {
            f.click_exempt = true
        });
    }

    // ---- 关通道（已开时判定）----
    if is_open && !should_open {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            // Escape 逐层消费（仅链中最深打开层消费——官方 KeyP「子层 Escape
            // 关当前子层」，嵌套时浅层编排放行、一次 Escape 只关最深层）：
            // 关本层子层 + 置已处理位（链根键，根层收尾见位保开——egui 全局
            // Escape 项各层同帧都判 should_close，仲裁必需）
            if is_deepest_open_layer(ctx, popup_id) {
                should_close = true;
                chain_flags_update(ctx, chain_root_of(ctx, parent_layer), |f| {
                    f.escape_handled = true
                });
            }
        } else if ctx.input(|i| i.key_pressed(Key::ArrowLeft))
            && ctx
                .memory(|mem| mem.focused())
                .and_then(|id| ctx.read_response(id))
                .is_some_and(|r| r.layer_id.id == popup_id)
        {
            // 键盘关：焦点在子层 Left（Right 链的镜像——Q16 关侧焦点回父行
            // 在 should_close 统一处理）。子层本帧已关、其 handle_keyboard
            // 不再跑、根层 handle_keyboard 对层外焦点早退——挂起的 Left 方向
            // 会到 end_pass 全局导航覆盖焦点回移，须显式取消
            should_close = true;
            ctx.memory_mut(|mem| mem.move_focus(egui::FocusDirection::None));
        } else {
            // hover 关定时（键盘开的子层被 ignore_hover 挂起——指针移动或
            // 点击后解除，egui MenuState 同款）
            let pointer_changed =
                ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO || i.pointer.any_click());
            if pointer_changed {
                timing.ignore_hover = false;
            }
            if in_hit {
                timing.close_at = None; // 指针回链上：取消关
            } else if !timing.ignore_hover {
                match timing.close_at {
                    None => {
                        timing.close_at = Some(now + MENU_SHOW_DELAY_SECS);
                        ctx.request_repaint_after(Duration::from_secs_f64(MENU_SHOW_DELAY_SECS));
                    }
                    Some(t) if now >= t => should_close = true,
                    Some(_) => {}
                }
            }
        }
    }

    if should_close {
        set_open_item(ctx, parent_layer, None);
        timing.close_at = None;
        timing.hover_since = None;
        timing.focus_pending = false;
        // 关侧焦点回父行（Escape / Left / hover 超时三通道同轨——Q16）
        ctx.memory_mut(|mem| mem.request_focus(row.id));
    }

    timing.pointer_was_in = in_hit;
    timing_store(ctx, row.id, timing);

    let open_now = (is_open && !should_close) || should_open;
    if !open_now {
        return;
    }

    // ---- 显式 Popup 子层（视觉 = 顶层菜单同款 frame）----
    let frame = popup_frame(p, MENU_PRESENTER_PADDING);
    Popup::from_response(row)
        .id(popup_id)
        .kind(PopupKind::Menu) // 白得 egui 层内 Up/Down 循环 + mark_shown
        .open(true)
        .close_behavior(PopupCloseBehavior::IgnoreClicks) // 关闭语义由根层编排接管
        .layout(Layout::top_down(Align::LEFT))
        .align(RectAlign::RIGHT_START)
        .gap(-MENU_SUBMENU_OVERLAP) // item 右缘 −4px 重叠 + 顶对齐
        .frame(frame)
        .show(|ui| {
            // 父行交互帧移顶（Q15——egui SubMenu 先例逐字同法：
            // 「Ensure our layer stays on top when the button is clicked」）
            if row.clicked() || row.is_pointer_button_down_on() {
                ui.ctx().move_to_top(ui.layer_id());
            }
            let sub_layer = ui.layer_id().id;
            // 链根传播（嵌套层的豁免位/Escape 位写回链根键）
            let chain_root = chain_root_of(ctx, parent_layer);
            ctx.data_mut(|d| d.insert_temp(sub_layer.with("menu_chain_root"), chain_root));
            // 子层同款两帧自锁：容器宽 = 基宽 + 自己的占位档 + 自己的 Δ
            // （子层行无 accelerator 列 → Δ 恒 0 自门控）
            let applied = scan_applied_load(ctx, sub_layer).unwrap_or_default();
            ui.set_width(FLYOUT_MIN_WIDTH + placeholder_band(applied) + accelerator_delta(applied));
            ui.spacing_mut().item_spacing.y = 0.0;
            scan_current_reset(ctx, sub_layer);
            contents(ui);
            // 开层焦点入子层首项（Q16 三通道同轨；落点 = 本帧扫描上报的首个
            // 可聚焦 item：渲染顺序第一个 enabled item、disabled 项与
            // hover-only 分隔线天然不上报，M7 兜底。焦点落点在**首个主 pass**
            // 帧——sizing pass 的 ui.is_enabled() 恒 false【egui 全局禁用
            // 交互】、enabled 判定失真，timing.focus_pending 承载待执行标志）
            let scan = scan_current_take(ctx, sub_layer);
            let first_focusable = scan.first_focusable;
            scan_applied_store(ctx, sub_layer, scan);
            if !ui.is_sizing_pass() {
                let mut timing = timing_load(ctx, row.id);
                if timing.focus_pending
                    && let Some(id) = first_focusable
                {
                    ctx.memory_mut(|mem| mem.request_focus(id));
                    timing.focus_pending = false;
                    timing_store(ctx, row.id, timing);
                }
            }
        });
}

/// 链根弹层 Id（本层未登记时即链根——顶层行场景等价）
fn chain_root_of(ctx: &Context, layer_id: Id) -> Id {
    ctx.data(|d| d.get_temp::<Id>(layer_id.with("menu_chain_root")))
        .unwrap_or(layer_id)
}

/// 整链关闭编排（Q14——根层收尾几何路由 + Escape 逐层仲裁；仅链含子菜单行时
/// 由 [`menu_flyout`] 在 show 之后调用）：
///
/// - **几何路由关链**：点击（press 起于链已开）且未命中任何子菜单行 rect
///   （豁免位未置）→ 全关链——覆盖根层项/子层项/根层空档/子层空档/链外点击
///   全部情形（项动作由控件自身 `clicked()` 同帧承担——Q13 单帧等价，无跨帧
///   「父关子留」窗口）；`press_started_while_open` 复刻 egui `Popup::show`
///   同款 temp 逻辑（开层那帧的点击不判关）
/// - **Escape 仲裁**：子层编排已消费（escape_handled 置位）→ 根层 Bool 轨
///   代理恢复（`*open = true`——egui show 收尾已按全局 Escape 项写回 false，
///   恢复发生在同帧收尾、次帧 Bool 照常驱动）；未消费（子层未开/焦点在根层）
///   → 关整链（show 写回 false 即关——编排补清 open_item 清链）
fn menu_chain_close_orchestration(
    ctx: &Context,
    root_id: Id,
    open: &mut bool,
    was_open_last_frame: bool,
) {
    let flags = chain_flags_get(ctx, root_id);
    let (any_pressed, any_click) = ctx.input(|i| (i.pointer.any_pressed(), i.pointer.any_click()));
    let escape_now = ctx.input(|i| i.key_pressed(Key::Escape));

    // press_started_while_open（egui show 同款 temp 逻辑）
    let press_key = root_id.with("menu_press_started");
    let press_started = if !was_open_last_frame {
        ctx.data_mut(|d| d.remove::<bool>(press_key));
        false
    } else if any_pressed {
        ctx.data_mut(|d| d.insert_temp(press_key, true));
        true
    } else {
        ctx.data(|d| d.get_temp::<bool>(press_key)).unwrap_or(false)
    };

    // 几何路由关链（Escape 帧让位于逐层仲裁——同帧点击+Escape 属物理不可行
    // 输入，语义结果良性）
    if !escape_now && press_started && any_click && !flags.click_exempt {
        *open = false;
        set_open_item(ctx, root_id, None);
        ctx.data_mut(|d| d.remove::<bool>(press_key));
    }

    if escape_now {
        if flags.escape_handled {
            // 子层已消费：根层 Bool 轨代理恢复（保开）
            *open = true;
        } else {
            // 子层未消费：关整链（show 已写回 false——编排补清 open_item）
            *open = false;
            set_open_item(ctx, root_id, None);
        }
    }
}

/// 菜单分隔线：1px、全宽直通容器边、纵向前后各 1px 间隙（项↔分隔线 3px
/// 节奏）。返回行 Response（高 1px 断言载体；家族一致——progress_bar
/// 先例，egui 内建 Separator 同返 Response）。
///
/// 色源 `divider` 槽（官方 MenuFlyoutSeparator 与 DividerStrokeColorDefault
/// 同源——SE-1 换轨治本对齐；迭代㉔ 起脱离 border_strong）+ a11y
/// `Role::Splitter` 同轨（SE-4——与新 separator 同视觉元素同语义无分叉）。
pub fn menu_separator(ui: &mut Ui) -> Response {
    let p = palette(ui.ctx().theme());
    // 纵向前后各 1px（官方项↔分隔线 3px 节奏 = item 后 space 2 + sep 前 space 1，
    // 两侧对称；官方 MenuFlyoutSeparatorThemePadding 纵向 1 的直译——数值与
    // 分隔线高同源，非同一概念，不作常量）
    ui.add_space(1.0);
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), MENU_SEPARATOR_HEIGHT),
        Sense::hover(),
    );
    response.widget_info(|| WidgetInfo::new(Role::Splitter));
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, 0, p.divider);
    }
    ui.add_space(1.0);
    response
}

// ---- EditMenu 编辑动作预设（menu 家族动作预设封装，非新控件——EM-1）----

/// EditMenu 六动作信号（EM-2）：**执行权全归调用方**——Copy 调用方拿选区
/// 自走 `ctx.copy_text`；Cut = 复制 + 删除两步；Paste 调用方自取剪贴板通道
/// （egui 无面板级「读剪贴板写进指定 String」通道）；Undo/Redo 调用方自持
/// 历史栈（egui 内建 undo 是光标状态栈、无外部触发通道）。库内不做任何
/// 剪贴板/文本变更。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditAction {
    Cut,
    Copy,
    Paste,
    Undo,
    Redo,
    SelectAll,
}

/// EditMenu 条件矩阵状态入参（EM-3）：调用方合成（按目标编辑器的真实状态），
/// 库内按官方 TextBox 矩阵裁剪动作集——Cut=非只读 ∧ 有选区 / Copy=有选区
///（只读也出）/ Paste=非只读 ∧ can_paste / Undo=非只读 ∧ can_undo /
/// Redo=非只读 ∧ can_redo / SelectAll=文本非空。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditMenuState {
    /// 目标只读（TextBlock 语义——只读门遮蔽 Cut/Paste/Undo/Redo，
    /// Copy/SelectAll 保留）
    pub read_only: bool,
    /// 有选区（Cut/Copy 的出现条件）
    pub has_selection: bool,
    /// 文本非空（SelectAll 的出现条件）
    pub text_non_empty: bool,
    /// 可撤销（非只读才出；egui 内建 undo 栈不可外触发——调用方自持历史栈
    /// 时置位，默认 false）
    pub can_undo: bool,
    /// 可重做（同上，默认 false）
    pub can_redo: bool,
    /// 可粘贴（非只读才出；egui 无剪贴板内容直查通道——调用方供，默认 true）
    pub can_paste: bool,
}

impl Default for EditMenuState {
    /// 默认 = 空编辑态：非只读、无选区、文本空、不可撤销重做、可粘贴
    ///（can_paste 默认 true；全 false 构造才得零可用项——空集不弹层需
    /// 显式 `can_paste: false`）
    fn default() -> Self {
        Self {
            read_only: false,
            has_selection: false,
            text_non_empty: false,
            can_undo: false,
            can_redo: false,
            can_paste: true,
        }
    }
}

/// Fluent EditMenu（文本编辑动作菜单预设，qfw EditMenu 菜单形态直译——官方
/// TextCommandBarFlyout 按钮集状态机的语义直译面）：条件矩阵库内判（EM-3）、
/// 六动作信号面返回（EM-2）、执行权全归调用方。**不是新控件**——menu_item
/// 家族（图标位 + accelerator 能力）上的动作预设封装。
///
/// # 挂接（EM-6——调用方在锚件上自探右键后调本函数）
///
/// ```text
/// let resp = text_edit(ui, &mut text);
/// if resp.secondary_clicked() { *open = true; }
/// if *open {
///     if let Some(action) = edit_menu_flyout(ui, &resp, open, &state) {
///         match action { /* 调用方执行：Copy→ctx.copy_text(sel)；Cut=复制+删除；… */ }
///     }
/// }
/// ```
///
/// # 行为
///
/// - 条目顺序照官方预设序：Cut / Copy / Paste / Undo / Redo / Select All
///   （PrimaryCommands 桌面档序；无分隔线两源直排）；图标与 accelerator 串
///   随预设（SelectAll 无图标——官方 IconSource(nullptr) 特例）
/// - **零可用项不弹层**（官方 Opened 自关语义直译）：矩阵裁剪后空集时函数
///   返回 None 且顺带关 `open`
/// - 点击动作后层关（[`menu_flyout`] 现役 CloseOnClick 契约；预设无子菜单行）
/// - 返回 `None` 的三种情形：open=false / 空集（顺带关 open）/ 本帧未点击
///   动作（含关闭当帧——弹层仍渲染一帧但不再命中新点击）
/// - **锚定**（EM-7 光标点锚探针优先，逐边沿语义——每次重开重捕获）：
///   open false→true 边沿帧捕获 pointer 悬停位、经 `PopupAnchor::Position`
///   锚光标点（弹层左上角贴光标——官方右键 BottomEdgeAlignedLeft 于光标处
///   的对位）；指针不可达（键盘触发等）退锚控件贴底 + 坑注申报
/// - **容器宽库内自适应**（EM-9）：消费 [`menu_flyout`] 同一动态宽度模型
///   （基宽 96 + 占位档增量 + Δ = max(0, 54 + max_i(text_i + accel_i) − 96)
///   ——六预设项全带 accelerator 串，非空集恒 accelerator 档），调用方无
///   宽度参数、无独立常量
///
/// # 坑注
///
/// - egui 内建 undo 栈不可外触发——can_undo/can_redo 默认 false 时两项恒隐；
///   调用方自持历史栈时置位出项、动作自执行
/// - can_paste 调用方供（egui 无剪贴板内容直查通道，探针后不可库内代判）
/// - 本库 [`crate::text_edit`] 返回 Response 不透出选区通道（egui
///   TextEditOutput.cursor_range 被封装吞掉）——消费方需真实选区合成
///   `has_selection` / 取选区文本执行 Copy 时，用 egui 裸 `TextEdit::show`
///   的 `TextEditOutput` 或扩展本库封装
pub fn edit_menu_flyout(
    ui: &mut Ui,
    anchor: &Response,
    open: &mut bool,
    state: &EditMenuState,
) -> Option<EditAction> {
    let ctx = ui.ctx().clone();
    let popup_id = anchor.id.with("edit_menu_flyout");
    // 光标点锚探针（EM-7 逐边沿语义）：open false→true 边沿帧捕获 pointer
    // 悬停位，经 PopupAnchor::Position（zero-size 锚 rect）锚光标点；不可达
    //（None——无指针入场）退控件锚贴底（from_response 默认 BOTTOM_START）。
    // 边沿判定读**上帧弹层层态**（`read_response`——menu_flyout 的
    // was_open_last_frame 同通道）：上帧层不存在 && 本帧 open = 新开边沿 →
    // 重捕获。不用 open 布尔桩（impl-r1 I1 教训）：门控调用形态（调用方
    // `if *open { flyout(...) }`）下关闭后函数不再被调用、桩永远停在 true，
    // 此后重开永不满足边沿条件、永久锚回首次点击位；层态是地面真值，对
    // 门控/无门控两种调用形态都成立。cursor 桩捕获即覆盖（残留无害）
    let cursor_key = anchor.id.with("edit_menu_cursor");
    let was_open_last_frame = ctx.read_response(popup_id).is_some();
    if *open && !was_open_last_frame {
        let pos = ctx.pointer_hover_pos();
        ctx.data_mut(|d| d.insert_temp(cursor_key, pos));
    }
    let cursor_pos = ctx
        .data(|d| d.get_temp::<Option<Pos2>>(cursor_key))
        .flatten();

    if !*open {
        return None;
    }
    // 条件矩阵（EM-3——官方 GetTextBoxButtonsToAdd 判定直译）
    let cut = !state.read_only && state.has_selection;
    let copy = state.has_selection;
    let paste = !state.read_only && state.can_paste;
    let undo = !state.read_only && state.can_undo;
    let redo = !state.read_only && state.can_redo;
    let select_all = state.text_non_empty;
    // 零可用项不弹层（官方 Opened 自关语义直译）——顺带关 open（簿记已在
    // 上方按当帧值写回，下一帧写 false，不影响重开边沿）
    if !(cut || copy || paste || undo || redo || select_all) {
        *open = false;
        return None;
    }

    // 预设恒无子菜单行 → 恒 CloseOnClick（点任意处关；菜单 kind 白得 egui
    // 层内方向键导航与 Escape 消费）——构造同 menu_flyout（显式构造不走
    // Popup::menu：menu_style 注入污染内容 Style，模块坑注）
    let mut popup = Popup::from_response(anchor)
        .id(popup_id)
        .open_bool(open)
        .kind(PopupKind::Menu)
        .close_behavior(PopupCloseBehavior::CloseOnClick)
        .layout(Layout::top_down(Align::LEFT))
        .gap(POPUP_GAP);
    if let Some(pos) = cursor_pos {
        popup = popup.anchor(PopupAnchor::Position(pos));
    }
    menu_popup_shell(ui, popup, |ui| {
        // 条目顺序照官方预设序（Cut/Copy/Paste/Undo/Redo/Select All——label
        // 语言裁定见组件页坑注）；
        // 图标 = StandardUICommand 预设 Symbol 直译（SelectAll 无图标——
        // 官方 IconSource(nullptr) 特例）；accelerator 五串照官方预设
        //（Redo = Ctrl+Y，不跟 qfw 的 Ctrl+Shift+Z 变体）
        let mut action = None;
        if cut {
            let row = MenuItem::new("Cut")
                .icon(crate::icon::CUT)
                .accelerator("Ctrl+X")
                .show(ui);
            if row.clicked() {
                action = Some(EditAction::Cut);
            }
        }
        if copy {
            let row = MenuItem::new("Copy")
                .icon(crate::icon::COPY)
                .accelerator("Ctrl+C")
                .show(ui);
            if row.clicked() {
                action = Some(EditAction::Copy);
            }
        }
        if paste {
            let row = MenuItem::new("Paste")
                .icon(crate::icon::PASTE)
                .accelerator("Ctrl+V")
                .show(ui);
            if row.clicked() {
                action = Some(EditAction::Paste);
            }
        }
        if undo {
            let row = MenuItem::new("Undo")
                .icon(crate::icon::UNDO)
                .accelerator("Ctrl+Z")
                .show(ui);
            if row.clicked() {
                action = Some(EditAction::Undo);
            }
        }
        if redo {
            let row = MenuItem::new("Redo")
                .icon(crate::icon::REDO)
                .accelerator("Ctrl+Y")
                .show(ui);
            if row.clicked() {
                action = Some(EditAction::Redo);
            }
        }
        if select_all {
            let row = MenuItem::new("Select All")
                .accelerator("Ctrl+A") // 无图标（官方特例）——占位档由图标行联动
                .show(ui);
            if row.clicked() {
                action = Some(EditAction::SelectAll);
            }
        }
        action
    })
    .flatten()
}

/// 弹层 Frame 预设（两容器同构）：`layer_bg` 底 + 1px `border_default` 边 +
/// `CORNER_WINDOW` 容器圆角 + 官方 padding 栅格；无阴影（`Frame::new` 阴影
/// 为 NONE，install_styles 已全局清零 popup_shadow）。
/// `pub(crate)`：command_bar_view 浮层容器构造共用（r3-M21——与 [`POPUP_GAP`]
/// 同批提权，不取 view 本地副本防同值双份漂移）
pub(crate) fn popup_frame(p: &Palette, inner_margin: Margin) -> Frame {
    Frame {
        inner_margin,
        fill: p.layer_bg,
        stroke: Stroke::new(1.0, p.border_default),
        corner_radius: CornerRadius::same(CORNER_WINDOW),
        ..Frame::new()
    }
}
