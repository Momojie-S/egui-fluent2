//! Fluent 分段控件（Windows Community Toolkit Segmented 直译；规格：迭代
//! change 10-ui.md 权威表，正典回写归 docs/dev/components/segmented.md
//! 文档阶段）。
//!
//! 2-5 个互斥选项的全可见单选钮组——纯视图切换选择器：Default 档容器
//! （底块 + 1px 描边 + 圆角 4）内横排项，项宽恒等宽（默认 = 最宽项内容
//! 宽统一 / `.equal_width(true)` 可用宽均分——官方 EqualPanel 直译）；
//! 选中指示三层 = 项底块（83ms 淡变）+ 1px 描边 + 底部 accent pill
//! （rest 4×3 藏 → 选中 167ms 展开 16×3）。`selected: Option<usize>`
//! 调用方持（官方 SelectedIndex=-1 初始直译）：`None` = 无选中（全项
//! rest，合法态）、点击项写 `Some(i)`（点已选写同值不取消——官方
//! ListViewBase Single 语义）。两样式档（Default / Button）与滑动指示
//! opt-in（`.slide_indicator(true)`——qfw 直译非官方形态）全量在档。
//!
//! 坑注（四轮设计 review + 实现期的机制结论，随实现留档）：
//!
//! - **dark 档 hover 底与 selected 底同值 `#27292C`**（官方 ControlFill
//!   Default 与 SubtleSecondary dark 底值同为 `#0FFFFFFF` 白 α15）——dark
//!   区分 hover/selected 靠 elevation 描边 + accent pill，不靠底块色；
//!   验收/读图勿以底块深浅作 dark 判据
//! - **light 档 pressed 比 hover 浅**（`#F3F3F3` > `#F0F0F0`——官方
//!   SubtleTertiary α6 < Secondary α9，叠算方向即浅），非误值
//! - **selected+hover/pressed 无底块变化**（官方 PointerOverSelected /
//!   PressedSelected storyboard 只换 pill Fill/ScaleX 与前景，不设
//!   hover 块底——vendor 直证）：唯一变化走 pill 色与宽，勿判「hover
//!   缺底块」
//! - **官方无跨项滑动动画**（pill/底块全逐项伸缩淡变，research B.4）；
//!   qfw「滑动指示器」系 qfw 自有实现——本库以 `.slide_indicator(true)`
//!   opt-in 承载（非官方形态——Default 档换选 = 底块（圆角 5 + 1px pen
//!   描边）与 pill 跨项平移 187ms；仅 Default 档生效、Button 档忽略），
//!   默认形态勿按滑动报 bug
//! - **底块淡变以 alpha 淡入近似**（实现级申报）：官方 BrushTransition
//!   83ms 交叉淡变——旧底多为透明（rest），mix_colors 不支持透明系，
//!   收敛为 `with_alpha(selected_bg, t)` 淡入（83ms 线性——Brush 过渡
//!   无 KeySpline；与 pill 展开共用同一迁移锚、各归各档时长——83ms/
//!   167ms 双档锁定见 [`FADE_SECS`]/[`PILL_SECS`]，s2-r1 I-2 归位）。
//!   pill opacity 0→1 按动效表①字面档随宽度同过 KeySpline(0,0,0,1)
//!   （167ms）
//! - **首帧边沿触发**：pill 伸缩/底块淡变仅「上帧未选→本帧选中」的帧间
//!   迁移起动画（容器级 prev temp 判首帧——temp 缺失 = 直落终态，无首帧
//!   闪烁）；取消选中瞬隐（官方无反向 storyboard）
//! - **pill 圆角收敛 1.5**：官方 RadiusX 0.5/RadiusY 1 椭圆角 egui
//!   CornerRadius 全角统一不可表达——qfw 对照值收敛（16×3 全圆端），
//!   半像素级差申报
//! - **`SEGMENTED_DISABLED_OPACITY` 0.55 不参与绘制**（官方
//!   DisabledOpacity 直译存档断言值——与现役 `DISABLED_ALPHA` 0.5 不同
//!   源不同值不得混用）：实际弱化由框架 disabled_alpha 0.5 单重承载
//!   （disabled Ui 手绘色已被框架单重弱化，手绘再叠 = 双重弱化返祖——
//!   indicator 两层口径教训）；0.55 vs 0.5 差 0.05 申报
//! - **项高无官方定值**（内容边距驱动）：内置字体行高 16 下纯文字项高
//!   = 5+16+6 = 27.0、带图标项 16+7+7 = 30.0 为预期形态，勿按 bug 修
//!   （combo 直译 padding 坑注同款）；全项统一取 max 自然高（官方
//!   EqualPanel 统一单元格直译精神）
//! - **选中描边单色收敛**：官方 ControlElevationBorderBrush 3px 渐变
//!   （dark 不翻转/light 翻转）不可表达——`border_default` 单色省略
//!   （button 家族渐变省略先例）
//! - **键盘差异申报**：←/→ 移焦不改选中（官方
//!   SingleSelectionFollowsFocus=False 直译）、无聚焦项 no-op（官方
//!   MoveFocus null 直译）、不回绕（官方 Math.Clamp 到端停——与
//!   navigation_view 回绕相反，各随正源勿互推）、跳过 disabled = egui 化
//!   裁定申报（官方只试相邻 index 的 Focus、失败即 false 不跳越——本库
//!   沿 egui 焦点链跳过，避「相邻 disabled 永久卡死」陷阱）；Tab 逐项
//!   停靠（egui 焦点链白得）vs 官方容器 TabNavigation=Once 只停一次——
//!   偏离申报；焦点锁 `set_focus_lock_filter(horizontal_arrows)` 逐帧
//!   （tab_view 镜像；filter 次帧生效——focus 后先 run 一帧）
//! - **官方初始 = 无选中**（`SelectedIndex=-1`，Seg.cs L14 直证）；越界
//!   `Some` 每帧 clamp len-1（egui 化裁定申报——官方越界行为未深挖，
//!   clamp 保「Some⇒有效」不变量，TabView 家族先例，非官方直译）
//! - **hover/pressed 块色切换瞬时**（官方 PART_Hover BackgroundTransition
//!   83ms 不复刻——申报；hover/pressed 快照单 run 直拍的确定性前提）
//! - **按下缩放释放瞬回**（167ms 0.96 收缩、无反向动画——combo 取舍
//!   同款）；选中按下 pill 16→8 收缩同通道 + accent pressed 档色插值
//! - **官方 2-5 项不支持溢出**（无滚动无省略）——egui 自然布局照录
//! - **a11y selected 落 Toggled 非 Selected**（egui 0.37 框架 gap——
//!   tab_view 同口径；kittest 断言走 `accesskit_node().toggled()` 通道）
//! - **焦点环贴 rect**（家族口径）vs 官方 FocusVisualMargin=-3 外扩
//!   3px——不复刻申报
//! - IconOnly/IconTop 视觉态不做（builder 必带文本）；竖排与 Pivot 样式
//!   档（`SegmentedStyle` 加成员回补）缓做非死档
//! - **正源层级**：Toolkit Segmented（微软发布）非 WinUI 3 核心——实机
//!   对照入口 = Windows Community Toolkit Gallery 应用

use egui::{
    Color32, CornerRadius, Id, Key, Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle,
    TextWrapMode, Ui, WidgetInfo, WidgetText, lerp, pos2, vec2,
};

use super::indicator::with_alpha;
use super::progress::{corner_radius, key_spline};
use crate::icons;
use crate::palette::{Palette, mix_colors, palette};
use crate::spec::{ANIM_FADE_SECS, CORNER_CONTROL, ITEM_SPACING_X};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律；
//      官方资源名 → 具名常量直译，十九枚全 pub——§0.3 command_bar 教训
//      全数覆盖口径）----

/// 项间间隙 1px（官方 `SegmentedItemSpacing`）
pub const SEGMENTED_ITEM_SPACING: f32 = 1.0;
/// Button 档项间间隙 2px（官方 `ButtonItemSpacing`）
pub const SEGMENTED_BUTTON_ITEM_SPACING: f32 = 2.0;
/// 内容 padding 11px（官方 ContentHolder Margin 11 与 ButtonItemPadding 11
/// 同值一共——Default 档消费水平分量、Button 档消费四边分量）
pub const SEGMENTED_ITEM_PADDING: f32 = 11.0;
/// 文字档边距（官方 PART_ContentPresenter Margin "0,5,0,6" 直译——上 5
/// 下 6 非对称）
pub const SEGMENTED_ITEM_CONTENT_MARGIN: egui::Margin = egui::Margin {
    left: 0,
    right: 0,
    top: 5,
    bottom: 6,
};
/// 图标档边距（官方 PART_IconBox Margin "0,7,0,7" 直译——上下对称 7）
pub const SEGMENTED_ITEM_ICON_MARGIN: egui::Margin = egui::Margin::symmetric(0, 7);
/// 图标字形尺寸 16px（官方 Viewbox Width 16 直译）
pub const SEGMENTED_ITEM_ICON_SIZE: f32 = 16.0;
/// hover 块贴容器边侧 margin 3px（官方 LeftItemHoverMargin /
/// RightItemHoverMargin 外缘分量直译）
pub const SEGMENTED_HOVER_MARGIN_EDGE: f32 = 3.0;
/// hover 块项间侧 margin 1px（官方三档 margin 内缘分量直译）
pub const SEGMENTED_HOVER_MARGIN_INNER: f32 = 1.0;
/// hover 块纵向 margin 3px（官方三档 margin 上下分量直译；三档复合值
/// 3,3,1,3 / 1,3,1,3 / 1,3,3,3 由三常量组装——[`hover_margin`] 探针）
pub const SEGMENTED_HOVER_MARGIN_V: f32 = 3.0;
/// pill rest 宽 4px（官方 PART_Pill Width）
pub const SEGMENTED_PILL_WIDTH_REST: f32 = 4.0;
/// pill 选中展开宽 16px（官方 ScaleX 4 终态）
pub const SEGMENTED_PILL_WIDTH_SELECTED: f32 = 16.0;
/// pill 选中按下收缩宽 8px（官方 ScaleX 2——PressedSelected）
pub const SEGMENTED_PILL_WIDTH_PRESSED: f32 = 8.0;
/// pill 高 3px（官方 Height）
pub const SEGMENTED_PILL_HEIGHT: f32 = 3.0;
/// pill 圆角 1.5（官方 RadiusX 0.5/RadiusY 1 椭圆角不可表达——qfw 对照值
/// 收敛，坑注）
pub const SEGMENTED_PILL_CORNER: f32 = 1.5;
/// 未选中项按下缩放比 0.96（官方 Pressed 态 CompositeTransform ScaleX/Y）
pub const SEGMENTED_PRESSED_SCALE: f32 = 0.96;
/// pill 伸缩动画时长 167ms（官方 `SegmentedItemScaleAnimationDuration`）
pub const SEGMENTED_PILL_SCALE_ANIM_SECS: f32 = 0.167;
/// disabled 弱化系数 0.55（官方 `SegmentedItemDisabledOpacity` 直译——
/// **存档断言值，不参与绘制**：实际弱化由框架 disabled_alpha 0.5 单重
/// 承载，坑注）
pub const SEGMENTED_DISABLED_OPACITY: f32 = 0.55;
/// slide 档平移时长 187ms（qfw FAST——opt-in 档，T3 点亮）
pub const SEGMENTED_SLIDE_ANIM_SECS: f32 = 0.187;
/// slide 档底块圆角 5px（qfw 底块圆角——opt-in 档，T3 点亮）
pub const SEGMENTED_SLIDE_BLOCK_CORNER: f32 = 5.0;

/// 节点 id salt（由 `next_auto_id` 派生——裸 next_auto_id 撞号会吞 a11y
/// 节点，info_bar 先例）：项与全部动画锚由同一基值加盐派生
const ITEM_ID_SALT: &str = "fluent2_segmented_item";
/// 容器上一帧选中态 temp salt（首帧判定——temp 缺失 = 直落终态）
const PREV_SEL_SALT: &str = "fluent2_segmented_prev_sel";
/// 选中迁移动画锚 temp salt（pill 展开与底块淡变共用——同帧多槽插值
/// 共用锚，两档时长 83ms/167ms 各自归一，见 [`FADE_SECS`]/[`PILL_SECS`]）
const SEL_ANIM_SALT: &str = "fluent2_segmented_sel_anim";
/// 选中按下 pill 收缩锚 temp salt（combo `PILL_PRESS_ID_SALT` 先例同型）
const PILL_PRESS_SALT: &str = "fluent2_segmented_pill_press";
/// 未选中按下块缩放锚 temp salt
const BLOCK_PRESS_SALT: &str = "fluent2_segmented_block_press";
/// slide 滑动锚 temp salt（per-container Memory 三元组 (from_x, to_x,
/// start_time)——qfw POINT_TO_POINT 直译；不按项加盐——滑动是容器级
/// 单指示器）
const SLIDE_ANIM_SALT: &str = "fluent2_segmented_slide_anim";

/// pill 伸缩/按下收缩缓动（官方 KeySpline(0,0,0,1)——combo
/// `KEY_SPLINE_PILL` 同源；只借 progress 曲线，其循环动画形态不适用边沿
/// 触发）
const KEY_SPLINE_PILL: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 1.0);
/// slide 档平移缓动（qfw POINT_TO_POINT Bezier(0.55,0.55,0,1)——opt-in
/// 档私有常量，20-api「私有常量不入公开面」口径）
const SLIDE_KEY_SPLINE: (f32, f32, f32, f32) = (0.55, 0.55, 0.0, 1.0);

/// 底块淡变时长 83ms（10-ui 动效表②「底块交叉淡变 83ms」——现役共享
/// 常量 `ANIM_FADE_SECS` 复用接线；Brush 过渡无 KeySpline，线性推进）。
/// s2-r1 I-2 时长锁定点：[`sel_anim_t`] 的淡变调用只准引用本常量——改喂
/// 其他时长即触发本常量 dead_code 告警 + 单测 `animation_durations_
/// match_spec` 双红
const FADE_SECS: f32 = ANIM_FADE_SECS;
/// pill 伸缩/opacity 时长 167ms（10-ui 动效表①——
/// [`SEGMENTED_PILL_SCALE_ANIM_SECS`] 同源别名，与 [`FADE_SECS`] 成对
/// 锁定，防两档时长换位/再漂）
const PILL_SECS: f32 = SEGMENTED_PILL_SCALE_ANIM_SECS;

/// 分段项参数集（官方 SegmentedItem 直译——自有属性面唯二：Content
/// （ContentProperty 标注）+ Icon；IsEnabled 继承面直译 pub 字段）。
///
/// pub 字段直接构造 + [`SegmentedItem::new`] 构造器链（NavigationItem/
/// TabItem 家族口径）。
#[derive(Clone)]
pub struct SegmentedItem {
    /// 项文本（官方 Content 直译；必带——IconOnly 视觉态不做，非目标
    /// 申报）
    pub text: WidgetText,
    /// 左侧图标码位（官方 Icon 直译；`None` 时不占图标列——
    /// `icons::icon::*` 码位，调用方自选）
    pub icon: Option<char>,
    /// 是否可用（官方 IsEnabled 直译；false 时点击不响应、焦点跳过、
    /// 整项 disabled 弱化）
    pub enabled: bool,
}

impl SegmentedItem {
    /// 构造文本项：无图标、enabled（官方默认值直译）
    pub fn new(text: impl Into<WidgetText>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            enabled: true,
        }
    }

    /// 设置左侧图标码位（官方 Icon=IconElement 对位）
    pub fn icon(mut self, icon: char) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 设置是否可用（false = disabled 项）
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// 样式档（官方 DefaultSegmentedStyle / ButtonSegmentedStyle 直译；
/// PivotSegmentedStyle 缓做——回补口 = 本枚举加 `Pivot` 成员，正源
/// vendor Item.xaml §700-933 存档在案，非死档；枚举扩员对 exhaustive
/// match 是 v0.x 破坏性变更，届时随 README 申报）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SegmentedStyle {
    /// 默认档：容器底块+描边，选中 = 底块+描边+accent pill 三层；项宽
    /// 恒等宽（默认 max 内容宽均分 / `.equal_width(true)` 可用宽均分——
    /// 官方 EqualPanel 直译）
    Default,
    /// 按钮组档：filled accent 底块即选中指示，无 pill 无描边
    /// （filled_button 家族同构）；项恒各自然宽（官方 StackPanel 直译），
    /// uniform Padding 11 四边（项高 ≈38）
    Button,
}

/// Fluent 分段控件容器 builder（样式档/等宽/滑动三形态钮——teaching_tip /
/// number_box builder 先例；薄函数 [`segmented`] 为 Default 档便捷入口）。
///
/// `selected: Option<usize>` 调用方持（官方 SelectedIndex DP 直译——
/// **官方初始 = 无选中**）：`None` = 无选中（全项 rest，合法态）；点击项
/// 写回 `Some(i)`，点已选写同值不取消（官方 ListViewBase Single 语义）；
/// `Some` 越界每帧 clamp 到 len-1（egui 化裁定申报）；空项集不渲染不动。
/// 返回容器 Response（Sense::hover——项级点击经 `*selected` 写回承载，
/// 不另发回调；tooltip 挂载等容器级用途可用）。
pub struct Segmented {
    items: Vec<SegmentedItem>,
    style: SegmentedStyle,
    equal_width: bool,
    slide_indicator: bool,
}

impl Segmented {
    /// 项集构造（builder 收集一次，逐帧复用——无 combo `alternatives`
    /// 耗尽坑）。
    pub fn new(items: impl IntoIterator<Item = SegmentedItem>) -> Self {
        Self {
            items: items.into_iter().collect(),
            style: SegmentedStyle::Default,
            equal_width: false,
            slide_indicator: false,
        }
    }

    /// 样式档（默认 [`SegmentedStyle::Default`]）。
    pub fn style(mut self, style: SegmentedStyle) -> Self {
        self.style = style;
        self
    }

    /// Default 档项宽模式（**恒等宽两模式——官方 EqualPanel 直译**）：
    /// 默认 false = 项宽统一为最宽项内容宽（容器宽 = max×n + 间隙和——
    /// 不等长标签下官方即等宽块列）；true = 占满可用宽均分（Stretch
    /// 直译；可用宽不足照分压缩、单行省略——核实项 4 定案）。**Button
    /// 档恒各自然宽**（官方 StackPanel 直译）——本参数在 Button 档不生效
    /// （doc 申报）。
    pub fn equal_width(mut self, equal_width: bool) -> Self {
        self.equal_width = equal_width;
        self
    }

    /// 滑动指示 opt-in（**非官方形态**——qfw 直译：Default 档换选时选中
    /// 底块（圆角 [`SEGMENTED_SLIDE_BLOCK_CORNER`] 5 + 1px pen 描边）与
    /// accent pill 跨项平移 [`SEGMENTED_SLIDE_ANIM_SECS`] 187ms；默认
    /// false = 官方逐项伸缩形态，不进默认行为路径——AGENTS.md §2 方法论；
    /// Button 档不生效（无 pill 无滑动对象——doc 申报）；首次选中直落
    /// （无旧位可滑）；换选中途再点 = 从当前插值位续滑。
    pub fn slide_indicator(mut self, slide_indicator: bool) -> Self {
        self.slide_indicator = slide_indicator;
        self
    }

    /// 渲染（细则见 [`Segmented`] 模块/类型 doc）。
    pub fn show(self, ui: &mut Ui, selected: &mut Option<usize>) -> Response {
        let n = self.items.len();
        // 空项集：不渲染不动 *selected（SG-10）——零尺寸占位仅取回 Response
        if n == 0 {
            let (_, response) = ui.allocate_exact_size(vec2(0.0, 0.0), Sense::hover());
            return response;
        }
        // Some 越界每帧 clamp len-1（保「Some⇒有效」不变量——tab_view 形的
        // Option 包装）；None 透传不动
        if let Some(s) = *selected {
            *selected = Some(s.min(n - 1));
        }
        match self.style {
            SegmentedStyle::Default => self.show_default(ui, selected),
            SegmentedStyle::Button => self.show_button(ui, selected),
        }
    }

    /// Default 档本体：容器手绘（底块+描边+圆角 4）+ 项横排恒等宽 +
    /// 选中指示三层 + hover 块三档 margin + 键盘（tab_view 手绘容器
    /// 模式：allocate 容器 → 预算项 rect → interact 注册 → 键盘 → 绘制
    /// → 交互处理）。
    fn show_default(self, ui: &mut Ui, selected: &mut Option<usize>) -> Response {
        let ui_enabled = ui.is_enabled();
        let p = palette(ui.ctx().theme());
        let n = self.items.len();
        let id_base = ui.next_auto_id();
        let item_id = |i: usize| id_base.with(ITEM_ID_SALT).with(i);

        // ---- 逐项布局预算（两遍之一：into_galley 取内容宽——combo 撑宽
        //      预算先例；Default 恒等宽 = 全项同按 max 宽排布 I1）----
        let mut galleys = Vec::with_capacity(n);
        let mut icon_galleys = Vec::with_capacity(n);
        let mut content_widths = Vec::with_capacity(n);
        let mut max_item_width = 0.0_f32;
        let mut item_height = 0.0_f32;
        for item in &self.items {
            let icon_galley = item.icon.map(|code| {
                let glyph: WidgetText = icons::icon_text(code, SEGMENTED_ITEM_ICON_SIZE).into();
                glyph.into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextStyle::Body,
                )
            });
            let galley = item.text.clone().into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            // 内容宽 = 图标 cell 16 + 间距 8 + 文字（无图标则文字独占——
            // 图标字形 cell 官方 Viewbox 定宽 16）
            let content_w = if icon_galley.is_some() {
                SEGMENTED_ITEM_ICON_SIZE + ITEM_SPACING_X + galley.size().x
            } else {
                galley.size().x
            };
            // 项自然宽 = 水平 padding 22 + 内容宽；项自然高 = max(图标档
            // 16+7+7, 文字档 行高+5+6)；全项统一取 max（EqualPanel 统一
            // 单元格——坑注「项高无官方定值」）
            let w = SEGMENTED_ITEM_PADDING * 2.0 + content_w;
            let h_icon = if icon_galley.is_some() {
                SEGMENTED_ITEM_ICON_SIZE + SEGMENTED_ITEM_ICON_MARGIN.top as f32 * 2.0
            } else {
                0.0
            };
            let h_text = galley.size().y
                + SEGMENTED_ITEM_CONTENT_MARGIN.top as f32
                + SEGMENTED_ITEM_CONTENT_MARGIN.bottom as f32;
            max_item_width = max_item_width.max(w);
            item_height = item_height.max(h_icon.max(h_text));
            content_widths.push(content_w);
            galleys.push(galley);
            icon_galleys.push(icon_galley);
        }

        // ---- 项宽两模式（Default 档恒等宽——I1）：默认 = 全项同按最宽
        //      项宽排布（官方 EqualPanel 非 Stretch 直译）；`.equal_width(
        //      true)` = 占满可用宽均分（Stretch 直译——核实项 4 定案：可用
        //      宽不足照分压缩无溢出，galley 改单行省略 Truncate、居中基于
        //      截断后实际宽；项高不受压缩影响——Truncate 单行行高不变）----
        let gap = SEGMENTED_ITEM_SPACING;
        let item_w;
        let container_w;
        if self.equal_width {
            item_w = ((ui.available_width() - gap * (n as f32 - 1.0)) / n as f32).max(0.0);
            container_w = ui.available_width();
            for (k, item) in self.items.iter().enumerate() {
                let icon_area = if icon_galleys[k].is_some() {
                    SEGMENTED_ITEM_ICON_SIZE + ITEM_SPACING_X
                } else {
                    0.0
                };
                let budget = (item_w - SEGMENTED_ITEM_PADDING * 2.0 - icon_area).max(0.0);
                galleys[k] = item.text.clone().into_galley(
                    ui,
                    Some(TextWrapMode::Truncate),
                    budget,
                    TextStyle::Body,
                );
                content_widths[k] = icon_area + galleys[k].size().x;
            }
        } else {
            item_w = max_item_width;
            container_w = max_item_width * n as f32 + gap * (n as f32 - 1.0);
        }

        // ---- 容器（底块 + 1px 描边 + 圆角 4；Sense::hover 不抢项命中
        //      ——tab_view strip 先例）----
        let (container_rect, container) =
            ui.allocate_exact_size(vec2(container_w, item_height), Sense::hover());
        container.widget_info(|| WidgetInfo::labeled(Role::List, ui_enabled, String::new()));

        let mut item_rects = Vec::with_capacity(n);
        let mut x = container_rect.left();
        for _ in 0..n {
            item_rects.push(Rect::from_min_size(
                pos2(x, container_rect.top()),
                vec2(item_w, item_height),
            ));
            x += item_w + gap;
        }

        // ---- 交互注册（disabled 项 hover 级：点击不响应、焦点跳过——
        //      nav_view 先例；Sense::click 自带 FOCUSABLE + Space/Enter
        //      合成点击白得；两档共用——见 [`register_items`]）----
        let responses =
            register_items(ui, &self.items, &item_rects, item_id, ui_enabled, *selected);

        // ---- 键盘 ←/→ 焦点移动（移焦不改选中直译；无聚焦项 no-op——
        //      M4；不回绕到端停；跳过 disabled——r2-R2-3 申报；两档共用
        //      ——见 [`keyboard_focus_nav`]）----
        keyboard_focus_nav(ui, &self.items, &responses, item_id, ui_enabled);

        // ---- 选中迁移锚（边沿触发：上帧未选→本帧选中起动画；两档共用
        //      ——见 [`advance_selection_anchor`]）----
        let prev_sel = advance_selection_anchor(ui, id_base, n, *selected);

        // ---- slide 滑动锚（opt-in 非官方形态——qfw POINT_TO_POINT 直译
        //      ，SG-7；per-container Memory 三元组 (from_x, to_x, start_time)
        //      ）：换选 = 底块+pill 从旧项中心平移到新项中心；首次选中直落
        //      （prev 无选中——无旧位可滑）；换选中途再点 = 从当前插值位
        //      续滑（核实项 3 定案——读现锚插值位作 from_x，不丢帧间位）；
        //      Button 档不生效（M5——show_button early-ignore）。陈旧 old
        //      防越界（I-s4-1——动态项集收缩时上帧 prev 可 ≥ 本帧 n）：
        //      get 回退，旧项已不存在即不设锚走无锚直落通道（与首滑直落
        //      同语义——旧项中心无据，不编造滑行起点）
        let slide_id = id_base.with(SLIDE_ANIM_SALT);
        // 清锚通道（N-s4-1 + s4-r2 残余子场景一行打磨）：切档（非 slide）
        // 或写回 None 时滑动锚无人消费应清——动画中途写 None 锚留存 → 再
        // 选读陈旧锚（t≥1 钳位）起步错位一帧自愈；同项点选（old==cur）
        // 不清——进行中动画不打断。无锚 remove 为 no-op
        if !self.slide_indicator || selected.is_none() {
            ui.ctx()
                .memory_mut(|mem| mem.data.remove::<(f32, f32, f64)>(slide_id));
        } else if let (Some(prev), Some(cur)) = (prev_sel, *selected)
            && let Some(old) = prev
            && old != cur
            && let Some(old_rect) = item_rects.get(old)
        {
            let now = ui.ctx().input(|input| input.time);
            let from_x = ui
                .ctx()
                .memory(|mem| mem.data.get_temp::<(f32, f32, f64)>(slide_id))
                .map(|(from, to, start)| {
                    let t = ((now - start) / SEGMENTED_SLIDE_ANIM_SECS as f64).clamp(0.0, 1.0);
                    lerp(from..=to, key_spline(t as f32, SLIDE_KEY_SPLINE))
                })
                .unwrap_or(old_rect.center().x);
            ui.ctx().memory_mut(|mem| {
                mem.data
                    .insert_temp(slide_id, (from_x, item_rects[cur].center().x, now))
            });
        }

        // ---- 绘制（插入序：容器底/描边 → 选中底块+描边+pill / 未选中
        //      hover 块 → 前景 → 焦点环）----
        if ui.is_rect_visible(container_rect) {
            let painter = ui.painter();
            let container_corner = CornerRadius::same(CORNER_CONTROL);
            painter.rect_filled(container_rect, container_corner, p.segmented_bg);
            painter.rect_stroke(
                container_rect,
                container_corner,
                Stroke::new(1.0, p.border_default),
                StrokeKind::Inside,
            );

            for (i, item) in self.items.iter().enumerate() {
                let rect = item_rects[i];
                let resp = &responses[i];
                let enabled = ui_enabled && item.enabled;
                let is_selected = *selected == Some(i);
                let pressed = enabled && resp.is_pointer_button_down_on();
                let hovered = enabled && resp.hovered();

                if is_selected {
                    let anim_id = id_base.with(SEL_ANIM_SALT).with(i);
                    let corner = CornerRadius::same(CORNER_CONTROL);
                    if self.slide_indicator {
                        // ---- slide 档（opt-in 非官方形态——qfw 直译，
                        //      SG-7）：底块（圆角
                        //      SEGMENTED_SLIDE_BLOCK_CORNER 5 + 1px pen
                        //      描边 border_default——qfw pen 双值 白 a14/
                        //      黑 a19 收敛现役槽申报，r2-R2-2）与 accent
                        //      pill 从旧项中心平移到新项中心（187ms
                        //      SLIDE_KEY_SPLINE——per-container 三元组锚
                        //      ，锚维护见上方滑动锚段）。settled = 底块框
                        //      选中项、pill 与底块同位；平移通道取代伸缩
                        //      淡变（无 83ms alpha 淡入、pill 恒 16 显形
                        //      ——展开通道不消费）；hover/pressed 块维持
                        //      官方档（未选中项——qfw dark hover a9 偏离
                        //      不取）；selected+hover/pressed 复合档照通
                        //      表（SG-4 唯一变化走 pill 色与 press 收缩
                        //      ——SG-6 全档）
                        let now = ui.ctx().input(|input| input.time);
                        let slide_id = id_base.with(SLIDE_ANIM_SALT);
                        let center_x = match ui
                            .ctx()
                            .memory(|mem| mem.data.get_temp::<(f32, f32, f64)>(slide_id))
                        {
                            Some((from, to, start)) => {
                                let t = ((now - start) / SEGMENTED_SLIDE_ANIM_SECS as f64)
                                    .clamp(0.0, 1.0);
                                if t >= 1.0 {
                                    ui.ctx().memory_mut(|mem| {
                                        mem.data.remove::<(f32, f32, f64)>(slide_id)
                                    });
                                } else {
                                    ui.request_repaint();
                                }
                                lerp(from..=to, key_spline(t as f32, SLIDE_KEY_SPLINE))
                            }
                            None => rect.center().x, // 首滑直落 / settled
                        };
                        let base_rect = slide_block_rect(rect, center_x);
                        let slide_corner = corner_radius(SEGMENTED_SLIDE_BLOCK_CORNER);
                        painter.rect_filled(base_rect, slide_corner, p.segmented_item_selected_bg);
                        painter.rect_stroke(
                            base_rect,
                            slide_corner,
                            Stroke::new(1.0, p.border_default),
                            StrokeKind::Inside,
                        );
                        // pill：贴底块底缘水平居中（与底块同位）；选中按
                        // 下 16→8 收缩 + accent pressed 档（SG-6 全档——
                        // 通表延续，释放瞬回）
                        let press_k = key_spline(
                            press_t(ui, id_base.with(PILL_PRESS_SALT).with(i), pressed),
                            KEY_SPLINE_PILL,
                        );
                        let pill_w = lerp(
                            SEGMENTED_PILL_WIDTH_SELECTED..=SEGMENTED_PILL_WIDTH_PRESSED,
                            press_k,
                        );
                        let pill = pill_rect(base_rect, pill_w);
                        painter.rect_filled(
                            pill,
                            corner_radius(SEGMENTED_PILL_CORNER),
                            pill_color(p, hovered, pressed, press_k),
                        );
                    } else {
                        // ---- 缺省档（官方逐项伸缩形态）：三层之一选中底
                        //      块（83ms alpha 淡入近似——坑注，时长 =
                        //      FADE_SECS 动效表②；s2-r1 I-2 归位）+ 1px
                        //      描边（单色收敛——坑注）。selected+hover/
                        //      pressed 底块与描边不变（vendor 直证无复合
                        //      态——坑注）
                        let fade_t = sel_anim_t(ui, anim_id, FADE_SECS);
                        painter.rect_filled(
                            rect,
                            corner,
                            with_alpha(p.segmented_item_selected_bg, fade_t),
                        );
                        painter.rect_stroke(
                            rect,
                            corner,
                            Stroke::new(1.0, p.border_default),
                            StrokeKind::Inside,
                        );

                        // 三层之三：底部 accent pill（三层之二 = 上描边）。
                        // rest 4 藏 → 选中 167ms 展开 16 + opacity 0→1（同
                        // 167ms 同 KeySpline——10-ui 动效表①字面档，s2-r1
                        // I-2 附注归位；锚 = 底边中心横向扩展——官方
                        // RenderTransformOrigin 等价锚）；选中按下 16→8 收缩
                        // + accent pressed 档色插值（释放瞬回——combo 取舍
                        // 同款）
                        let expand_raw = sel_anim_t(ui, anim_id, PILL_SECS);
                        let expand_k = key_spline(expand_raw, KEY_SPLINE_PILL);
                        let base_w = lerp(
                            SEGMENTED_PILL_WIDTH_REST..=SEGMENTED_PILL_WIDTH_SELECTED,
                            expand_k,
                        );
                        let press_k = key_spline(
                            press_t(ui, id_base.with(PILL_PRESS_SALT).with(i), pressed),
                            KEY_SPLINE_PILL,
                        );
                        let pill_w = lerp(base_w..=SEGMENTED_PILL_WIDTH_PRESSED, press_k);
                        let pill = pill_rect(rect, pill_w);
                        // 色档 = pill_color 三分支（色面表 selected 系——
                        // SG-4 无复合态，唯一变化走 pill 色；s2-r1 I-1 归位）
                        // ；opacity 0→1 与展开同 167ms 同曲线（rest pill
                        // opacity 0 官方直译——动画期淡入，settled 全色恒显）
                        painter.rect_filled(
                            pill,
                            corner_radius(SEGMENTED_PILL_CORNER),
                            with_alpha(pill_color(p, hovered, pressed, press_k), expand_k),
                        );
                    }
                } else if enabled {
                    // hover 块（未选中项三档 margin——selected+hover 无底
                    // 块变化 vendor 直证；pressed 判定优先于 hover——家族
                    // 判定序；pressed 块缩放 0.96 锚=块中心、释放瞬回）
                    let margin = hover_margin(i, n);
                    let block = Rect::from_min_max(
                        pos2(rect.left() + margin.0, rect.top() + margin.1),
                        pos2(rect.right() - margin.2, rect.bottom() - margin.3),
                    );
                    let fill = if pressed {
                        Some(p.segmented_item_pressed_bg)
                    } else if hovered {
                        Some(p.segmented_item_hover_bg)
                    } else {
                        None
                    };
                    if let Some(fill) = fill {
                        let scale_t = press_t(ui, id_base.with(BLOCK_PRESS_SALT).with(i), pressed);
                        let scale = lerp(
                            1.0..=SEGMENTED_PRESSED_SCALE,
                            key_spline(scale_t, KEY_SPLINE_PILL),
                        );
                        let shrunk = Rect::from_center_size(block.center(), block.size() * scale);
                        painter.rect_filled(shrunk, corner_radius(CORNER_CONTROL as f32), fill);
                    }
                }

                // 前景：图标 + 文字横排间距 8、内容整体水平居中（官方
                // ContentHolder HorizontalAlignment=Center）；text_primary
                // / pressed 退 text_secondary / disabled text_muted；图标
                // 字形 cell 16 内居中、锚顶 margin 7，文字锚顶 margin 5
                // （Top 对齐直译——坑注「项高无官方定值」）
                let text_color = if !enabled {
                    p.text_muted
                } else if pressed {
                    p.text_secondary
                } else {
                    p.text_primary
                };
                let mut cx = rect.left() + (rect.width() - content_widths[i]) * 0.5;
                if let Some(g) = &icon_galleys[i] {
                    painter.galley(
                        pos2(
                            cx + (SEGMENTED_ITEM_ICON_SIZE - g.size().x) * 0.5,
                            rect.top() + SEGMENTED_ITEM_ICON_MARGIN.top as f32,
                        ),
                        g.clone(),
                        text_color,
                    );
                    cx += SEGMENTED_ITEM_ICON_SIZE + ITEM_SPACING_X;
                }
                painter.galley(
                    pos2(cx, rect.top() + SEGMENTED_ITEM_CONTENT_MARGIN.top as f32),
                    galleys[i].clone(),
                    text_color,
                );
            }

            // 焦点环（家族化 Outside accent；环角 4——10-ui「焦点环」节；
            // 仅 enabled 项可聚焦）
            for (i, item) in self.items.iter().enumerate() {
                if ui_enabled && item.enabled && responses[i].has_focus() {
                    crate::paint_focus_ring(ui, &responses[i], item_rects[i], CORNER_CONTROL);
                }
            }
        }

        // ---- 交互处理（点击写回 Some(i)——同值写 = 无变化 Single 语义；
        //      disabled 项 Sense::hover 无 clicked 通道结构性不响应）----
        for (i, item) in self.items.iter().enumerate() {
            if ui_enabled && item.enabled && responses[i].clicked() {
                *selected = Some(i);
            }
        }

        container
    }

    /// Button 档本体（官方 ButtonSegmentedStyle 直译——filled_button 家族
    /// 同构）：容器全透明无边框、间隙 2（`SEGMENTED_BUTTON_ITEM_SPACING`）、
    /// 项恒各自然宽（StackPanel 直译——`equal_width` 不生效，doc 申报）、
    /// uniform padding 11 四边（I3——官方 ButtonItemPadding 均匀四边 +
    /// ContentHolder Margin 直挂，图标/文字无独立竖向 Margin，项高 = 11 +
    /// 内容高 + 11 ≈38）、选中 = filled accent 底块即指示（无 pill 无描边
    /// ；底色 = accent 交互三档即时档位——filled_button 家族口径，83ms
    /// 选中淡变同款）、按下缩放 0.96 同款（官方未定义——申报）。键盘/
    /// 选择语义/a11y 与 Default 档完全共用（[`keyboard_focus_nav`] 等）。
    fn show_button(self, ui: &mut Ui, selected: &mut Option<usize>) -> Response {
        let ui_enabled = ui.is_enabled();
        let p = palette(ui.ctx().theme());
        let n = self.items.len();
        let id_base = ui.next_auto_id();
        let item_id = |i: usize| id_base.with(ITEM_ID_SALT).with(i);
        // `equal_width` / `slide_indicator` 两参数在本档不生效（20-api doc
        // 申报——恒各自然宽 / 无 pill 无滑动对象）；显式消费申报编译意图。
        // slide→Button 切档清滑动锚（N-s4-1——残留锚切回 slide 换选时被
        // 读作现锚起步错位；无锚 remove 为 no-op）
        let _ = (self.equal_width, self.slide_indicator);
        ui.ctx().memory_mut(|mem| {
            mem.data
                .remove::<(f32, f32, f64)>(id_base.with(SLIDE_ANIM_SALT))
        });

        // ---- 逐项预算：各自然宽（StackPanel 直译）——内容宽口径同
        //      Default（图标 cell 16 + 间距 8 + 文字）；内容高 = max(图标
        //      cell 16, 文字行高)（无独立竖向 Margin——官方 L1089-1091
        //      直译）；项高 = 11 + 内容高 + 11（uniform padding 11 四边
        //      ——I3，内置字体行高 16 下 ≈38.0）
        let mut galleys = Vec::with_capacity(n);
        let mut icon_galleys = Vec::with_capacity(n);
        let mut content_widths = Vec::with_capacity(n);
        let mut item_widths = Vec::with_capacity(n);
        let mut item_height = 0.0_f32;
        for item in &self.items {
            let icon_galley = item.icon.map(|code| {
                let glyph: WidgetText = icons::icon_text(code, SEGMENTED_ITEM_ICON_SIZE).into();
                glyph.into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextStyle::Body,
                )
            });
            let galley = item.text.clone().into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            let content_w = if icon_galley.is_some() {
                SEGMENTED_ITEM_ICON_SIZE + ITEM_SPACING_X + galley.size().x
            } else {
                galley.size().x
            };
            let content_h = if icon_galley.is_some() {
                SEGMENTED_ITEM_ICON_SIZE.max(galley.size().y)
            } else {
                galley.size().y
            };
            let w = SEGMENTED_ITEM_PADDING * 2.0 + content_w;
            item_height = item_height.max(SEGMENTED_ITEM_PADDING * 2.0 + content_h);
            item_widths.push(w);
            content_widths.push(content_w);
            galleys.push(galley);
            icon_galleys.push(icon_galley);
        }

        // ---- 容器（全透明无边框——官方 Transparent/0 直译；仅节点承载
        //      Role::List 与返回 Response）
        let gap = SEGMENTED_BUTTON_ITEM_SPACING;
        let container_w = item_widths.iter().sum::<f32>() + gap * (n as f32 - 1.0);
        let (container_rect, container) =
            ui.allocate_exact_size(vec2(container_w, item_height), Sense::hover());
        container.widget_info(|| WidgetInfo::labeled(Role::List, ui_enabled, String::new()));

        let mut item_rects = Vec::with_capacity(n);
        let mut x = container_rect.left();
        for w in &item_widths {
            item_rects.push(Rect::from_min_size(
                pos2(x, container_rect.top()),
                vec2(*w, item_height),
            ));
            x += w + gap;
        }

        let responses =
            register_items(ui, &self.items, &item_rects, item_id, ui_enabled, *selected);
        keyboard_focus_nav(ui, &self.items, &responses, item_id, ui_enabled);
        advance_selection_anchor(ui, id_base, n, *selected);

        // ---- 绘制（容器零绘制——透明无边框；项 = filled 色面表 Button 列
        //      直译；插入序：选中底 → 未选中 hover 块 → 前景 → 焦点环）----
        if ui.is_rect_visible(container_rect) {
            let painter = ui.painter();
            for (i, item) in self.items.iter().enumerate() {
                let rect = item_rects[i];
                let resp = &responses[i];
                let enabled = ui_enabled && item.enabled;
                let is_selected = *selected == Some(i);
                let pressed = enabled && resp.is_pointer_button_down_on();
                let hovered = enabled && resp.hovered();
                let corner = CornerRadius::same(CORNER_CONTROL);

                if is_selected {
                    // filled accent 底块（选中指示本体——无 pill 无描边）：
                    // 底色 = accent 交互三档即时档位（SG-14——rest accent /
                    // hover ACCENT_HOVER 公式 / pressed ACCENT_PRESSED 公式
                    // ，filled_button 家族口径 press_k 恒 1.0）；83ms 选中
                    // 淡变同款（alpha 淡入——迁移锚 FADE_SECS）
                    let fade_t = sel_anim_t(ui, id_base.with(SEL_ANIM_SALT).with(i), FADE_SECS);
                    painter.rect_filled(
                        rect,
                        corner,
                        with_alpha(pill_color(p, hovered, pressed, 1.0), fade_t),
                    );
                } else if enabled {
                    // 未选中底：rest 透明 / hover hover_bg / pressed
                    // pressed_bg（pressed 判定优先——家族判定序）；按下
                    // 缩放 0.96 同款（官方未定义——随 Default 申报复刻，
                    // 锚=块中心、释放瞬回）
                    let fill = if pressed {
                        Some(p.pressed_bg)
                    } else if hovered {
                        Some(p.hover_bg)
                    } else {
                        None
                    };
                    if let Some(fill) = fill {
                        let scale_t = press_t(ui, id_base.with(BLOCK_PRESS_SALT).with(i), pressed);
                        let scale = lerp(
                            1.0..=SEGMENTED_PRESSED_SCALE,
                            key_spline(scale_t, KEY_SPLINE_PILL),
                        );
                        let shrunk = Rect::from_center_size(rect.center(), rect.size() * scale);
                        painter.rect_filled(shrunk, corner, fill);
                    }
                }

                // 前景（色面表 Button 列）：selected = on_accent_fg（hover
                // 不变档直译）/ selected+pressed = accent_fg（filled_button
                // 现役口径恒 accent_fg——家族偏离申报随 filled_button 坑注
                // ）；未选中 = pressed 退 text_secondary / 其余
                // text_primary；disabled = text_muted。内容水平居中、垂直
                // = padding 11 锚顶（uniform 四边——11+内容+11 恰满高）
                let text_color = if !enabled {
                    p.text_muted
                } else if is_selected {
                    if pressed { p.accent_fg } else { p.on_accent_fg }
                } else if pressed {
                    p.text_secondary
                } else {
                    p.text_primary
                };
                let mut cx = rect.left() + (rect.width() - content_widths[i]) * 0.5;
                let center_y = rect.center().y;
                if let Some(g) = &icon_galleys[i] {
                    painter.galley(
                        pos2(
                            cx + (SEGMENTED_ITEM_ICON_SIZE - g.size().x) * 0.5,
                            center_y - g.size().y * 0.5,
                        ),
                        g.clone(),
                        text_color,
                    );
                    cx += SEGMENTED_ITEM_ICON_SIZE + ITEM_SPACING_X;
                }
                painter.galley(
                    pos2(cx, center_y - galleys[i].size().y * 0.5),
                    galleys[i].clone(),
                    text_color,
                );
            }

            // 焦点环（家族化 Outside accent；环角 4——两档同参）
            for (i, item) in self.items.iter().enumerate() {
                if ui_enabled && item.enabled && responses[i].has_focus() {
                    crate::paint_focus_ring(ui, &responses[i], item_rects[i], CORNER_CONTROL);
                }
            }
        }

        // ---- 交互处理（同 Default——写回 Some(i) Single 语义）----
        for (i, item) in self.items.iter().enumerate() {
            if ui_enabled && item.enabled && responses[i].clicked() {
                *selected = Some(i);
            }
        }

        container
    }
}

/// Fluent 分段控件 Default 档薄函数 = `Segmented::new(items).show(ui,
/// selected)` 的便捷入口（2-5 项单选视图切换主场景零样板；项宽 = max
/// 内容宽均分——官方默认形态）。
pub fn segmented(ui: &mut Ui, selected: &mut Option<usize>, items: &[SegmentedItem]) -> Response {
    Segmented::new(items.iter().cloned()).show(ui, selected)
}

/// 项交互注册（两档共用）：enabled 项 `Sense::click()`（自带 FOCUSABLE +
/// Space/Enter 合成点击白得）；disabled 项 `Sense::hover()` 不注册点击、
/// 焦点结构性跳过（nav_view 先例）；a11y `WidgetInfo::selected(Role::
/// ListItem, ..)`（selected 落 Toggled——框架 gap 坑注）。
fn register_items(
    ui: &Ui,
    items: &[SegmentedItem],
    item_rects: &[Rect],
    item_id: impl Fn(usize) -> Id,
    ui_enabled: bool,
    selected: Option<usize>,
) -> Vec<Response> {
    let mut responses = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let enabled = ui_enabled && item.enabled;
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let resp = ui.interact(item_rects[i], item_id(i), sense);
        resp.widget_info(|| {
            WidgetInfo::selected(
                Role::ListItem,
                enabled,
                selected == Some(i),
                item.text.text().to_string(),
            )
        });
        responses.push(resp);
    }
    responses
}

/// 键盘 ←/→ 焦点移动（两档共用）：移焦不改选中（官方
/// SingleSelectionFollowsFocus=False 直译）；无聚焦项 no-op（M4——官方
/// MoveFocus null 直译）；不回绕到端停（官方 Math.Clamp 直译）；跳过
/// disabled（egui 化裁定申报——r2-R2-3）；聚焦项锁横向方向键逐帧（
/// tab_view 水平锁镜像；filter 次帧生效——focus 后先 run 一帧再按键）。
fn keyboard_focus_nav(
    ui: &Ui,
    items: &[SegmentedItem],
    responses: &[Response],
    item_id: impl Fn(usize) -> Id,
    ui_enabled: bool,
) {
    let n = items.len();
    for (i, item) in items.iter().enumerate() {
        if ui_enabled && item.enabled && responses[i].has_focus() {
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
        // 聚焦项一次性捕获（has_focus 活读坑注——tab_view 同款：先
        // position 定位再单次移焦）；无聚焦项 → no-op（结构上成立）
        let focused_idx = responses.iter().position(|resp| resp.has_focus());
        if let Some(i) = focused_idx {
            let dir: isize = if arrow_right { 1 } else { -1 };
            let mut target = None;
            let mut cur = i as isize;
            loop {
                cur += dir;
                if cur < 0 || cur >= n as isize {
                    break; // 到端停（官方 Math.Clamp 直译——不回绕）
                }
                if ui_enabled && items[cur as usize].enabled {
                    target = Some(cur as usize); // 跳过 disabled（r2-R2-3）
                    break;
                }
            }
            if let Some(t) = target {
                ui.ctx().memory_mut(|mem| mem.request_focus(item_id(t)));
            }
        }
    }
}

/// 选中迁移锚维护（两档共用）：边沿触发——仅「上帧未选→本帧选中」的帧间
/// 迁移起动画；容器级 prev temp 判首帧（temp 缺失 = 首帧直落终态，无首帧
/// 闪烁）；取消选中瞬隐清锚（官方无反向 storyboard）。帧末写入 prev。
/// 返回帧首捕获的 prev（`None` = 首帧、`Some(None)` = 上帧无选中、
/// `Some(Some(i))` = 上帧选 i）——slide 档滑动锚判定消费（换选 = prev 与
/// cur 均有且异值）。
fn advance_selection_anchor(
    ui: &Ui,
    id_base: Id,
    n: usize,
    selected: Option<usize>,
) -> Option<Option<usize>> {
    let prev_sel: Option<Option<usize>> = ui
        .ctx()
        .memory(|mem| mem.data.get_temp(id_base.with(PREV_SEL_SALT)));
    let first_frame = prev_sel.is_none();
    if !first_frame {
        for i in 0..n {
            let is_sel = selected == Some(i);
            let was_sel = prev_sel == Some(Some(i));
            let anim_id = id_base.with(SEL_ANIM_SALT).with(i);
            if is_sel && !was_sel {
                let now = ui.ctx().input(|input| input.time);
                ui.ctx()
                    .memory_mut(|mem| mem.data.insert_temp(anim_id, now));
            } else if !is_sel {
                ui.ctx().memory_mut(|mem| mem.data.remove::<f64>(anim_id));
            }
        }
    }
    ui.ctx()
        .memory_mut(|mem| mem.data.insert_temp(id_base.with(PREV_SEL_SALT), selected));
    prev_sel
}

/// hover 块三档 margin 组装（首 (3,3,1,3) / 中 (1,3,1,3) / 末 (1,3,3,3)
/// ——左,上,右,下；官方 SegmentedMarginConverter 逐位次绑定直译）。
///
/// `pub(crate)` 探针（50-plan 核实项 1 定案——手绘元素无 a11y 节点，
/// 三档 margin 分派经本纯函数单元测试锁定；集成面归常量断言 + 快照
/// 读图）。
pub(crate) fn hover_margin(index: usize, n: usize) -> (f32, f32, f32, f32) {
    let outer = |is_outer: bool| {
        if is_outer {
            SEGMENTED_HOVER_MARGIN_EDGE
        } else {
            SEGMENTED_HOVER_MARGIN_INNER
        }
    };
    (
        outer(index == 0),
        SEGMENTED_HOVER_MARGIN_V,
        outer(index + 1 == n),
        SEGMENTED_HOVER_MARGIN_V,
    )
}

/// pill rect（贴项 rect 底缘、水平居中、`width` × [`SEGMENTED_PILL_HEIGHT`]
/// ——官方 VerticalAlignment=Bottom 无 margin 直译；变换锚 = 底边中心
/// 等价，坑注）。
///
/// `pub(crate)` 探针（核实项 1 定案同 [`hover_margin`]）：实现绘制路径
/// 消费本函数，pill 几何判定值（底缘贴底 / 中心对齐 / 16×3 / 按下 8）
/// 经单元测试锁定。
pub(crate) fn pill_rect(item_rect: Rect, width: f32) -> Rect {
    Rect::from_center_size(
        pos2(
            item_rect.center().x,
            item_rect.bottom() - SEGMENTED_PILL_HEIGHT * 0.5,
        ),
        vec2(width, SEGMENTED_PILL_HEIGHT),
    )
}

/// 选中态 pill 色档分派（10-ui 色面表 selected 系三行——SG-4 无复合态，
/// 「selected+hover/pressed 唯一变化走 pill 色」）：rest = `accent` 本色；
/// hovered = accent hover 档（`ACCENT_HOVER_OPACITY` 公式——进出瞬时
/// 切换，同「hover/pressed 块色切换瞬时」申报口径）；pressed = accent
/// pressed 档（`ACCENT_PRESSED_OPACITY` 公式——167ms 插值，动效表
/// 「选中按下 pill」行，`press_k` 为 KeySpline 后插值权重）。pressed
/// 判定优先于 hovered（家族判定序——按住时指针必然 hover）。
///
/// `pub(crate)` 探针（核实项 1 方案甲口径同 [`hover_margin`]）：绘制
/// 路径消费本函数，三分支经单元测试锁定——s2-r1 I-1 补：防「公式值
/// 断言绿而绘制消费缺席」同类盲区。
pub(crate) fn pill_color(p: &Palette, hovered: bool, pressed: bool, press_k: f32) -> Color32 {
    if pressed {
        mix_colors(
            p.accent,
            mix_colors(p.panel_bg, p.accent, crate::ACCENT_PRESSED_OPACITY),
            press_k,
        )
    } else if hovered {
        mix_colors(p.panel_bg, p.accent, crate::ACCENT_HOVER_OPACITY)
    } else {
        p.accent
    }
}

/// slide 档指示器底块 rect（`center_x` 为插值中心 x——settled 时 =
/// 选中项 rect 本身「底块框选中项」；平移中 = 以插值中心为水平中心的
/// 同尺寸 rect，qfw POINT_TO_POINT 直译）。pill 贴本 rect 底缘居中（
/// [`pill_rect`] 消费——「pill 与底块同位」）。
///
/// `pub(crate)` 探针（核实项 1 方案甲口径同 [`hover_margin`]）：绘制
/// 路径消费本函数，settled/平移两态几何经单元测试锁定——40-acceptance
/// #10「settled 断言」载体（手绘元素无 a11y 节点）。
pub(crate) fn slide_block_rect(item_rect: Rect, center_x: f32) -> Rect {
    Rect::from_center_size(
        pos2(center_x, item_rect.center().y),
        vec2(item_rect.width(), item_rect.height()),
    )
}

/// 选中迁移动画进度（0..=1 线性，按 `secs` 归一）：无锚 = 1.0（settled /
/// 首帧直落终态）；同一迁移锚喂两档时长（同帧多槽插值共用锚——10-ui
/// 「同①时间锚」）：底块淡变 [`FADE_SECS`] 83ms（动效表②）与 pill 伸缩
/// [`PILL_SECS`] 167ms（动效表①）；锚清除以长档（pill 167ms）到位为准，
/// 动画期 `request_repaint` 驱动帧推进。
fn sel_anim_t(ui: &Ui, anim_id: Id, secs: f32) -> f32 {
    match ui.ctx().memory(|mem| mem.data.get_temp::<f64>(anim_id)) {
        None => 1.0,
        Some(start) => {
            let now = ui.ctx().input(|input| input.time);
            let t = ((now - start) / secs as f64).clamp(0.0, 1.0);
            if t >= 1.0 {
                // 清锚以最长档到位为准（短档 83ms 先到 1.0 时锚保留，
                // pill 继续推进至 167ms）
                if secs >= PILL_SECS {
                    ui.ctx().memory_mut(|mem| mem.data.remove::<f64>(anim_id));
                }
            } else {
                ui.request_repaint();
            }
            t as f32
        }
    }
}

/// 按下动画进度（0..=1；combo `pill_height_with_press` 先例直译）：
/// pressed 边沿记 per-item Memory temp 起点 → ctx.time 差值插值；释放
/// 瞬回（清锚即回 0，无反向动画）。动画期 `request_repaint` 驱动帧推进。
fn press_t(ui: &Ui, press_id: Id, pressed_now: bool) -> f32 {
    let now = ui.ctx().input(|input| input.time);
    let mut press_start = ui.ctx().memory(|mem| mem.data.get_temp::<f64>(press_id));
    if pressed_now {
        if press_start.is_none() {
            ui.ctx()
                .memory_mut(|mem| mem.data.insert_temp(press_id, now));
            press_start = Some(now);
        }
    } else if press_start.is_some() {
        // 释放瞬回：清锚（无反向动画——combo 决策取舍同款）
        ui.ctx().memory_mut(|mem| mem.data.remove::<f64>(press_id));
        press_start = None;
    }
    match press_start {
        Some(start) => {
            let t = ((now - start) / PILL_SECS as f64).clamp(0.0, 1.0);
            if t < 1.0 {
                ui.request_repaint();
            }
            t as f32
        }
        None => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DARK;
    use egui::Color32;

    /// hover 三档 margin 分派（40-acceptance #5；值 = 10-ui「项」节
    /// MarginConverter 三档复合值逐字——首 (3,3,1,3) / 中 (1,3,1,3) /
    /// 末 (1,3,3,3)，左,上,右,下）。
    #[test]
    fn hover_margin_triplet_dispatch() {
        assert_eq!(
            hover_margin(0, 3),
            (
                SEGMENTED_HOVER_MARGIN_EDGE,
                SEGMENTED_HOVER_MARGIN_V,
                SEGMENTED_HOVER_MARGIN_INNER,
                SEGMENTED_HOVER_MARGIN_V
            ),
            "首项：贴容器边 3 / 项间侧 1"
        );
        assert_eq!(
            hover_margin(1, 3),
            (
                SEGMENTED_HOVER_MARGIN_INNER,
                SEGMENTED_HOVER_MARGIN_V,
                SEGMENTED_HOVER_MARGIN_INNER,
                SEGMENTED_HOVER_MARGIN_V
            ),
            "中项：两侧均项间侧 1"
        );
        assert_eq!(
            hover_margin(2, 3),
            (
                SEGMENTED_HOVER_MARGIN_INNER,
                SEGMENTED_HOVER_MARGIN_V,
                SEGMENTED_HOVER_MARGIN_EDGE,
                SEGMENTED_HOVER_MARGIN_V
            ),
            "末项：项间侧 1 / 贴容器边 3"
        );
        // 复合值判定（10-ui 三档 margin 直译形态）
        assert_eq!(hover_margin(0, 3).0, 3.0);
        assert_eq!(hover_margin(0, 3).2, 1.0);
        assert_eq!(hover_margin(1, 3).0, 1.0);
        assert_eq!(hover_margin(2, 3).2, 3.0);
    }

    /// pill 几何（40-acceptance #7 判定值——载体 = 探针函数，核实项 1
    /// 定案）：底缘 == 项 rect 底缘（贴底）、水平中心 == 项 rect 水平
    /// 中心、settled 尺寸 16×3、按下收缩 8×3。
    #[test]
    fn pill_geometry_anchors() {
        let item = Rect::from_min_max(pos2(100.0, 50.0), pos2(160.0, 80.0));
        // settled：宽 16 高 3
        let pill = pill_rect(item, SEGMENTED_PILL_WIDTH_SELECTED);
        assert_eq!(pill.height(), SEGMENTED_PILL_HEIGHT, "pill 高 3");
        assert_eq!(pill.width(), SEGMENTED_PILL_WIDTH_SELECTED, "settled 宽 16");
        assert_eq!(pill.bottom(), item.bottom(), "pill 底缘贴项 rect 底缘");
        assert_eq!(pill.center().x, item.center().x, "pill 水平中心 == 项中心");
        // 按下收缩：宽 8 同锚（底缘居中不变——ScaleX 锚=底边中心等价）
        let pressed = pill_rect(item, SEGMENTED_PILL_WIDTH_PRESSED);
        assert_eq!(pressed.width(), SEGMENTED_PILL_WIDTH_PRESSED, "按下宽 8");
        assert_eq!(pressed.bottom(), item.bottom(), "按下 pill 底缘不变");
        assert_eq!(pressed.center().x, item.center().x, "按下 pill 中心不变");
        // rest 形态：宽 4（动画插值起点——#8 插值起点 == 4.0）
        let rest = pill_rect(item, SEGMENTED_PILL_WIDTH_REST);
        assert_eq!(rest.width(), SEGMENTED_PILL_WIDTH_REST, "rest 宽 4");
    }

    /// 选中态 pill 色档分派（10-ui 色面表 selected 系三行——s2-r1 I-1
    /// 补：绘制路径消费断言，探针函数 `pill_color` 三分支 + pressed 优先
    /// 序 + dark 具值锁定；light 公式值归 tests/segmented.rs 消费面锁）。
    #[test]
    fn pill_color_states() {
        let p = &DARK;
        // selected（rest）：pill = accent 本色
        assert_eq!(pill_color(p, false, false, 0.0), p.accent, "rest = accent");
        // selected+hover：pill = accent hover 档（I-1 归位行——瞬时档）
        let hover_tone = mix_colors(p.panel_bg, p.accent, crate::ACCENT_HOVER_OPACITY);
        assert_eq!(
            pill_color(p, true, false, 0.0),
            hover_tone,
            "hovered = ACCENT_HOVER_OPACITY 公式档"
        );
        assert_eq!(
            hover_tone,
            Color32::from_rgb(0x02, 0x6F, 0xC2),
            "accent hover 档 dark #026FC2"
        );
        // selected+pressed：accent → accent pressed 档 167ms 插值
        // （press_k=0 起点 = accent 本色、k=1 终点 = pressed 档）
        let pressed_tone = mix_colors(p.panel_bg, p.accent, crate::ACCENT_PRESSED_OPACITY);
        assert_eq!(
            pill_color(p, true, true, 0.0),
            p.accent,
            "按下插值起点 = accent"
        );
        assert_eq!(
            pill_color(p, true, true, 1.0),
            pressed_tone,
            "按下插值终点 = ACCENT_PRESSED_OPACITY 公式档"
        );
        assert_eq!(
            pressed_tone,
            Color32::from_rgb(0x05, 0x66, 0xB0),
            "accent pressed 档 dark #0566B0"
        );
        // pressed 判定优先于 hovered（家族判定序——按住时指针必然 hover，
        // 分派必须落 pressed 档而非 hover 档）
        assert_ne!(
            pill_color(p, true, true, 1.0),
            hover_tone,
            "pressed 优先：不落 hover 档"
        );
        // 释放瞬回（press_k 归 0）：指针仍在项上 → 回 hover 档；指针离项 →
        // 回 accent 本色（色面表逐行对读）
        assert_eq!(pill_color(p, true, false, 0.0), hover_tone);
        assert_eq!(pill_color(p, false, false, 0.0), p.accent);
    }

    /// 动效两档时长锁定（s2-r1 I-2——底块淡变 83ms ≠ pill 伸缩 167ms）。
    /// 真实防线（s2-r2 N-1 勘正）：①本测试具值锁常量定义值不变；②
    /// dead_code 防字面量旁路——调用点绕开 `FADE_SECS`/`PILL_SECS` 直接
    /// 写数字时未用常量即告警；③时长错乱的视觉后果归 T4 快照/读图兜底。
    /// 常量互相换位（调用点实参互换）不在本测试捕获面内（常量值未变）。
    #[test]
    fn animation_durations_match_spec() {
        assert_eq!(
            FADE_SECS, 0.083,
            "底块淡变 = 10-ui 动效表② 83ms（现役 ANIM_FADE_SECS 复用）"
        );
        assert_eq!(
            PILL_SECS, 0.167,
            "pill 伸缩/opacity = 动效表① 167ms（SEGMENTED_PILL_SCALE_ANIM_SECS）"
        );
    }

    /// slide 档缓动具值锁（qfw POINT_TO_POINT Bezier(0.55,0.55,0,1)——
    /// 20-api 私有常量节逐值；时长 0.187 已在 nineteen_constants 集成
    /// 锁，此处锁曲线四参防漂）。
    #[test]
    fn slide_key_spline_spec() {
        assert_eq!(
            SLIDE_KEY_SPLINE,
            (0.55, 0.55, 0.0, 1.0),
            "slide 平移曲线 = qfw POINT_TO_POINT Bezier(0.55,0.55,0,1)"
        );
    }

    /// slide 指示器底块几何（40-acceptance #10 settled 断言载体——核实
    /// 项 1 方案甲探针）：settled = 选中项 rect 本身（底块框选中项）；
    /// 平移中 = 插值中心同尺寸 rect（中心随 from→to 移动、尺寸/底缘
    /// 不变）。
    #[test]
    fn slide_block_rect_anchors() {
        let item = Rect::from_min_max(pos2(100.0, 50.0), pos2(180.0, 80.0));
        // settled：center_x = 项中心 → 底块 == 项 rect（框选中项）
        let settled = slide_block_rect(item, item.center().x);
        assert_eq!(settled, item, "settled 底块 == 选中项 rect（底块框选中项）");
        // 平移中：center_x 偏移 → 中心随插值移动、尺寸不变（同宽同高）
        let mid = slide_block_rect(item, 140.0);
        assert_eq!(mid.center().x, 140.0, "平移中水平中心 = 插值中心");
        assert_eq!(mid.width(), item.width(), "平移中宽度不变（同尺寸 rect）");
        assert_eq!(mid.height(), item.height(), "平移中高度不变");
        assert_eq!(
            mid.center().y,
            item.center().y,
            "平移中垂直中心不变（横向平移）"
        );
        // settled 位与 pill 中心复合（#10① pill 中心 == 首项中心——
        // pill_rect 贴底居中已在 pill_geometry_anchors 锁，此处锁复合链）
        let pill = pill_rect(
            slide_block_rect(item, item.center().x),
            SEGMENTED_PILL_WIDTH_SELECTED,
        );
        assert_eq!(
            pill.center().x,
            item.center().x,
            "settled pill 中心 == 项中心"
        );
    }
}
