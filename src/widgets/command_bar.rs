//! CommandBar / CommandBarView（迭代㉚——四区命令条双形态）：
//! [`command_button`]（组成件，官方 AppBarButton 直译）+
//! [`command_bar`]（内嵌布局件：Content 左 + PrimaryCommands 右对齐横排 +
//! MoreButton + 溢出菜单）+ [`command_bar_view`](浮层件，qfw
//! CommandBarView 直译)。规格真源：迭代 change 10-command-bar.md /
//! 20-command-bar-view.md（正典回写归 docs/dev/components/command-bar.md
//! 文档阶段）。
//!
//! 官方对应面：CommandBar（WinUI 3 v2 链主题正源）+ AppBarButton /
//! AppBarSeparator（ICommandBarElement 系组成件）+ qfw 双形态落地参考。
//! 溢出菜单 = menu_flyout 直出（CB-8——MenuItem 同构视觉，官方溢出项
//! 图标 16 + 标签右置形态与现役 MenuItem 一致）；色档直译 abb26 表 =
//! 现役 hover_bg/pressed_bg/text 系零新 token（A.9 复核一致）。
//!
//! 决策 CB-1~15 见 change overview.md；坑注组随组件页回写（T7）。

use egui::{
    Align, CornerRadius, Key, Layout, Margin, Modifiers, Popup, PopupCloseBehavior, Rect, Response,
    Sense, TextStyle, TextWrapMode, Ui, UiBuilder, Vec2, WidgetInfo, WidgetText, pos2, vec2,
};

use super::popup::{MenuItem, POPUP_GAP, menu_flyout, menu_separator, popup_frame};
use crate::icons::icon::MORE;
use crate::palette::palette;
use crate::spec::CORNER_CONTROL;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// bar Compact 闭合高 48（官方 AppBarThemeCompactHeight = 48，res §72）
pub const COMPACT_HEIGHT: f32 = 48.0;
/// bar 展开最小高 64（官方 AppBarThemeMinHeight = 64，res §71；v2 链正源
/// ——老链 40/56 不取，research 勘误注）
pub const EXPANDED_MIN_HEIGHT: f32 = 64.0;
/// MoreButton 字形字号 20（官方 res §839 FontSize="20"）
pub const MORE_BUTTON_GLYPH_SIZE: f32 = 20.0;
/// MoreButton 列最小宽 6（官方 AppBarMoreButtonColumnMinWidth = 6，res §74）
pub const MORE_BUTTON_COLUMN_MIN_WIDTH: f32 = 6.0;
/// 组成件标签字阶 12（官方 AppBarButtonLabelFontSize = 12，abb-res §105）
pub const LABEL_FONT_SIZE: f32 = 12.0;
/// 图标槽边长 16（CB-10——库内图标体系统一；Learn primary 20 无源仓正源
/// 锚留档坑注；官方 Overflow 态 ContentViewbox 显式 16×16 同值）
pub const ICON_SIZE: f32 = 16.0;
/// 组成件内边距（官方 AppBarButtonInnerBorderMargin 2,6,2,6，abb-res §120；
/// XAML 序 left,top,right,bottom）
pub const INNER_BORDER_MARGIN: Margin = Margin {
    left: 2,
    top: 6,
    right: 2,
    bottom: 6,
};
/// Compact 态内边距（官方 AppBarButtonInnerBorderCompactMargin 2,6,2,22，
/// abb-res §121——底距 22 为展开标签预留位）
pub const INNER_BORDER_COMPACT_MARGIN: Margin = Margin {
    left: 2,
    top: 6,
    right: 2,
    bottom: 22,
};
/// 分隔符线宽 1（官方 AppBarSeparator SeparatorRectangle Width="1"，
/// sep-res §49）
pub const SEPARATOR_WIDTH: f32 = 1.0;
/// 主区分隔符外边距（官方 AppBarSeparatorThemeMargin 2,8,2,8，sep-res）
pub const SEPARATOR_MAIN_MARGIN: Margin = Margin::symmetric(2, 8);
/// bar 左内距（官方 CommandBar Padding 4,0,0,0，res §82）
const BAR_PADDING_LEFT: f32 = 4.0;
/// MoreButton 字形左右距（官方 CommandBarMoreButtonMargin——v2 链引用无
/// 定义，Reveal 链值 14,19,14,0 左右距取值；research A.2 留档）
const MORE_BUTTON_MARGIN: f32 = 14.0;
/// 图标槽顶距（**BottomExpanded 档专属锚位**：内边距顶 6 + 官方 FullSize
/// Viewbox 顶距 12 = 18——abb-res §114 直译；图标上标签下布局的图标 y。
/// Compact 闭合不经此值——走紧凑内边距内 galley 居中，数值与推导值巧合
/// 对齐系居中 + 字形行高偏移相抵，勿据此调参——阶段评审 r1 M-3）
const ICON_TOP: f32 = 18.0;
/// 图标→标签纵向隙（展开 Bottom 档；官方 FullSize Viewbox 底距 10 +
/// TextLabel 顶距 0 的收敛取值）
const LABEL_GAP: f32 = 8.0;
/// LabelOnRight 横排推导距（官方 ContentViewboxMargin 左 12（abb-res §113）
/// 与 TextLabelOnRightMargin 左 8 右 12（abb-res §119）——icon x = 内边
/// 2+12、label x = icon 右 + 8、标签右缘至钮右 = 标签右 12 + 内边右 2）
const RIGHT_LABEL_ICON_LEFT: f32 = 14.0;
const RIGHT_LABEL_GAP: f32 = 8.0;
const RIGHT_LABEL_RIGHT: f32 = 12.0;

// ---- view 档几何（qfw B.4 数值直译——20 分文档「几何」节）----

/// view 紧凑钮宽 36（qfw CommandViewBar 紧凑钮 sizeHint 直译——icon-only
/// tight 档，research B.4 §43-56）
pub const VIEW_BUTTON_WIDTH: f32 = 36.0;
/// view 紧凑钮高 34（qfw 同源——恒紧凑档条高下限，r3-M18）
pub const VIEW_BUTTON_HEIGHT: f32 = 34.0;
/// view MoreButton 宽 40（qfw MoreActionsButton §144-157 直译）
pub const VIEW_MORE_BUTTON_WIDTH: f32 = 40.0;
/// view 图标槽边长 14（qfw setIconSize(14) §608-609 直译；MoreButton 字形同
/// 按 14 档渲染——库内图标链对齐，qfw FluentIcon 自绘三点不取）
pub const VIEW_ICON_SIZE: f32 = 14.0;
/// view 浮层内边距（四向 6，qfw paintEvent contentsMargins §599-606 直译
/// ——popup_frame inner_margin 载体）
pub const VIEW_MARGIN: f32 = 6.0;

/// CommandBar 组成件描述符（官方 AppBarButton 独立控件 + qfw CommandButton
/// 公开类双锚同向——CB-3）：图标 + 标签 + disabled 的 builder。
///
/// bar 内消费载体：`CommandBarUi::button` / `secondary` 收集后由 bar 布局
/// 阶段注入档态（标签显隐 / 几何 / view 档图标尺寸——CB-3 既定，组成件
/// 无档位参数，r2-M17）；bar 态收集需跨段传递——Clone（WidgetText Clone
/// 同构）。独立使用走 [`command_button`]，默认 = Bottom 档
/// 常显。
///
/// icon 参数 = `char` 码位直传（r4-I7——egui 0.38 WidgetText 无
/// `From<char>`，`CommandButton::new(icon::EDIT, "编辑")` 主消费路径须可
/// 编译；内部经 `icon_text` 构造，icons.rs 图标纪律）。
#[derive(Clone)]
pub struct CommandButton {
    icon: char,
    label: WidgetText,
    disabled: bool,
}

impl CommandButton {
    /// 新建组成件（图标码位 + 标签；图标经 [`crate::icon_text`] 构造——
    /// r4-I7 既定构造路径）
    pub fn new(icon: char, label: impl Into<WidgetText>) -> Self {
        Self {
            icon,
            label: label.into(),
            disabled: false,
        }
    }

    /// disabled 档（abb26 Disabled 档直译：disabled 弱化 + 点击恒 false）
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// bar 态注入的视觉档（CB-3——组成件公开面无档位参数，bar 布局阶段注入；
/// r2-M17）。五变体构造位齐全（阶段评审 r1 M-4 移除 staged-landing 期
/// allow）：BottomExpanded 独立件 + 内嵌展开、CompactClosed / RightLabel /
/// Collapsed 内嵌布局段、ViewTight 浮层档按钮行
#[derive(Clone, Copy, PartialEq, Debug)]
enum ButtonVisual {
    /// Bottom 档展开（图标上标签下）——独立件默认 / 内嵌档展开态
    BottomExpanded,
    /// Compact 闭合（藏标签、紧凑内边距）
    CompactClosed,
    /// LabelOnRight（横排、标签恒显——闭合展开同态）
    RightLabel,
    /// LabelCollapsed（恒无标签）
    Collapsed,
    /// view 档紧凑（36×34、图标 14）——恒无标签
    ViewTight,
}

impl ButtonVisual {
    /// 标签是否可见（tooltip/a11y 规则判据——r1-M7：标签不可见态 label
    /// 兼 a11y 名 + tooltip 自动挂；标签可见态不挂 tooltip）
    fn label_visible(self) -> bool {
        matches!(
            self,
            ButtonVisual::BottomExpanded | ButtonVisual::RightLabel
        )
    }
}

/// 渲染组成件（bar 内消费 + [`command_button`] 共用；几何随视觉档）。
///
/// 状态档四态（abb26 直译）：rest 全透明底 / hover `hover_bg` /
/// pressed `pressed_bg` + 前景降档 `text_secondary`（官方 Pressed 文字
/// Secondary）/ disabled 无底色 + 前景 `text_muted`；hover 淡入 0.083s
/// （button 家族同款）。圆角 CORNER_CONTROL（官方 ControlCornerRadius 4，
/// abb-res §132）。
fn command_button_show(
    ui: &mut Ui,
    btn: &CommandButton,
    visual: ButtonVisual,
    icon_size: f32,
    size: Vec2,
) -> Response {
    let p = palette(ui.ctx().theme());
    let enabled = ui.is_enabled() && !btn.disabled;
    let label = btn.label.text().to_owned();

    // disabled 非交互：hover sense（无 click 通道——allocate 无 enabled
    // 参数的手绘等价物；widget_info enabled 同步透传）
    let (_, response) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, enabled, label.clone()));

    // hover/pressed 本帧即知（caption_button_at 手绘同款——response 已在手，
    // 无载体钮的 1 帧预读）
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let factor =
        crate::widgets::button::hover_fade_factor(ui.ctx(), response.id, hovered || pressed);
    let fill = if !enabled {
        None // disabled 无底色（abb26 Disabled 档）
    } else if pressed {
        Some(p.pressed_bg)
    } else if hovered {
        Some(p.hover_bg)
    } else {
        None
    };

    let icon_gal = WidgetText::from(crate::icon_text(btn.icon, icon_size)).into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    let label_gal = btn.label.clone().into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Small, // 官方 AppBarButtonLabelFontSize 12 = Small 档同值（style.rs 字阶）
    );

    // 前景三态：rest/hover text_primary、pressed 降档 text_secondary
    //（官方 Pressed 前景 Secondary 直译）、disabled text_muted
    let fg = if !enabled {
        p.text_muted
    } else if pressed {
        p.text_secondary
    } else {
        p.text_primary
    };

    if ui.is_rect_visible(response.rect) {
        let painter = ui.painter();
        if let Some(fill) = fill {
            // 淡入 alpha 链（icon_button 同款：mix_colors 只吃不透明色，
            // 透明 rest 走 with_alpha 0→1）
            painter.rect_filled(
                response.rect,
                CornerRadius::same(CORNER_CONTROL),
                crate::widgets::indicator::with_alpha(fill, factor),
            );
        }
        let rect = response.rect;
        // 逐档布局（官方各视觉态 margin 直译推导——常量节注释）
        let (icon_pos, label_pos) = match visual {
            ButtonVisual::BottomExpanded => {
                let icon_x = rect.center().x - icon_gal.size().x / 2.0;
                let icon_y = rect.top() + ICON_TOP;
                let label_x = rect.center().x - label_gal.size().x / 2.0;
                let label_y = icon_y + ICON_SIZE + LABEL_GAP;
                (pos2(icon_x, icon_y), Some(pos2(label_x, label_y)))
            }
            ButtonVisual::CompactClosed | ButtonVisual::Collapsed => {
                // 图标居中（内边距内的内容区居中——Compact 档官方左 2 右 6
                // 内均分；标签位不渲染，底距 22 只影响几何语义不入视觉）
                let inner = rect - INNER_BORDER_COMPACT_MARGIN;
                let icon_x = inner.center().x - icon_gal.size().x / 2.0;
                let icon_y = inner.center().y - icon_gal.size().y / 2.0;
                (pos2(icon_x, icon_y), None)
            }
            ButtonVisual::RightLabel => {
                // 横排：icon 左（内边 2 + Viewbox 左 12）、label 右隙 8
                //（官方 LabelOnRight 直译）；行内垂直居中
                let icon_x = rect.left() + RIGHT_LABEL_ICON_LEFT;
                let icon_y = rect.center().y - icon_gal.size().y / 2.0;
                let label_x = icon_x + icon_gal.size().x + RIGHT_LABEL_GAP;
                let label_y = rect.center().y - label_gal.size().y / 2.0;
                (pos2(icon_x, icon_y), Some(pos2(label_x, label_y)))
            }
            ButtonVisual::ViewTight => {
                // qfw tight：图标居中（x=11 与 qfw paintEvent 图标 x 同值）
                let icon_x = rect.center().x - icon_gal.size().x / 2.0;
                let icon_y = rect.center().y - icon_gal.size().y / 2.0;
                (pos2(icon_x, icon_y), None)
            }
        };
        // 图标与标签画在钮 rect 内（BottomExpanded 长标签裁剪——官方
        // Width=68 固定宽裁剪语义）
        let clip = painter.with_clip_rect(rect);
        clip.galley(icon_pos, icon_gal, fg);
        if let Some(label_pos) = label_pos {
            clip.galley(label_pos, label_gal, fg);
        }
    }

    // 标签不可见态：label 兼 a11y 名（widget_info 已带）+ tooltip 自动挂
    // label 文本（r1-M7——icon_button「tooltip 兼 a11y」惯例对齐；qfw
    // CommandToolTipFilter 仅 icon-only 显 tooltip 同构）；标签可见态不挂
    //（官方 tooltip = 独立 ToolTip 控件非自动）
    if !visual.label_visible() {
        crate::tooltip(&response, &label);
    }

    if response.has_focus() {
        crate::paint_focus_ring(ui, &response, response.rect, CORNER_CONTROL);
    }
    response
}

/// CommandBar 组成件独立渲染（官方 AppBarButton 独立控件级——CB-3）：
/// Bottom 档常显（图标上标签下），68 宽（abb-res 默认 Setter Width=68，
/// 状态无关——r3-M19）、64 高（展开档几何）。返回裸 Response
/// （button 五钮家族对齐——r1-M1）。
///
/// bar 内消费不走本函数（走 [`CommandBarUi`] 收集——bar 态显式注入档）。
pub fn command_button(ui: &mut Ui, button: CommandButton) -> egui::Response {
    command_button_show(
        ui,
        &button,
        ButtonVisual::BottomExpanded,
        ICON_SIZE,
        vec2(68.0, EXPANDED_MIN_HEIGHT),
    )
}

// ---------------------------------------------------------------------------
// bar 本体 command_bar（CB-2/5/6/8/9/12/13——收集-布局两段式）
// ---------------------------------------------------------------------------

/// 标签位置（官方 DefaultLabelPosition 三档直译——CB-4）。与
/// ClosedDisplayMode 正交：正交的是档组合，不是「闭合一律藏标签」——
/// Right 档闭合标签照显（官方卖点直译）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelPosition {
    /// 标签在图标下（默认）：闭合 Compact 藏标签（IsCompact 覆写直译）、
    /// 展开显（图标上文字下）
    #[default]
    Bottom,
    /// 标签在图标右（横排，闭合展开同态恒显；不触发 MoreButton 条件④
    /// ——闭合标签本就可见，CB-4 自洽）
    Right,
    /// 恒无标签（LabelCollapsed）
    Collapsed,
}

/// 闭合显示模式（官方 ClosedDisplayMode 三档直译——CB-5，r1-C1 修正）
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClosedDisplayMode {
    /// content + 主命令图标（无标签）+ MoreButton（按计算链显隐）
    #[default]
    Compact,
    /// 闭合只显细条、整条可点开（官方 MinimalClosed Opacity 0 +
    /// IsHitTestVisible=False 直译——content/主命令不渲染不命中）
    Minimal,
    /// 闭合整条裁出可视区——含 MoreButton（res HiddenClosed 直译）；
    /// egui 对应 = 零绘制 + 零命中 + 布局槽保留 48（官方 clip 不改测量
    /// 直译）；重开 = 消费方置 open=true
    Hidden,
}

/// 逐项动作令牌（CB-12——收集序：同帧闭包内调用序即 id，button/secondary
/// 统一编号；集合恒定时跨帧稳定，条件收集会使 id 漂移——消费方自管）。
/// 定名随 overview「API 定稿」节（阶段评审 r1 M-5——模块内双公开名收敛，
/// 主名即公开名）
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CommandButtonId(pub(crate) u32);

/// 收集段描述符项（主命令/溢出显式序列共用）
enum BarItem {
    Button {
        btn: CommandButton,
        id: CommandButtonId,
    },
    Separator,
}

/// content 槽闭包类型（type_complexity 拆名）
type ContentFn<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// bar 收集器（[`command_bar`] contents 闭包参数——CB-12 闭包收集式 +
/// 声明式描述符）：主区横排序列 / 溢出显式序列 / content 闭包槽三通道。
pub struct CommandBarUi<'a> {
    primary: Vec<BarItem>,
    secondary: Vec<BarItem>,
    next_id: u32,
    content: Option<ContentFn<'a>>,
}

impl<'a> CommandBarUi<'a> {
    fn new() -> Self {
        Self {
            primary: Vec::new(),
            secondary: Vec::new(),
            next_id: 0,
            content: None,
        }
    }

    fn take_item(&mut self, btn: CommandButton) -> BarItem {
        let id = CommandButtonId(self.next_id);
        self.next_id += 1;
        BarItem::Button { btn, id }
    }

    /// 主命令（右对齐横排；宽度不足时尾部动态收进溢出——CB-6 恒开）
    pub fn button(&mut self, button: CommandButton) -> CommandButtonId {
        let item = self.take_item(button);
        let id = match &item {
            BarItem::Button { id, .. } => *id,
            BarItem::Separator => unreachable!(),
        };
        self.primary.push(item);
        id
    }

    /// 溢出命令（只进溢出菜单，永不驻主区）
    pub fn secondary(&mut self, button: CommandButton) -> CommandButtonId {
        let item = self.take_item(button);
        let id = match &item {
            BarItem::Button { id, .. } => *id,
            BarItem::Separator => unreachable!(),
        };
        self.secondary.push(item);
        id
    }

    /// 主区分隔符（AppBarSeparator 竖线档：1px 竖线、margin 2,8,2,8——
    /// sep-res 正源；分隔符不可点、无令牌）
    pub fn separator(&mut self) {
        self.primary.push(BarItem::Separator);
    }

    /// 溢出内显式分组线（r2-M12 入面——官方 SecondaryCommands 合法含
    /// AppBarSeparator 直译；溢出档横线渲染与自动界分隔符同档）
    pub fn secondary_separator(&mut self) {
        self.secondary.push(BarItem::Separator);
    }

    /// Content 区（CB-9——官方 Content 专槽直译：bar 内首段左对齐自由
    /// 闭包槽；预算语义 = content 先按自然宽预算、主命令拿剩余（r1-M8）；
    /// 槽内 Response 在消费方闭包作用域——menu_flyout contents 家族先例，
    /// 不经令牌通道）
    pub fn content(&mut self, add_contents: impl FnOnce(&mut Ui) + 'a) {
        self.content = Some(Box::new(add_contents));
    }
}

/// bar 返回值：bar 本体 Response + 逐项点击通道（CB-12 令牌动作通道——
/// 主区态与溢出态同轨）
pub struct CommandBarResponse {
    resp: Response,
    clicked: Vec<CommandButtonId>,
}

impl CommandBarResponse {
    /// 该收集序令牌对应的命令本帧是否被点击（主区态/溢出态同轨）
    pub fn clicked(&self, id: CommandButtonId) -> bool {
        self.clicked.contains(&id)
    }

    /// bar 本体 Response（整条 rect；空档区点击不产生命令动作）
    pub fn inner(&self) -> &Response {
        &self.resp
    }
}

/// Fluent CommandBar（内嵌布局件，官方 WinUI 3 CommandBar 直译）：四区
/// 命令条 = Content 左（闭包槽）+ PrimaryCommands 右对齐横排 + MoreButton
/// 最右（E712、FontSize 20）+ 溢出菜单装 SecondaryCommands。
///
/// # 开合与参数
///
/// - `open` 消费方持态（官方 IsOpen 直译——menu_flyout open 先例）：
///   MoreButton 点击翻转 = 显标签（Compact 48 → 展开 ≥64）；闭合态由
///   `closed_display_mode` 定形态（Compact / Minimal / Hidden）
/// - 溢出弹层仅溢出项集合非空时开（Learn 直译）；宽度不足主命令从尾部
///   动态收进溢出（恒开——官方 IsDynamicOverflowEnabled 默认档 + qfw 同构）
/// - light dismiss 三关闭通道（官方默认档直译——r3-I6）：点 bar 外 → bar
///   收（open 写回 false）；选溢出项 → 菜单关 + bar 收；主区命令点击不关。
///   Escape 逐层：菜单开 → 只关菜单（consume_key 消费仲裁）；菜单关 +
///   展开 → 收 bar（坑注 #14 设计期裁定申报）
///
/// # 用法
///
/// ```text
/// let resp = command_bar(ui, &mut open, LabelPosition::Bottom,
///     ClosedDisplayMode::Compact, |bar| {
///         let id = bar.button(CommandButton::new(icon::ADD, "新增"));
///         bar.separator();
///         bar.secondary(CommandButton::new(icon::DELETE, "删除"));
///     });
/// if resp.clicked(id) { … }
/// ```
///
/// 返回 `CommandBarResponse`：`inner()` 为 bar 本体 Response、`clicked(id)`
/// 为逐项动作判定（令牌经收集序序号回查）。
pub fn command_bar(
    ui: &mut Ui,
    open: &mut bool,
    label_position: LabelPosition,
    closed_display_mode: ClosedDisplayMode,
    contents: impl FnOnce(&mut CommandBarUi<'_>),
) -> CommandBarResponse {
    let ctx = ui.ctx().clone();
    let avail = ui.available_width();
    let origin = ui.cursor().min;
    // bar 内部态键（溢出菜单开合——位置派生、同 ui 多 bar 各自独立）
    let state_key = ui.make_persistent_id(("command_bar", origin.x as i32, origin.y as i32));
    let closed = !*open;
    // 闭合态清档溢出内部态（阶段评审 r1 M-1）：消费方经三关闭通道之外的
    // 外部写入置 open=false 时，状态键残留 true 会让溢出菜单在闭合 bar 上
    // 残留自开——与 view 档「!*open 清档」对称（Hidden/Minimal 闭合早退
    // 路径同受益）
    let overflow_open_prev = if closed {
        ctx.data_mut(|d| d.insert_temp(state_key, false));
        false
    } else {
        ctx.data(|d| d.get_temp::<bool>(state_key)).unwrap_or(false)
    };

    // ---- 收集段（contents 闭包只跑一次——收集-布局两段式）----
    let mut collected = CommandBarUi::new();
    contents(&mut collected);
    let CommandBarUi {
        primary,
        secondary,
        content,
        ..
    } = collected;

    // ---- Hidden 闭合：零绘制零命中 + 布局槽保留 48（CB-5——res
    // HiddenClosed clip 直译；无 widget_info = 无 a11y 节点；hover sense
    // 不参与点击路由）----
    if closed_display_mode == ClosedDisplayMode::Hidden && closed {
        let (_, resp) = ui.allocate_exact_size(vec2(avail, COMPACT_HEIGHT), Sense::hover());
        return CommandBarResponse {
            resp,
            clicked: Vec::new(),
        };
    }

    // ---- Minimal 闭合：只显细条、整条可点开（CB-5——官方 MinimalClosed
    // 直译：content/主命令不渲染不命中、MoreButton 铺满整条；r1-M5）----
    if closed_display_mode == ClosedDisplayMode::Minimal && closed {
        let (rect, resp) = ui.allocate_exact_size(vec2(avail, COMPACT_HEIGHT), Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, "More"));
        if ui.is_rect_visible(rect) {
            // rest 全透明（官方 CommandBarBackground 透明档 A.9）；hover 细条
            // 淡底 affordance（Subtle 档）
            let p = palette(ui.ctx().theme());
            let hovered = resp.hovered();
            let pressed = resp.is_pointer_button_down_on();
            let factor =
                crate::widgets::button::hover_fade_factor(ui.ctx(), resp.id, hovered || pressed);
            let fill = if pressed {
                Some(p.pressed_bg)
            } else if hovered {
                Some(p.hover_bg)
            } else {
                None
            };
            if let Some(fill) = fill {
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(CORNER_CONTROL),
                    crate::widgets::indicator::with_alpha(fill, factor),
                );
            }
        }
        // 整条 rect 任意点点击 → 展开（Learn「The user can press anywhere
        // on the bar to open it」直译）
        if resp.clicked() {
            *open = true;
        }
        return CommandBarResponse {
            resp,
            clicked: Vec::new(),
        };
    }

    // ---- 展开态/Compact 闭合布局段（收集-布局两段式的布局段）----
    // bar 容器（横向排布子 ui；行宽 = avail；高度 = max(下限, content 高)
    // ——闭合恒 48、展开 max(64, content)（r2-M13 高预算唯一出处））
    let bar_ui = &mut ui.new_child(
        UiBuilder::new()
            .max_rect(Rect::from_min_size(origin, vec2(avail, f32::INFINITY)))
            .layout(Layout::left_to_right(Align::Min)),
    );
    bar_ui.spacing_mut().item_spacing.x = 0.0; // 区间距全手工（官方横排无隙）

    // MoreButton 列宽（字形先行量取——列预留恒定，与显隐无关）
    let more_gal = WidgetText::from(crate::icon_text(MORE, MORE_BUTTON_GLYPH_SIZE)).into_galley(
        bar_ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    let more_w = (more_gal.size().x + 2.0 * MORE_BUTTON_MARGIN).max(MORE_BUTTON_COLUMN_MIN_WIDTH);

    // ---- Content 测量段（CB-9/r1-M8：content 先按自然宽预算——预算 =
    // avail − 左内距 − More 列宽；高度不设预算上限（r2-M13——宽预算唯一、
    // 高随内容，MoreButton 条件③判据的测量源）。裁剪：宽恒开（闭合/展开
    // 同——超宽截到预算，r1 M-2 随修）、高绑闭合态（官方 ClosedTemplate
    // ClipGeometryTransform 直译——egui painter clip 承接；min_rect 不受
    // max_rect 钳制、自然高照测）----
    bar_ui.add_space(BAR_PADDING_LEFT);
    let content_budget = (avail - BAR_PADDING_LEFT - more_w).max(0.0);
    let (content_w, content_h) = match content {
        Some(closure) => {
            let cpos = bar_ui.cursor().min;
            let cap_h = if closed {
                COMPACT_HEIGHT
            } else {
                f32::INFINITY
            };
            let mut cui = bar_ui.new_child(
                UiBuilder::new()
                    .max_rect(Rect::from_min_size(cpos, vec2(content_budget, cap_h)))
                    .layout(Layout::top_down(Align::Min)),
            );
            // 宽裁剪恒开（闭合/展开同——content 超宽截到预算，防油墨溢出
            // 主命令区与 More 列；设计「截到可用−More 列宽」未绑开合态
            // ——r1 M-2 随修）；高裁剪仍绑闭合态（展开条高随 content
            // 生长——r2-M13）
            cui.set_clip_rect(Rect::from_min_size(
                cpos,
                vec2(
                    content_budget,
                    if closed {
                        COMPACT_HEIGHT
                    } else {
                        f32::INFINITY
                    },
                ),
            ));
            closure(&mut cui);
            let size = cui.min_rect().size();
            bar_ui.add_space(size.x);
            (size.x, size.y)
        }
        None => (0.0, 0.0),
    };

    // ---- bar 高（下限/闭合语义——10 分文档「布局与几何」bar 高条目）----
    let bar_h = if closed {
        COMPACT_HEIGHT
    } else {
        EXPANDED_MIN_HEIGHT.max(content_h)
    };

    // ---- 主命令逐项宽（Bottom/Collapsed 定宽 68——abb-res Width 状态
    // 无关 r3-M19；Right 档自然宽 = icon 左 14 + icon 16 + 隙 8 + 标签宽
    // + 标签右 12 + 内边右 2（官方 LabelOnRight 直译）；分隔符 = margin
    // 2+2 + 线 1）----
    let sep_total_w =
        SEPARATOR_MAIN_MARGIN.left as f32 + SEPARATOR_WIDTH + SEPARATOR_MAIN_MARGIN.right as f32;
    let pri_widths: Vec<f32> = primary
        .iter()
        .map(|it| match it {
            BarItem::Button { btn, .. } => match label_position {
                LabelPosition::Right => {
                    let g = btn.label.clone().into_galley(
                        bar_ui,
                        Some(TextWrapMode::Extend),
                        f32::INFINITY,
                        TextStyle::Small,
                    );
                    RIGHT_LABEL_ICON_LEFT
                        + ICON_SIZE
                        + RIGHT_LABEL_GAP
                        + g.size().x
                        + RIGHT_LABEL_RIGHT
                        + INNER_BORDER_MARGIN.right as f32
                }
                _ => 68.0,
            },
            BarItem::Separator => sep_total_w,
        })
        .collect();

    // ---- 动态溢出分割（前缀装到放不下——CB-6 恒开；More 列预留版先行，
    // MoreButton 隐藏档重算——列宽让还主命令区）----
    let fit_count = |more_reserved: bool| -> usize {
        let budget =
            avail - BAR_PADDING_LEFT - content_w - if more_reserved { more_w } else { 0.0 };
        let mut acc = 0.0;
        let mut n = 0;
        for w in &pri_widths {
            if acc + *w <= budget {
                acc += *w;
                n += 1;
            } else {
                break;
            }
        }
        n
    };

    // 主区尾分隔符剔除（库合成口径 r2-M12——主区收进后主区末项永非分隔符；
    // 移动边界悬空分隔符随块走、不进溢出）。**只绑溢出场景**：官方
    // TrimPrimaryCommandSeparatorInOverflow 只在移动过渡中执行（CB.cpp
    // §498-530 MeasureOverride 溢出段）——全 fit 无收进时消费方自排的
    // 分隔符原样保留（含尾分隔符，消费方自管悬空形态）
    let trim_tail = |n: usize| -> usize {
        let mut n = n;
        while n > 0 && matches!(primary[n - 1], BarItem::Separator) {
            n -= 1;
        }
        n
    };
    let fitted_raw = fit_count(true);
    let fitted_n = if fitted_raw < primary.len() {
        trim_tail(fitted_raw)
    } else {
        fitted_raw
    };

    // 移动块 = 收进项（分隔符剔除不进溢出——官方 TrimPrimaryCommandSeparator
    // InOverflow §3721 直译）
    let moved: Vec<(CommandButton, CommandButtonId)> = primary[fitted_n..]
        .iter()
        .filter_map(|it| match it {
            BarItem::Button { btn, id } => Some((btn.clone(), *id)),
            BarItem::Separator => None,
        })
        .collect();

    // 自动界分隔符（仅首移时插入——官方 MoveTransition 直译：两类并存时
    // 中间隔开；库合成口径 r2-M12：永居收进块与显式 secondary 之间、不作
    // 溢出首/末项）
    let sec_btn_count = secondary
        .iter()
        .filter(|it| matches!(it, BarItem::Button { .. }))
        .count();
    let auto_sep = !moved.is_empty() && sec_btn_count > 0;

    // ---- MoreButton 可见性四条件（CB.cpp §2312-2379 直译——Auto 档恒用，
    // 不暴露 OverflowButtonVisibility 参数 r1-C1 随带）----
    // ① secondary 集合非空（含动态收进项）② ClosedDisplayMode 非 Compact
    // ③ content 自然高 > 48 ④ Bottom 档带标签主命令（Right 档标签恒显不触发）
    let cond1 = !moved.is_empty() || sec_btn_count > 0;
    let cond2 = closed_display_mode != ClosedDisplayMode::Compact;
    let cond3 = content_h > COMPACT_HEIGHT;
    let cond4 = label_position == LabelPosition::Bottom
        && primary
            .iter()
            .any(|it| matches!(it, BarItem::Button { btn, .. } if !btn.label.text().is_empty()));
    let more_visible = cond1 || cond2 || cond3 || cond4;
    // MoreButton 可见性翻假期清档（r1 M-1 同族边缘）：菜单开期窗宽变化等
    // 使四条件全失效时 menu_flyout 不再调用、状态键仍存 true——MoreButton
    // 复现时菜单会无点击自开；可见性为假的帧一律按关档处理
    let overflow_open_prev = if more_visible {
        overflow_open_prev
    } else {
        false
    };
    let fitted_n = if more_visible {
        fitted_n
    } else {
        // MoreButton 隐藏：列宽让还，重装前缀（隐藏前提 = 无收进——重算
        // 只会多装不会少装；无收进不 trim——同上守卫口径）
        fit_count(false)
    };

    // ---- 右对齐 spacer（Learn「The primary command area is aligned to the
    // right side of the bar」直译）----
    let fitted_total: f32 = pri_widths[..fitted_n].iter().sum();
    let spacer = (avail
        - BAR_PADDING_LEFT
        - content_w
        - fitted_total
        - if more_visible { more_w } else { 0.0 })
    .max(0.0);
    bar_ui.add_space(spacer);

    // ---- 主命令渲染（bar 态注入视觉档——CB-3；直切无动画——坑注申报）----
    let mut clicked_ids: Vec<CommandButtonId> = Vec::new();
    let btn_visual = match (label_position, closed) {
        (LabelPosition::Bottom, true) => ButtonVisual::CompactClosed,
        (LabelPosition::Bottom, false) => ButtonVisual::BottomExpanded,
        (LabelPosition::Right, _) => ButtonVisual::RightLabel,
        (LabelPosition::Collapsed, _) => ButtonVisual::Collapsed,
    };
    for (i, item) in primary.iter().enumerate().take(fitted_n) {
        match item {
            BarItem::Button { btn, id } => {
                let r = command_button_show(
                    bar_ui,
                    btn,
                    btn_visual,
                    ICON_SIZE,
                    vec2(pri_widths[i], bar_h),
                );
                if r.clicked() {
                    clicked_ids.push(*id);
                }
            }
            BarItem::Separator => separator_show(bar_ui, bar_h),
        }
    }

    // ---- MoreButton（E712 三点、FontSize 20——res §839 直译；列最小宽 6
    // 兜底；a11y 名「More」本库自定——官方 EllipsisButton 自动化名本地化
    // 资源无源仓锚，坑注留档）----
    let more_resp = more_visible.then(|| {
        let (rect, resp) = bar_ui.allocate_exact_size(vec2(more_w, bar_h), Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, "More"));
        let p = palette(bar_ui.ctx().theme());
        let hovered = resp.hovered();
        let pressed = resp.is_pointer_button_down_on();
        let factor =
            crate::widgets::button::hover_fade_factor(bar_ui.ctx(), resp.id, hovered || pressed);
        let fg = if pressed {
            p.text_secondary
        } else {
            p.text_primary
        };
        if ui.is_rect_visible(rect) {
            let painter = bar_ui.painter();
            let fill = if pressed {
                Some(p.pressed_bg)
            } else if hovered {
                Some(p.hover_bg)
            } else {
                None
            };
            if let Some(fill) = fill {
                painter.rect_filled(
                    rect,
                    CornerRadius::same(CORNER_CONTROL),
                    crate::widgets::indicator::with_alpha(fill, factor),
                );
            }
            painter.galley(
                pos2(
                    rect.center().x - more_gal.size().x / 2.0,
                    rect.center().y - more_gal.size().y / 2.0,
                ),
                more_gal.clone(),
                fg,
            );
        }
        if resp.has_focus() {
            crate::paint_focus_ring(bar_ui, &resp, rect, CORNER_CONTROL);
        }
        resp
    });

    // ---- bar 本体 response（后置 hover 底板——egui hit-test 只路由
    // senses_click 的 widget（hit_test.rs click 候选过滤），hover 感知
    // 底板不参与点击归属；按钮 hover 由 hits.click 恒保——interaction.rs
    // hovered 集语义）----
    let (bar_rect, bar_resp) = ui.allocate_exact_size(vec2(avail, bar_h), Sense::hover());

    // ---- MoreButton 点击 = IsOpen 翻转（CB-2 官方直译）；溢出弹层仅溢出
    // 项集合非空时开（Learn「opens the overflow menu if there are secondary
    // commands」直译——无溢出项只展开标签）----
    let mut overflow_open = overflow_open_prev;
    if let Some(more_resp) = &more_resp
        && more_resp.clicked()
    {
        *open = !*open;
        // 溢出项集合 = 动态收进 + 显式 secondary（cond1——任一非空即可开）
        overflow_open = *open && cond1;
    }

    // ---- 溢出菜单（menu_flyout 直出——CB-8；开态含上帧遗留与本帧新开两路；
    // 菜单项动作经令牌通道回查——主区态/溢出态同轨 CB-12）----
    let mut overflow_item_clicked = false;
    if let Some(more_resp) = &more_resp
        && overflow_open
    {
        let menu = menu_flyout(bar_ui, more_resp, &mut overflow_open, |ui| {
            for (btn, id) in &moved {
                if render_overflow_item(ui, btn).clicked() {
                    clicked_ids.push(*id);
                    overflow_item_clicked = true;
                }
            }
            if auto_sep {
                menu_separator(ui);
            }
            for item in &secondary {
                match item {
                    BarItem::Button { btn, id } => {
                        if render_overflow_item(ui, btn).clicked() {
                            clicked_ids.push(*id);
                            overflow_item_clicked = true;
                        }
                    }
                    BarItem::Separator => {
                        menu_separator(ui);
                    }
                }
            }
        });
        let _ = menu;
    }

    // Escape 逐层仲裁（r3-I6 设计期裁定——菜单层收尾处消费、bar 层不可见；
    // consume_key 物理移除事件，同族先例 = popup.rs escape_handled 位仲裁；
    // 坑注 #14 申报）：菜单开期 Escape 由 menu_flyout（Menu kind）承接
    // 关闭，此处消费残留事件——一次 Escape 只关最深层
    if overflow_open_prev {
        ctx.input_mut(|i| {
            i.consume_key(Modifiers::NONE, Key::Escape);
        });
    }

    // 选溢出项 → 菜单关 + bar 收（CB-15 通道②——非 sticky 档 sticky 原文
    // 反译：「selects an item from the overflow menu」必关）
    if overflow_item_clicked {
        *open = false;
        overflow_open = false;
    }

    // ---- light dismiss 通道① + Escape 第二段（CB-15/r3-I6；仅展开态——
    // 官方 light dismiss 语义绑 IsOpen）：点 bar 外（且不在溢出菜单内——
    // 菜单空档点击只关菜单层）→ bar 收；菜单关 + 展开态 Escape → 收 bar
    //（菜单消费帧 key_pressed=false——consume_key 已物理移除）----
    if *open {
        let menu_rect = more_resp
            .as_ref()
            .and_then(|r| ctx.read_response(r.id.with("menu_flyout")))
            .map(|r| r.rect);
        let clicked_outside = ctx.input(|i| {
            i.pointer.any_click()
                && i.pointer.interact_pos().is_some_and(|pos| {
                    !bar_rect.contains(pos) && menu_rect.is_none_or(|m| !m.contains(pos))
                })
        });
        let escape_now = ctx.input(|i| i.key_pressed(Key::Escape));
        if clicked_outside || escape_now {
            *open = false;
            overflow_open = false;
        }
    }

    // 内部态存档（跨帧——溢出菜单开合）
    ctx.data_mut(|d| d.insert_temp(state_key, overflow_open));

    CommandBarResponse {
        resp: bar_resp,
        clicked: clicked_ids,
    }
}

// ---------------------------------------------------------------------------
// view 浮层档 command_bar_view（CB-14——qfw CommandBarView 直译）
// ---------------------------------------------------------------------------

/// Fluent CommandBarView（浮层件，qfw CommandBarView 直译——官方无对应控件，
/// 锚唯一性 CB-14）：flyout 弹层装恒紧凑 bar（icon-only tight 档 36×34、
/// 图标 14），溢出机制（MoreButton 可见性 / 动态溢出 / 溢出项排序与分隔符 /
/// Content 区）全复用 [`command_bar`] 内嵌档。
///
/// # 开合与双层编排
///
/// - `open` 消费方持态（r2-I5——flyout/menu_flyout 家族同构）：入口钮由
///   消费方自绘、持其 Response 传 `anchor`（不代绘），点击在消费方作用域
///   翻转 open 开弹层；light dismiss 关闭写回 open=false（
///   CloseOnClickOutside 默认档）
/// - MoreButton 点击 = 纯开溢出菜单（qfw 直译——与内嵌档 IsOpen 翻转的
///   分档差异）；可见性 = 溢出项集合非空（恒紧凑档下官方四条件 ②③④ 无
///   意义——无标签档 / 无开合态 / 超高 content 由浮层生长承接、不产生
///   裁剪后果故条件③无触发场景）
/// - 双层弹层关闭编排（r2-M15 取 qfw 档）：溢出菜单开期外层 close_behavior
///   切 IgnoreClicks（menu_flyout 根层分档同构——次帧生效）；菜单内点项 →
///   菜单关、外层弹层留；菜单开期点弹层外只关菜单；Escape 逐层——菜单开
///   只关菜单（consume_key 仲裁），再按关外层
/// - content 高度（r3-M18）：34 下限、content 超高浮层随 content 自然高
///   生长（无裁剪档——内嵌档「闭合 48 裁剪」绑开合态，view 无闭合态）
///
/// # 用法
///
/// ```text
/// let anchor = ui.button("工具");
/// if anchor.clicked() { open = !open; }
/// if let Some(resp) = command_bar_view(ui, &anchor, &mut open, |bar| {
///     let id = bar.button(CommandButton::new(icon::ADD, "新增"));
///     bar.secondary(CommandButton::new(icon::DELETE, "删除"));
/// }) && resp.clicked(id) { … }
/// ```
///
/// 返回 `Option<CommandBarResponse>`（r2-M16——弹层关着 bar 不渲染、
/// Response 无实体）：Some 档 `clicked(id)` / `inner()` 语义同内嵌档；
/// None 档无通道可查；关闭判定当帧仍 Some（内容闭包多跑一帧）、None 次帧
/// 起——flyout 家族边角语义继承。
pub fn command_bar_view(
    ui: &mut Ui,
    anchor: &egui::Response,
    open: &mut bool,
    contents: impl FnOnce(&mut CommandBarUi<'_>),
) -> Option<CommandBarResponse> {
    let ctx = ui.ctx().clone();
    // 溢出菜单开合内部态（键挂 anchor——同 ui 多 view 各自独立）
    let state_key = anchor.id.with("command_bar_view_overflow");

    // 弹层关着：溢出内部态清档（防重开后溢出菜单残留自开 + IgnoreClicks
    // 误档）+ 家族早退（flyout 同款——is_open false → None，内容闭包不跑）
    if !*open {
        ctx.data_mut(|d| d.insert_temp(state_key, false));
        return None;
    }
    let overflow_open_prev = ctx.data(|d| d.get_temp::<bool>(state_key)).unwrap_or(false);

    // ---- 收集段（contents 闭包只跑一次——与内嵌档收集接口全同）----
    let mut collected = CommandBarUi::new();
    contents(&mut collected);
    let CommandBarUi {
        primary,
        secondary,
        content,
        ..
    } = collected;

    let sec_btn_count = secondary
        .iter()
        .filter(|it| matches!(it, BarItem::Button { .. }))
        .count();

    // 双层编排（r2-M15）：溢出菜单开期外层 IgnoreClicks（点外只关菜单层、
    // 层内交互照常）——两帧自锁（menu_flyout 根层分档同构：上帧档位本帧生效）
    let close_behavior = if overflow_open_prev {
        PopupCloseBehavior::IgnoreClicks
    } else {
        PopupCloseBehavior::CloseOnClickOutside
    };

    let frame = popup_frame(palette(ui.ctx().theme()), Margin::same(VIEW_MARGIN as i8));

    let result = Popup::from_response(anchor)
        .open_bool(open)
        .close_behavior(close_behavior)
        .gap(POPUP_GAP)
        .frame(frame)
        .show(|ui| {
            // 预算基面 = 屏幕宽（**不可用 ui.available_width()**——弹层自适
            // 尺寸，content ui max_rect = 上帧内容宽：首帧近零、次帧起自我
            // 锁死小宽，动态溢出永不回还。屏幕宽确定性同帧稳定，浮层超屏
            // 时尾项自然收进溢出——机制语义保持）
            let avail = ui.ctx().viewport_rect().width();
            let origin = ui.cursor().min;

            // ---- content 测量段（自然宽高——浮层随 content 生长，r3-M18
            // 无裁剪档；content 左、按钮行底对齐同条）----
            let (content_w, content_h) = match content {
                Some(closure) => {
                    let mut cui = ui.new_child(
                        UiBuilder::new()
                            .max_rect(Rect::from_min_size(origin, vec2(avail, f32::INFINITY)))
                            .layout(Layout::top_down(Align::Min)),
                    );
                    closure(&mut cui);
                    let size = cui.min_rect().size();
                    (size.x, size.y)
                }
                None => (0.0, 0.0),
            };

            // 条高（r3-M18）：34 下限、content 超高随 content 生长
            let bar_h = VIEW_BUTTON_HEIGHT.max(content_h);

            // ---- 主命令逐项宽（恒紧凑档定宽 36；分隔符 = margin 2+2 + 线 1
            // ——内嵌档常量复用）----
            let sep_total_w = SEPARATOR_MAIN_MARGIN.left as f32
                + SEPARATOR_WIDTH
                + SEPARATOR_MAIN_MARGIN.right as f32;
            let pri_widths: Vec<f32> = primary
                .iter()
                .map(|it| match it {
                    BarItem::Button { .. } => VIEW_BUTTON_WIDTH,
                    BarItem::Separator => sep_total_w,
                })
                .collect();

            // ---- 动态溢出分割（机制复用内嵌档——More 列预留版先行；浮层
            // 自适内容宽正常全 fit，屏幕边缘钳制收紧预算时自然收进）----
            let fit_count = |more_reserved: bool| -> usize {
                let budget = (avail
                    - content_w
                    - if more_reserved {
                        VIEW_MORE_BUTTON_WIDTH
                    } else {
                        0.0
                    })
                .max(0.0);
                let mut acc = 0.0;
                let mut n = 0;
                for w in &pri_widths {
                    if acc + *w <= budget {
                        acc += *w;
                        n += 1;
                    } else {
                        break;
                    }
                }
                n
            };
            // 主区尾分隔符剔除（内嵌档同口径 r2-M12——只绑溢出场景）
            let trim_tail = |n: usize| -> usize {
                let mut n = n;
                while n > 0 && matches!(primary[n - 1], BarItem::Separator) {
                    n -= 1;
                }
                n
            };
            let fitted_raw = fit_count(true);
            let fitted_n = if fitted_raw < primary.len() {
                trim_tail(fitted_raw)
            } else {
                fitted_raw
            };

            // 移动块 = 收进项（分隔符剔除不进溢出——内嵌档同口径）
            let moved: Vec<(CommandButton, CommandButtonId)> = primary[fitted_n..]
                .iter()
                .filter_map(|it| match it {
                    BarItem::Button { btn, id } => Some((btn.clone(), *id)),
                    BarItem::Separator => None,
                })
                .collect();
            let auto_sep = !moved.is_empty() && sec_btn_count > 0;

            // MoreButton 可见性（view 档链 = 溢出项集合非空——20 分文档
            // 「MoreButton 可见性」节；恒紧凑档 ②③④ 无意义）
            let more_visible = !moved.is_empty() || sec_btn_count > 0;
            // 可见性翻假期清档（r1 M-1 同族边缘 view 档对称——overall r1）：
            // 菜单开期动态溢出复原使 MoreButton 翻假时 menu_flyout 不再调用、
            // 状态键仍存 true，MoreButton 复现帧菜单会无点击自开
            let overflow_open_prev = if more_visible {
                overflow_open_prev
            } else {
                false
            };
            let fitted_n = if more_visible {
                fitted_n
            } else {
                fit_count(false)
            };

            // ---- 按钮行（钮撑底——row 顶 = 条底 − 34；定高 34 内横排）----
            let row_origin = pos2(origin.x + content_w, origin.y + bar_h - VIEW_BUTTON_HEIGHT);
            let row_ui = &mut ui.new_child(
                UiBuilder::new()
                    .max_rect(Rect::from_min_size(
                        row_origin,
                        vec2((avail - content_w).max(0.0), VIEW_BUTTON_HEIGHT),
                    ))
                    .layout(Layout::left_to_right(Align::Min)),
            );
            row_ui.spacing_mut().item_spacing.x = 0.0;

            let mut clicked_ids: Vec<CommandButtonId> = Vec::new();
            for item in primary.iter().take(fitted_n) {
                match item {
                    BarItem::Button { btn, id } => {
                        let r = command_button_show(
                            row_ui,
                            btn,
                            ButtonVisual::ViewTight,
                            VIEW_ICON_SIZE,
                            vec2(VIEW_BUTTON_WIDTH, VIEW_BUTTON_HEIGHT),
                        );
                        if r.clicked() {
                            clicked_ids.push(*id);
                        }
                    }
                    BarItem::Separator => separator_show(row_ui, VIEW_BUTTON_HEIGHT),
                }
            }

            // ---- MoreButton（40×34、E712 按 14 档渲染——20 分文档几何表；
            // a11y 名「More」同内嵌档口径）----
            let more_resp = more_visible.then(|| {
                let (rect, resp) = row_ui.allocate_exact_size(
                    vec2(VIEW_MORE_BUTTON_WIDTH, VIEW_BUTTON_HEIGHT),
                    Sense::click(),
                );
                resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, "More"));
                let more_gal = WidgetText::from(crate::icon_text(MORE, VIEW_ICON_SIZE))
                    .into_galley(
                        row_ui,
                        Some(TextWrapMode::Extend),
                        f32::INFINITY,
                        TextStyle::Body,
                    );
                let p = palette(row_ui.ctx().theme());
                let hovered = resp.hovered();
                let pressed = resp.is_pointer_button_down_on();
                let factor = crate::widgets::button::hover_fade_factor(
                    row_ui.ctx(),
                    resp.id,
                    hovered || pressed,
                );
                let fg = if pressed {
                    p.text_secondary
                } else {
                    p.text_primary
                };
                if row_ui.is_rect_visible(rect) {
                    let painter = row_ui.painter();
                    let fill = if pressed {
                        Some(p.pressed_bg)
                    } else if hovered {
                        Some(p.hover_bg)
                    } else {
                        None
                    };
                    if let Some(fill) = fill {
                        painter.rect_filled(
                            rect,
                            CornerRadius::same(CORNER_CONTROL),
                            crate::widgets::indicator::with_alpha(fill, factor),
                        );
                    }
                    painter.galley(
                        pos2(
                            rect.center().x - more_gal.size().x / 2.0,
                            rect.center().y - more_gal.size().y / 2.0,
                        ),
                        more_gal,
                        fg,
                    );
                }
                if resp.has_focus() {
                    crate::paint_focus_ring(row_ui, &resp, rect, CORNER_CONTROL);
                }
                resp
            });

            // ---- bar 本体 response（后置 hover 底板——内嵌档同款：hover
            // 感知底板不参与点击归属）----
            let row_w = row_ui.min_rect().width();
            let bar_rect = Rect::from_min_size(origin, vec2(content_w + row_w, bar_h));
            let bar_resp = ui.allocate_rect(bar_rect, Sense::hover());

            // ---- MoreButton 点击 = 纯开溢出菜单（qfw 直译——不触 IsOpen；
            // cond1 门控；菜单开期再点 = 菜单自关不重开）----
            let mut overflow_open = overflow_open_prev;
            if let Some(more_resp) = &more_resp
                && more_resp.clicked()
            {
                overflow_open = (!moved.is_empty() || sec_btn_count > 0) && !overflow_open_prev;
            }

            // ---- 溢出菜单（menu_flyout 直出——机制全复用内嵌档；r2-M15：
            // 菜单内点项菜单自关（CloseOnClick）、外层不受连带（本帧
            // IgnoreClicks）——无内嵌档「选溢出项关 bar」通道，open 只承载
            // 弹层可见性）----
            if overflow_open && let Some(more_resp) = &more_resp {
                menu_flyout(row_ui, more_resp, &mut overflow_open, |menu_ui| {
                    for (btn, id) in &moved {
                        if render_overflow_item(menu_ui, btn).clicked() {
                            clicked_ids.push(*id);
                        }
                    }
                    if auto_sep {
                        menu_separator(menu_ui);
                    }
                    for item in &secondary {
                        match item {
                            BarItem::Button { btn, id } => {
                                if render_overflow_item(menu_ui, btn).clicked() {
                                    clicked_ids.push(*id);
                                }
                            }
                            BarItem::Separator => {
                                menu_separator(menu_ui);
                            }
                        }
                    }
                });
            }

            // Escape 逐层仲裁（r2-M15——菜单层收尾处消费、外层判定即不可见；
            // 一次 Escape 只关最深层，同族先例 = 内嵌档 / popup.rs
            // escape_handled 位仲裁）
            if overflow_open_prev {
                ctx.input_mut(|i| {
                    i.consume_key(Modifiers::NONE, Key::Escape);
                });
            }

            // 内部态存档（跨帧——溢出菜单开合）
            ctx.data_mut(|d| d.insert_temp(state_key, overflow_open));

            CommandBarResponse {
                resp: bar_resp,
                clicked: clicked_ids,
            }
        });

    result.map(|inner| inner.inner)
}

/// 溢出菜单项渲染（MenuItem 同构直出——CB-8：官方溢出项图标 16 + 标签右置
/// 形态与现役 MenuItem 一致（调研 A.7/C.1 交叉结论）；disabled 经
/// add_enabled_ui 家族口径——点击恒 false）
fn render_overflow_item(ui: &mut Ui, btn: &CommandButton) -> Response {
    let enabled = ui.is_enabled() && !btn.disabled;
    let item = MenuItem::new(btn.label.clone()).icon(btn.icon);
    if enabled {
        item.show(ui)
    } else {
        ui.add_enabled_ui(false, |ui| item.show(ui)).inner
    }
}

/// 主区分隔符（AppBarSeparator 竖线档直译：1px 竖线、margin 2,8,2,8、
/// 圆角 0.5——egui u8 圆角通道容不下半值、1px 线上半圆角不可辨取 0，
/// 零视觉差；色源 divider 槽 = 官方 DividerStrokeColorDefault 同源——
/// SE-1 换轨口径）
fn separator_show(ui: &mut Ui, height: f32) {
    let p = palette(ui.ctx().theme());
    let (rect, resp) = ui.allocate_exact_size(
        vec2(
            SEPARATOR_MAIN_MARGIN.left as f32
                + SEPARATOR_WIDTH
                + SEPARATOR_MAIN_MARGIN.right as f32,
            height,
        ),
        Sense::hover(),
    );
    resp.widget_info(|| WidgetInfo::new(egui::Role::Splitter));
    let line = Rect::from_min_size(
        pos2(
            rect.left() + SEPARATOR_MAIN_MARGIN.left as f32,
            rect.top() + SEPARATOR_MAIN_MARGIN.top as f32,
        ),
        vec2(
            SEPARATOR_WIDTH,
            height - SEPARATOR_MAIN_MARGIN.top as f32 - SEPARATOR_MAIN_MARGIN.bottom as f32,
        ),
    );
    if ui.is_rect_visible(line) {
        ui.painter().rect_filled(line, 0, p.divider);
    }
}
