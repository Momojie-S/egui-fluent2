//! Fluent NavigationView（导航视图；规格：迭代 change 10-ui.md 权威表，
//! 正典回写归 docs/dev/components/navigation-view.md 文档阶段）。
//!
//! WinUI NavigationView（左 pane 档直译）：侧边 pane（汉堡钮行 + 导航项
//! 列表 + footer 项列表）+ 内容区分栏容器。点击项选中（左缘 3×16 accent
//! 指示器）；有子项时内联展开（每层缩进 31px，官方建议层级 ≤2）。
//! `pane_open` 由调用方持（官方 IsPaneOpen DP 直译）——true 展开宽 320
//! 停靠 / false 折叠 48 图标列，点击汉堡钮翻转；`selected` 为调用方持的
//! **路径单选**（官方 indexPath 直译；空 = 无选中），越界路径每帧清空
//! 写回。子项展开态控件内 Memory 自持（官方 IsExpanded 是项级 DP，egui
//! 无逐项对位——展开态是 UI 态非业务态）。官方五档 PaneDisplayMode
//! （research 勘误 1）收敛为单布局两态，覆盖官方 Left(Expanded)/Compact
//! 静态形态；Top/Auto/浮层形态非目标。
//!
//! 坑注（四轮设计 review + 实现期探针/实测的机制结论，随实现留档）：
//!
//! - **选中辨识主锚 = 指示器非底色**（官方色面关键事实）：左 pane 选中
//!   底 = Subtle Secondary 与 hover 同级同源（现役 `hover_bg` 收敛复用
//!   ——决策 7 palette 零新增）；selected+hover 反而升深 Subtle Tertiary
//!   （复用 `pressed_bg`）、selected+pressed 回退 Secondary（复用
//!   `hover_bg`）。三态组合判定序 **pressed → hovered → selected 组合
//!   分支**（[`super::combo_box::combo_item`] 三态组合先例同构——探针 2
//!   结论，回填 10-ui 色面表）
//! - **前景三态恒 Primary**（官方 Rest/selected/hover 全
//!   TextFillColorPrimary——与 TabView Rest=Secondary 不同勿互推）；
//!   pressed 退 Secondary；disabled muted；图标与文字同刷
//! - **全瞬时 + 显式偏离申报**：官方存在动画（指示器 600ms 滑动/缩放 +
//!   overlay 阴影 0.35s/0.12s + 项头淡入 0.2s——research A.7 逐处核实）
//!   ——与 TabView「官方全瞬时」口径相反，勿照抄「官方不存在」表述；
//!   pane 收展官方由 SplitView 承担——本库瞬切
//! - **footer 哨兵编码**（设计裁定）：footer 项点击只回调
//!   `on_invoke(&[usize::MAX, k…])`（首元素 usize::MAX 标识 footer、后续
//!   为 footer 内索引——与 items 树路径零冲突）；不置 selected、无指示
//!   器、不翻展开。官方 footer 可选中，本库索引路径空间仅在 items 树上
//!   有定义（footer 索引与 items 撞车）——坑注申报官方可选中语义；
//!   footer 渲染走同一项渲染路径、点击分支按哨兵分流
//! - **chevron 命中隔离 = 注册序**（实现期核实勘误——50-plan 原文
//!   「注册序 chevron 先于项」按 egui hit_test.rs 机制实为反向）：重叠
//!   同距时后注册者在上（hit_test.rs `find_closest_within` tie 取 last，
//!   `dist_sq <= closest_dist_sq` 后者覆盖），项 interact 先注册、
//!   chevron 后注册，chevron 点击被自身消费不落项——与 tab_view 关闭钮
//!   先例（项先、关闭钮后）同构
//! - **键盘**：↑/↓ 移焦相邻项（跳过 disabled；**回绕为 egui 化裁定**
//!   ——官方到列表尾移焦 Settings 项不回绕，坑注申报）；Home/End 官方
//!   确证存在（NV.cpp §3004-3011——与 TabView 无 Home/End 相反勿互推）；
//!   Space/Enter 白得（聚焦合成点击）；父项 Space/Enter = 置选中 + 翻
//!   转展开不移焦（官方左模式语义直译）。聚焦项逐帧
//!   `set_focus_lock_filter(vertical_arrows)` 锁竖直方向键（tab_view 水平
//!   锁镜像；filter 聚焦次帧生效）；has_focus 是活读——焦点定位一次性
//!   捕获 position（同帧连跳坑注）；chevron 用 [`Sense::CLICK`]（纯
//!   click 非 focusable）不进键盘焦点链（tab_view 关闭钮先例口径）
//! - **per-path 展开态 id 稳定**（探针 1 结论，回填 10-ui）：展开态
//!   temp 键 = path 派生 id（salt + 逐级索引），与布局序/可见性无关
//!   ——选中切换、再点收起、pane 开合均不扰动展开标记；折叠态展开标记
//!   保留（探针 3 结论——收 pane 子项不渲染，重开 pane 子树自动展开，
//!   自持 temp 未清）
//! - **折叠态只收标题不收节点**：pane_open=false 项标题 galley 不画、
//!   a11y label 置空串（kittest label 通道查不到——40-acceptance #6
//!   口径；role 通道节点仍在）；子项不渲染（图标列无内联空间——官方
//!   flyout 形态坑注留档后置）
//! - **pane 底透明不画**（官方 ExpandedPaneBackground #00202020 全透明
//!   直译——透窗底）；pane-内容区分界线由内容区左边框承担（pane 侧不
//!   画线——避免双线）
//! - **内容区底语义收敛**（决策 7）：官方 LayerFillColorDefault 叠暗方向
//!   与现役 `layer_bg` 实算值相反——语义位同 LayerFill 收敛复用（坑注
//!   留档）；边框 1,1,0,0（CardStroke → `border_default`）+ 顶左角 8
//!   （ContentGrid CornerRadius 8,0,0,0 直译）
//! - **footer 项列表紧随主列表之下**（官方 FooterMenuItems 底部锚定
//!   简化——PaneFooter 槽/滚动锚定坑注留档）；pane 无滚动（家族收容
//!   口径——超宽超高裁剪）
//! - **选中指示器跨折叠祖先显示砍**（官方语义：子树收起时指示器显示在
//!   第一个可见祖先——实现成本高，坑注留档偏离）：子树收起时指示器
//!   不显示；焦点+选中时指示器上移 3px 让位焦点环（官方 NVI.cpp
//!   §1132-1148 直译）
//! - Header 内容区大标题槽不做（官方 28px SemiBold 超本库字阶 ramp——
//!   标题归 content 闭包自排，非目标）；Esc 不处理（overlay 轻关非目标
//!   连带）；Delete/Ctrl 系官方就没有（research A.8 逐键核实）
//! - **条区顶 padding 4 私有常量**：官方 NavigationViewButtonHolderGridMargin
//!   0,4 顶分量直译，不在十八枚公开常量清单内（20-api 计数封顶）——
//!   expander/tab_view STRIP_PADDING_TOP 私有先例同口径
//! - `Option<impl Trait>` 实参 `None` 需 turbofish 类型标注
//!   （`None::<fn(&[usize])>`）——推断限制（E0283），doc 注释已注明

use egui::{
    Align, CornerRadius, EventFilter, Id, Key, Layout, Pos2, Rect, Response, Role, Sense, Stroke,
    StrokeKind, TextStyle, TextWrapMode, Ui, UiBuilder, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::icons;
use crate::palette::palette;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----
// 官方资源名 → 具名常量直译（research A.4/A.5；十八枚全 pub——20-api 计数封顶）

/// pane 展开宽 320px（官方 `OpenPaneLength`）
pub const NAV_PANE_OPEN_WIDTH: f32 = 320.0;
/// pane 折叠宽 48px（官方 `CompactPaneLength`）
pub const NAV_PANE_COMPACT_WIDTH: f32 = 48.0;
/// 导航项最小高 36px（官方 `NavigationViewItemOnLeftMinHeight`）
pub const NAV_ITEM_MIN_HEIGHT: f32 = 36.0;
/// 项外距水平 4px（官方 `NavigationViewItemButtonMargin` 4,2 逐向拆分）
pub const NAV_ITEM_MARGIN_HORIZONTAL: f32 = 4.0;
/// 项外距垂直 2px（官方同上资源逐向拆分；相邻项距 = 2+2=4）
pub const NAV_ITEM_MARGIN_VERTICAL: f32 = 2.0;
/// 项圆角 8px（官方 presenter `OverlayCornerRadius`）
pub const NAV_ITEM_CORNER_RADIUS: f32 = 8.0;
/// 子项每层缩进 31px（官方 `c_itemIndentation` 每层深度直译）
pub const NAV_ITEM_INDENT: f32 = 31.0;
/// 项图标 16×16px（官方 `NavigationViewItemOnLeftIconBoxHeight` Viewbox）
pub const NAV_ITEM_ICON_SIZE: f32 = 16.0;
/// 无图标列收宽 8px（官方无图标时列宽收 8 直译）
pub const NAV_ITEM_NO_ICON_COLUMN: f32 = 8.0;
/// 选中指示器宽 3px（官方 SelectionIndicator 3×16 圆角 2）
pub const NAV_INDICATOR_WIDTH: f32 = 3.0;
/// 选中指示器高 16px（官方同上资源）
pub const NAV_INDICATOR_HEIGHT: f32 = 16.0;
/// 选中指示器圆角 2px（官方同上资源 RadiusX/Y）
pub const NAV_INDICATOR_RADIUS: f32 = 2.0;
/// chevron 图标格 12×12px（官方展开箭头图标格直译）
pub const NAV_CHEVRON_SIZE: f32 = 12.0;
/// chevron 字形字号 8px（官方 `NavigationViewItemExpandedGlyphFontSize`）
pub const NAV_CHEVRON_FONT_SIZE: f32 = 8.0;
/// chevron 命中格宽 40px（官方展开箭头命中格直译）
pub const NAV_CHEVRON_HIT_WIDTH: f32 = 40.0;
/// 汉堡钮最小宽 40px（官方 `PaneToggleButtonStyle` Min 宽）
pub const NAV_HAMBURGER_MIN_WIDTH: f32 = 40.0;
/// 汉堡钮最小高 36px（官方 `PaneToggleButtonStyle` Min 高）
pub const NAV_HAMBURGER_MIN_HEIGHT: f32 = 36.0;
/// 内容区顶左角圆角 8px（官方 ContentGrid CornerRadius 8,0,0,0 顶左分量）
pub const NAV_CONTENT_CORNER_RADIUS: f32 = 8.0;

/// 条区顶 padding 4px（官方 `NavigationViewButtonHolderGridMargin` 0,4 顶
/// 分量直译；私有不入公开常量面——十八枚封顶，模块坑注）
const STRIP_PADDING_TOP: f32 = 4.0;

/// 项内容左距 4px（官方 `NavigationViewItemContentPresenterMargin` 4,−1,8,−1
/// 左分量直译；私有不入公开面——十八枚封顶）
const ITEM_CONTENT_LEFT: f32 = 4.0;
/// 图标列-标题列间距 4px（官方同上资源左分量第二段直译；私有不入公开面）
const ITEM_TEXT_GAP: f32 = 4.0;

/// footer 哨兵路径首元素（usize::MAX 标识 footer——与 items 树路径零冲突；
/// usize 路径索引永不取到该值，越界清空判定天然排除哨兵路径）
const FOOTER_SENTINEL: usize = usize::MAX;

/// 节点 id salt（由 `next_auto_id` 派生——裸 next_auto_id 撞号会吞 a11y
/// 节点，info_bar/tab_view 先例）：项/chevron/展开态/汉堡钮/列表容器节点
/// 全部由同一基值加盐派生
const ITEM_ID_SALT: &str = "fluent2_navigation_view_item";
const CHEVRON_ID_SALT: &str = "fluent2_navigation_view_chevron";
const EXPAND_ID_SALT: &str = "fluent2_navigation_view_expand";
const HAMBURGER_ID_SALT: &str = "fluent2_navigation_view_hamburger";
const LIST_ID_SALT: &str = "fluent2_navigation_view_list";
const FOOTER_LIST_ID_SALT: &str = "fluent2_navigation_view_footer_list";

/// 汉堡钮 a11y label（组件内联——20-api 零独立 label 常量，info_bar 先例
/// 口径；官方 a11y LandmarkType=Navigation 直译中文化）
const HAMBURGER_LABEL: &str = "导航";

/// 路径派生 id（salt + 逐级索引链——per-path 展开态 temp 键与节点 id 共用
/// 派生式；树结构静态 ⇒ id 稳定，探针 1 结论见模块坑注）
fn path_id(base: Id, salt: &'static str, path: &[usize]) -> Id {
    let mut id = base.with(salt);
    for &k in path {
        id = id.with(k);
    }
    id
}

/// 展开态翻转（控件内 Memory 自持——决策 5；首查缺省 false = 官方
/// IsExpanded 默认 false 直译）
fn toggle_expanded(ui: &Ui, base: Id, path: &[usize]) {
    let id = path_id(base, EXPAND_ID_SALT, path);
    let cur = ui
        .memory(|mem| mem.data.get_temp::<bool>(id))
        .unwrap_or(false);
    ui.memory_mut(|mem| mem.data.insert_temp(id, !cur));
}

/// selected 路径有效性（逐级下钻 items 树；空路径 = 无选中恒有效；
/// 哨兵 usize::MAX 首元素天然失配 → 清空——设计裁定：越界整路径清空，
/// 语义与 TabView clamp 不同，路径无「最近有效前缀」官方语义可用）
fn path_exists(items: &[NavigationItem], path: &[usize]) -> bool {
    if path.is_empty() {
        return true;
    }
    let mut cur = items;
    for (i, k) in path.iter().enumerate() {
        match cur.get(*k) {
            None => return false,
            Some(item) => {
                if i + 1 == path.len() {
                    return true;
                }
                cur = &item.children;
            }
        }
    }
    true
}

/// chevron 命中 rect（项右缘 40px 全高命中格——官方命中格宽 40 + 右越界
/// margin −14 净得贴右缘直译；注册与绘制共用同一算式）
fn chevron_rect(item: Rect) -> Rect {
    Rect::from_min_max(
        pos2(item.right() - NAV_CHEVRON_HIT_WIDTH, item.top()),
        pos2(item.right(), item.bottom()),
    )
}

/// 可见项线性化条目（递归展开收集——展开态查 Memory temp；折叠态子树
/// 不收集、展开标记保留于 temp 不清；缩进在收集期折入 rect，depth 不再
/// 携带）
struct NavEntry<'a> {
    item: &'a NavigationItem,
    /// 树路径（items 根相对；footer 项自带哨兵首元素 [usize::MAX, k…]——
    /// 路径空间与 items 树零重叠，per-path id 与回调编码共用同一编码）
    path: Vec<usize>,
    rect: Rect,
    /// 当前展开态（含 pane_open 与有子项前提；chevron 方向消费）
    expanded: bool,
    is_footer: bool,
}

/// 递归收集可见项（前序遍历：父项先入列、子项随展开态入列；缩进 =
/// depth × [`NAV_ITEM_INDENT`] 官方每层深度直译；项高 36 + 外距垂直 2×2）
#[allow(clippy::too_many_arguments)]
fn collect_entries<'a>(
    ui: &Ui,
    base: Id,
    out: &mut Vec<NavEntry<'a>>,
    items: &'a [NavigationItem],
    prefix: &[usize],
    depth: usize,
    is_footer: bool,
    pane_open: bool,
    pane_left: f32,
    pane_right: f32,
    y: &mut f32,
) {
    for (k, item) in items.iter().enumerate() {
        let mut path = prefix.to_vec();
        path.push(k);
        let expanded = pane_open
            && !item.children.is_empty()
            && ui.memory(|mem| {
                mem.data
                    .get_temp::<bool>(path_id(base, EXPAND_ID_SALT, &path))
            }) == Some(true);
        let left = pane_left + NAV_ITEM_MARGIN_HORIZONTAL + depth as f32 * NAV_ITEM_INDENT;
        let top = *y + NAV_ITEM_MARGIN_VERTICAL;
        let rect = Rect::from_min_max(
            pos2(left, top),
            pos2(
                pane_right - NAV_ITEM_MARGIN_HORIZONTAL,
                top + NAV_ITEM_MIN_HEIGHT,
            ),
        );
        *y = rect.bottom() + NAV_ITEM_MARGIN_VERTICAL;
        let expandable = pane_open && expanded;
        out.push(NavEntry {
            item,
            path: path.clone(),
            rect,
            expanded,
            is_footer,
        });
        if expandable {
            collect_entries(
                ui,
                base,
                out,
                &item.children,
                &path,
                depth + 1,
                is_footer,
                pane_open,
                pane_left,
                pane_right,
                y,
            );
        }
    }
}

/// 导航项参数集（官方 NavigationViewItem 属性面直译；递归 children
/// 表达层级——官方建议 ≤2 层）。
///
/// pub 字段直接构造 + 构造器链（tab_view::TabItem 家族口径延伸）。
#[derive(Clone)]
pub struct NavigationItem {
    /// 项标题（官方 Content/Header 语义直译）
    pub header: WidgetText,
    /// 左侧图标码位（官方 Icon 直译；None 时图标列收 8px）
    pub icon: Option<char>,
    /// 是否可用（false 时点击不响应、焦点跳过、色档 disabled）
    pub enabled: bool,
    /// 子项（内联展开——每层缩进 31px；展开态控件内自持）
    pub children: Vec<NavigationItem>,
}

impl NavigationItem {
    /// 构造标题项：enabled 默认 true、无图标无子项（官方 IsEnabled /
    /// IsExpanded 默认值直译）
    pub fn new(header: impl Into<WidgetText>) -> Self {
        Self {
            header: header.into(),
            icon: None,
            enabled: true,
            children: Vec::new(),
        }
    }

    /// 设置左侧图标码位
    pub fn icon(mut self, icon: char) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 设置是否可用（false = disabled 项）
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 追加子项（builder 链——消费自并返回 Self）
    pub fn push_child(mut self, child: NavigationItem) -> Self {
        self.children.push(child);
        self
    }
}

/// Fluent 导航视图（WinUI NavigationView 直译）：左侧 pane（汉堡钮行 +
/// 导航项列表 + footer 项列表）+ 内容区闭包一体分栏。`pane_open` 由调用
/// 方持（官方 IsPaneOpen DP 直译）——true 展开宽 320 停靠 / false 折叠
/// 48 图标列，点击汉堡钮翻转。`selected` 为调用方持的**路径单选**（官方
/// indexPath 直译；空 = 无选中）——点项置路径，有子项时同时翻转展开
/// （官方 invoke 语义）；越界路径（指向不存在项）由控件每帧**清空**（写
/// 调用方状态——调用方勿缓存该 Vec 副本）。
///
/// **footer 项不参与选中**（点击只发 `on_invoke`、不改 `selected`、无指
/// 示器——官方 footer 可选中，索引路径空间仅在 items 树上有定义，坑注申
/// 报）；footer 项的回调 path 为**哨兵编码** `[usize::MAX, k…]`（首元素
/// usize::MAX 标识 footer、后续为 footer 内索引——与 items 树路径零冲
/// 突）。`on_invoke(path)` 恒发（官方 ItemInvoked 直译——含已选中再点；
/// SelectionChanged 双事件语义由 selected 差分承担，坑注）。
///
/// `content(ui)` 为内容区闭包（底 layer_bg + 边框 1,1,0,0 + 顶左角 8，
/// 无 selected 参数——标题与内容侧状态自读调用方）。子项展开态控件内
/// 自持（官方 IsExpanded 项级 DP 无 egui 逐项对位）；chevron 点击只翻转
/// 展开不 invoke。Home/End 键盘官方确证存在（本控件与 TabView 不同）。
/// 官方五档 PaneDisplayMode 收敛为单布局两态；Top/Auto/浮层形态/pane 动
/// 画（官方 600ms——显式偏离）坑注留档。返回 pane 容器 `Response`
/// （Role::Navigation 节点——pane 区宽即 `rect().width()`）。
///
/// `Option<impl Trait>` 推断限制：`None` 实参需类型标注
/// `None::<fn(&[usize])>`；`Some(..)` 无需标注。
pub fn navigation_view(
    ui: &mut Ui,
    pane_open: &mut bool,
    selected: &mut Vec<usize>,
    items: &[NavigationItem],
    footer_items: &[NavigationItem],
    on_invoke: Option<impl FnMut(&[usize])>,
    content: impl FnOnce(&mut Ui),
) -> Response {
    let ui_enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    // id 预查（peek 不消费——info_bar/tab_view 先例）：全部节点由同一基值
    // 加盐派生，杜绝撞号吞 a11y 节点
    let base = ui.next_auto_id();
    let mut on_invoke = on_invoke;

    // 越界路径清空（设计裁定）：指向不存在项的路径整路径清空
    // 写回（空 = 无选中；哨兵路径天然失配同判）
    if !path_exists(items, selected) {
        selected.clear();
    }

    // ---- 分区布局：pane（左，宽随两态）+ 内容区（右剩余）----
    let pane_w = if *pane_open {
        NAV_PANE_OPEN_WIDTH
    } else {
        NAV_PANE_COMPACT_WIDTH
    };
    let pane_h = ui.available_height();
    let (pane_rect, pane) = ui.allocate_exact_size(vec2(pane_w, pane_h), Sense::hover());
    pane.widget_info(|| WidgetInfo::labeled(Role::Navigation, ui_enabled, String::new()));

    // ---- 汉堡钮（条区顶部独立命中：Min 40×36 + 外距 4,2；命中隔离独立
    //      id——点击只翻 pane_open）----
    let hamburger_rect = Rect::from_min_size(
        pos2(
            pane_rect.left() + NAV_ITEM_MARGIN_HORIZONTAL,
            pane_rect.top() + STRIP_PADDING_TOP,
        ),
        vec2(NAV_HAMBURGER_MIN_WIDTH, NAV_HAMBURGER_MIN_HEIGHT),
    );
    let hamburger = ui.interact(
        hamburger_rect,
        base.with(HAMBURGER_ID_SALT),
        Sense::CLICK, // 纯 click 非 focusable——不进键盘链（设计裁定，
                      // tab_view 关闭钮先例口径）
    );
    hamburger.widget_info(|| WidgetInfo::labeled(Role::Button, true, HAMBURGER_LABEL));

    // ---- 可见项线性化（递归展开收集；列表起点 = 汉堡钮行底 + 首项顶
    //      外距；footer 列表紧随主列表——官方底部锚定简化坑注）----
    let list_top = hamburger_rect.bottom();
    let mut y = list_top;
    let mut entries: Vec<NavEntry> = Vec::new();
    collect_entries(
        ui,
        base,
        &mut entries,
        items,
        &[],
        0,
        false,
        *pane_open,
        pane_rect.left(),
        pane_rect.right(),
        &mut y,
    );
    let main_list_bottom = y;
    // footer 路径自带哨兵首元素（[usize::MAX, k…]）——id 空间与回调编码
    // 与 items 树零重叠（哨兵编码的实现载体）
    collect_entries(
        ui,
        base,
        &mut entries,
        footer_items,
        &[FOOTER_SENTINEL],
        0,
        true,
        *pane_open,
        pane_rect.left(),
        pane_rect.right(),
        &mut y,
    );
    let list_bottom = y;

    // 列表容器 a11y 节点（Role::List×2；hover 级不抢命中——hit-test click
    // 只在 senses_click 控件里解析，info_bar 先例）
    if !items.is_empty() {
        ui.interact(
            Rect::from_min_max(
                pos2(pane_rect.left(), list_top),
                pos2(pane_rect.right(), main_list_bottom),
            ),
            base.with(LIST_ID_SALT),
            Sense::hover(),
        )
        .widget_info(|| WidgetInfo::labeled(Role::List, ui_enabled, String::new()));
    }
    if !footer_items.is_empty() {
        ui.interact(
            Rect::from_min_max(
                pos2(pane_rect.left(), main_list_bottom),
                pos2(pane_rect.right(), list_bottom),
            ),
            base.with(FOOTER_LIST_ID_SALT),
            Sense::hover(),
        )
        .widget_info(|| WidgetInfo::labeled(Role::List, ui_enabled, String::new()));
    }

    // ---- galley 预算（图标列恒备；标题列仅展开档排版——折叠档无标题）----
    let mut icon_galleys = Vec::with_capacity(entries.len());
    let mut title_galleys = Vec::with_capacity(entries.len());
    for e in &entries {
        icon_galleys.push(e.item.icon.map(|code| {
            let glyph: WidgetText = icons::icon_text(code, NAV_ITEM_ICON_SIZE).into();
            glyph.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Small,
            )
        }));
        title_galleys.push(if *pane_open {
            // 标题预算 = 项宽 − 内容左距 − 图标列（16/收 8）− 列距 −
            // chevron 命中格（有子项时；单行收容——家族口径）
            let icon_col = if e.item.icon.is_some() {
                NAV_ITEM_ICON_SIZE
            } else {
                NAV_ITEM_NO_ICON_COLUMN
            };
            let chevron_w = if e.item.children.is_empty() {
                0.0
            } else {
                NAV_CHEVRON_HIT_WIDTH
            };
            let budget =
                (e.rect.width() - ITEM_CONTENT_LEFT - icon_col - ITEM_TEXT_GAP - chevron_w)
                    .max(0.0);
            Some(e.item.header.clone().into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                budget,
                TextStyle::Body,
            ))
        } else {
            None
        });
    }

    // ---- 交互注册（命中隔离前提：项 → chevron，重叠同距后注册者在上
    //      ——egui hit_test.rs find_closest_within tie 取 last；模块坑注
    //      勘误：50-plan 原文「chevron 先于项」按机制实为反向）----

    // 项（disabled 项 hover 级：点击不响应、↑/↓ 跳过；a11y enabled=false
    // 经 WidgetInfo 透传；折叠态 label 置空串——40-acceptance #6 口径）
    let mut item_responses = Vec::with_capacity(entries.len());
    for e in &entries {
        let sense = if e.item.enabled {
            Sense::click() // 自带 FOCUSABLE：Tab 可聚焦 + Space/Enter 白得
        } else {
            Sense::hover()
        };
        let resp = ui.interact(e.rect, path_id(base, ITEM_ID_SALT, &e.path), sense);
        let is_selected = !e.is_footer && selected.as_slice() == e.path.as_slice();
        let label = if *pane_open {
            e.item.header.text().to_string()
        } else {
            String::new()
        };
        resp.widget_info(|| {
            WidgetInfo::selected(Role::ListItem, e.item.enabled, is_selected, label.clone())
        });
        item_responses.push(resp);
    }

    // chevron（展开档且有子项；Sense::CLICK 纯 click 非 focusable——不进
    // Tab/↑/↓ 焦点链；无 widget_info：手绘无独立 a11y 节点——官方
    // AccessibilityView=Raw 直译）
    let mut chevron_responses = Vec::with_capacity(entries.len());
    for e in &entries {
        if *pane_open && !e.item.children.is_empty() {
            chevron_responses.push(Some(ui.interact(
                chevron_rect(e.rect),
                path_id(base, CHEVRON_ID_SALT, &e.path),
                Sense::CLICK,
            )));
        } else {
            chevron_responses.push(None);
        }
    }

    // ---- 键盘 ↑/↓ + Home/End（决策 10；官方 NV.cpp §2981-3019 直译 +
    //      回绕 egui 化裁定；焦点锁逐帧——tab_view 水平锁镜像）----

    // 聚焦项锁竖直方向键：egui 0.37 内建方向键空间焦点导航会抢先把 ↑/↓
    // 移到空间上相邻的任意控件——不锁则项间移焦失效（tab_view 坑注镜像）；
    // filter 聚焦次帧起生效（set_focus_lock_filter 要求 had_focus_last_frame）
    for (i, e) in entries.iter().enumerate() {
        if e.item.enabled && item_responses[i].has_focus() {
            let id = path_id(base, ITEM_ID_SALT, &e.path);
            ui.memory_mut(|mem| {
                mem.set_focus_lock_filter(
                    id,
                    EventFilter {
                        vertical_arrows: true,
                        ..Default::default()
                    },
                );
            });
        }
    }

    let arrow_down = ui.input(|i| i.key_pressed(Key::ArrowDown));
    let arrow_up = ui.input(|i| i.key_pressed(Key::ArrowUp));
    let key_home = ui.input(|i| i.key_pressed(Key::Home));
    let key_end = ui.input(|i| i.key_pressed(Key::End));
    if arrow_down || arrow_up || key_home || key_end {
        // 聚焦项一次性捕获（has_focus 是活读——循环内 request_focus 后
        // 真值跟着变会同帧连跳；tab_view 坑注同款）
        let focused_idx = item_responses.iter().position(|resp| resp.has_focus());
        if let Some(i) = focused_idx {
            let n = entries.len();
            let next = if key_home {
                // Home → 首个 enabled 项（官方「焦点移列表第一项」+ 跳
                // disabled 家族口径）
                (0..n).find(|&j| entries[j].item.enabled)
            } else if key_end {
                // End → 末个 enabled 项
                (0..n).rev().find(|&j| entries[j].item.enabled)
            } else {
                // ↑/↓ 相邻 enabled 项，回绕（egui 化裁定——坑注申报官方
                // 不回绕）
                let dir: isize = if arrow_down { 1 } else { -1 };
                let mut j = i;
                for _ in 0..n {
                    j = (j as isize + dir).rem_euclid(n as isize) as usize;
                    if entries[j].item.enabled || j == i {
                        break;
                    }
                }
                (j != i).then_some(j)
            };
            if let Some(j) = next {
                let id = path_id(base, ITEM_ID_SALT, &entries[j].path);
                ui.ctx().memory_mut(|mem| mem.request_focus(id));
            }
        }
    }

    // ---- 绘制（插入序：汉堡钮底/字形 → 逐项底 → 指示器 → 前景 → chevron
    //      字形 → 焦点环；pane 底透明不画——官方 ExpandedPaneBackground 全
    //      透明直译，坑注）----
    if ui.is_rect_visible(pane_rect) {
        let painter = ui.painter();

        // 汉堡钮（Rest 透明 / hover hover_bg / pressed pressed_bg——官方
        // Subtle 系直译；圆角 4 ControlCornerRadius 直译；字形 E700 16px）
        let hamburger_pressed = hamburger.is_pointer_button_down_on();
        if hamburger_pressed {
            painter.rect_filled(hamburger_rect, CornerRadius::same(4), p.pressed_bg);
        } else if hamburger.hovered() {
            painter.rect_filled(hamburger_rect, CornerRadius::same(4), p.hover_bg);
        }
        let menu_glyph: WidgetText =
            icons::icon_text(icons::icon::NAV_MENU, NAV_ITEM_ICON_SIZE).into();
        let menu_galley = menu_glyph.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Small,
        );
        painter.galley(
            pos2(
                hamburger_rect.center().x - menu_galley.size().x * 0.5,
                hamburger_rect.center().y - menu_galley.size().y * 0.5,
            ),
            menu_galley,
            if hamburger_pressed {
                p.text_secondary
            } else {
                p.text_primary
            },
        );

        // 逐项绘制
        for (i, e) in entries.iter().enumerate() {
            let rect = e.rect;
            let resp = &item_responses[i];
            let enabled = e.item.enabled;
            let is_selected = !e.is_footer && selected.as_slice() == e.path.as_slice();
            let hovered = enabled && resp.contains_pointer();
            let pressed = enabled && resp.is_pointer_button_down_on();
            let focused = enabled && resp.has_focus();

            // 底色档（10-ui 色面表逐字；判定序 pressed → hovered →
            // selected 组合——探针 2 结论坑注；Rest 透明不涂底）
            let fill = if !enabled {
                None
            } else if is_selected {
                if pressed {
                    Some(p.hover_bg) // selected+pressed 回退 Secondary（官方直译）
                } else if hovered {
                    Some(p.pressed_bg) // selected+hover 升深 Tertiary（官方直译）
                } else {
                    Some(p.hover_bg) // selected = Subtle Secondary 与 hover 同级
                }
            } else if pressed {
                Some(p.pressed_bg)
            } else if hovered {
                Some(p.hover_bg)
            } else {
                None
            };
            if let Some(fill) = fill {
                painter.rect_filled(
                    rect,
                    CornerRadius::same(NAV_ITEM_CORNER_RADIUS.round() as u8),
                    fill,
                );
            }

            // 选中指示器（左缘 3×16 圆角 2 accent 垂直居中；仅选中项显示
            // ——跨折叠祖先显示砍坑注；焦点+选中上移 3px 让位焦点环）
            if is_selected {
                let dy = if focused { -3.0 } else { 0.0 };
                let ind = Rect::from_min_size(
                    pos2(
                        rect.left(),
                        rect.center().y - NAV_INDICATOR_HEIGHT * 0.5 + dy,
                    ),
                    vec2(NAV_INDICATOR_WIDTH, NAV_INDICATOR_HEIGHT),
                );
                painter.rect_filled(
                    ind,
                    CornerRadius::same(NAV_INDICATOR_RADIUS.round() as u8),
                    p.accent,
                );
            }

            // 前景档（官方三态全 Primary / pressed 退 Secondary / disabled
            // muted——图标与文字同刷）
            let fg = if !enabled {
                p.text_muted
            } else if pressed {
                p.text_secondary
            } else {
                p.text_primary
            };

            let center_y = rect.center().y;
            if *pane_open {
                // 展开档三列：图标列（16，无图标收 8 占位）→ 标题列 →
                // chevron 列（有子项时独立命中）
                if let Some(g) = &icon_galleys[i] {
                    painter.galley(
                        pos2(rect.left() + ITEM_CONTENT_LEFT, center_y - g.size().y * 0.5),
                        g.clone(),
                        fg,
                    );
                }
                let icon_col = if e.item.icon.is_some() {
                    NAV_ITEM_ICON_SIZE
                } else {
                    NAV_ITEM_NO_ICON_COLUMN
                };
                let text_left = rect.left() + ITEM_CONTENT_LEFT + icon_col + ITEM_TEXT_GAP;
                if let Some(g) = &title_galleys[i] {
                    painter.galley(pos2(text_left, center_y - g.size().y * 0.5), g.clone(), fg);
                }
                // chevron 字形（12×12 格居中于 40 命中格；字形 8px 按
                // 展开态切 E70D/E70E——fallback 静态字形直译）
                if !e.item.children.is_empty() {
                    let cr = chevron_rect(rect);
                    let code = if e.expanded {
                        icons::icon::CHEVRON_UP
                    } else {
                        icons::icon::CHEVRON_DOWN
                    };
                    let glyph: WidgetText = icons::icon_text(code, NAV_CHEVRON_FONT_SIZE).into();
                    let gg = glyph.into_galley(
                        ui,
                        Some(TextWrapMode::Extend),
                        f32::INFINITY,
                        TextStyle::Small,
                    );
                    painter.galley(
                        pos2(
                            cr.center().x - gg.size().x * 0.5,
                            cr.center().y - gg.size().y * 0.5,
                        ),
                        gg,
                        fg,
                    );
                }
            } else {
                // 折叠态（48 列）：只画图标 16×16 居中列（标题/chevron 不
                // 画——坑注；指示器同款已画）
                if let Some(g) = &icon_galleys[i] {
                    painter.galley(
                        pos2(
                            rect.center().x - g.size().x * 0.5,
                            center_y - g.size().y * 0.5,
                        ),
                        g.clone(),
                        fg,
                    );
                }
            }

            // 焦点环（家族化 Outside accent；环角 4——50-plan 实现要点；
            // 仅 enabled 项可聚焦）
            if focused {
                crate::paint_focus_ring(ui, resp, rect, 4);
            }
        }
    }

    // ---- 交互处理（抬起帧；chevron 点击被自身消费不落项——命中隔离）----
    for (i, e) in entries.iter().enumerate() {
        if !e.item.enabled || !item_responses[i].clicked() {
            continue;
        }
        if e.is_footer {
            // footer 哨兵编码（模块坑注）：path 已含哨兵首元素，只回调、
            // 不置 selected、无指示器、不翻展开（设计裁定——footer 不参
            // 与选中）
            if let Some(cb) = on_invoke.as_mut() {
                cb(&e.path);
            }
        } else {
            // 官方 invoke 语义直译：置选中 + 有子项同时翻展开 + 回调恒发
            *selected = e.path.clone();
            if !e.item.children.is_empty() {
                toggle_expanded(ui, base, &e.path);
            }
            if let Some(cb) = on_invoke.as_mut() {
                cb(&e.path);
            }
        }
    }
    for (i, e) in entries.iter().enumerate() {
        if let Some(chev) = &chevron_responses[i]
            && chev.clicked()
        {
            // chevron 只翻展开不 invoke 不置 selected（官方独立命中元素直译）
            toggle_expanded(ui, base, &e.path);
        }
    }
    if hamburger.clicked() {
        *pane_open = !*pane_open;
    }

    // ---- 内容区（右侧剩余区）：底 layer_bg + 边框 1,1,0,0 + 顶左角 8 +
    //      Role::Main + content(ui) 闭包（无 selected 参数——决策 12）----
    // 回退 item_spacing——内容区顶边紧接 pane（expander/tab_view 接缝修正
    // 先例）
    ui.add_space(-ui.spacing().item_spacing.y);
    let content_rect = Rect::from_min_max(
        pos2(pane_rect.right(), pane_rect.top()),
        pos2(ui.max_rect().right(), ui.max_rect().bottom()),
    );
    let content_resp = ui.allocate_rect(content_rect, Sense::hover());
    content_resp.widget_info(|| WidgetInfo::labeled(Role::Main, ui_enabled, String::new()));
    if ui.is_rect_visible(content_rect) {
        let painter = ui.painter();
        let corner = CornerRadius {
            nw: NAV_CONTENT_CORNER_RADIUS as u8,
            ne: 0,
            sw: 0,
            se: 0,
        };
        painter.rect_filled(content_rect, corner, p.layer_bg);
        // 边框 1,1,0,0（上 1 左 1——承担 pane-内容区分界线，pane 侧不画线
        // 避免双线坑注；四边 stroke 经裁切裁掉底/右边线——顶边裁除法
        // tab_view 先例，净得顶/左两边、顶左角随圆角无穿帮）
        let border_clip = Rect::from_min_max(
            content_rect.left_top(),
            Pos2::new(content_rect.right() - 1.0, content_rect.bottom() - 1.0),
        );
        painter.with_clip_rect(border_clip).rect_stroke(
            content_rect,
            corner,
            Stroke::new(1.0, p.border_default),
            StrokeKind::Inside,
        );
    }
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(content_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    content(&mut child);

    pane
}
