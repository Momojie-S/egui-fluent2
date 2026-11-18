//! Fluent TabView（标签视图；规格：迭代 change 10-ui.md 权威表，正典回写
//! 归 docs/dev/components/tab-view.md 文档阶段）。
//!
//! WinUI TabView：tab 条区（横排 tab 项：图标 + 标题 + 关闭钮、可选尾部
//! Add 钮）+ 选中项内容区一体容器。点击 tab 项切换内容区；关闭钮发关闭
//! 请求（回调移交调用方删项）；`selected` 由调用方持（官方 SelectedIndex
//! DP 直译），控件内每帧 clamp 到项集范围实现恒有选中（删选中项自动补
//! 选后邻的 egui 等效——删项归调用方、钳制归控件）。选中底形状 = 主体
//! rect（顶两角 8 圆角）+ 左右两片 4px 反弧翼片（路径形状，首例路径形状
//! 控件）。
//!
//! 坑注（三轮设计 review + 实现期探针/实测的机制结论，随实现留档）：
//!
//! - **翼片 = 凸 quarter-disc 近似反弧**（实现期探针定论）：官方
//!   TabGeometry 反弧整体是凹形路径，epaint 填充分片为「首顶点扇形三
//!   角化」（tessellator.rs triangulate_convex_path 实读）——凹形整体路
//!   径填充会破；本实现收敛为「圆心在主体底角的 4×4 凸 quarter-disc」
//!   （[`PathShape::convex_polygon`]，8 段采样），探针逐像素取证：盘内
//!   填充正确、外角缺口留空、与主体拼接列无暗缝、弧缘抗锯齿正常（探
//!   针临时件已删，结论在实现报告）。主体 rect（[`CornerRadius`] 顶 8
//!   底 0）与两翼片分体绘制，翼片 Fill = 底线同色 `border_default`
//!   （官方翼片 Fill=TabViewBorderBrush 直译）视觉无缝
//! - **视觉外扩不占布局、命中区不外扩**（research C.2 预判 2 裁定 +
//!   实测）：选中底整体 Margin −1,0,−1,1（左右各压邻位 1px、下移 1px
//!   盖住条区底线）与翼片 −4 压邻位全部走 painter 层偏移绘制；各 tab
//!   项 interact 只认自身 rect——视觉重叠命中不重叠，相邻项 hover 分界
//!   即 rect 边界、无 1px 空档（项 hover 用 `contains_pointer` 判定：
//!   `hovered()` 在指针落关闭钮上会翻 false——close 是点击命中项时非交
//!   互项不进 hovered 集（egui interaction.rs hovered 集构造实读），
//!   contains_pointer 才保证「悬停关闭钮时项 hover 档保持」的官方行为）
//! - **关闭钮/Add 钮命中隔离 = 注册序**（egui hit_test.rs 实读：重叠同
//!   距时后注册者在上——find_closest_within tie 取 last）：项 interact
//!   先注册、关闭钮/Add 钮后注册，关闭钮点击被自身消费、不落到所在
//!   tab（settings_card Content 槽先例同款机制）
//! - **Equal 等分的 add_reserve 口径**（实现期实测定论）：可用宽先扣
//!   Add 区 35（[`TAB_ADD_PADDING_LEFT`] 3 + [`TAB_ADD_WIDTH`] 32；下
//!   padding 3 不占横向）再均分——Add 钮 rect = 项集右端 + 3，等分宽
//!   不与 Add 重叠（结论回填 10-ui 宽度档节）
//! - **超宽溢出裁剪**（决策 7）：Equal clamp 到最小宽 100 后仍超容 =
//!   后续项被裁不可见，不做滚动钮（官方滚动钮全套规格 32×24、步长
//!   50px、RepeatButton Delay 50/Interval 100、两端禁用留档——research
//!   A.5；egui 横向重复按钮语义成本不成比例）
//! - **选中态悬停/按下不变档**：选中项 hover/pressed 均保持选中底
//!   `tab_selected_bg` + 前景 `text_primary`（官方 Selected /
//!   PointerOverSelected / PressedSelected 态底同 SelectedBackground 直
//!   译）；选中字重 SemiBold 砍（内置字体链无档——色档区分，决策 13）
//! - **关闭钮悬停项底保档**：关闭钮自身 hover/pressed 只作用于自身
//!   32×24 区（Subtle 档），所在 tab pressed 时关闭钮底/前景不变档
//!   （官方 TabViewItemHeaderPressedCloseButton* 透明 + Primary 直译）；
//!   disabled tab 的关闭钮不呈现交互档、点击不回调
//! - **键盘 ←/→ = 焦点移动非选择**（官方直译）：项聚焦时 request_focus
//!   兄弟项（回绕、跳过 disabled 项）；egui 0.37 内建方向键空间焦点导航
//!   （Focus::begin_pass 武装 focus_direction、end_pass 覆盖移焦）会抢先
//!   把 ←/→ 移到空间上相邻的任意控件——聚焦项逐帧
//!   `set_focus_lock_filter(horizontal_arrows)` 锁定横向方向键（slider
//!   keyboard_steps 同款机制），锁定后 ←/→ 归本控件接管；filter 聚焦次
//!   帧起生效（set_focus_lock_filter 要求 had_focus_last_frame）。关闭
//!   钮/Add 钮用 [`Sense::CLICK`]（纯 click 非 focusable）不进 Tab/焦点
//!   链——官方焦点序含关闭钮与 Add 钮（tab→关闭钮→下一 tab→…→Add→回
//!   绕），本库显式简化偏离坑注留档（决策 11）；Space/Enter 选择、Tab
//!   出入条区为 [`Sense::click`] 白得；Ctrl+Tab/Ctrl+F4 归应用层（egui
//!   无加速键基建——显式偏离）
//! - **分隔线隐藏规则**（research A.4 源码逐条直译）：分隔线挂在项右缘
//!   （1px 右对齐、上下 margin 8）；选中项与选中项左邻的分隔线恒隐、
//!   hover/pressed 项自己的与其左邻的亦隐（官方 PointerOver/Pressed 态
//!   Setter 隐自己 + HideLeftAdjacentTabSeparator 隐左邻双机制合并）；
//!   disabled 项分隔线通长
//! - **条区底线三段绘制**（research B.9 状态机直译）：选中段不画（被
//!   选中底 +1 下移覆盖替代）、左邻段右端缩 [`TAB_BOTTOM_LINE_INSET`]
//!   2px、右邻段左端缩 2px、其余通长；首末项让位并入（选中项 0 = 仅
//!   右段、选中末项 = 仅左段）
//! - **标题字号走 TextStyle::Small**：[`TAB_ITEM_FONT_SIZE`] 12 与共享
//!   规格 FONT_SIZE_SMALL 同值——galley 以 Small 档排版即 12px 实现路
//!   径，token 是决策值、style 是达成手段（tokens.md 单一真源不受影响）
//! - **a11y selected 落 Toggled 非 Selected**（egui 0.37 框架 gap——
//!   research C.3 实源核对 response.rs §1034）：tab 项选中态经
//!   `WidgetInfo::selected` 落 accesskit 为 Toggled 语义，屏幕阅读器读
//!   作「已切换」非「已选中」；kittest 断言走 `accesskit_node().toggled()`
//!   通道
//! - **Compact 宽度档未做**（官方三档中两档——未选中折纯图标的视觉态
//!   组复杂，接口稳定后加档，research B.5 留档）；中键关闭（egui 0.37
//!   Response 无 middle_clicked API——官方触发面留档，后置）；
//!   Ctrl+点选（官方绕过拖选语义的特化——无对应场景）、拖拽重排/
//!   tear-out（egui 单窗模型 + 无 DnD 基建，整体不可达）均非目标
//! - **官方无 Home/End/Delete 键绑定**（源码 grep 核实——勿被其他框架
//!   习惯带偏，research A.9）
//! - **条区顶 padding 8 私有常量**：官方 TabViewHeaderPadding 0,8,0,0
//!   顶分量直译，不在二十三枚公开常量清单内（20-api 计数封顶）——
//!   expander HEADER_PADDING 私有先例同口径

use egui::{
    Align, Color32, CornerRadius, Key, Layout, Pos2, Rect, Response, Role, Sense, Shape, Stroke,
    StrokeKind, TextWrapMode, Ui, UiBuilder, WidgetInfo, WidgetText, epaint::PathShape, pos2, vec2,
};

use crate::icons;
use crate::palette::palette;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----
// 官方资源名 → 具名常量直译（research A.1-A.5；二十三枚全 pub——20-api 计数封顶）

/// tab 项最小高 32px（官方 `TabViewItemMinHeight`）
pub const TAB_ITEM_MIN_HEIGHT: f32 = 32.0;
/// 选中底顶两角圆角 8px（官方 `OverlayCornerRadius`，模板经
/// TopCornerRadiusFilterConverter 只取上两角直译）
pub const TAB_ITEM_CORNER_RADIUS: f32 = 8.0;
/// tab 项最小宽 100px（官方 `TabViewItemMinWidth`，仅 Equal 模式消费）
pub const TAB_ITEM_MIN_WIDTH: f32 = 100.0;
/// tab 项最大宽 240px（官方 `TabViewItemMaxWidth`，仅 Equal 模式消费）
pub const TAB_ITEM_MAX_WIDTH: f32 = 240.0;
/// 选中底翼片尺寸 4×4px（官方反弧硬编码 4px 直译）
pub const TAB_WING_SIZE: f32 = 4.0;
/// 条区底线在选中项两侧的让位 2px（官方 LeftOfSelectedTab /
/// RightOfSelectedTab 底线 Margin 缩进直译）
pub const TAB_BOTTOM_LINE_INSET: f32 = 2.0;
/// 选中底视觉外扩 1px（官方 `TabViewSelectedItemHeaderMargin` −1,0,−1,1
/// 左右分量直译——左右各压邻位 1px；下移 1px 盖底线同源）
pub const TAB_SELECTED_OVERLAP: f32 = 1.0;
/// 图标区尺寸 16×16px（官方 `TabViewItemHeaderIconSize`，Viewbox MaxSize
/// 直译）
pub const TAB_ICON_SIZE: f32 = 16.0;
/// 图标右距 10px（官方 `TabViewItemHeaderIconMargin` 右分量直译）
pub const TAB_ICON_MARGIN_RIGHT: f32 = 10.0;
/// 分隔线上下 margin 8px（官方 `TabViewItemSeparatorMargin` 0,8,0,8 直译）
pub const TAB_SEPARATOR_MARGIN_VERTICAL: f32 = 8.0;

/// 项头左内距 8px（官方 `TabViewItemHeaderPadding` 8,3,4,3 左分量直译）
pub const TAB_ITEM_PADDING_LEFT: f32 = 8.0;
/// 项头纵向内距 3px（官方同上资源上下分量直译）
pub const TAB_ITEM_PADDING_VERTICAL: f32 = 3.0;
/// 项头右内距 4px（closable 项——官方
/// `TabViewItemHeaderPaddingWithCloseButton` 右分量直译）
pub const TAB_ITEM_PADDING_RIGHT_CLOSE: f32 = 4.0;
/// 项头右内距 8px（非 closable 项——官方
/// `TabViewItemHeaderPaddingWithoutCloseButton` 右分量直译）
pub const TAB_ITEM_PADDING_RIGHT_PLAIN: f32 = 8.0;

/// tab 标题字号 12px（官方 `TabViewItemHeaderFontSize` 直译）
pub const TAB_ITEM_FONT_SIZE: f32 = 12.0;
/// 关闭钮/Add 钮字形字号 12px（官方 `TabViewItemHeaderCloseFontSize` 与
/// `TabViewItemAddButtonFontSize` 同值 12——两资源一常量，坑注同值恰合）
pub const TAB_BUTTON_FONT_SIZE: f32 = 12.0;

/// 关闭钮命中区宽 32px（官方 `TabViewItemHeaderCloseButtonWidth` 直译）
pub const TAB_CLOSE_WIDTH: f32 = 32.0;
/// 关闭钮命中区高 24px（官方 `TabViewItemHeaderCloseButtonHeight` 直译）
pub const TAB_CLOSE_HEIGHT: f32 = 24.0;
/// 关闭钮左距 4px（官方 `TabViewItemHeaderCloseMargin` 4,0,0,0 直译）
pub const TAB_CLOSE_MARGIN_LEFT: f32 = 4.0;
/// Add 钮命中区宽 32px（官方 `TabViewItemAddButtonWidth` 直译）
pub const TAB_ADD_WIDTH: f32 = 32.0;
/// Add 钮命中区高 24px（官方 `TabViewItemAddButtonHeight` 直译）
pub const TAB_ADD_HEIGHT: f32 = 24.0;
/// Add 钮容器左 padding 3px（官方 `TabViewItemAddButtonContainerPadding`
/// 3,0,0,3 左分量直译）
pub const TAB_ADD_PADDING_LEFT: f32 = 3.0;
/// Add 钮容器下 padding 3px（官方同上资源下分量直译）
pub const TAB_ADD_PADDING_BOTTOM: f32 = 3.0;

/// 条区顶 padding 8px（官方 `TabViewHeaderPadding` 0,8,0,0 顶分量直译；
/// 私有不入公开常量面——二十三枚封顶，模块坑注）
const STRIP_PADDING_TOP: f32 = 8.0;

/// 节点 id salt（由 `next_auto_id` 派生——裸 next_auto_id 撞号会吞 a11y
/// 节点，info_bar 先例）：项/关闭钮/Add 钮节点全部由同一基值加盐派生；
/// 条区容器与内容区面板沿 allocate 自动 id（单命中无撞号面）
const ITEM_ID_SALT: &str = "fluent2_tab_view_item";
const CLOSE_ID_SALT: &str = "fluent2_tab_view_close";
const ADD_ID_SALT: &str = "fluent2_tab_view_add";

/// 关闭钮 a11y label（组件内联——20-api 零独立 label 常量，info_bar 先例
/// 口径；官方 a11y 名 "Close Tab" 中文化）
const CLOSE_BUTTON_LABEL: &str = "关闭";
/// Add 钮 a11y label（官方 a11y 名 "Add New Tab" 直译中文化）
const ADD_BUTTON_LABEL: &str = "新建标签页";

/// tab 项参数集（官方 TabViewItem 属性面直译）。
///
/// pub 字段直接构造 + [`TabItem::new`] 构造器；icon/closable/enabled 链式
/// 设置（家族无 builder 先例，pub 字段自赋值亦可）。
#[derive(Clone)]
pub struct TabItem {
    /// tab 标题（官方 Header 直译）
    pub header: WidgetText,
    /// 左侧图标码位（官方 IconSource 直译；`None` 时图标列收起）
    pub icon: Option<char>,
    /// 是否显示关闭钮（官方 IsClosable 默认 true 直译）
    pub closable: bool,
    /// 是否可用（官方 ListViewItem.IsEnabled 直译）；false 时点击/焦点
    /// 跳过、色档 disabled（值留档）
    pub enabled: bool,
}

impl TabItem {
    /// 构造标题项：closable/enabled 默认 true、无图标（官方 IsClosable /
    /// IsEnabled 默认值直译）
    pub fn new(header: impl Into<WidgetText>) -> Self {
        Self {
            header: header.into(),
            icon: None,
            closable: true,
            enabled: true,
        }
    }

    /// 设置左侧图标码位
    pub fn icon(mut self, icon: char) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 设置是否显示关闭钮
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// 设置是否可用（false = disabled 项）
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// tab 宽度档（官方 TabWidthMode 三档中两档直译——Compact 留非目标）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TabWidthMode {
    /// 等分：可用宽均分 clamp [`TAB_ITEM_MIN_WIDTH`, `TAB_ITEM_MAX_WIDTH`]
    /// （官方 Equal 默认档直译；Add 钮在场时先扣 Add 区 35 再均分——坑注）
    Equal,
    /// 自然宽：逐项按内容宽（官方 SizeToContent 直译）
    SizeToContent,
}

/// Fluent 标签视图（WinUI TabView 直译）：tab 条区（横排 tab 项
/// 图标+标题+关闭钮、可选 Add 钮）+ 内容区闭包一体容器。`selected`
/// 由调用方持（官方 SelectedIndex DP 直译）——点击 tab 项置值；恒有
/// 选中 = 控件内每帧 clamp 到项集范围。`on_close(idx)`（官方
/// TabCloseRequested 直译，无 Cancel 槽——调用方不删项即取消）与
/// `on_add()`（官方 AddTabButtonClick 直译——控件不自动加项）为可选
/// 回调（`Option<impl FnMut>` 家族口径——`None` 实参需类型标注
/// `None::<fn(usize)>` / `None::<fn()>`）；`content(selected)` 为
/// 内容区闭包（底色/装饰归调用方自绘，官方 TabContentPresenter 无
/// 专色直译）。项集为空时条区仅底线 + Add 钮、`content` 不执行
/// （无选中项即无内容）。
///
/// 拖拽重排/tear-out/中键关闭/Ctrl+Tab/Ctrl+F4 不做（显式偏离坑注）；
/// 关闭钮/Add 钮不进 ←/→ 键盘焦点链（官方焦点序含二钮——显式简化
/// 偏离坑注）；选中字重 SemiBold 砍（内置字体链无档——色档区分）；
/// 滚动钮不做（超宽溢出裁剪——官方规格坑注留档）。返回条区
/// `Response`（TabList 容器节点）。
pub fn tab_view(
    ui: &mut Ui,
    selected: &mut usize,
    width_mode: TabWidthMode,
    tabs: &[TabItem],
    on_close: Option<impl FnMut(usize)>,
    on_add: Option<impl FnMut()>,
    content: impl FnOnce(&mut Ui, usize),
) -> Response {
    let ui_enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    // id 预查（peek 不消费——info_bar 先例）：条区/项/关闭钮/Add 钮/内容
    // 区节点全部由同一基值加盐派生，杜绝撞号吞 a11y 节点
    let id_base = ui.next_auto_id();
    let item_id = |i: usize| id_base.with(ITEM_ID_SALT).with(i);
    let close_id = |i: usize| id_base.with(ITEM_ID_SALT).with(i).with(CLOSE_ID_SALT);

    // 恒有选中钳制（决策 2）：越界 selected 钳到 len-1；len=0 不动
    // selected（调用方状态保留——不钳制不写 0）
    let n = tabs.len();
    if n > 0 {
        *selected = (*selected).min(n - 1);
    }
    let sel = if n > 0 { Some(*selected) } else { None };

    let available = ui.available_width();
    // Add 钮在场时等分先扣 Add 区 35（左 padding 3 + 宽 32；下 padding 3
    // 不占横向——坑注 add_reserve 口径）
    let add_reserve = if on_add.is_some() {
        TAB_ADD_PADDING_LEFT + TAB_ADD_WIDTH
    } else {
        0.0
    };
    // Equal 等分宽（与逐项内容无关，先算——标题 galley 预算按最终项宽）
    let equal_width = if width_mode == TabWidthMode::Equal && n > 0 {
        ((available - add_reserve) / n as f32).clamp(TAB_ITEM_MIN_WIDTH, TAB_ITEM_MAX_WIDTH)
    } else {
        0.0
    };

    // ---- 逐项布局预算（图标区 / 标题 galley / 项宽；Equal 统一宽、
    //      SizeToContent 逐项自然宽）----
    let mut galleys = Vec::with_capacity(n);
    let mut icon_galleys = Vec::with_capacity(n);
    let mut icon_areas = Vec::with_capacity(n);
    let mut item_widths = Vec::with_capacity(n);
    let mut content_height = TAB_ITEM_MIN_HEIGHT;
    for tab in tabs {
        let icon_galley = tab.icon.map(|code| {
            let glyph: WidgetText = icons::icon_text(code, TAB_ICON_SIZE).into();
            glyph.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Small,
            )
        });
        // 图标区 = cell 16（Viewbox MaxSize 直译）+ 右距 10；无图标列收起
        let icon_area = if icon_galley.is_some() {
            TAB_ICON_SIZE + TAB_ICON_MARGIN_RIGHT
        } else {
            0.0
        };
        let right_side = if tab.closable {
            TAB_CLOSE_MARGIN_LEFT + TAB_CLOSE_WIDTH + TAB_ITEM_PADDING_RIGHT_CLOSE
        } else {
            TAB_ITEM_PADDING_RIGHT_PLAIN
        };
        let galley = match width_mode {
            // 单行省略不换行（官方头是单行——10-ui 标题文本列）；预算 =
            // 最终项宽扣 padding/图标区/关闭钮区（下限 clamp 0）
            TabWidthMode::Equal => {
                let budget =
                    (equal_width - TAB_ITEM_PADDING_LEFT - icon_area - right_side).max(0.0);
                tab.header.clone().into_galley(
                    ui,
                    Some(TextWrapMode::Truncate),
                    budget,
                    egui::TextStyle::Small,
                )
            }
            TabWidthMode::SizeToContent => tab.header.clone().into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Small,
            ),
        };
        // 项高 = max(32, 纵向 padding + max(标题高, 图标 cell 16))
        content_height = content_height.max(
            TAB_ITEM_PADDING_VERTICAL * 2.0
                + galley.size().y.max(if icon_galley.is_some() {
                    TAB_ICON_SIZE
                } else {
                    0.0
                }),
        );
        let width = match width_mode {
            TabWidthMode::Equal => equal_width,
            TabWidthMode::SizeToContent => {
                TAB_ITEM_PADDING_LEFT + icon_area + galley.size().x + right_side
            }
        };
        item_widths.push(width);
        galleys.push(galley);
        icon_galleys.push(icon_galley);
        icon_areas.push(icon_area);
    }

    // ---- 条区容器（TabList；hover 级不抢命中——hit-test click 只在
    //      senses_click 控件里解析，info_bar 本体先例；高 = 顶 padding 8
    //      + 项高 + 底线行 1）----
    let strip_h = STRIP_PADDING_TOP + content_height + 1.0;
    let (strip_rect, strip) = ui.allocate_exact_size(vec2(available, strip_h), Sense::hover());
    strip.widget_info(|| WidgetInfo::labeled(Role::TabList, ui_enabled, String::new()));

    let items_top = strip_rect.top() + STRIP_PADDING_TOP;
    let mut item_rects = Vec::with_capacity(n);
    let mut x = strip_rect.left();
    for w in &item_widths {
        item_rects.push(Rect::from_min_size(
            pos2(x, items_top),
            vec2(*w, content_height),
        ));
        x += w;
    }
    // Add 钮 rect（on_add 在场才注册/绘制——None 时零占位；rect 与绘制/
    // 交互两处共用同一算式，闭包防漂移）
    let items_right = item_rects.last().map_or(strip_rect.left(), |r| r.right());
    let add_rect = Rect::from_min_max(
        pos2(
            items_right + TAB_ADD_PADDING_LEFT,
            items_top + content_height - TAB_ADD_HEIGHT - TAB_ADD_PADDING_BOTTOM,
        ),
        pos2(
            items_right + TAB_ADD_PADDING_LEFT + TAB_ADD_WIDTH,
            items_top + content_height - TAB_ADD_PADDING_BOTTOM,
        ),
    );

    // ---- 交互注册（全部先于绘制——painter 借用与 interact 的 &mut 冲突
    //      前置规避，info_bar 关闭钮先注册后画的同型解法；注册序 = 命中
    //      隔离前提：项 → 关闭钮 → Add 钮，重叠同距后注册者在上）----

    // 项（disabled 项 hover 级：点击不响应、←/→ 跳过；a11y enabled=false
    // 经 WidgetInfo 透传）
    let mut item_responses = Vec::with_capacity(n);
    for (i, tab) in tabs.iter().enumerate() {
        let sense = if tab.enabled {
            Sense::click() // 自带 FOCUSABLE：Tab 可聚焦 + Space/Enter 白得
        } else {
            Sense::hover()
        };
        let resp = ui.interact(item_rects[i], item_id(i), sense);
        let is_selected = sel == Some(i);
        resp.widget_info(|| {
            WidgetInfo::selected(
                Role::Tab,
                tab.enabled,
                is_selected,
                tab.header.text().to_string(),
            )
        });
        item_responses.push(resp);
    }

    // 关闭钮（closable 时注册；Sense::CLICK 纯 click 非 focusable——不进
    // Tab/←/→ 焦点链，官方 IsTabStop=false 直译）
    let mut close_responses = Vec::with_capacity(n);
    for (i, tab) in tabs.iter().enumerate() {
        if tab.closable {
            close_responses.push(Some(ui.interact(
                close_rect_of(&item_rects[i]),
                close_id(i),
                Sense::CLICK,
            )));
        } else {
            close_responses.push(None);
        }
    }
    for (i, tab) in tabs.iter().enumerate() {
        if let Some(close) = &close_responses[i] {
            close.widget_info(|| {
                WidgetInfo::labeled(Role::Button, tab.enabled, CLOSE_BUTTON_LABEL.to_string())
            });
        }
    }

    // Add 钮（on_add 在场才注册——None 时条区尾无「新建标签页」节点）
    let add_response = on_add
        .is_some()
        .then(|| ui.interact(add_rect, id_base.with(ADD_ID_SALT), Sense::CLICK));
    if let Some(add) = &add_response {
        add.widget_info(|| WidgetInfo::labeled(Role::Button, true, ADD_BUTTON_LABEL.to_string()));
    }

    // ---- 键盘 ←/→ 焦点移动（决策 11 控件内建——移焦点非选择直译；
    //      回绕、跳过 disabled 项；request_focus 下帧生效）----

    // 聚焦项锁横向方向键（slider keyboard_steps 同款机制）：egui 0.37
    // 内建方向键空间焦点导航（begin_pass 武装 focus_direction、end_pass
    // 覆盖移焦——memory/mod.rs Focus::begin_pass/end_pass 实读），不锁则
    // ←/→ 被空间导航抢先移焦（首选到关闭钮/相邻控件），tab 项间移焦失
    // 效。锁定后 ←/→ 归本控件接管；次帧起生效（set_focus_lock_filter 要
    // 求 had_focus_last_frame——聚焦后一帧内落定，坑注）
    for (i, tab) in tabs.iter().enumerate() {
        if tab.enabled && item_responses[i].has_focus() {
            ui.memory_mut(|mem| {
                mem.set_focus_lock_filter(
                    item_id(i),
                    egui::EventFilter {
                        horizontal_arrows: true,
                        ..Default::default()
                    },
                );
            });
        }
    }
    let arrow_right = ui.input(|i| i.key_pressed(Key::ArrowRight));
    let arrow_left = ui.input(|i| i.key_pressed(Key::ArrowLeft));
    if arrow_right || arrow_left {
        // 聚焦项一次性捕获（has_focus 是活读——response.rs:406 直读
        // memory：循环内 request_focus 后下一项的 has_focus 真值跟着变，
        // 会同帧连跳；先 position 定位再单次移焦）
        let focused_idx = item_responses.iter().position(|resp| resp.has_focus());
        if let Some(i) = focused_idx {
            let dir: isize = if arrow_right { 1 } else { -1 };
            let mut next = i;
            for _ in 0..n {
                next = (next as isize + dir).rem_euclid(n as isize) as usize;
                if tabs[next].enabled || next == i {
                    break;
                }
            }
            if next != i {
                ui.ctx().memory_mut(|mem| mem.request_focus(item_id(next)));
            }
        }
    }

    // ---- 绘制（插入序：底线 → 分隔线 → 未选中项底 → 选中底形状 →
    //      前景/关闭钮/Add 钮 → 焦点环）----
    if ui.is_rect_visible(strip_rect) {
        let painter = ui.painter();

        // 条区底线 1px 通长（官方 TabViewBorderBrush = CardStrokeColorDefault
        // 直译）；选中段让位三段绘制（research B.9——选中段被选中底 +1 下
        // 移覆盖替代，左右邻段各缩 2px，首末项让位并入）
        let line_top = strip_rect.bottom() - 1.0;
        let line_rect =
            |x0: f32, x1: f32| Rect::from_min_max(pos2(x0, line_top), pos2(x1, line_top + 1.0));
        match sel {
            Some(s) => {
                if s > 0 {
                    painter.rect_filled(
                        line_rect(
                            strip_rect.left(),
                            item_rects[s].left() - TAB_BOTTOM_LINE_INSET,
                        ),
                        CornerRadius::ZERO,
                        p.border_default,
                    );
                }
                if s + 1 < n {
                    painter.rect_filled(
                        line_rect(
                            item_rects[s].right() + TAB_BOTTOM_LINE_INSET,
                            strip_rect.right(),
                        ),
                        CornerRadius::ZERO,
                        p.border_default,
                    );
                }
            }
            None => {
                painter.rect_filled(
                    line_rect(strip_rect.left(), strip_rect.right()),
                    CornerRadius::ZERO,
                    p.border_default,
                );
            }
        }

        // 分隔线（项间 1px 右对齐、上下 margin 8；隐藏规则见模块坑注）
        for (i, r) in item_rects.iter().enumerate().take(n.saturating_sub(1)) {
            if separator_hidden(&item_responses, tabs, sel, i) {
                continue;
            }
            let sep = Rect::from_min_max(
                pos2(r.right() - 1.0, r.top() + TAB_SEPARATOR_MARGIN_VERTICAL),
                pos2(r.right(), r.bottom() - TAB_SEPARATOR_MARGIN_VERTICAL),
            );
            painter.rect_filled(sep, CornerRadius::ZERO, p.border_default);
        }

        // 未选中项底档（Rest 透明 / hover hover_bg / pressed pressed_bg；
        // disabled 透明。hover 用 contains_pointer——悬停关闭钮时项 hover
        // 档保持，官方项 hover 含关闭钮区直译，模块坑注）
        for (i, tab) in tabs.iter().enumerate() {
            if sel == Some(i) || !tab.enabled {
                continue;
            }
            let resp = &item_responses[i];
            let fill = if resp.is_pointer_button_down_on() {
                Some(p.pressed_bg)
            } else if resp.contains_pointer() {
                Some(p.hover_bg)
            } else {
                None
            };
            if let Some(fill) = fill {
                painter.rect_filled(item_rects[i], CornerRadius::ZERO, fill);
            }
        }

        // 选中底形状（决策 5 首例路径形状）：主体 rect（左右各外扩 1px、
        // 下移 1px 盖底线——视觉外扩不占布局）+ 左右两片翼片 + 左 1 上 1
        // 右 1 下 0 边框。绘制序在未选中项底之后——1px 重叠带选中底在上
        if let Some(s) = sel {
            let ir = item_rects[s];
            let body = Rect::from_min_max(
                pos2(ir.left() - TAB_SELECTED_OVERLAP, ir.top()),
                pos2(
                    ir.right() + TAB_SELECTED_OVERLAP,
                    ir.bottom() + TAB_SELECTED_OVERLAP,
                ),
            );
            let corner = CornerRadius {
                nw: TAB_ITEM_CORNER_RADIUS.round() as u8,
                ne: TAB_ITEM_CORNER_RADIUS.round() as u8,
                sw: 0,
                se: 0,
            };
            painter.rect_filled(body, corner, p.tab_selected_bg);

            // 选中边框（官方 TabViewSelectedItemBorderThickness 1,1,1,0 直
            // 译）：左 1 上 1 右 1、下 0（与内容区无缝）。stroke 裁掉底线
            // 行——四边 stroke 的底边线落 [bottom−1, bottom] 被裁，净得
            // 左/右/顶三边、顶两角随圆角无穿帮（expander 顶边裁除法先例
            // 同款机制）
            let border_clip =
                Rect::from_min_max(body.left_top(), pos2(body.right(), body.bottom() - 1.0));
            ui.painter().with_clip_rect(border_clip).rect_stroke(
                body,
                corner,
                Stroke::new(1.0, p.border_default),
                StrokeKind::Inside,
            );

            // 翼片两片（最后绘保证压在邻项之上）：圆心 = 主体底两角、
            // 4×4 凸 quarter-disc（官方反弧的 epaint 可填充近似——模块
            // 坑注探针结论），Fill = border_default（官方翼片
            // Fill=TabViewBorderBrush 直译）
            let wing_fill = p.border_default;
            painter.add(Shape::Path(wing_shape(
                body.left_bottom(),
                TAB_WING_SIZE,
                wing_fill,
                false,
            )));
            painter.add(Shape::Path(wing_shape(
                body.right_bottom(),
                TAB_WING_SIZE,
                wing_fill,
                true,
            )));
        }

        // ---- 前景层：图标 + 标题 + 关闭钮底/字形 + Add 钮 ----
        for (i, tab) in tabs.iter().enumerate() {
            let rect = item_rects[i];
            let resp = &item_responses[i];
            let is_selected = sel == Some(i);
            // 前景档（10-ui 色面表逐字；图标与文字同刷）：disabled muted /
            // selected primary（hover/pressed 不变档）/ pressed muted /
            // 其余 secondary
            let fg = if !tab.enabled {
                p.text_muted
            } else if is_selected {
                p.text_primary
            } else if resp.is_pointer_button_down_on() {
                p.text_muted
            } else {
                p.text_secondary
            };
            let center_y = rect.center().y;
            if let Some(g) = &icon_galleys[i] {
                painter.galley(
                    pos2(
                        rect.left() + TAB_ITEM_PADDING_LEFT + (TAB_ICON_SIZE - g.size().x) * 0.5,
                        center_y - g.size().y * 0.5,
                    ),
                    g.clone(),
                    fg,
                );
            }
            let text_left = rect.left() + TAB_ITEM_PADDING_LEFT + icon_areas[i];
            painter.galley(
                pos2(text_left, center_y - galleys[i].size().y * 0.5),
                galleys[i].clone(),
                fg,
            );

            // 关闭钮底与字形（Subtle 透明/hover_bg/pressed_bg；disabled
            // tab 不呈现交互档；所在 tab pressed 时不变档——官方
            // PressedCloseButton* 透明 + Primary 直译）
            if let Some(close) = &close_responses[i] {
                let close_rect = close.rect;
                let close_pressed = tab.enabled && close.is_pointer_button_down_on();
                if close_pressed {
                    painter.rect_filled(close_rect, CornerRadius::same(4), p.pressed_bg);
                } else if tab.enabled && close.hovered() {
                    painter.rect_filled(close_rect, CornerRadius::same(4), p.hover_bg);
                }
                let glyph: WidgetText =
                    icons::icon_text(icons::icon::CLOSE, TAB_BUTTON_FONT_SIZE).into();
                let gg = glyph.into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    egui::TextStyle::Small,
                );
                painter.galley(
                    pos2(
                        close_rect.center().x - gg.size().x * 0.5,
                        close_rect.center().y - gg.size().y * 0.5,
                    ),
                    gg,
                    if !tab.enabled {
                        p.text_muted
                    } else if close_pressed {
                        p.text_secondary
                    } else {
                        p.text_primary
                    },
                );
            }
        }

        // Add 钮底与字形（色档同关闭钮——Subtle 系）
        if let Some(add) = &add_response {
            let add_pressed = add.is_pointer_button_down_on();
            if add_pressed {
                painter.rect_filled(add_rect, CornerRadius::same(4), p.pressed_bg);
            } else if add.hovered() {
                painter.rect_filled(add_rect, CornerRadius::same(4), p.hover_bg);
            }
            let glyph: WidgetText = icons::icon_text(icons::icon::ADD, TAB_BUTTON_FONT_SIZE).into();
            let gg = glyph.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Small,
            );
            painter.galley(
                pos2(
                    add_rect.center().x - gg.size().x * 0.5,
                    add_rect.center().y - gg.size().y * 0.5,
                ),
                gg,
                if add_pressed {
                    p.text_secondary
                } else {
                    p.text_primary
                },
            );
        }

        // 焦点环（家族化 Outside accent；环角 4——40-acceptance #12；仅
        // enabled 项可聚焦）
        for (i, tab) in tabs.iter().enumerate() {
            if tab.enabled && item_responses[i].has_focus() {
                crate::paint_focus_ring(ui, &item_responses[i], item_rects[i], 4);
            }
        }
    }

    // ---- 交互处理（抬起帧；关闭钮/Add 钮点击被自身消费不落项——命中
    //      隔离）----
    for (i, tab) in tabs.iter().enumerate() {
        if tab.enabled && item_responses[i].clicked() {
            *selected = i;
        }
    }
    let close_clicked = (0..n).find(|&i| {
        tabs[i].enabled
            && close_responses[i]
                .as_ref()
                .is_some_and(|close| close.clicked())
    });
    if let Some(idx) = close_clicked
        && let Some(mut cb) = on_close
    {
        cb(idx);
    }
    if add_response.as_ref().is_some_and(|add| add.clicked())
        && let Some(mut cb) = on_add
    {
        cb();
    }

    // ---- 内容区（连内容区封装——决策 4）：条区下方贴接占满剩余高，
    //      TabPanel role 挂点 + content(selected) 闭包；len=0 不执行 ----
    if n > 0 {
        // 回退 item_spacing——内容区顶边紧接条区（expander 接缝修正先例）
        ui.add_space(-ui.spacing().item_spacing.y);
        let content_rect = Rect::from_min_max(
            pos2(strip_rect.left(), strip_rect.bottom()),
            pos2(ui.max_rect().right(), ui.max_rect().bottom()),
        );
        let panel = ui.allocate_rect(content_rect, Sense::hover());
        panel.widget_info(|| WidgetInfo::labeled(Role::TabPanel, ui_enabled, String::new()));
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(content_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        content(&mut child, *selected);
    }

    strip
}

/// 关闭钮 rect（32×24 命中区：贴项右缘内 padding 4、垂直居中；注册与
/// 绘制共用同一算式）
fn close_rect_of(item_rect: &Rect) -> Rect {
    let center_y = item_rect.center().y;
    Rect::from_min_max(
        pos2(
            item_rect.right() - TAB_ITEM_PADDING_RIGHT_CLOSE - TAB_CLOSE_WIDTH,
            center_y - TAB_CLOSE_HEIGHT * 0.5,
        ),
        pos2(
            item_rect.right() - TAB_ITEM_PADDING_RIGHT_CLOSE,
            center_y + TAB_CLOSE_HEIGHT * 0.5,
        ),
    )
}

/// 分隔线隐藏判定（项 i 右缘分隔线）：选中项与选中项左邻恒隐；hover/
/// pressed 项自己的与左邻的亦隐（hover 判定 contains_pointer 同项底档
/// 口径——悬停关闭钮时左邻分隔线亦隐；disabled 项无 hover/pressed 档、
/// 分隔线通长）
fn separator_hidden(
    item_responses: &[Response],
    tabs: &[TabItem],
    sel: Option<usize>,
    i: usize,
) -> bool {
    let active = |j: usize| {
        tabs[j].enabled
            && (item_responses[j].contains_pointer()
                || item_responses[j].is_pointer_button_down_on())
    };
    sel == Some(i) || sel == Some(i + 1) || active(i) || active(i + 1)
}

/// 选中底翼片形状：圆心 = 主体底角、半径 `r` 的凸 quarter-disc（官方反弧
/// 的 epaint 可填充近似——凹形不可整体单路径填充，模块坑注）。`mirror`
/// = 右翼片（对圆心 x 镜像）。points = [圆心, 弧采样…] 闭凸多边形，
/// [`PathShape::convex_polygon`] 首顶点扇形分片精确填充。
fn wing_shape(center: Pos2, r: f32, fill: Color32, mirror: bool) -> PathShape {
    const SAMPLES: usize = 8;
    let mut points = Vec::with_capacity(SAMPLES + 2);
    points.push(center);
    for k in 0..=SAMPLES {
        // 数学角 θ 从 180° 扫到 90°（弧自主体左侧水平点升至主体底边上方
        // 端点；屏幕 y 向下取 −sin）
        let theta = std::f32::consts::PI * (1.0 - k as f32 / SAMPLES as f32);
        let mut px = center.x + r * theta.cos();
        let py = center.y - r * theta.sin();
        if mirror {
            px = 2.0 * center.x - px;
        }
        points.push(pos2(px, py));
    }
    PathShape::convex_polygon(points, fill, Stroke::NONE)
}
