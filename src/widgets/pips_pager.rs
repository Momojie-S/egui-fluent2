//! Fluent PipsPager 分页圆点指示器（WinUI 3 PipsPager 直译；规格：迭代
//! change 10-ui.md 权威表，正典回写归 docs/dev/components/pips-pager.md
//! 文档阶段）。
//!
//! 线性分页内容的页位伴生指示与导航：pips 由页数数值合成（无项集概念），
//! 选中页以更大圆点（径 6 vs 常态 4）标示；页数超出一次可见上限时视口
//! 滚动使选中 pip 居中（对齐比 0.5）；前后导航钮三档显隐（Visible /
//! VisibleOnPointerOver / Collapsed，默认 Collapsed）。典型场景照片查看器
//! / 应用列表 / carousel，常与 FlipView 类内容控件的选中索引双向配对。
//!
//! 值模型：`selected: usize` 调用方持（**恒有选中**——官方 "A pip is
//! always selected"，初始第 0 项）：有限页每帧 clamp 到 pages−1、无限页
//! 无上界；`number_of_pages: Option<usize>`，`Some(n)` = n 页（`Some(0)`
//! = 空态合法）、`None` = 无限模式（官方 NumberOfPages<0 直译——pips 随
//! 选中前进按需增长、永不收缩）。
//!
//! 容器本体零底色零描边（官方 RootPanel Background Transparent 直译——
//! 无容器节点绘制面）；pip 圆点 = painter 实心圆（官方 FontIcon 通道 →
//! painter 几何等价，坑注）；导航钮 24×24 字形 8px chevron（钮底全态
//! 透明，色三槽与 pip 同族）。
//!
//! 坑注（设计四轮 review + 官方源码实勘的机制结论，随实现留档）：
//!
//! - **选中态与常态同色**：选中差异是纯尺寸（4→6）无色差——dark 档勿以
//!   「选中更亮」判读；hover 才有色变（active 槽）且径同步放大
//! - **官方状态切换全瞬切**（pip 径变、色档、钮按压缩放——Discrete
//!   KeyFrame 直译）：与本库 button 族 0.083s hover 淡入观感不同是官方
//!   形态非 bug；本件无 hover 淡入通道（无插值锚）
//! - **水平档 chevron 是码位映射**（E96F/E970）非旋转：官方模板竖直基准
//!   码位（EDDB/EDDC）+ RotateTransform −90° 换向；egui painter 无旋转
//!   galley 通道，水平档以语义朝向码位直绘——视觉与官方旋转终点同形，
//!   两档跨字形代际（EDDB/EDDC 8px 优选族 advance 2048 vs E96 族）微差
//!   申报
//! - **Tab 落首个 pip 非选中 pip**：官方 GettingFocus 钩子把焦点定向到
//!   选中 pip，egui 无该钩子（可行性缺失）——egui 焦点链自然序申报；
//!   Tab 逐项停靠同 segmented 坑注口径
//! - **双键双轴**：←/↑ 同收 previous、→/↓ 同收 next（官方 OnKeyDown
//!   不随排布方向分键）——水平 pager 按 ↑ 也走 previous 是官方形态；
//!   双轴焦点锁恒双锁，排布方向切换无 filter 残留（移焦不换选——
//!   segmented 家族口径，pivot 相反各随正源勿互推）
//! - **到端 Hidden 与 Collapsed 语义不同**：Hidden = 占布局空间不绘制
//!   （Visible / VisibleOnPointerOver 档的到端子态）；Collapsed = 不占
//!   布局。Collapsed 档到端隐藏的布局收拢抖动是官方语义非 bug
//! - **无限模式 pips 尺寸路径依赖**：尺寸沿触发镜像官方 UpdatePipsItems
//!   分支（清空 / min 补齐 / 落末位追加——与官方调用沿精确等价）——
//!   「逐次推进」与「一次跳置」到同页尺寸不同（8 vs 7）是官方语义非
//!   bug；翻到高位再回低位、或可见上限降档，pips 数不回落；可见上限
//!   清零后恢复则重新生长（旧峰遗忘）。勿按「多余的 pips」报 bug。
//!   有限模式可见上限经 0 往返时，官方向量可能滞留空集（其重建沿缺失、
//!   pager 恒空白到下次页数变化）——本件每变化沿重推分支、恢复显示，
//!   取本件行为并申报（官方滞留空白为缺陷形态不复制）
//! - **无限模式 selected 饱和边界**：`selected+1` 在 usize::MAX 处以饱和
//!   步进（`saturating_add`）承载——官方 Int32 同界；饱和算术位不
//!   panic，但 usize::MAX 级 total 先行于 `Vec::with_capacity` 预分配
//!   capacity overflow / 分配失败 panic（公开 API 可达）——端到端
//!   panic 面如实申报，实操不可达定性不变
//! - **`PIPS_PAGER_SCROLL_ANIM_SECS` 0.25 是自定值**：官方 BringIntoView
//!   动画数值未公开（XAML 系统默认）；0.25s 对位系统滚动观感量级
//!   （qfw 500ms 不取）。其余 7 枚常量均官方资源逐字直译
//! - **disabled 弱化单重承载**：手绘 disabled 档直填
//!   `pips_pager_fg_disabled`，弱化由框架 disabled_alpha 0.5 单重承载，
//!   不另乘系数（双重弱化返祖——indicator 两层口径；segmented
//!   `SEGMENTED_DISABLED_OPACITY` 坑注同源）
//! - **指针容差不复刻**：官方 1px 容差出界判定（防按钮自隐伪 exit），
//!   egui contains_pointer 实时判定无容差概念——申报
//! - **色槽在异色底上观感偏移随库纪律**：官方半透明刷（白/黑 α 阶）在
//!   本库收敛为 over panel_bg 截断实色（全库既有限度）——pip 悬浮于
//!   图片等异色底上时与 WinUI 原生叠色有偏差，申报
//! - **a11y 缺位组**：容器 Menu 角色 / Selection pattern /
//!   PositionInSet·SizeOfSet / SelectionPatternOnInvalidated 事件无
//!   egui 对应通道；pip selected 落 Toggled 非 Selected（框架 gap——
//!   tab_view/segmented 同口径）
//! - **tooltip placement 分向不复刻**：官方水平档 Left/Right、竖直档
//!   Top/Bottom——本库 tooltip 家族无 left/right 通道，恒默认档申报；
//!   回补口 = tooltip 家族加 placement 变体
//! - **正源层级**：WinUI 3 框架核心件（非 Toolkit）——实机对照入口 =
//!   WinUI Gallery 应用 PipsPager 页

use egui::{
    Color32, CornerRadius, EventFilter, Id, Key, Rect, Response, Role, Sense, Stroke, StrokeKind,
    TextStyle, TextWrapMode, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::icons::{self, icon_text};
use crate::palette::{Palette, palette};
use crate::spec::{CORNER_CONTROL, FOCUS_RING_WIDTH};
use crate::widgets::tooltip;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律；
//      官方资源名 → 具名常量直译，八枚全 pub——20-api §4；命中区圆角/
//      焦点环宽走 spec.rs 现役 CORNER_CONTROL / FOCUS_RING_WIDTH 不另立
//      ——焦点环经视口 painter 直绘（t2-r1 I-T2-1 视口裁剪），环几何
//      镜像 focus_ring.rs）----

/// pip 命中区**长轴** 12px（官方 `PipsPagerHorizontalOrientationButtonWidth`
/// ——pip 命中区排布步距与视口滚动数学的唯一长轴单位）
pub const PIPS_PAGER_PIP_HIT_SIZE: f32 = 12.0;
/// pip 命中区**交叉轴** 24px（官方 `PipsPagerHorizontalOrientationButtonHeight`
/// ——竖直档两值互换消费；亦 = 容器交叉轴 = 导航钮边长）
pub const PIPS_PAGER_PIP_CROSS_SIZE: f32 = 24.0;
/// pip 圆点常态径 4（官方 `PipsPagerNormalGlyphFontSize` 字号直译——
/// FontIcon 通道 → painter 实心圆几何等价）
pub const PIPS_PAGER_PIP_DIAMETER: f32 = 4.0;
/// pip 圆点选中·悬停径 6（官方 `PipsPagerSelectedGlyphFontSize` 字号直译）
pub const PIPS_PAGER_PIP_DIAMETER_SELECTED: f32 = 6.0;
/// 导航钮 24×24（官方 `PipsPagerNavigationButtonWidth`/`Height`）
pub const PIPS_PAGER_NAV_BUTTON_SIZE: f32 = 24.0;
/// 导航钮字形字号 8（官方模板 `FontSize`——导航钮字形渲染消费）
pub const PIPS_PAGER_NAV_GLYPH_SIZE: f32 = 8.0;
/// 导航钮按压缩放 0.875（官方 `PipsPagerNavigationButtonScalePressed`——
/// 锚 = 钮中心、瞬切（按住帧缩放绘制，无插值锚））
pub const PIPS_PAGER_NAV_PRESSED_SCALE: f32 = 0.875;
/// 滚动偏移动画时长 0.25s（**本库自定值**——官方 BringIntoView 数值未
/// 公开，PG-滚动动画留档；`animate_value_with_time` 消费，动画期框架
/// 自驱动 repaint）
pub const PIPS_PAGER_SCROLL_ANIM_SECS: f32 = 0.25;

/// 无限模式 `max_visible_pips` 默认（官方 MaxVisiblePips 默认值直译——
/// 私有构造默认，20-api §1 builder doc 口径）
const DEFAULT_MAX_VISIBLE_PIPS: usize = 5;

/// pip 节点 id salt（由 `next_auto_id` 派生——裸 next_auto_id 撞号会吞
/// a11y 节点，info_bar 先例；segmented `ITEM_ID_SALT` 同型）：pip 交互
/// 节点全部由同一基值加盐派生。
const PIP_ID_SALT: &str = "fluent2_pips_pager_pip";

/// 导航钮节点 id salt（20-api §2 salt 清单——previous / next 各一枚，
/// 同一 id_base 派生防撞号）
const PREV_BTN_ID_SALT: &str = "fluent2_pips_pager_prev_btn";
/// 导航钮节点 id salt（next 件）
const NEXT_BTN_ID_SALT: &str = "fluent2_pips_pager_next_btn";

/// 滚动偏移动画锚 id salt（`animate_value_with_time` per-id 态——中途
/// 重定向收敛白得）
const SCROLL_ANIM_SALT: &str = "fluent2_pips_pager_scroll_anim";

/// 无限模式尺寸态 temp salt（usize——沿触发镜像的尺寸持存，供渲染
/// 逐帧读取）
const SIZE_SALT: &str = "fluent2_pips_pager_size";
/// 尺寸态沿门卫 prev 三参打包 temp salt（`(selected, max_visible,
/// pages)`——pages 用 Option 直存不定哨兵，r4-M-AA）
const PREV_PARAMS_SALT: &str = "fluent2_pips_pager_prev_params";

/// 导航按钮可见性（官方 `PipsPagerButtonVisibility` 枚举三值直译，
/// [IDL] L6-11）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PipsPagerButtonVisibility {
    /// 恒可见；到端 Hidden（占布局空间、不绘制——官方 Opacity=0 子态
    /// 直译；非 wrap 时连 disabled）。
    Visible,
    /// 指针悬停容器或键盘焦点在容器内才可见（占布局空间；显隐不抖）。
    VisibleOnPointerOver,
    /// 不可见且不占布局空间（官方默认值）。
    Collapsed,
}

/// 排布方向（官方 Orientation 属性直译——XAML 全局 Orientation 枚举
/// 两值的本库控件前缀表达；egui 0.37 无对应通用枚举，
/// `egui::SliderOrientation` 语义属 Slider 域不复用——PG-方向枚举）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PipsPagerOrientation {
    /// 水平：钮左右 + pips 横排（命中区 12×24，默认值）。
    Horizontal,
    /// 竖直：钮上下 + pips 竖排（命中区 24×12）。
    Vertical,
}

/// Fluent PipsPager builder（全参数形态——薄函数 [`pips_pager`] 为默认
/// 档便捷入口）。
///
/// `selected: &mut usize` 调用方持（恒有选中——官方 "A pip is always
/// selected" 不变量的本库承载）：有限页每帧 clamp 到 pages−1、无限页
/// 无上界、空态（`Some(0)` / max_visible 0）不渲染不动。
///
/// 返回容器 `Response`（Sense::hover——pip/钮级点击经 `*selected` 写回
/// 承载，不另发回调；官方 SelectedIndexChanged 语义 = 写回本身，变化
/// 边沿由调用方 diff——pivot 口径）。
pub struct PipsPager {
    number_of_pages: Option<usize>,
    max_visible: usize,
    orientation: PipsPagerOrientation,
    previous_button_visibility: PipsPagerButtonVisibility,
    next_button_visibility: PipsPagerButtonVisibility,
    wrap_mode: bool,
}

impl PipsPager {
    /// 页数构造（`None` = 无限模式——见 [`pips_pager`] doc）。
    pub fn new(number_of_pages: Option<usize>) -> Self {
        Self {
            number_of_pages,
            max_visible: DEFAULT_MAX_VISIBLE_PIPS,
            orientation: PipsPagerOrientation::Horizontal,
            previous_button_visibility: PipsPagerButtonVisibility::Collapsed,
            next_button_visibility: PipsPagerButtonVisibility::Collapsed,
            wrap_mode: false,
        }
    }

    /// 一次最多可见的 pip 数（官方 MaxVisiblePips 直译，默认 5；
    /// 0 = 空态；视口宽与显示数真源）。
    pub fn max_visible_pips(mut self, max_visible_pips: usize) -> Self {
        self.max_visible = max_visible_pips;
        self
    }

    /// 排布方向（官方 Orientation 直译，默认
    /// [`PipsPagerOrientation::Horizontal`]——pips 与导航按钮排布方向，
    /// 影响命中区换装 / 键盘方向轴 / 导航钮字形映射）。
    pub fn orientation(mut self, orientation: PipsPagerOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Previous 钮可见性（官方 PreviousButtonVisibility 直译，默认
    /// [`PipsPagerButtonVisibility::Collapsed`]）。
    pub fn previous_button_visibility(mut self, visibility: PipsPagerButtonVisibility) -> Self {
        self.previous_button_visibility = visibility;
        self
    }

    /// Next 钮可见性（官方 NextButtonVisibility 直译，默认
    /// [`PipsPagerButtonVisibility::Collapsed`]）。
    pub fn next_button_visibility(mut self, visibility: PipsPagerButtonVisibility) -> Self {
        self.next_button_visibility = visibility;
        self
    }

    /// 首尾回绕（官方 WrapMode None/Wrap 两值枚举的 bool 直译，默认
    /// false）：true 时导航钮点击在端部回绕（0→pages−1 / pages−1→0
    /// ——只作用钮点击路径，键盘不移；无限模式不适用；端部钮恒显
    /// 恒启——**限有限页**：wrap 分支要求页数 >1，无限模式下该分支
    /// 恒假、端部钮照常 Hidden+Disabled）。
    pub fn wrap_mode(mut self, wrap_mode: bool) -> Self {
        self.wrap_mode = wrap_mode;
        self
    }

    /// 渲染（细则见 [`pips_pager`] 与模块 doc）。
    pub fn show(self, ui: &mut Ui, selected: &mut usize) -> Response {
        pager_ui(
            ui,
            selected,
            self.number_of_pages,
            self.max_visible,
            self.orientation,
            self.previous_button_visibility,
            self.next_button_visibility,
            self.wrap_mode,
        )
    }
}

/// Fluent PipsPager 分页圆点指示器薄函数（水平布局 + MaxVisiblePips 5 +
/// 双导航钮 Collapsed + 无 wrap 的官方默认形态便捷入口）。
///
/// `selected` 调用方持（官方 SelectedPageIndex 直译——恒有选中，
/// 官方初始第 0 项）：有限页每帧 clamp 到 pages−1、无限页无上界、
/// 空态（`Some(0)` / max_visible 0）不渲染不动。
/// `number_of_pages`: `Some(n)` = n 页（`Some(0)` = 空态合法）；
/// `None` = 无限模式（官方 NumberOfPages<0 直译——pips 随选中前进
/// 按需增长、永不收缩）。
pub fn pips_pager(ui: &mut Ui, selected: &mut usize, number_of_pages: Option<usize>) -> Response {
    pager_ui(
        ui,
        selected,
        number_of_pages,
        DEFAULT_MAX_VISIBLE_PIPS,
        PipsPagerOrientation::Horizontal,
        PipsPagerButtonVisibility::Collapsed,
        PipsPagerButtonVisibility::Collapsed,
        false,
    )
}

/// 静态管线 + 行为附着本体（薄函数与 builder 共用——20-api §1 双轨同管线）：
/// 显示数 → 尺寸态沿触发镜像 → 布局/容器（透明）→ 空态/clamp → 偏移
/// 0.25s 动画 → pip 全量 interact 注册（salt 派生 id）→ 导航钮注册
/// （三档可见性状态机）→ 视口 clip 绘制（相交短路）→ 焦点环（pip 视口
/// painter / 钮父级 painter）→ 键盘移焦 → 点击写回（pip + 钮转移表）。
#[allow(clippy::too_many_arguments)]
fn pager_ui(
    ui: &mut Ui,
    selected: &mut usize,
    pages: Option<usize>,
    max_visible: usize,
    orientation: PipsPagerOrientation,
    previous_button_visibility: PipsPagerButtonVisibility,
    next_button_visibility: PipsPagerButtonVisibility,
    wrap_mode: bool,
) -> Response {
    let ui_enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    // id 预查（peek 不消费——pivot/segmented 先例）：pip 与导航钮节点全部
    // 由同一基值加盐派生，杜绝撞号吞 a11y 节点
    let id_base = ui.next_auto_id();
    let pip_id = |i: usize| id_base.with(PIP_ID_SALT).with(i);

    // 显示数 visible = 无限 max_visible / 有限 min(pages, max_visible)
    // （10-ui §2；max_visible 0 或 Some(0) → 0 空态）
    let visible = match pages {
        None => max_visible,
        Some(n) => n.min(max_visible),
    };

    // 内容 pips 数 total = 尺寸态沿触发镜像（10-ui §9——私有态两件 temp +
    // 沿门卫，与官方三事件沿精确等价；有限页分支覆写 pages 与旧闭式同值，
    // 无限分支含落末位追加 / Clear / 持存——路径依赖，逐次与跳置稳定尺寸
    // 不同是官方语义）。先于空态返回：Clear 面（分支①）须在空态帧写尺寸
    // temp——恢复沿重新生长、旧峰遗忘（坑注「可见上限经 0 往返」本件行为面）
    let total = mirror_total_pips(ui, id_base, *selected, max_visible, pages);

    // 几何布局：视口长轴 = 12 × visible、交叉轴 = 24（[PG-R] L94-97——
    // 水平 12×24 / 竖直 24×12）；导航钮 24×24 占位随可见性档——Collapsed
    // 不占布局，Visible/VOnPO 恒占位（含到端 Hidden 子态——F3 占位语义，
    // 10-ui §6）；钮贴邻 pips 行、交叉轴对齐（容器交叉轴 24 = 钮边长）
    let prev_occupied = previous_button_visibility != PipsPagerButtonVisibility::Collapsed;
    let next_occupied = next_button_visibility != PipsPagerButtonVisibility::Collapsed;
    let viewport_len = PIPS_PAGER_PIP_HIT_SIZE * visible as f32;
    let occupied_len =
        PIPS_PAGER_NAV_BUTTON_SIZE * ((prev_occupied as usize + next_occupied as usize) as f32);
    let container_size = match orientation {
        PipsPagerOrientation::Horizontal => {
            vec2(occupied_len + viewport_len, PIPS_PAGER_PIP_CROSS_SIZE)
        }
        PipsPagerOrientation::Vertical => {
            vec2(PIPS_PAGER_PIP_CROSS_SIZE, occupied_len + viewport_len)
        }
    };
    let pip_size = match orientation {
        PipsPagerOrientation::Horizontal => {
            vec2(PIPS_PAGER_PIP_HIT_SIZE, PIPS_PAGER_PIP_CROSS_SIZE)
        }
        PipsPagerOrientation::Vertical => vec2(PIPS_PAGER_PIP_CROSS_SIZE, PIPS_PAGER_PIP_HIT_SIZE),
    };

    // 容器（透明零绘制——官方 RootPanel TemplateBinding Transparent 直译，
    // 无容器节点绘制面）：仅节点承载 Role::List 与返回 Response；Sense::
    // hover 不抢 pip/钮命中（tab_view strip 先例）
    let (container_rect, container) = ui.allocate_exact_size(container_size, Sense::hover());

    // 钮位与视口 rect（prev = pips 行前、next = 后，排布方向随
    // orientation——10-ui §1 官方 RootPanel Orientation 绑定直译）
    let btn_size = vec2(PIPS_PAGER_NAV_BUTTON_SIZE, PIPS_PAGER_NAV_BUTTON_SIZE);
    let prev_rect = Rect::from_min_size(container_rect.left_top(), btn_size);
    let next_rect = Rect::from_min_size(
        match orientation {
            PipsPagerOrientation::Horizontal => pos2(
                container_rect.right() - PIPS_PAGER_NAV_BUTTON_SIZE,
                container_rect.top(),
            ),
            PipsPagerOrientation::Vertical => pos2(
                container_rect.left(),
                container_rect.bottom() - PIPS_PAGER_NAV_BUTTON_SIZE,
            ),
        },
        btn_size,
    );
    let prev_occupied_len = PIPS_PAGER_NAV_BUTTON_SIZE * (prev_occupied as usize as f32);
    let viewport_rect = Rect::from_min_size(
        match orientation {
            PipsPagerOrientation::Horizontal => pos2(
                container_rect.left() + prev_occupied_len,
                container_rect.top(),
            ),
            PipsPagerOrientation::Vertical => pos2(
                container_rect.left(),
                container_rect.top() + prev_occupied_len,
            ),
        },
        match orientation {
            PipsPagerOrientation::Horizontal => vec2(viewport_len, PIPS_PAGER_PIP_CROSS_SIZE),
            PipsPagerOrientation::Vertical => vec2(PIPS_PAGER_PIP_CROSS_SIZE, viewport_len),
        },
    );

    // 空态（页数 0 / max_visible 0 / 空集）：不渲染不动 *selected（clamp
    // 不进——Some(0) 的 n−1 下溢面结构性不可达），仅取回 Response
    // （segmented 空集先例；官方 0 铺满 Selected 保持无渲染直译——[PG-C]
    // L420-422）；占位钮（Visible/VOnPO）注册 disabled——is_generally_
    // visible == false 连 disabled（10-ui §6 判定式 / F8）
    if visible == 0 {
        if prev_occupied {
            let resp = ui.interact(prev_rect, id_base.with(PREV_BTN_ID_SALT), Sense::hover());
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, false, "Previous Page"));
        }
        if next_occupied {
            let resp = ui.interact(next_rect, id_base.with(NEXT_BTN_ID_SALT), Sense::hover());
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, false, "Next Page"));
        }
        return container;
    }

    container.widget_info(|| WidgetInfo::labeled(Role::List, ui_enabled, String::new()));

    // 有限页每帧 clamp 到 pages−1（10-ui T11——`<0` 不存在（usize）；空态
    // 已在上方返回；无限页无 clamp）
    if let Some(n) = pages {
        *selected = (*selected).min(n - 1);
    }

    // 滚动偏移 0.25s 动画（10-ui §11——本件唯一动画面；
    // `animate_value_with_time` 内建缓动 + 中途重定向收敛白得 + 动画期
    // 框架自驱动 request_repaint——button.rs hover_fade 同纪律）；无溢出
    // 恒 0（viewport_offset 上界防御——r3-M-Q）
    let offset = ui.ctx().animate_value_with_time(
        id_base.with(SCROLL_ANIM_SALT),
        viewport_offset(*selected, total, visible),
        PIPS_PAGER_SCROLL_ANIM_SECS,
    );

    // 内容坐标 → 屏幕坐标：pip i 原点 = 视口原点沿长轴 + 12×i − offset
    // （贴邻无缝间距 0——[PG-X] L85-87 StackLayout 无 spacing 直译；
    // 圆点锚 = 命中区中心——官方 FontIcon 居中直译）
    let pip_rect = |i: usize| -> Rect {
        let origin = match orientation {
            PipsPagerOrientation::Horizontal => pos2(
                viewport_rect.left() + PIPS_PAGER_PIP_HIT_SIZE * i as f32 - offset,
                viewport_rect.top(),
            ),
            PipsPagerOrientation::Vertical => pos2(
                viewport_rect.left(),
                viewport_rect.top() + PIPS_PAGER_PIP_HIT_SIZE * i as f32 - offset,
            ),
        };
        Rect::from_min_size(origin, pip_size)
    };

    // 交互全量注册（id 恒定防滚动抖动——PG-滚动载体；Sense::click 自带
    // FOCUSABLE + Space/Enter 合成点击白得——T2 转移表 T2 白得面；disabled
    // 容器 hover 级：点击不响应、焦点结构性跳过——nav_view 先例；a11y
    // enabled=false 经 WidgetInfo 透传——H3a）。先于导航钮注册：egui Tab
    // 焦点链 = 注册自然序，pip 前置使 Tab 进容器落首个 pip（G1/C5/F7 冻结
    // 断言锚——注册序申报见交付报告）
    let mut responses = Vec::with_capacity(total);
    for i in 0..total {
        let sense = if ui_enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let resp = ui.interact(pip_rect(i), pip_id(i), sense);
        resp.widget_info(|| {
            WidgetInfo::selected(
                Role::Button,
                ui_enabled,
                *selected == i,
                format!("Page {}", i + 1),
            )
        });
        responses.push(resp);
    }

    // 导航钮可见性状态机（10-ui §6 判定式——官方 A.4.5 直译）：
    // is_generally_visible = ¬hidden_on_edge ∨ (wrap ∧ 有限页 ∧ pages > 1)
    // （¬空态子句在空态早返后恒真不重复；无限模式 hidden_on_edge(next)
    // 恒 false——无末页，prev 同有限页式）
    let wrap_edge_hold = wrap_mode && matches!(pages, Some(n) if n > 1);
    let generally_visible_prev = *selected != 0 || wrap_edge_hold;
    let generally_visible_next = match pages {
        Some(n) => *selected != n - 1 || wrap_edge_hold,
        None => true,
    };
    // 指针在容器 = 容器 rect contains_pointer（官方 m_isPointerOver；
    // 1px 容差出界判定不复刻——坑注）；键盘焦点在容器 = pip 与钮 responses
    // 任一 has_focus（官方 m_isFocused 直译——钮件未注册先以 memory 活读）
    let pointer_in_container = ui.rect_contains_pointer(container_rect);
    let focus_in_container = responses.iter().any(|resp| resp.has_focus())
        || ui.ctx().memory(|mem| {
            mem.has_focus(id_base.with(PREV_BTN_ID_SALT))
                || mem.has_focus(id_base.with(NEXT_BTN_ID_SALT))
        });

    // 钮注册 + 绘制（nav_button 全链——Hidden 占位短路零绘制；VOnPO 未
    // 悬停 Hidden 但 enabled 可点击——F5 官方 opacity 0 可点击直译）
    let shown_prev = generally_visible_prev
        && (previous_button_visibility == PipsPagerButtonVisibility::Visible
            || pointer_in_container
            || focus_in_container);
    let shown_next = generally_visible_next
        && (next_button_visibility == PipsPagerButtonVisibility::Visible
            || pointer_in_container
            || focus_in_container);
    let prev_button = prev_occupied.then(|| {
        nav_button(
            ui,
            prev_rect,
            id_base.with(PREV_BTN_ID_SALT),
            true,
            orientation,
            shown_prev,
            ui_enabled && generally_visible_prev,
            p,
        )
    });
    let next_button = next_occupied.then(|| {
        nav_button(
            ui,
            next_rect,
            id_base.with(NEXT_BTN_ID_SALT),
            false,
            orientation,
            shown_next,
            ui_enabled && generally_visible_next,
            p,
        )
    });

    // 绘制（视口 clip——painter_at(viewport_rect)；相交短路：裁外 pip
    // 不绘不交互——官方 ScrollViewer 裁剪直译，PG-滚动载体 F5 对位；动画
    // 中途 pip 越出视口缘的面由视口 clip 排除、不溢入钮区）。
    // pip 双轴矩阵（10-ui §4）：色档三槽判定序（disabled → pressed·hovered
    // → rest——径探针与色探针独立判定：pressed 径缩回但色走 active 档），
    // 全瞬切直填无插值锚（PG-状态动效）
    let painter = ui.painter_at(viewport_rect);
    for (i, resp) in responses.iter().enumerate() {
        let rect = pip_rect(i);
        if !rect.intersects(viewport_rect) {
            continue;
        }
        let pressed = ui_enabled && resp.is_pointer_button_down_on();
        let hovered = resp.hovered();
        let color = glyph_color(p, !ui_enabled, pressed, hovered);
        painter.circle_filled(
            rect.center(),
            pip_diameter(*selected == i, hovered, pressed) * 0.5,
            color,
        );
    }

    // 焦点环（家族化 Outside accent，环角 CORNER_CONTROL——画在 12×24
    // 命中区上，官方 UseSystemFocusVisuals + FocusVisualMargin 0 直译；
    // 仅 enabled 容器可聚焦）：相交短路 + 视口 painter 双承载，与绘制
    // 循环同门（t2-r1 I-T2-1 修复——环原经 paint_focus_ring 走
    // ui.painter() 父级 clip，不受上方 painter_at 视口裁剪，裁外聚焦
    // pip 的 accent 环外溢画进视口外邻接内容，PoC 实证 176 非透明
    // 像素；官方 ScrollViewer 裁剪下视口外不出现任何控件绘制，含焦点
    // 视觉）。focus_ring 原语签名固定收 &Ui 无 painter 注入口，环几何
    // 与 focus_ring.rs 逐行镜像——expand(FOCUS_RING_WIDTH) 外扩 + 外角
    // 随外扩放大 + Outside accent 描边；focus_ring 语义演进须同步本镜像
    for (i, resp) in responses.iter().enumerate() {
        let rect = pip_rect(i);
        if !rect.intersects(viewport_rect) {
            continue;
        }
        if ui_enabled && resp.has_focus() {
            let w = FOCUS_RING_WIDTH;
            painter.rect_stroke(
                rect.expand(w),
                CornerRadius::from(CORNER_CONTROL) + w as u8,
                Stroke::new(w, p.accent),
                StrokeKind::Outside,
            );
        }
    }

    // 键盘移焦（10-ui §8——双键双轴 + 双轴恒锁 + 到端停不回绕 + 不换选；
    // segmented keyboard_focus_nav 改型）
    keyboard_focus_nav(ui, &responses, id_base, ui_enabled);

    // pip 点击写回（10-ui T1——pip Click → SelectedPageIndex 赋值；相交
    // 判定短路：裁外 pip 点击不写回；disabled 容器 Sense::hover 无 clicked
    // 通道结构性不响应——T14 纯指示器模式直译）
    for (i, resp) in responses.iter().enumerate() {
        if ui_enabled && resp.clicked() && pip_rect(i).intersects(viewport_rect) {
            *selected = i;
        }
    }

    // 钮点击写回（10-ui §7 转移表 T5/T6 官方直译）：previous 饱和 0、
    // wrap 0→pages−1（wrap 分支要求有限页 >1——无限不适用）；next 有限
    // min(pages−1) 端停、无限 saturating +1 无上界、wrap pages−1→0；
    // 页数 0/1 公式自然 no-op（官方 L528-531 防重模板死钮直译）+ 空态
    // disabled 结构短路（F8）
    if let Some(resp) = prev_button
        && resp.clicked()
    {
        *selected = match pages {
            Some(n) if wrap_mode && n > 1 && *selected == 0 => n - 1,
            _ => (*selected).saturating_sub(1),
        };
    }
    if let Some(resp) = next_button
        && resp.clicked()
    {
        *selected = match pages {
            Some(n) if wrap_mode && n > 1 && *selected == n - 1 => 0,
            Some(n) => (*selected + 1).min(n - 1),
            None => (*selected).saturating_add(1),
        };
    }

    container
}

/// 导航钮单件（注册 + 字形绘制 + 焦点环 + tooltip——水平/竖直两档共用，
/// 10-ui §5 官方 A.3.3 直译 + §6 状态机判定消费）：
/// - 字形映射：水平 prev/next = E96F/E970（ChevronLeft/RightSmall）、
///   竖直 = EDDB/EDDC（官方模板码位）——官方 RotateTransform −90° 换向的
///   码位映射对位（坑注：视觉终点同形，两档跨字形代际微差申报）
/// - 色三槽判定序共用 [`glyph_color`]（rest/active/disabled 与 pip 同族
///   同 token——判定序 disabled → pressed → hovered → rest）
/// - 按压缩放 0.875 瞬切：按住帧字形字号 ×0.875 直绘（钮内容唯一可视面
///   即字形、底色全态透明——字号缩放等价锚钮中心的 ScaleTransform；无
///   插值锚，官方 Discrete 16ms 跳入保持直译）
/// - `shown == false`（Hidden 占位）短路零绘制——官方 Opacity=0 子态直译
/// - tooltip 与 a11y label 同串（"Previous Page"/"Next Page" 官方资源串
///   直译）；placement 分向不复刻恒默认档（坑注在档）；disabled 悬停不弹
///   （tooltip 家族 enabled 分支语义 = 官方默认）
/// - 焦点环：家族化 Outside accent 画在 24×24 命中区上（几何与 pip 环
///   同款镜像 focus_ring.rs；钮不经视口 clip——父级 painter 直绘）
#[allow(clippy::too_many_arguments)]
fn nav_button(
    ui: &Ui,
    rect: Rect,
    id: Id,
    is_prev: bool,
    orientation: PipsPagerOrientation,
    shown: bool,
    enabled: bool,
    p: &Palette,
) -> Response {
    let label = if is_prev {
        "Previous Page"
    } else {
        "Next Page"
    };
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, id, sense);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    if shown {
        let pressed = enabled && resp.is_pointer_button_down_on();
        let hovered = resp.hovered();
        let color = glyph_color(p, !enabled, pressed, hovered);
        let glyph = match (orientation, is_prev) {
            (PipsPagerOrientation::Horizontal, true) => icons::icon::PIPS_CHEVRON_LEFT,
            (PipsPagerOrientation::Horizontal, false) => icons::icon::PIPS_CHEVRON_RIGHT,
            (PipsPagerOrientation::Vertical, true) => icons::icon::PIPS_CHEVRON_UP,
            (PipsPagerOrientation::Vertical, false) => icons::icon::PIPS_CHEVRON_DOWN,
        };
        let font_size = if pressed {
            PIPS_PAGER_NAV_GLYPH_SIZE * PIPS_PAGER_NAV_PRESSED_SCALE
        } else {
            PIPS_PAGER_NAV_GLYPH_SIZE
        };
        let text: WidgetText = icon_text(glyph, font_size).color(color).into();
        let galley = text.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        );
        ui.painter()
            .galley(rect.center() - galley.size() * 0.5, galley, color);
    }
    if enabled && resp.has_focus() {
        let w = FOCUS_RING_WIDTH;
        ui.painter().rect_stroke(
            rect.expand(w),
            CornerRadius::from(CORNER_CONTROL) + w as u8,
            Stroke::new(w, p.accent),
            StrokeKind::Outside,
        );
    }
    tooltip::tooltip(&resp, label);
    resp
}

/// 键盘移焦（10-ui §8 官方 OnKeyDown 直译——segmented
/// `keyboard_focus_nav` 双轴锁改型）：
/// - 双键双轴：←/↑ 同收 previous、→/↓ 同收 next（官方 OnKeyDown 不随
///   排布方向分键——水平 pager 按 ↑ 也走 previous 是官方形态）
/// - 双轴恒锁：聚焦 pip `set_focus_lock_filter` 横竖双轴——egui 内建空间
///   导航不抢先、四方向键全走本件逻辑（filter 次帧生效——focus 后先 run
///   一帧再按键，segmented/tab_view 家族坑注；恒双锁无 Orientation 切换
///   残留面）；方向键不出容器（G5——内建逃逸靶被锁压制）
/// - 到端停不回绕（键盘无 wrap 通道——官方 wrap 只作用钮点击 A.4.4）；
///   无 Home/End（官方 OnKeyDown 仅四方向键——实勘负面直录，egui 内建
///   焦点导航亦无 Home/End 通道，结构性 no-op）
/// - 移焦不换选（官方 SingleSelectionFollowsFocus=False 同型语义——
///   仅 request_focus 不写 `*selected`）；per-pip disabled 不存在
///   （PG-Tab 焦点），移焦目标恒可达
fn keyboard_focus_nav(ui: &Ui, responses: &[Response], id_base: Id, ui_enabled: bool) {
    // 聚焦 pip 双轴恒锁（逐帧维护——has_focus 活读；disabled 容器 pip
    // hover 级无焦点，结构性跳过）
    for (i, resp) in responses.iter().enumerate() {
        if ui_enabled && resp.has_focus() {
            ui.memory_mut(|mem| {
                mem.set_focus_lock_filter(
                    id_base.with(PIP_ID_SALT).with(i),
                    EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                );
            });
        }
    }
    let go_prev =
        ui.input(|input| input.key_pressed(Key::ArrowLeft) || input.key_pressed(Key::ArrowUp));
    let go_next =
        ui.input(|input| input.key_pressed(Key::ArrowRight) || input.key_pressed(Key::ArrowDown));
    if go_prev || go_next {
        // 聚焦项一次性捕获（has_focus 活读坑注——segmented 同款：先定位
        // 再单次移焦）；无聚焦项 no-op（官方 MoveFocus null 直译）
        let focused_idx = responses.iter().position(|resp| resp.has_focus());
        if let Some(i) = focused_idx {
            let dir: isize = if go_next { 1 } else { -1 };
            let target = i as isize + dir;
            // 到端停（官方 Math.Clamp 直译——不回绕）
            if target >= 0 && target < responses.len() as isize {
                let target_id = id_base.with(PIP_ID_SALT).with(target as usize);
                ui.ctx().memory_mut(|mem| mem.request_focus(target_id));
            }
        }
    }
}

/// 无限模式尺寸态沿触发三分支镜像（10-ui §9——官方 UpdatePipsItems 变化
/// 沿直译，r3-I1'' 沿门卫裁定；PG-高水位路径依赖）：私有态两件 temp——
/// 尺寸 `SIZE_SALT`（usize）+ 沿门卫 prev 三参打包 `PREV_PARAMS_SALT`
/// （`(selected, max_visible, pages)`，pages 用 Option 直存不定哨兵——
/// r4-M-AA）。
///
/// 沿门卫：temp 缺失（首帧）∨ 任一参数 ≠ prev 才跑镜像并写 prev，其余
/// 帧跳过（尺寸持存供渲染读取）——与官方三事件沿（pages 变化恒调 /
/// maxVis 变化仅无限调 / selected 变化仅无限调）精确等价；官方初始化沿
/// 实为双调用、镜像首帧只跑一次（渲染不可观察角——10-ui §9 申报）。
///
/// 镜像三分支（尺寸 temp 缺失按 0 起算）：
/// ① `pages == Some(0) ∨ max_visible == 0` → 0（官方 Clear 面镜像——含
///    有限页 0 与可见上限 0 两触发；旧峰遗忘，恢复后从 min 重新生长）；
/// ② `pages == None`（无限）：`min = max(selected+1, max_visible)`——
///    不足补齐（补齐帧不求值追加分支——跳置落点稳定 7 = 官方语义，
///    t2-r1 §3 复核锚）／`selected == size−1` 追加一项／else 持存
///    （永不主动收缩——翻回低位不收缩、可见上限降档不回落）；饱和算术
///    （usize::MAX 端不 panic——坑注⑧）
/// ③ `pages == Some(n)`（有限）→ n（覆写——官方有限分支尾部对齐直译；
///    pages 变化帧重置被本覆写自然吸收）
fn mirror_total_pips(
    ui: &Ui,
    id_base: Id,
    selected: usize,
    max_visible: usize,
    pages: Option<usize>,
) -> usize {
    let params = (selected, max_visible, pages);
    let size_key = id_base.with(SIZE_SALT);
    let prev_key = id_base.with(PREV_PARAMS_SALT);
    let prev_size: Option<usize> = ui.ctx().memory(|mem| mem.data.get_temp(size_key));
    let prev_params: Option<(usize, usize, Option<usize>)> =
        ui.ctx().memory(|mem| mem.data.get_temp(prev_key));
    match prev_params {
        // 沿门卫放行帧：参数无变化——尺寸持存（不重跑镜像、不重写 temp）
        Some(prev) if prev == params => prev_size.unwrap_or(0),
        // 变化沿（含首帧 temp 缺失）：跑镜像三分支并写 prev
        _ => {
            let size = prev_size.unwrap_or(0);
            let next = if pages == Some(0) || max_visible == 0 {
                0
            } else {
                match pages {
                    None => {
                        let min = selected.saturating_add(1).max(max_visible);
                        if size < min {
                            min // min 补齐分支（补齐后本帧不求值追加分支）
                        } else if selected == size.saturating_sub(1) {
                            size.saturating_add(1) // 落末位追加分支
                        } else {
                            size // 持存（永不主动收缩）
                        }
                    }
                    Some(n) => n, // 有限帧覆写
                }
            };
            ui.ctx().memory_mut(|mem| {
                mem.data.insert_temp(size_key, next);
                mem.data.insert_temp(prev_key, params);
            });
            next
        }
    }
}

/// 视口滚动偏移（10-ui §2 公式纯函数探针——`pub(crate)` 模块内单测锁定
/// 与绘制路径消费防盲区，segmented `pill_rect` 方案甲同型）：
/// `offset* = clamp(selected_center − 12×visible/2, 0, 12×(total−visible))`，
/// `selected_center = 12×selected + 6`（选中居中对齐比 0.5 直译——
/// 官方 BringIntoView）；total ≤ visible（无溢出）→ offset 恒 0。
///
/// 实现带上界 `.max(0.0)` 防御：total < visible 时 `12×(total−visible)`
/// 为负、`f32::clamp` 要求 min ≤ max 否则 panic（r3-M-Q）。
pub(crate) fn viewport_offset(selected: usize, total: usize, visible: usize) -> f32 {
    let selected_center = PIPS_PAGER_PIP_HIT_SIZE * selected as f32 + PIPS_PAGER_PIP_HIT_SIZE * 0.5;
    let half_viewport = PIPS_PAGER_PIP_HIT_SIZE * visible as f32 * 0.5;
    let max_offset = (PIPS_PAGER_PIP_HIT_SIZE * (total as f32 - visible as f32)).max(0.0);
    (selected_center - half_viewport).clamp(0.0, max_offset)
}

/// pip 圆点径分派（10-ui §4 浓缩式纯函数探针——官方 A.3.2 矩阵逐格）：
/// `径 = pressed ? 4 : ((hovered ∨ selected) ? 6 : 4)`——pressed 缩回盖
/// hover（官方 Pressed 盖 hover），选中 rest 同放大；disabled 在色档层
/// 不在径层（透传不变——探针无 disabled 维度）。
///
/// `pub(crate)` 探针（同 [`viewport_offset`] 口径）。
pub(crate) fn pip_diameter(selected: bool, hovered: bool, pressed: bool) -> f32 {
    if pressed {
        PIPS_PAGER_PIP_DIAMETER
    } else if selected || hovered {
        PIPS_PAGER_PIP_DIAMETER_SELECTED
    } else {
        PIPS_PAGER_PIP_DIAMETER
    }
}

/// pip 与导航钮共用色档分派（10-ui §3 判定式纯函数探针——官方同 token
/// 同前景四阶直译、判定序 disabled → pressed → hovered → rest 家族总则；
/// pressed ∨ hovered 同落 active 档——官方两键同指 TextFillColorSecondary）：
/// rest → `pips_pager_fg` / pressed·hovered → `pips_pager_fg_active` /
/// disabled → `pips_pager_fg_disabled`。
///
/// `pub(crate)` 探针（PG-钮色断言——pip 圆点与导航钮共用，三分支模块内
/// 单测锁定；钮不设像素采样点——零绘制透明底 + 替换形笔画位置不可预知，
/// 钮集成像素面归快照回归 + 读图）。
pub(crate) fn glyph_color(p: &Palette, disabled: bool, pressed: bool, hovered: bool) -> Color32 {
    if disabled {
        p.pips_pager_fg_disabled
    } else if pressed || hovered {
        p.pips_pager_fg_active
    } else {
        p.pips_pager_fg
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DARK;
    use crate::spec::CORNER_CONTROL;
    use egui::Color32;

    /// B4 现役在役锚：`CORNER_CONTROL` 4（pub(crate)——集成面无裸断言，
    /// 模块内 `#[cfg(test)]` 在役锚 assert 直锁——50-plan §3 B4 注
    /// r4-M-S/M-X；消费位 = 命中区圆角与焦点环角，焦点环经视口
    /// painter 直绘镜像 focus_ring.rs——t2-r2 M-T2-4 口径订正）
    #[test]
    fn b4_corner_control_anchor() {
        assert_eq!(CORNER_CONTROL, 4);
    }

    /// I6 色档分派探针三分支（50-plan §3 值前置块逐字——rest →
    /// `pips_pager_fg` / pressed·hovered → `_active` / disabled →
    /// `_disabled`；dark 具值锁定，light 具值归 T7 light harness 复跑；
    /// 判定序 disabled → pressed → hovered → rest——disabled 盖全序、
    /// pressed ∨ hovered 同槽）
    #[test]
    fn i6_glyph_color_dispatch() {
        let p = &DARK;
        // rest → pips_pager_fg #98999A
        assert_eq!(glyph_color(p, false, false, false), p.pips_pager_fg);
        assert_eq!(
            glyph_color(p, false, false, false),
            Color32::from_rgb(0x98, 0x99, 0x9A),
            "rest 档 dark #98999A"
        );
        // hovered → _active #CBCCCC
        assert_eq!(glyph_color(p, false, false, true), p.pips_pager_fg_active);
        assert_eq!(
            glyph_color(p, false, false, true),
            Color32::from_rgb(0xCB, 0xCC, 0xCC),
            "hover 档 dark #CBCCCC"
        );
        // pressed → _active 同槽（官方两键同指 TextFillColorSecondary）
        assert_eq!(glyph_color(p, false, true, false), p.pips_pager_fg_active);
        // pressed ∨ hovered 同落 active（复合档不另立第四值）
        assert_eq!(glyph_color(p, false, true, true), p.pips_pager_fg_active);
        // disabled 盖全序 → _disabled #545658
        assert_eq!(glyph_color(p, true, false, false), p.pips_pager_fg_disabled);
        assert_eq!(glyph_color(p, true, true, true), p.pips_pager_fg_disabled);
        assert_eq!(
            glyph_color(p, true, false, false),
            Color32::from_rgb(0x54, 0x56, 0x58),
            "disabled 档 dark #545658"
        );
    }

    /// J1 偏移探针四锚（50-plan §3 值前置块逐字——viewport_offset(total=9,
    /// visible=5) 纯函数具值载体验算：offset* = clamp(center − 30, 0, 48)）
    /// 与 M1 防御锚（t1-r1 移交——total < visible 时 12×(total−visible)
    /// 为负，`.max(0.0)` 防御分支具值锚（r3-M-Q：无防御时 clamp(min>max)
    /// panic）；40 §一 J2「探针恒 0」的探针半边随之有主）。
    #[test]
    fn j1_viewport_offset_anchors() {
        // selected=0 → 0.0（center 6 − 30 = −24 钳 0）
        assert_eq!(viewport_offset(0, 9, 5), 0.0);
        // selected=2 → 0.0（center 30 − 30 = 0 恰界首）
        assert_eq!(viewport_offset(2, 9, 5), 0.0);
        // selected=4 → 24.0（center 54 − 30 = 24，∈[0,48] 界内）
        assert_eq!(viewport_offset(4, 9, 5), 24.0);
        // selected=8 → 48.0（center 102 − 30 = 72 钳 max 12×(9−5)=48）
        assert_eq!(viewport_offset(8, 9, 5), 48.0);
        // M1 防御锚：total(3) < visible(5) → max_offset = −24 → 钳 0
        // （无 .max(0.0) 时 clamp(0, −24) panic——防御分支具值锚）
        assert_eq!(viewport_offset(2, 3, 5), 0.0);
    }

    /// J7 径分派探针八格（50-plan §3 值前置块逐字——官方矩阵逐格，
    /// r2-I2' 八格无冲突版）：(false,false,false)→4 / (true,*,false)→6 /
    /// (false,true,false)→6 / (*,*,true)→4（pressed 缩回盖 hover——含
    /// (F,T,T)=4 与选中∧按下 (T,T,T)=4）；disabled 透传不变（disabled
    /// 在色档层不在径层——探针无 disabled 维度）。
    #[test]
    fn j7_pip_diameter_grid() {
        // (false,false,false) → 4（常态 rest）
        assert_eq!(pip_diameter(false, false, false), 4.0);
        // (true,*,false) → 6（选中 rest/hover 放大——含 (T,T,F)=6）
        assert_eq!(pip_diameter(true, false, false), 6.0);
        assert_eq!(pip_diameter(true, true, false), 6.0);
        // (false,true,false) → 6（未选中 hover 放大）
        assert_eq!(pip_diameter(false, true, false), 6.0);
        // (*,*,true) → 4（pressed 缩回盖 hover——(F,F,T)/(F,T,T)/(T,F,T)/
        // (T,T,T) 四格全缩回）
        assert_eq!(pip_diameter(false, false, true), 4.0);
        assert_eq!(pip_diameter(false, true, true), 4.0);
        assert_eq!(pip_diameter(true, false, true), 4.0);
        assert_eq!(pip_diameter(true, true, true), 4.0);
    }
}
