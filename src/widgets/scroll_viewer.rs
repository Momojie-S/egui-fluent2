//! Fluent 滚动视图基建（官方 ScrollViewer 滚动条形态直译；规格真源归
//! docs/dev/foundations/scroll-viewer.md 文档阶段，实现期以 change
//! 10-ui.md 权威表为准）。
//!
//! 封装 egui [`egui::ScrollArea`]（内建滚动条恒关）+ 自绘 Fluent 滚动条
//! 三段（track / thumb / 双箭头钮），滚动手感（滚轮 / 拖内容 / 惯性 /
//! 程序滚动）全链 egui 原生。滚动条 shy 双形态：细条（收起 8px）常备 ↔
//! 展开（12px + 轨道 + 双箭头，指针入带停留 0.4s），滚动停止 2s 全隐。
//! 布局全浮零占位（条浮于内容右/下缘内侧——消费方建议自留 16px 边距
//! 防交互内容被遮）。
//!
//! 选型指引：一切需要滚动容器的场景（弹层列表 / 对话框内容区 / 长文本 /
//! 横向宽内容）用它替换裸 `egui::ScrollArea`——滚动面视觉即官方档；需要
//! 只关条不关滚动的场景用 [`ScrollViewerScrollBarVisibility::Hidden`] 档。
//!
//! 程序滚动：调用方在内容闭包内直调 `ui.scroll_to_rect_animation`（或
//! `Response::scroll_to_me` 等同族）——条随偏移差分自动跟随，无需感知
//! 本件状态。多实例同 ui 须显式 [`ScrollViewer::id_salt`]（缺省 salt
//! 同源会撞号——egui ScrollArea 同坑）。
//!
//! 坑注（设计 review + 官方源码实勘的机制结论，随实现留档）：
//!
//! - **全浮零占位，条遮内容右/下缘**：官方 ScrollPresenter 占满 + 条浮层
//!   直译——内容不因条出现而收缩；交互内容距右/下缘 16px 内会被命中带
//!   盖住（官方同构 + learn 留边建议）。列表类消费方按需留边或接受遮挡。
//! - **视口 = 收缩后矩形（egui `inner_rect` 是收缩前申请矩形）**：egui
//!   `ScrollAreaOutput::inner_rect` 取自 `begin()`，实际排版矩形由 `end()`
//!   按 `auto_shrink` 四分支表重算（egui-0.38.1 `scroll_area.rs:1291-1297`）
//!   且不公开——本件按同表重算（`shrunk_viewport`），条带绘制 / 命中带 /
//!   溢出判定 / 输出面 `inner_rect` 统一以它为基准。默认 `auto_shrink`
//!   下：滚动轴内容不足即收到内容长、非滚动轴随内容——条贴载体边缘而非
//!   宿主可用区边缘；`auto_shrink(false)` 钉满轴：滚动轴视口 = 申请矩形，
//!   非滚动轴 = max(申请矩形, 内容)——内容更宽时扩到容下内容。
//! - **细条态箭头不可见但可点**：官方条根 IsHitTestVisible 直译——细条态
//!   点击条带两端 12px 区触发步进（不可见通道）；点击 thumb 外其余区翻页。
//! - **「指针驻留不进全隐」与官方一致，条交互结束路径除外**：官方
//!   IsConscious 是系统「动态滚动条」设置的静态判定（mux main
//!   ScrollBar_Partial.h L79-81 `ShouldUseDynamicScrollbars()`——与指针
//!   无关），全隐由容器计时驱动。指示条显示动画完成后，光标停在任一条上
//!   就不自动隐藏（新代 `ScrollView.cpp` L766-781、老代
//!   `ScrollViewer_Partial.cpp` L14722-14737——新代注释「If the cursor is
//!   currently directly over either scroll controller then do not
//!   automatically hide the indicators」；指针离开条带时重起全隐计时，
//!   新代 L2221-2238、老代 L5577-5590）——本件「指针驻留带内期间不进
//!   全隐」与此一致。真正的出入：拖 thumb 或用滚动条滚动结束这条路径，
//!   官方不看指针即起全隐过渡（老代 L5543-5562 → L14633-14635；新代
//!   `ScrollView.cpp` L897-902 → L1741-1758），本件指针仍在带内时不隐
//!   （悬停中条消失不可接受）——可用性偏离申报。
//! - **Traditional 恒显档不复刻**：系统关闭动态滚动条时官方走 Traditional
//!   形态（`!IsConscious` → 恒展开 + MouseIndicator 恒显——辅助功能档），
//!   系统设置面非本库语义面（egui 无此设置通道）；恒显需求用 `Visible`
//!   可见性档承载近似。
//! - **滚动不自动展开**：展开唯一触发是指针入带停留 0.4s——滚轮滚动期
//!   条保持细条（官方「shy: mouse over content」术语面直译）；官方模板
//!   `!IsConscious → Expanded` 分支属 Traditional 档（上条）非「滚动自动
//!   展开」，不复刻并申报。
//! - **点击滑行是 egui 动画近似**：官方箭头/轨道点击走惯性通道（速度 +
//!   指数衰减 0.9995/ms），egui 公开 API 无速度写入口——以 egui 滑行动画
//!   （0.1–0.3s）近似，缓动手感与官方有差；官方速度常数在像素量纲下不
//!   可复算（孤立常数），不复刻留档。
//! - **按住重复首发即时**：官方 RepeatButton Delay 属性在滚动条模板未载
//!   （只载 Interval=50）——不复刻 Delay，按下立即首跳。
//! - **拖动直动、一帧滞后**：条交互写回走次帧通道（immediate mode 帧序）
//!   ——连续拖动逐帧重发目标观感平滑；同帧内容侧 scroll_to 请求被条写
//!   覆盖（条意图优先）。拖动打断未收敛的点击滑行时有 ≤0.3s 旧动画 span
//!   收敛尾（egui update 分支保留旧 span——旧 span 到期精确落位，过渡态
//!   自收敛）。
//! - **写回落点受全局 `scroll.content_margin` 影响**（缺省配置下精确）：
//!   条交互写回以内容闭包 ui 的 `min_rect().min` 为起点，egui 换算落点
//!   以 egui 内容 ui 的 `min_rect().min` 为起点——两者仅在内容边距为 0
//!   时相等（egui 缺省即 0，本库 `install_styles` 不设该值）。现象：消费
//!   方在全局样式里设了非零边距时落点整体偏一个边距值——
//!   `content_margin = 6` 时点 Increase 箭头落点 64 ≠ 58（`max(1, 464/8)`）。
//!   根因：落点算式含视口矩形——非零边距使闭包 ui 相对 egui 内容 ui 内缩
//!   一个边距，两起点相差一个边距。处置：缺省行为精确；自定义边距属消费
//!   方自由度，本件不修算式（落点偏一个边距值，Center 对齐下目标仍可见
//!   ——库不承诺非缺省全局样式下的逐像素落点）。
//! - **hidden 态命中带与 a11y 偏离**：条全隐后 hover-only 命中带仍占内容
//!   右/下缘 16px（复活侦测通道——带内内容控件 hover 视觉可被盖，留边
//!   建议同源）；hidden 态仍注册 Role::ScrollBar 节点（官方 NoIndicator
//!   不进 a11y 树——偏离申报）。
//! - **条带不进 Tab 焦点链，节点经 widget_info 注册**：官方 ScrollBar 的
//!   `DefaultScrollBarStyle` 把 `IsTabStop` 设为 False
//!   （ScrollBar_themeresources.xaml L206）。egui 0.38 的
//!   `Sense::click_and_drag()` 自带可聚焦位——可聚焦控件在
//!   `Context::create_widget` 里被登记进焦点链（Tab、Shift+Tab 都会把焦点
//!   落到条带上）并被建无障碍节点，所以条带命中带与角格命中件的感知都要
//!   减去 `Sense::focusable_noninteractive()`。减去之后条带的
//!   Role::ScrollBar 节点仍在、只是不再带 Focus 动作：节点是
//!   `Response::widget_info` 注册的（内部调
//!   `Context::accesskit_node_builder`，节点不存在就创建），与可聚焦位
//!   无关——hidden / 禁用态的 hover-only 条带本来就是这样带节点的。角格
//!   命中件不调 `widget_info`，所以不注册节点。
//! - **wheel 无平滑**：官方滚轮平滑曲线未公开（InteractionTracker 内部）
//!   ——egui 直跳保留申报；拖内容/触控板的惯性是 egui 内建物理（指数
//!   衰减 + 越界回弹），非官方 InteractionTracker 复刻——行为域一致、
//!   参数系不同，申报。键盘滚动同不在本件面（官方由 ScrollView 承担、
//!   egui 无键盘滚动通道——申报）。
//! - **`SCROLL_WIDTH_ANIM_SECS` 是双官方键收敛**：官方展开/收起时长分立
//!   两键（ScrollBarExpandDuration / ScrollBarContractDuration）现值同
//!   0.167——收敛单常量；官方分叉时拆双常量（回补口）。
//! - **命中带 16 非模板资源**：唯一非模板几何值（learn 布局建议直译——
//!   视觉 12 + 边距 1 + 命中余量 3）。
//! - **轨道底是 Acrylic 退化值**：`#2C2C2C`/`#F9F9F9` 为官方无实时模糊
//!   环境的 FallbackColor 逐字——分层观感弱于 WinUI 原生 Acrylic 属官方
//!   退化形态非 bug（与全库无背景模糊能力口径一致）。
//! - **弹层圆角处条端突出**：egui 无容器圆角裁剪通道——条端矩形在弹层
//!   圆角区（8px 内）视觉突出，申报；消费方可在弹层 padding 内留边缓解。
//! - **双向条角部让位**：两条同在时各被另一条的占位带截短（让位量 = 视口
//!   边距 1 + 条宽 12——官方 ScrollView 模板 2×2 网格：纵条只占第 0 行、
//!   横条只占第 0 列，角格属 separator、背景透明不可见）。角格 13×13 不属
//!   于任何一条的命中带——悬停两条都不展开、点击空操作；两条都在且未禁用
//!   时，角格另注册一个不绘制的命中件（官方角格 separator 可命中的直译
//!   ——ScrollView.xaml L169 透明画刷 Border，指针事件不传到下层内容），
//!   点击与拖动不落到下层内容，条全隐后同样注册：官方 ScrollBar 控件
//!   自身有最小宽高 12（ScrollBar_themeresources.xaml L200-202
//!   `MinWidth` / `MinHeight`），全隐态折叠的只是模板内部的根（同文件
//!   L495-508），控件占位不受影响，角格 separator 恒 14×14 可命中，
//!   可见性只随两条是否在场（ScrollView.cpp L1709-1713）——静态读档
//!   推断，未实机验证。禁用时不注册：官方禁用态整棵子树不响应输入，
//!   本件点击落到同样禁用的内容，标准控件下效果等价。命中件感知不带可聚焦
//!   位：egui 0.38 的 `Sense::click_and_drag()` 自带可聚焦位，可聚焦控件会
//!   被建无障碍节点并进 Tab 链——须减去 `Sense::focusable_noninteractive()`，
//!   才不注册 a11y 节点。两条命中带（各比视觉条带宽 3px）在角内缘交叠
//!   3×3，归纵条（后注册同口径）。任一条被按住期间另一条按「指针不在
//!   带内」处理（官方按下即 CapturePointer，捕获期其余对象收不到指针
//!   事件）——拖 thumb 或按箭头滑过另一条区域不会把它带开。
//! - **sticky 内容增长算滚动活动**：stick_to_bottom/right 粘底期内容增长
//!   引起的偏移变化计入 2s 计时重置（罕见无害申报）。另一罕见边界：内容
//!   缩到不溢出再溢出时（偏移为 0、全隐计时已过期），条按初始态现一帧，
//!   随即走 0.083s 淡出全隐——缺席期间条状态清零，重现的初始帧赶在计时
//!   判定之前。
//! - **禁用视同指针离带**：官方 thumb 模板的 Disabled 态把 thumb 淡到不可
//!   见（ScrollBar_themeresources.xaml L394-426；根级 Disabled L432-444 另把
//!   轨道与箭头整体降到透明度 0.5），且禁用时清指针悬停标记
//!   （ScrollBar_Partial.cpp L507-525）——禁用的条不保持展开。本件：禁用
//!   即不画 thumb，条带走 0.5s 收回序列后全隐，禁用稳态整条不可见；过渡
//!   期内轨道与箭头由框架 disabled_alpha 单重承载（不叠第二重），箭头前景
//!   换 `scrollbar_fg_disabled` 槽（官方箭头模板 Disabled 分支）。禁用即时
//!   取消在飞的按压——拖 thumb 与按住重复一并停，箭头按压标记同清（官方
//!   禁用时结束拖动，Thumb_Partial.cpp L106-130）；禁用后不松手直接重新
//!   启用，按新按下处理（已知形态）。运行期禁用时 thumb 是瞬切，官方是
//!   0.083s 淡出——差异留档。
//! - **`EDDA`/`EDD9` 为表外码位**：learn 字形表未载（声明段外同
//!   EDDB/EDDC）——cmap + 轮廓几何实测通道定名（EDDB/EDDC 先例）；与
//!   `PIPS_CHEVRON_UP/DOWN` 同码位双名是消费位命名消歧（官方两控件模板
//!   同源码位），勿互改互引。
//! - **range value 缺位**：滚动条位置比例语义 egui WidgetInfo 无通道——
//!   屏幕阅读器只读条存在性不读位置，申报。
//! - **动画在飞须逐帧请求重画**：egui 与 eframe 默认「有输入或被请求才
//!   重画」。只给动画预约结束帧（`request_repaint_after` 取各锚结束时刻）
//!   时，无输入的宿主里 0.083s 淡入淡出一个中间帧都没有、每次转换晚约
//!   83ms 才可见；帧步测试恒出一帧测不出，demo 里的常驻进度条也会把它盖
//!   住。解法：动画锚在飞时每帧 `request_repaint()`（toggle_switch /
//!   combo_box 同纪律），计时锚只预约未来时刻，闲置稳态零请求。
//! - **正源层级**：mux 源码 > learn 文档（矛盾以源码为准——learn 图示
//!   6px thumb 疑旧版，源码 ScrollBarSize=12 采信）；实机对照入口 =
//!   WinUI Gallery 应用滚动容器页。

use std::time::Duration;

use egui::containers::scroll_area::{
    ScrollArea, ScrollBarVisibility as EguiScrollBarVisibility, State,
};
use egui::style::ScrollAnimation;
use egui::{
    Align, Color32, CornerRadius, Id, IdSalt, Pos2, Rect, Response, Role, Sense, TextStyle,
    TextWrapMode, Ui, Vec2, Vec2b, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::icons::{self, icon_text};
use crate::palette::{Palette, palette};
use crate::spec::{
    ANIM_FADE_SECS, SCROLL_ARROW_GLYPH_MARGIN, SCROLL_ARROW_GLYPH_SIZE, SCROLL_ARROW_PRESSED_SCALE,
    SCROLL_ARROW_SIZE, SCROLL_BAR_CORNER_RADIUS, SCROLL_BAR_HIT_BAND, SCROLL_BAR_MARGIN,
    SCROLL_BAR_SIZE, SCROLL_BAR_THIN_WIDTH, SCROLL_BAR_THUMB_MIN_LENGTH, SCROLL_BAR_THUMB_OFFSET,
    SCROLL_CONTRACT_DELAY_SECS, SCROLL_EXPAND_DELAY_SECS, SCROLL_HIDE_DELAY_SECS,
    SCROLL_REPEAT_SECS, SCROLL_SMALL_CHANGE_DIVISOR, SCROLL_WIDTH_ANIM_SECS,
};
use crate::widgets::progress::key_spline;

// ---- 私有 salt（id 单喂两处——egui ScrollArea 与本件状态 temp 同源派生；
//      条带 interact id 走独立 salt 防与 egui 内建 bar id `id.with(d)`
//      撞号——内建已关仍防御式隔离）----

/// 状态 temp 挂键 salt（[`BarTemp`]——面积 id 派生）
const TEMP_SALT: &str = "fluent2_scroll_viewer_temp";
/// 纵向条带 interact id salt
const VBAR_SALT: &str = "fluent2_scroll_viewer_vbar";
/// 横向条带 interact id salt
const HBAR_SALT: &str = "fluent2_scroll_viewer_hbar";
/// 角格命中件 interact id salt（双向载体两条都在时的角格——官方模板角格 separator）
const CORNER_SALT: &str = "fluent2_scroll_viewer_corner";

/// 本件缓动参数组（KeySpline "0,0,0,1" 直译——10-ui §9，强 ease-out；
/// 复用 [`crate::widgets::progress::key_spline`] 不另立插值器）
const KEY_SPLINE_SCROLL: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 1.0);

/// 自持插值值（SV-动效通道——禁用内建 `animate_bool_responsive` 于时序面
/// ——kittest `animation_time = 0` 瞬跳废时序测试，50-plan §6 风险 #8）。
/// 求值走 [`key_spline`]；目标变化即重锚（from = 当前值——官方
/// VisualTransition 中断重启语义）。
#[derive(Clone)]
struct AnimVal {
    /// 当前值（动画收敛后精确落 to）
    value: f32,
    /// 插值锚 (from, to, t0)；None = 静止
    anim: Option<(f32, f32, f64)>,
}

impl AnimVal {
    fn new(value: f32) -> Self {
        Self { value, anim: None }
    }

    /// 设目标（from = 当前值；目标与当前同值时清除锚防零时长锚残留）
    fn set_target(&mut self, to: f32, now: f64) {
        if to == self.value {
            self.anim = None;
        } else {
            self.anim = Some((self.value, to, now));
        }
    }

    /// 瞬跳（无动画——thin 瞬现无淡入 MouseIndicator Setter 直译 / 复活通道）
    fn jump(&mut self, value: f32) {
        self.value = value;
        self.anim = None;
    }

    /// 帧步推进（进度 = (now − t0)/dur 钳 [0,1]；u ≥ 1 精确落 to 并清锚）
    fn advance(&mut self, now: f64, dur: f32) {
        if let Some((from, to, t0)) = self.anim {
            let u = (((now - t0) / f64::from(dur)).clamp(0.0, 1.0)) as f32;
            self.value = if u >= 1.0 {
                to
            } else {
                from + (to - from) * key_spline(u, KEY_SPLINE_SCROLL)
            };
            if u >= 1.0 {
                self.anim = None;
            }
        }
    }

    /// 动画是否在飞（锚未清 = 未收敛——帧驱动据此逐帧请求立即重画）
    fn in_flight(&self) -> bool {
        self.anim.is_some()
    }
}

/// 单条带侧状态（分轴持有——M4 裁定 a：官方模板两 ScrollBar 各持独立
/// VisualState 直译，hover 任一条只展开该条，S6 双轴可独立展开；数组按
/// 轴索引 `[0]` = 横向条 / `[1]` = 纵向条）。
#[derive(Clone)]
struct BarSide {
    /// 指针入带时刻（0.4s 展开延迟锚——T2/T3 行）
    hover_since: Option<f64>,
    /// 指针离带时刻（0.5s 收回延迟锚；期间回带取消——T4/T5 行）
    leave_since: Option<f64>,
    /// 全隐态（2s 到点淡出后——T6 行；复活双通道见机内）
    hidden: bool,
    /// expanded 驻留闩（离带 0.5s 内回带不重走 0.4s——T4 取消语义）
    expanded: bool,
    /// thumb 宽度插值值（8..12——0.167s 锚）
    width: AnimVal,
    /// 轨道/箭头透明度插值值（0..1——0.083s 锚）
    fade: AnimVal,
    /// 整条透明度插值值（0..1——hidden 通道 0.083s 锚；复活瞬跳 1）
    opacity: AnimVal,
    /// thumb 拖动 grab 偏移（Some = 拖动中；None = 无拖动）
    drag: Option<f32>,
    /// 按住重复下一跳时刻（50ms tick——RepeatButton Interval 直译）
    repeat_at: Option<f64>,
    /// 按住重复每跳步长（带符号——Small/Large 通道判别随按下分流定格）
    repeat_step: Option<f32>,
    /// 按住重复目标累进基（target ± change 后再钳制——写回滞后一帧，
    /// 累进须独立于 offset 读值）
    repeat_target: Option<f32>,
    /// 上帧条带按压态（just_pressed 边沿检测——click|drag 双感知下
    /// `drag_started` 有按压/拖动判窗，按压帧不置位，不可作按下沿）
    down_last: bool,
    /// 上帧「指针在带内」判定（离带边沿检测——重锚 2s 全隐计时）
    was_hovered: bool,
}

impl Default for BarSide {
    /// 初始 = thin 可见态（宽 8 / 轨道箭头透明 / 整条不透明——10-ui §3
    /// 「初始态 thin 常备」直译）
    fn default() -> Self {
        Self {
            hover_since: None,
            leave_since: None,
            hidden: false,
            expanded: false,
            width: AnimVal::new(SCROLL_BAR_THIN_WIDTH),
            fade: AnimVal::new(0.0),
            opacity: AnimVal::new(1.0),
            drag: None,
            repeat_at: None,
            repeat_step: None,
            repeat_target: None,
            down_last: false,
            was_hovered: false,
        }
    }
}

/// 条带私有状态 temp（键 = 面积 id 派生 salt，与 ScrollArea id 同源——
/// `id_salt` 单喂两处）。
///
/// 字段三分：`last_offset` / `last_scroll_at` / `pending` 是容器级共享
/// 面（官方 IndicatorMode 由容器统驱、写回通道单指针单 pending）；
/// `bars` 分轴持有三态机状态（M4 裁定 a——两 ScrollBar 独立 VisualState）。
#[derive(Clone, Default)]
struct BarTemp {
    /// 上帧 clamped_offset（滚动差分检测——「滚动中」判定源）
    last_offset: Vec2,
    /// 最近滚动活动时刻（2s 全隐锚；None = 未滚动过——初始 thin 常备；
    /// 活动帧重锚——10-ui §7 三元式）
    last_scroll_at: Option<f64>,
    /// 分轴条带侧状态（`[0]` 横 / `[1]` 纵）
    bars: [BarSide; 2],
    /// 写回通道（次帧闭包尾 scroll_to_rect_animation 消费——10-ui §6 帧序；
    /// 单指针同帧至多一条带交互，单 pending 足载）
    pending: Option<(Vec2, ScrollAnimation)>,
}

/// 滚动条可见性档（官方 ScrollBarVisibility 枚举三值直译——Disabled
/// 第四档非目标不复刻；`egui::containers::scroll_area::ScrollBarVisibility`
/// 深路径类型不入公开签名，1:1 对照见变体 doc）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ScrollViewerScrollBarVisibility {
    /// 内容溢出才现（官方默认值；无溢出零条零交互面）。
    #[default]
    Auto,
    /// 恒现（无溢出时 thin 态 thumb 满长；现代档 shy 行为照走）。
    Visible,
    /// 不现但可滚（wheel/drag/kinetic 保留——官方 Hidden 档语义）。
    Hidden,
}

/// 渲染输出（egui `ScrollAreaOutput` 同构超集——滚动状态原样透出供
/// 调用方读 offset/velocity，条级 response 供测试与后续扩展定位）。
pub struct ScrollViewerOutput<R> {
    /// 内容闭包返回值。
    pub inner: R,
    /// 本件面积 id（= egui ScrollArea id 同源派生——id_salt 单喂）。
    pub id: Id,
    /// 内容尺寸（溢出判定 = 对应轴 > 视口）。
    pub content_size: Vec2,
    /// 视口屏幕 rect（条落位基准——egui 按 `auto_shrink` 收缩后的实际
    /// 排版矩形，非申请矩形：滚动轴内容不足时收到内容长、非滚动轴随
    /// 内容；`auto_shrink(false)` 钉满：滚动轴 = 申请矩形，非滚动轴 =
    /// max(申请矩形, 内容)——内容更宽时扩到容下内容。模块坑注「视口 =
    /// 收缩后矩形」）。
    pub inner_rect: Rect,
    /// egui 滚动状态（`clamped_offset()` / `velocity()` / `overscroll()`
    /// 读方法 pub——写回只有内容闭包内 scroll_to 系通道）。
    pub state: State,
    /// 纵向条带命中响应（溢出 ∧ 非 Hidden 档才有——a11y Role::ScrollBar
    /// 载体；无则为 None）。
    pub vbar: Option<Response>,
    /// 横向条带命中响应（同上）。
    pub hbar: Option<Response>,
}

/// Fluent 滚动视图 builder（全参数形态——薄函数 [`scroll_viewer`] 为
/// 默认档便捷入口）。
///
/// `id_salt` / `max_width` 等透传槽缺省走 egui 内建默认；可见性档默认
/// [`ScrollViewerScrollBarVisibility::Auto`]（官方默认直译）。
pub struct ScrollViewer {
    direction: Vec2b,
    id_salt: Option<Id>,
    max_width: Option<f32>,
    max_height: Option<f32>,
    min_scrolled_width: Option<f32>,
    min_scrolled_height: Option<f32>,
    auto_shrink: Option<Vec2b>,
    stick_to_bottom: Option<bool>,
    stick_to_right: Option<bool>,
    visibility: ScrollViewerScrollBarVisibility,
}

impl Default for ScrollViewer {
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollViewer {
    /// 新建纵向滚动视图（官方 ScrollView ContentOrientation 默认
    /// Vertical 直译）。
    pub fn new() -> Self {
        Self {
            direction: Vec2b { x: false, y: true },
            id_salt: None,
            max_width: None,
            max_height: None,
            min_scrolled_width: None,
            min_scrolled_height: None,
            auto_shrink: None,
            stick_to_bottom: None,
            stick_to_right: None,
            visibility: ScrollViewerScrollBarVisibility::Auto,
        }
    }

    /// 换向横向滚动视图（条带画视口下缘，箭头在左右端）。
    pub fn horizontal(mut self) -> Self {
        self.direction = Vec2b { x: true, y: false };
        self
    }

    /// 换向双向滚动视图（双条各自直绘、在角部互相让位——模块 doc 坑注
    /// 「双向条角部让位」）。
    pub fn both(mut self) -> Self {
        self.direction = Vec2b { x: true, y: true };
        self
    }

    /// 恢复纵向（构造默认档——链式中途换向回退用）。
    pub fn vertical(mut self) -> Self {
        self.direction = Vec2b { x: false, y: true };
        self
    }

    /// id 源（同时喂 egui ScrollArea 与本件状态 temp——单参数单真源；
    /// 缺省用 egui 内建 "scroll_area" salt 派生，同 ui 内多实例须显式给）。
    pub fn id_salt(mut self, id_salt: impl Into<Id>) -> Self {
        self.id_salt = Some(id_salt.into());
        self
    }

    /// 视口最大宽（egui `max_width` 透传）。
    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = Some(max_width);
        self
    }

    /// 视口最大高（egui `max_height` 透传——弹层列表封顶等场景）。
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = Some(max_height);
        self
    }

    /// 横向滚动区最小宽（egui `min_scrolled_width` 透传）。
    pub fn min_scrolled_width(mut self, min_scrolled_width: f32) -> Self {
        self.min_scrolled_width = Some(min_scrolled_width);
        self
    }

    /// 纵向滚动区最小高（egui `min_scrolled_height` 透传——压平 egui
    /// 默认 64 地板场景，text_edit 迁移随件）。
    pub fn min_scrolled_height(mut self, min_scrolled_height: f32) -> Self {
        self.min_scrolled_height = Some(min_scrolled_height);
        self
    }

    /// 内容小于视口时是否收缩（egui `auto_shrink` 透传，默认 true）。
    pub fn auto_shrink(mut self, auto_shrink: impl Into<Vec2b>) -> Self {
        self.auto_shrink = Some(auto_shrink.into());
        self
    }

    /// 内容增长时粘底（egui `stick_to_bottom` 透传）。
    pub fn stick_to_bottom(mut self, stick: bool) -> Self {
        self.stick_to_bottom = Some(stick);
        self
    }

    /// 内容增长时粘右（egui `stick_to_right` 透传）。
    pub fn stick_to_right(mut self, stick: bool) -> Self {
        self.stick_to_right = Some(stick);
        self
    }

    /// 滚动条可见性档（官方 ScrollBarVisibility 三值直译，默认
    /// [`ScrollViewerScrollBarVisibility::Auto`]）。
    pub fn scroll_bar_visibility(mut self, visibility: ScrollViewerScrollBarVisibility) -> Self {
        self.visibility = visibility;
        self
    }

    /// 渲染（细则见 [`scroll_viewer`] 与模块 doc）。
    pub fn show<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> ScrollViewerOutput<R> {
        let ScrollViewer {
            direction,
            id_salt,
            max_width,
            max_height,
            min_scrolled_width,
            min_scrolled_height,
            auto_shrink,
            stick_to_bottom,
            stick_to_right,
            visibility,
        } = self;
        let p = palette(ui.ctx().theme());
        let enabled = ui.is_enabled();
        let now = ui.input(|i| i.time);

        // auto_shrink 有效值（builder 缺省 = egui 内建默认 Vec2b::TRUE——
        // 透传与收缩后视口重算同源取值，见 shrunk_viewport）
        let auto_shrink = auto_shrink.unwrap_or(Vec2b::TRUE);

        // 内建滚动条恒关（条全自绘——官方「可见性档只管条不管滚动」直译：
        // 本件可见性档只管自绘面，滚动通道恒全开；egui bar 的绘制与交互
        // 全链在 AlwaysHidden 下不跑，wheel/drag 滚动不受影响）
        let mut area =
            ScrollArea::new(direction).scroll_bar_visibility(EguiScrollBarVisibility::AlwaysHidden);
        if let Some(salt) = id_salt {
            area = area.id_salt(salt);
        }
        if let Some(w) = max_width {
            area = area.max_width(w);
        }
        if let Some(h) = max_height {
            area = area.max_height(h);
        }
        if let Some(w) = min_scrolled_width {
            area = area.min_scrolled_width(w);
        }
        if let Some(h) = min_scrolled_height {
            area = area.min_scrolled_height(h);
        }
        area = area.auto_shrink(auto_shrink);
        if let Some(stick) = stick_to_bottom {
            area = area.stick_to_bottom(stick);
        }
        if let Some(stick) = stick_to_right {
            area = area.stick_to_right(stick);
        }

        // 状态 temp（show 前取回——写回通道次帧闭包尾消费需本帧先读；
        // 面积 id 与 egui ScrollArea 同源派生：begin 内
        // `make_persistent_id(id_salt.unwrap_or(IdSalt::new("scroll_area")))`
        // 同式复算，`id_salt` 单喂两处）
        let salt = match id_salt {
            Some(salt) => IdSalt::new(salt),
            None => IdSalt::new("scroll_area"),
        };
        let temp_key = ui.make_persistent_id(salt).with(TEMP_SALT);
        let mut temp: BarTemp = ui
            .ctx()
            .memory(|mem| mem.data.get_temp(temp_key))
            .unwrap_or_default();

        let out = area.show(ui, |ui| {
            let inner = add_contents(ui);
            // 写回通道闭包尾消费（10-ui §6 帧序：帧 N bar 交互存 pending，
            // 帧 N+1 在此 scroll_to_rect_animation——视口等尺寸 rect @
            // content_origin + target 配 Align::Center，spacing 项 ×0 归零
            // 、几何项 lerp(rect)−lerp(visible) = target 归零，offset_target
            // 精确落 target；与内容侧 scroll_to 同帧时 bar 后写覆盖
            // ——last-writer-wins）
            if let Some((target, anim)) = temp.pending.take() {
                let content_origin = ui.min_rect().min;
                let viewport_size = ui.clip_rect().size();
                ui.scroll_to_rect_animation(
                    Rect::from_min_size(content_origin + target, viewport_size),
                    Some(Align::Center),
                    anim,
                );
            }
            inner
        });

        // 视口 = 收缩后矩形（egui `end()` 实际排版矩形——auto_shrink 四分支
        // 表同式重算，见 shrunk_viewport；egui ScrollAreaOutput::inner_rect
        // 是 begin 阶段的收缩前申请矩形，默认 auto_shrink 下与排版矩形
        // 不等——t8-r1 C1）。条带绘制 / 命中带 / 溢出判定 / 输出面
        // inner_rect 统一以此为基准：条贴载体边缘而非宿主可用区边缘。
        let viewport = shrunk_viewport(out.inner_rect, direction, auto_shrink, out.content_size);

        // 可见性三档分流（溢出判定 = 对应轴 content_size > 视口长）：
        // Auto 溢出才现 / Visible 恒现 / Hidden 不现（连命中带侦测都
        // 不注册——零交互面零 a11y 节点）
        let v_present = direction.y
            && match visibility {
                ScrollViewerScrollBarVisibility::Auto => out.content_size.y > viewport.height(),
                ScrollViewerScrollBarVisibility::Visible => true,
                ScrollViewerScrollBarVisibility::Hidden => false,
            };
        let h_present = direction.x
            && match visibility {
                ScrollViewerScrollBarVisibility::Auto => out.content_size.x > viewport.width(),
                ScrollViewerScrollBarVisibility::Visible => true,
                ScrollViewerScrollBarVisibility::Hidden => false,
            };

        // 滚动活动差分（10-ui §7 三元式前两项：Δclamped_offset ∨
        // velocity ≠ 0——kinetic 衰减期 / scroll_to 推进期 / rubber-band
        // 期 / sticky 内容增长期全走此差分；bar 交互项随命中分流计入）
        let offset = out.state.clamped_offset();
        let scroll_activity = offset != temp.last_offset || out.state.velocity() != Vec2::ZERO;
        if scroll_activity {
            temp.last_scroll_at = Some(now);
        }

        // 双向角部让位（官方 ScrollView 模板 2×2 网格直译——ScrollView.xaml
        // L162-169：纵条只占第 0 行、横条只占第 0 列，角格属 separator）：
        // 两条同在时各自让出另一条的全部占位带（视觉 12 + 视口边距 1 =
        // `SCROLL_BAR_MARGIN + SCROLL_BAR_SIZE`；官方角格 14 含每条四周 1px
        // 内衬，本件规格无此内衬）。箭头位置 / thumb 旅行区 / 命中带都从让位
        // 后的条带基矩形推出；滚动量（max_offset / ±viewport）仍按真实视口长
        // 换算。单条载体不让位（另一条缺席 = 官方对应行 / 列 Collapsed）
        let yield_corner = SCROLL_BAR_MARGIN + SCROLL_BAR_SIZE;
        let bar_v = if h_present {
            Rect::from_min_max(
                viewport.min,
                pos2(viewport.right(), viewport.bottom() - yield_corner),
            )
        } else {
            viewport
        };
        let bar_h = if v_present {
            Rect::from_min_max(
                viewport.min,
                pos2(viewport.right() - yield_corner, viewport.bottom()),
            )
        } else {
            viewport
        };

        // 条带几何（分流与绘制共源——thumb_geometry 探针同式）
        let frame_h = bar_frame(0, bar_h, viewport.width(), out.content_size, offset);
        let frame_v = bar_frame(1, bar_v, viewport.height(), out.content_size, offset);
        // 全隐豁免：Visible 档无溢出 → thin 恒显（10-ui §8「恒显」直译；
        // 溢出载体照走三态机）
        let exempt = [
            h_present
                && visibility == ScrollViewerScrollBarVisibility::Visible
                && frame_h.max_offset <= 0.0,
            v_present
                && visibility == ScrollViewerScrollBarVisibility::Visible
                && frame_v.max_offset <= 0.0,
        ];

        // 条带命中带 interact（条带基矩形上的 16px 带，后注册覆盖带内内容
        // hover——官方 overlay 直译）。thin/expanded 态 click|drag 且不带
        // 可聚焦位（命中分流——官方 Root IsHitTestVisible 直译，thin 态箭头
        // 不可见但可点同此带；官方 ScrollBar IsTabStop=False，条带不进 Tab
        // 焦点链——egui 0.38 的 `Sense::click_and_drag()` 自带可聚焦位，可聚焦
        // 控件会被收进焦点链，须减去 `Sense::focusable_noninteractive()`，
        // 角格命中件同式）；hidden 态降 hover-only（复活侦测通道——不消费
        // 点击，点击穿透到内容）；disabled 降 hover-only（T12）。a11y 单节点
        // 恒注册（hidden 态 Role::ScrollBar 偏离申报在模块坑注）：注册靠下面
        // 的 `widget_info`（内部调 `Context::accesskit_node_builder`，节点不
        // 存在就创建），不靠可聚焦位——减去后节点仍在，只是不带 Focus 动作
        let hbar = h_present.then(|| {
            let band = Rect::from_min_max(
                pos2(bar_h.left(), bar_h.bottom() - SCROLL_BAR_HIT_BAND),
                bar_h.max,
            );
            let sense = if enabled && !temp.bars[0].hidden {
                Sense::click_and_drag() - Sense::focusable_noninteractive()
            } else {
                Sense::hover()
            };
            let resp = ui.interact(band, out.id.with(HBAR_SALT), sense);
            resp.widget_info(|| WidgetInfo::new(Role::ScrollBar));
            resp
        });
        let vbar = v_present.then(|| {
            let band = Rect::from_min_max(
                pos2(bar_v.right() - SCROLL_BAR_HIT_BAND, bar_v.top()),
                bar_v.max,
            );
            let sense = if enabled && !temp.bars[1].hidden {
                Sense::click_and_drag() - Sense::focusable_noninteractive()
            } else {
                Sense::hover()
            };
            let resp = ui.interact(band, out.id.with(VBAR_SALT), sense);
            resp.widget_info(|| WidgetInfo::new(Role::ScrollBar));
            resp
        });

        // 角格命中件（官方模板角格 separator 可命中的直译——ScrollView.xaml
        // L169：背景透明画刷的 Border，最上层、无事件处理）：两条都在且未
        // 禁用时，角格 [R−13, R] × [B−13, B] 注册一个不绘制的命中件——整格
        // 不响应任一条的悬停，点击与拖动不落到下层内容。条全隐后照常注册
        // ——官方 ScrollBar 控件自身有最小宽高 12（ScrollBar_themeresources
        // .xaml L200-202 `MinWidth` / `MinHeight` = ScrollBarSize），全隐态
        // 折叠的只是模板内部的根（同文件 L495-508），控件占位不受影响，角格
        // separator 恒 14×14 可命中——可见性只随两条是否在场
        // （ScrollView.cpp L1709-1713）。以上为静态读档推断，未实机验证。
        // 禁用时不注册：官方禁用态整棵子树不响应输入，本件点击落到同样
        // 禁用的内容——标准控件下效果等价。不注册 a11y 节点（J6）：egui 0.38
        // 的 `Sense::click_and_drag()` 自带可聚焦位，可聚焦控件都会被建无障碍
        // 节点并进 Tab 链（egui-0.38.1 context.rs:1581 `create_widget`「Make sure
        // anything that can receive focus has an AccessKit node」）——减去
        // 可聚焦位才算数；官方角格 separator 是不可聚焦的 Border
        let _corner = (h_present && v_present && enabled).then(|| {
            ui.interact(
                Rect::from_min_max(pos2(bar_h.right(), bar_v.bottom()), viewport.max),
                out.id.with(CORNER_SALT),
                Sense::click_and_drag() - Sense::focusable_noninteractive(),
            )
        });

        // 三态显隐状态机（三计时器编排——10-ui §3 转移表 T1-T7；机内
        // contains 走命中面语义——弹层覆盖时条不响应指针）。命中余量交叠：
        // 两条命中带各比视觉条带宽 3px（内容侧余量），让位后在角内缘交叠
        // 3×3（[R−16, R−13] × [B−16, B−13]）——矩形命中带做不出 L 形，这片
        // 归纵条（后注册，与按压命中同口径）：指针同时在两条命中矩形内时
        // 只算纵条
        let v_contains = vbar.as_ref().is_some_and(|r| r.contains_pointer());
        let contains = [
            hbar.as_ref().is_some_and(|r| r.contains_pointer()) && !v_contains,
            v_contains,
        ];
        advance_state_machine(
            &mut temp,
            now,
            [h_present, v_present],
            enabled,
            exempt,
            contains,
        );

        // 命中分流 + 按住重复 + 拖动目标换算（10-ui §5——按下/拖动/重复
        // tick 计入滚动活动；横条先路由，纵条后路由——命中余量交叠片归纵条
        // 口径）
        let pointer = ui.input(|i| i.pointer.latest_pos());
        route_press(&mut temp, 0, &frame_h, hbar.as_ref(), pointer, now);
        route_press(&mut temp, 1, &frame_v, vbar.as_ref(), pointer, now);

        // 帧步驱动（动画在飞每帧 request_repaint / 计时锚只预约未来时刻
        // ——见 request_bar_repaint；全闲置零请求防空转）
        let drag_any = temp.bars.iter().any(|b| b.drag.is_some());
        let gate = drag_any || contains[0] || contains[1];
        request_bar_repaint(ui, &temp, now, gate, exempt, [h_present, v_present]);

        // 箭头双态标记（pressed/hovered 色档——F1/F2 落地面；判定随命中
        // 带响应 + 指针落点分流，hidden 态恒 rest）
        let h_arrows = arrow_states(hbar.as_ref(), 0, pointer, &temp);
        let v_arrows = arrow_states(vbar.as_ref(), 1, pointer, &temp);

        // 条绘制（纵条后画）；绘制读插值宽/透明度（T2 静态几何换动态因子，
        // 管线零改动）
        if hbar.is_some() {
            paint_bar_h(
                ui,
                &BarPaint {
                    p,
                    enabled,
                    bar: bar_h,
                    viewport_len: viewport.width(),
                    content_len: out.content_size.x,
                    offset: offset.x,
                    width: temp.bars[0].width.value,
                    fade: temp.bars[0].fade.value,
                    opacity: temp.bars[0].opacity.value,
                    dec: h_arrows.0,
                    inc: h_arrows.1,
                },
            );
        }
        if vbar.is_some() {
            paint_bar_v(
                ui,
                &BarPaint {
                    p,
                    enabled,
                    bar: bar_v,
                    viewport_len: viewport.height(),
                    content_len: out.content_size.y,
                    offset: offset.y,
                    width: temp.bars[1].width.value,
                    fade: temp.bars[1].fade.value,
                    opacity: temp.bars[1].opacity.value,
                    dec: v_arrows.0,
                    inc: v_arrows.1,
                },
            );
        }

        // 状态 temp 回写（last_offset 供次帧滚动差分）
        temp.last_offset = offset;
        ui.ctx()
            .memory_mut(|mem| mem.data.insert_temp(temp_key, temp));

        ScrollViewerOutput {
            inner: out.inner,
            id: out.id,
            content_size: out.content_size,
            inner_rect: viewport,
            state: out.state,
            vbar,
            hbar,
        }
    }
}

/// 收缩后视口（egui `Prepared::end()` 四分支表同式重算——egui-0.38.1
/// `scroll_area.rs:1291-1297`）。egui `ScrollAreaOutput::inner_rect` 是
/// `begin()` 的申请矩形（`end()` 之前取走），实际排版用的是按下表重算
/// 的矩形，且 `State` 不公开它——本件按同表重算（t8-r1 C1）：
///
/// | 方向 \\ auto_shrink | true（收缩） | false（钉满） |
/// |---|---|---|
/// | 滚动轴 | min(申请, 内容)——内容不足即收到内容长 | 申请矩形原样（空白留在区内） |
/// | 非滚动轴 | 随内容（expand/contract 贴合内容） | max(申请, 内容)（扩到容下内容） |
///
/// `requested` 须是 egui `inner_rect` 原值（`min_scrolled_size` 地板已在
/// `begin()` 施加——重算输入与 egui `end()` 逐字同源；内建 bar 恒关
/// → bar 占位 0，收缩后 inner == outer）。左上角恒 = 申请矩形左上角。
fn shrunk_viewport(
    requested: Rect,
    direction: Vec2b,
    auto_shrink: Vec2b,
    content_size: Vec2,
) -> Rect {
    let mut size = requested.size();
    for d in 0..2 {
        size[d] = match (direction[d], auto_shrink[d]) {
            (true, true) => size[d].min(content_size[d]),
            (true, false) => size[d],
            (false, true) => content_size[d],
            (false, false) => size[d].max(content_size[d]),
        };
    }
    Rect::from_min_size(requested.min, size)
}

/// Fluent 滚动视图薄函数（纵向 + [`ScrollViewerScrollBarVisibility::Auto`]
/// 的官方默认形态便捷入口）。
///
/// 封装 egui [`egui::ScrollArea`]（内建滚动条恒关）+ 自绘 Fluent 滚动
/// 条（track / thumb / 双箭头钮三段、shy 双形态三态显隐、官方时序编排）
/// ——滚动手感（wheel / drag / kinetic / scroll_to）全链 egui 原生保留。
/// 布局全浮零占位（条浮于内容右/下缘内侧——消费方建议自留 16px 边距
/// 防交互内容被遮）。
///
/// 程序滚动：调用方在内容闭包内直调 `ui.scroll_to_rect_animation`（或
/// `Response::scroll_to_me` 等同族）——条随 offset 差分自动跟随，无需
/// 感知本件状态。
pub fn scroll_viewer<R>(
    ui: &mut Ui,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> ScrollViewerOutput<R> {
    ScrollViewer::new().show(ui, add_contents)
}

// ---- 行为域（三态机编排 + 命中分流 + 按住重复 + 写回目标换算——10-ui
//      §3/§5/§6/§7 权威表直译；与绘制面只经 BarPaint 因子解耦）----

/// 单条带单帧几何快照（命中分流与豁免判定共源——thumb_geometry 探针
/// 同式，绘制面独立重算同值）。
struct BarFrame {
    /// 条带基矩形（双向载体在角部让出另一条占位带后的矩形——箭头区 / thumb
    /// 旅行区判定基准：`[0]` 横 = [left, bar.right] 贴下缘、`[1]` 纵 = 贴右缘
    /// × [top, bar.bottom]）
    bar: Rect,
    /// 滚动视口沿轴长（滚动量换算——不随角部让位缩短）
    viewport_len: f32,
    /// 最大滚动量（content − viewport 下限 0）
    max_offset: f32,
    /// 旅行区长（条带长 − 2×箭头钮）
    track_len: f32,
    /// thumb 长（min 30 钳制后）
    thumb_len: f32,
    /// thumb 旅行位（offset 钳 [0, max_offset] 后按比例换算）
    thumb_pos: f32,
    /// 对轴当前偏移（clamped）
    offset: f32,
    /// 另一轴当前偏移（写回 pending 向量的非滚动轴分量——delta 0 无扰）
    other_offset: f32,
}

/// 条带几何（`d` = 0 横 / 1 纵；`bar` = 条带基矩形、`viewport_len` = 滚动
/// 视口沿轴长——两者在双向载体角部让位后不等长）
fn bar_frame(d: usize, bar: Rect, viewport_len: f32, content_size: Vec2, offset: Vec2) -> BarFrame {
    let (content_len, offset, other_offset) = match d {
        0 => (content_size.x, offset.x, offset.y),
        _ => (content_size.y, offset.y, offset.x),
    };
    let max_offset = (content_len - viewport_len).max(0.0);
    let bar_len = match d {
        0 => bar.width(),
        _ => bar.height(),
    };
    let track_len = bar_len - 2.0 * SCROLL_ARROW_SIZE;
    let (thumb_len, thumb_pos) =
        thumb_geometry(offset, max_offset, viewport_len, content_len, track_len);
    BarFrame {
        bar,
        viewport_len,
        max_offset,
        track_len,
        thumb_len,
        thumb_pos,
        offset,
        other_offset,
    }
}

/// 三态显隐状态机推进（10-ui §3 转移表 T1-T7 直译——三计时器 0.4s 展开
/// / 0.5s 收回 / 2.0s 全隐 + hidden 复活双通道 + T7 驻留门禁 + 插值锚
/// 接线；分轴推进——M4 裁定 a，两 ScrollBar 独立 VisualState）。
///
/// 调用时序约束：滚动活动差分已重锚 `last_scroll_at`（活动帧判定 T6 时
/// clock 恒未到点——同帧活动防同帧全隐；hidden 复活的「滚动活动」通道
/// 由此达成，机内不再单设参数）。
fn advance_state_machine(
    temp: &mut BarTemp,
    now: f64,
    present: [bool; 2],
    enabled: bool,
    exempt: [bool; 2],
    contains: [bool; 2],
) {
    // 按压压制：任一条被按住（按压 / 拖动——官方按下即 CapturePointer
    // 〔Thumb_Partial.cpp L392 / ScrollBar_Partial.cpp L595〕，捕获期「only
    // that object receives pointer input events」），其余条按「指针不在带内」
    // 处理——拖 thumb 或按箭头滑过另一条区域，不会把另一条带展开；被按的
    // 条自己不变
    let held = [
        temp.bars[0].down_last || temp.bars[0].drag.is_some(),
        temp.bars[1].down_last || temp.bars[1].drag.is_some(),
    ];
    let held_any = held[0] || held[1];
    // 「指针在带内」判定（dwell / contract 锚的输入）= contains ∧ enabled ∧ 在场
    // ∧ ¬(另一条按压中)——禁用视同指针离带（官方 OnIsEnabledChanged 清
    // m_isPointerOver、ConsciousStates 分派 Expanded 需 isEnabled——禁用后不
    // 保持展开，走 T4/T5 的 0.5s 收回通道；T7 门禁仍按原始 contains 判，
    // 禁用带内驻留同样不进全隐）
    let in_band = [
        present[0] && contains[0] && enabled && !(held_any && !held[0]),
        present[1] && contains[1] && enabled && !(held_any && !held[1]),
    ];
    // 离带边沿重锚：上帧在带、本帧不在 → 重锚 2s 全隐计时。官方离带时刻重起
    // 全隐倒计时（老代 ScrollViewer 离带 → NoIndicator 转换 2 秒；新代
    // ScrollView 离带 → HideIndicatorsAfterDelay），没有「过期残钟、离带即隐」
    // ——残钟已过期的条指针复活再离带，也先走 0.5s 收回、满 2s 才隐。只对
    // 已有计时的条生效：从未滚动过的条离带后保持细条常备（初始态裁定）
    let left_any = temp
        .bars
        .iter()
        .zip(in_band)
        .any(|(side, h)| side.was_hovered && !h);
    if left_any && temp.last_scroll_at.is_some() {
        temp.last_scroll_at = Some(now);
    }
    // T6/T7 门禁：指针在任一带内 ∨ 拖动中不进全隐——与官方一致（指示条
    // 显示动画完成后光标在任一条上官方就不自动隐藏；出入只在条交互结束
    // 路径——坑注「指针驻留不进全隐」在模块 doc）
    let drag_any = temp.bars.iter().any(|b| b.drag.is_some());
    let gate = drag_any || contains[0] || contains[1];
    // T6 判定式：now − last_scroll_at ≥ 2.0 ∧ 门禁不成立
    let clock_expired = temp
        .last_scroll_at
        .is_some_and(|t0| now - t0 >= f64::from(SCROLL_HIDE_DELAY_SECS));

    for d in 0..2 {
        if !present[d] {
            // 缺席条状态清零（档位/溢出变化防残态复活）
            temp.bars[d] = BarSide::default();
            continue;
        }
        let side = &mut temp.bars[d];
        // 插值锚推进（宽度 0.167s / 轨道箭头透明度 0.083s / 整条透明度
        // 0.083s——目标变化重锚 from = 当前值）
        side.width.advance(now, SCROLL_WIDTH_ANIM_SECS);
        side.fade.advance(now, ANIM_FADE_SECS);
        side.opacity.advance(now, ANIM_FADE_SECS);

        let hidden_now = clock_expired && !gate && !exempt[d];
        if hidden_now && !side.hidden {
            // T6：全隐转移——整条淡出 + thumb 收回 8（NoIndicator 直译：
            // 0.083s 透明度 + 0.167s 宽度同步）；显示通道与计时通道解耦，
            // 交互态一并清空
            side.hidden = true;
            side.expanded = false;
            side.hover_since = None;
            side.leave_since = None;
            side.drag = None;
            side.repeat_at = None;
            side.repeat_step = None;
            side.repeat_target = None;
            side.was_hovered = false;
            side.width.set_target(SCROLL_BAR_THIN_WIDTH, now);
            side.fade.set_target(0.0, now);
            side.opacity.set_target(0.0, now);
            continue;
        }
        if side.hidden && !hidden_now {
            // T1：hidden 复活双通道（滚动活动 ∨ 指针入带——带 hover-only
            // 侦测）；thin 瞬现无淡入（MouseIndicator Setter 直译）。指针
            // 复活不重锚 2s 计时（10-ui §7 重锚 = 滚动活动专属 + 离带边沿）
            // ——带内驻留由 T7 门禁保显，离带后重锚、满 2s 才隐
            side.hidden = false;
            side.opacity.jump(1.0);
            side.width.jump(SCROLL_BAR_THIN_WIDTH);
            side.fade.jump(0.0);
        }
        if side.hidden {
            side.was_hovered = false;
            continue;
        }

        // dwell / contract 锚（T2-T5 行）
        let hovered = in_band[d];
        side.was_hovered = hovered;
        if hovered {
            if side.leave_since.is_some() {
                // T4：0.5s 内回带——收回取消（expanded 闩保持，不重走
                // 0.4s——ContractBeginTime 延迟直译）
                side.leave_since = None;
            } else if !side.expanded && side.hover_since.is_none() {
                // T2：入带——0.4s 驻留锚（ExpandBeginTime 起始延迟直译）
                side.hover_since = Some(now);
            }
        } else {
            if side.expanded && side.leave_since.is_none() {
                // T4：离带保持 expanded + 启动 0.5s 收回锚
                side.leave_since = Some(now);
            }
            if !side.expanded {
                // T3：驻留未满即离——展开定时取消（未满不走）
                side.hover_since = None;
            }
        }

        // T2 触发：驻留 ≥0.4s → expanded（宽度 8→12 0.167s + 轨道/箭头
        // 透明度 0→1 0.083s 同步起——双动画并发直译）；拖动不豁免 dwell
        // （T8——thin 态按下即拖不立即展开）
        if enabled
            && !side.expanded
            && side
                .hover_since
                .is_some_and(|t0| now - t0 >= f64::from(SCROLL_EXPAND_DELAY_SECS))
        {
            side.expanded = true;
            side.hover_since = None;
            side.width.set_target(SCROLL_BAR_SIZE, now);
            side.fade.set_target(1.0, now);
        }
        // T5 触发：离带 ≥0.5s → thin（宽度 12→8 + 透明度 →0 同步）
        if side.expanded
            && side
                .leave_since
                .is_some_and(|t0| now - t0 >= f64::from(SCROLL_CONTRACT_DELAY_SECS))
        {
            side.expanded = false;
            side.leave_since = None;
            side.width.set_target(SCROLL_BAR_THIN_WIDTH, now);
            side.fade.set_target(0.0, now);
        }
    }
}

/// 写回 pending 向量（滚动轴 = 目标，另一轴 = 当前偏移——非滚动轴分量
/// 与 offset 无关项同减归零；双向两轴各自成立）
fn pending_vec(d: usize, target: f32, other: f32) -> Vec2 {
    let mut v = Vec2::ZERO;
    v[d] = target;
    v[1 - d] = other;
    v
}

/// 命中分流 + 按住重复 + 拖动目标换算（10-ui §5 表直译——thin/expanded
/// 同规则，官方 Root IsHitTestVisible 直译；hidden 态 hover-only 不分流）。
/// 按下/拖动/重复 tick 计入滚动活动（10-ui §7 bar 交互项）。
fn route_press(
    temp: &mut BarTemp,
    d: usize,
    frame: &BarFrame,
    resp: Option<&Response>,
    pointer: Option<Pos2>,
    now: f64,
) {
    let Some(resp) = resp else {
        return;
    };
    if temp.bars[d].hidden {
        // hidden 态带 hover-only：无按压态可续（边沿基准复位防复活后
        // 误判 released）
        temp.bars[d].down_last = false;
        return;
    }
    // 按压判定并入启用项——禁用边沿取消在飞的按压（官方禁用时立即结束拖动，
    // Thumb_Partial.cpp L106-130 OnIsEnabledChanged）。egui 的按压归属按下时
    // 登记、松开才清，不随禁用清除：禁用帧按「已松开」处理，走下面的释放
    // 清理（拖动与按住重复一并停）。已知形态：禁用后不松手直接重新启用，
    // 按压归属仍在，按新按下处理
    let down = resp.is_pointer_button_down_on() && resp.enabled();
    let just_pressed = down && !temp.bars[d].down_last;
    let released = temp.bars[d].down_last && !down;
    temp.bars[d].down_last = down;

    // 释放清理（拖动结束 / 按住重复停止）
    if released {
        temp.bars[d].drag = None;
        temp.bars[d].repeat_at = None;
        temp.bars[d].repeat_step = None;
        temp.bars[d].repeat_target = None;
    }

    // 指针沿轴坐标与旅行区坐标（条带带轴范围 = 条带基矩形沿轴范围——命中带
    // 全高/全宽直译，箭头区在带端 12px）
    let (axis, axis_lo, axis_hi) = match d {
        0 => (pointer.map(|p| p.x), frame.bar.left(), frame.bar.right()),
        _ => (pointer.map(|p| p.y), frame.bar.top(), frame.bar.bottom()),
    };
    let travel = axis.map(|a| a - axis_lo - SCROLL_ARROW_SIZE);

    // 按下分流（落点 → 通道；首发即时——官方 RepeatButton Delay 不载直译）
    let mut jump: Option<f32> = None;
    let mut grab: Option<f32> = None;
    if just_pressed
        && let Some(a) = axis
        && let Some(travel) = travel
    {
        if a < axis_lo + SCROLL_ARROW_SIZE {
            // Decrease 箭头区——Small −（max(1, viewport/8) 下限）
            jump = Some(-small_change(frame.viewport_len));
        } else if a > axis_hi - SCROLL_ARROW_SIZE {
            // Increase 箭头区——Small +
            jump = Some(small_change(frame.viewport_len));
        } else if travel >= frame.thumb_pos && travel <= frame.thumb_pos + frame.thumb_len {
            // thumb rect——拖动 grab 保形（按下不跳、拖动通道无重复）
            grab = Some(travel - frame.thumb_pos);
        } else {
            // thumb 外轨道——Large ±viewport（点击位在 thumb 减/增侧定向）
            let dir = if travel < frame.thumb_pos { -1.0 } else { 1.0 };
            jump = Some(dir * frame.viewport_len);
        }
    }

    // 拖动每帧目标换算（grab 保形 + 端部钳制；travel_len 负值边缘钳制
    // ——t2-r1 M5；`ScrollAnimation::none()` 直动，官方 ScrollTo(Disabled)
    // 1:1 直译）
    let mut drag_target: Option<f32> = None;
    if down
        && let Some(grab_off) = temp.bars[d].drag
        && let Some(travel) = travel
    {
        let span = frame.track_len.max(0.0);
        let travel_len = (frame.track_len - frame.thumb_len).max(0.0);
        let new_pos = (travel - grab_off).clamp(0.0, span);
        drag_target = Some(if travel_len > 0.0 {
            (new_pos / travel_len * frame.max_offset).clamp(0.0, frame.max_offset)
        } else {
            0.0
        });
    }

    // 按住重复 tick（首发后每 SCROLL_REPEAT_SECS 累进一跳——target ±
    // change 后再钳制；独立累进基防写回一帧滞后重计）
    let mut tick_target: Option<f32> = None;
    let mut tick_repeat_at: Option<f64> = None;
    if down
        && let Some(step) = temp.bars[d].repeat_step
        && let Some(base) = temp.bars[d].repeat_target
        && let Some(mut ra) = temp.bars[d].repeat_at
        && now >= ra
    {
        let mut base = base;
        let mut jumped = false;
        while now >= ra {
            base = (base + step).clamp(0.0, frame.max_offset);
            ra += SCROLL_REPEAT_SECS;
            jumped = true;
        }
        if jumped {
            tick_target = Some(base);
            tick_repeat_at = Some(ra);
        }
    }

    // 落盘（写回 pending + 滚动活动重锚）
    if let Some(g) = grab {
        temp.bars[d].drag = Some(g);
    }
    if let Some(delta) = jump {
        let base = (frame.offset + delta).clamp(0.0, frame.max_offset);
        temp.bars[d].repeat_step = Some(delta);
        temp.bars[d].repeat_target = Some(base);
        temp.bars[d].repeat_at = Some(now + SCROLL_REPEAT_SECS);
        temp.pending = Some((
            pending_vec(d, base, frame.other_offset),
            ScrollAnimation::default(),
        ));
        temp.last_scroll_at = Some(now);
    }
    if let Some(target) = drag_target {
        temp.pending = Some((
            pending_vec(d, target, frame.other_offset),
            ScrollAnimation::none(),
        ));
        temp.last_scroll_at = Some(now);
    }
    if let Some(target) = tick_target {
        temp.bars[d].repeat_target = Some(target);
        temp.bars[d].repeat_at = tick_repeat_at;
        temp.pending = Some((
            pending_vec(d, target, frame.other_offset),
            ScrollAnimation::default(),
        ));
        temp.last_scroll_at = Some(now);
    }
}

/// 箭头双态标记 (pressed, hovered) × (Decrease, Increase)（F1/F2 落地面
/// ——判定随命中带响应 + 指针落点；hidden 态恒 rest；disabled 下 egui 不置
/// hovered 旗，按压标记随禁用取消——与 [`route_press`] 同口径，天然 rest）
fn arrow_states(
    resp: Option<&Response>,
    d: usize,
    pointer: Option<Pos2>,
    temp: &BarTemp,
) -> ((bool, bool), (bool, bool)) {
    let Some(resp) = resp else {
        return ((false, false), (false, false));
    };
    if temp.bars[d].hidden {
        return ((false, false), (false, false));
    }
    // 按压标记并入启用项（禁用取消在飞的按压——route_press 同口径）
    let down = resp.is_pointer_button_down_on() && resp.enabled();
    let hovered = resp.hovered();
    let in_region = |inc: bool| {
        pointer.is_some_and(|p| {
            let (a, lo, hi) = match d {
                0 => (p.x, resp.rect.left(), resp.rect.right()),
                _ => (p.y, resp.rect.top(), resp.rect.bottom()),
            };
            if inc {
                a > hi - SCROLL_ARROW_SIZE
            } else {
                a < lo + SCROLL_ARROW_SIZE
            }
        })
    };
    let dec = (down && in_region(false), hovered && in_region(false));
    let inc = (down && in_region(true), hovered && in_region(true));
    (dec, inc)
}

/// 帧步驱动（两条通道）：
/// - **动画锚在飞 → 每帧 `request_repaint()`**（立即重画，下一帧接着推进插值
///   ——toggle_switch / combo_box 等兄弟控件同纪律）。egui 与 eframe 默认
///   「有输入或被请求才重画」：不逐帧请求，无输入的宿主里 0.083s 淡入淡出
///   一个中间帧都没有、每次转换晚约 83ms 才可见（gallery 的常驻进度条会把
///   它盖住，消费方应用没有这个条件）；
/// - **计时锚 → `request_repaint_after` 只预约未来时刻**（三计时器 + 按住重复
///   tick——popup 延迟编排先例）。闲置零请求防空转：到点已过的锚一律不排——
///   排过去时刻经 `(at − now).max(0)` = 0 → 等于每帧请求立即重画、每帧重发
///   自我维持（t4-r2 I1 修复判据——全隐稳态零请求）。
///
/// 收敛帧：`advance` 清锚后不再请求立即重画；egui 的 outstanding 记账让该帧
/// 本身再报一次零延时，次帧起回到计时通道。
fn request_bar_repaint(
    ui: &Ui,
    temp: &BarTemp,
    now: f64,
    gate: bool,
    exempt: [bool; 2],
    present: [bool; 2],
) {
    // 通道一：动画锚在飞——逐帧立即重画（缺席条状态已清零，锚只在在场条上）
    let animating = temp.bars.iter().zip(present).any(|(side, p)| {
        p && (side.width.in_flight() || side.fade.in_flight() || side.opacity.in_flight())
    });
    if animating {
        ui.request_repaint();
    }
    // 通道二：计时锚只排未来时刻
    let mut at = f64::INFINITY;
    for d in 0..2 {
        if !present[d] {
            continue;
        }
        let side = &temp.bars[d];
        if side.hidden {
            continue;
        }
        // 计时锚只排未来时刻（同型排查 t4-r2 I1）：到点已过的锚若滞留，
        // 排过去时刻等于每帧请求立即重画。现役不变量下两锚到点即被消费
        // 或清掉（dwell：T2 触发 / T3 离带清，禁用视同离带；contract：
        // 「Some ⇒ expanded ∧ T5 同帧消费」），守卫是防御性冗余
        if !side.expanded
            && let Some(t0) = side.hover_since
            && now < t0 + f64::from(SCROLL_EXPAND_DELAY_SECS)
        {
            at = at.min(t0 + f64::from(SCROLL_EXPAND_DELAY_SECS));
        }
        if let Some(t0) = side.leave_since
            && now < t0 + f64::from(SCROLL_CONTRACT_DELAY_SECS)
        {
            at = at.min(t0 + f64::from(SCROLL_CONTRACT_DELAY_SECS));
        }
        if let Some(ra) = side.repeat_at {
            at = at.min(ra);
        }
    }
    // 全隐计时到点（T6——门禁成立 / 全豁免时无到点面）。只排未来时刻
    // （t4-r2 I1）：hidden 已达成稳态下 last_scroll_at 保持 Some（T6 转移
    // 不清锚）而到点已过——不设守卫则每帧排过去时刻 asap 重绘空转
    let hideable = present[0] && !exempt[0] || present[1] && !exempt[1];
    if !gate
        && hideable
        && let Some(t0) = temp.last_scroll_at
        && now < t0 + f64::from(SCROLL_HIDE_DELAY_SECS)
    {
        at = at.min(t0 + f64::from(SCROLL_HIDE_DELAY_SECS));
    }
    if at.is_finite() {
        ui.ctx()
            .request_repaint_after(Duration::from_secs_f64((at - now).max(0.0)));
    }
}

// ---- 探针（pub(crate) 纯函数 + 模块内单测——绘制路径消费防「断言绿而
//      绘制缺席」盲区，pips viewport_offset 方案甲同型）----

/// thumb 几何公式（官方 thumb 长度/位置式纯函数探针）：
/// `thumb_len = max(MIN_LENGTH, track_len × viewport_len / content_len)`、
/// `thumb_pos = travel_len × (offset / max_offset)`（offset 先钳
/// [0, max_offset]——rubber-band 期用 clamped_offset 读值）；带上界防御
/// `max_offset ≤ 0 → (track_len, 0)` 满长贴头（无溢出 / 除零防御）。
pub(crate) fn thumb_geometry(
    offset: f32,
    max_offset: f32,
    viewport_len: f32,
    content_len: f32,
    track_len: f32,
) -> (f32, f32) {
    if max_offset <= 0.0 {
        return (track_len, 0.0);
    }
    let thumb_len = (track_len * viewport_len / content_len).max(SCROLL_BAR_THUMB_MIN_LENGTH);
    let travel_len = track_len - thumb_len;
    let thumb_pos = travel_len * (offset.clamp(0.0, max_offset) / max_offset);
    (thumb_len, thumb_pos)
}

/// SmallChange 步进档（官方 `SmallChange(max(1.0, viewportLength /
/// s_defaultViewportToSmallChangeRatio))` 直译——max(1,…) 下限；消费位 =
/// 箭头命中分流 [`route_press`]）
pub(crate) fn small_change(viewport_len: f32) -> f32 {
    (viewport_len / SCROLL_SMALL_CHANGE_DIVISOR).max(1.0)
}

/// 箭头前景色档三分支（判定序 disabled → pressed → hovered → rest 家族
/// 总则；官方箭头模板前景三键直译——rest/pressed·hovered/disabled）：
/// rest → `scrollbar_fg` / pressed·hovered → `scrollbar_fg_active` /
/// disabled → `scrollbar_fg_disabled`。
pub(crate) fn arrow_glyph_color(
    p: &Palette,
    disabled: bool,
    pressed: bool,
    hovered: bool,
) -> Color32 {
    if disabled {
        p.scrollbar_fg_disabled
    } else if pressed || hovered {
        p.scrollbar_fg_active
    } else {
        p.scrollbar_fg
    }
}

/// 箭头底色档三分支（判定序同上；官方箭头模板底三键直译——rest 透明 /
/// hover Subtle Secondary over track 收敛 / pressed ControlStrong 同
/// thumb 色直填 / disabled 透明）：rest·disabled → None / hovered →
/// `scrollbar_button_hover_bg` / pressed → `scrollbar_fg` 槽直填。
pub(crate) fn arrow_bg_color(
    p: &Palette,
    disabled: bool,
    pressed: bool,
    hovered: bool,
) -> Option<Color32> {
    if disabled {
        None
    } else if pressed {
        Some(p.scrollbar_fg)
    } else if hovered {
        Some(p.scrollbar_button_hover_bg)
    } else {
        None
    }
}

// ---- 条绘制（静态管线 + 行为域因子换装——宽度/透明度走三态机插值
//      值，管线几何零改动；alpha 直乘只乘 alpha 通道）----

/// 条带绘制入参（三态机插值因子 + 箭头双态标记——show 组装，横纵
/// 共用一参）
struct BarPaint<'p> {
    p: &'p Palette,
    enabled: bool,
    /// 条带基矩形（双向载体在角部让出另一条占位带——几何基准）
    bar: Rect,
    /// 滚动视口沿轴长（thumb 长度式的视口项——不随角部让位缩短）
    viewport_len: f32,
    content_len: f32,
    offset: f32,
    /// thumb 宽度插值值（8..12——thin=8 / expanded=12）
    width: f32,
    /// 轨道/箭头透明度因子（0..1——expanded 淡入淡出；0 = 不绘）
    fade: f32,
    /// 整条透明度因子（0..1——hidden 通道；0 = 不绘）
    opacity: f32,
    /// (Decrease, Increase) × (pressed, hovered)
    dec: (bool, bool),
    inc: (bool, bool),
}

/// alpha 因子直乘（egui Color32 预乘存储：`gamma_multiply` 是全字节同乘
/// f（预乘 RGB + alpha）= 预乘 alpha 衰减的正确形式，非二次衰减——原注
/// 释「连 RGB 同缩、预乘渲染下二次衰减」表述反置，t4-r2 M1 勘正；本函
/// 数现役消费点全部恒 α=255，此域内只乘 alpha 与全乘 f 精确等价、行为
/// 正确；前提失效面 = 未来消费位传半透明色（α≠255）：unmultiplied 入口
/// 会把预乘字节再乘 α/255 成真二次衰减，届时应改用 `gamma_multiply`）
fn fade_color(c: Color32, factor: f32) -> Color32 {
    let [r, g, b, a] = c.to_array();
    Color32::from_rgba_unmultiplied(r, g, b, (a as f32 * factor).round() as u8)
}

/// 纵向条绘制（条带落位 [R−13, R−1] / thumb 插值宽几何圆角 3 / 轨道满
/// 条带高圆角 6 / 双箭头绘制与色档）：thin 态仅 thumb（宽 8 @ x+2——
/// TranslateTransform X=2 直译）；expanded 态 thumb 满宽 12 + 轨道 +
/// 双箭头（淡入淡出随 fade 因子；thin 态箭头不可见但可点——命中分流
/// 在带级不在此）。纵向 = 条带贴条带基矩形右缘、满基矩形高（双向载体
/// 基矩形已在角部让位）。
fn paint_bar_v(ui: &Ui, s: &BarPaint<'_>) {
    if s.opacity <= 0.0 {
        return;
    }
    let p = s.p;
    // 条带视觉区 x = [R − MARGIN − SIZE, R − MARGIN]（命中带仅侦测面，
    // 绘制坐标全由视觉区承载）
    let visual = Rect::from_min_max(
        pos2(
            s.bar.right() - SCROLL_BAR_MARGIN - SCROLL_BAR_SIZE,
            s.bar.top(),
        ),
        pos2(s.bar.right() - SCROLL_BAR_MARGIN, s.bar.bottom()),
    );
    let track_len = s.bar.height() - 2.0 * SCROLL_ARROW_SIZE;
    let max_offset = (s.content_len - s.viewport_len).max(0.0);
    let (thumb_len, thumb_pos) = thumb_geometry(
        s.offset,
        max_offset,
        s.viewport_len,
        s.content_len,
        track_len,
    );

    if s.fade > 0.0 {
        // 轨道满条带高（端部贴箭头外缘不缩短），圆角 6 = thumb 同角 ×2
        // 官方 converter 口径
        ui.painter().rect_filled(
            visual,
            CornerRadius::same(SCROLL_BAR_CORNER_RADIUS * 2),
            fade_color(p.scrollbar_track_bg, s.fade * s.opacity),
        );
    }

    // thumb：宽随插值值（8..12）线性换位（thin 偏移 THUMB_OFFSET 2 /
    // expanded 0——offset × (SIZE − w)/(SIZE − THIN) 线性补间）；圆角 3；
    // 旅行区 y = [top+12, bottom−12]。禁用不画（官方 thumb 模板 Disabled 态
    // 把 thumb 淡到不可见——[SB-R] L394-426）
    let thumb_x = SCROLL_BAR_THUMB_OFFSET
        * ((SCROLL_BAR_SIZE - s.width) / (SCROLL_BAR_SIZE - SCROLL_BAR_THIN_WIDTH));
    let thumb_rect = Rect::from_min_size(
        pos2(
            visual.left() + thumb_x,
            visual.top() + SCROLL_ARROW_SIZE + thumb_pos,
        ),
        vec2(s.width, thumb_len),
    );
    if s.enabled {
        ui.painter().rect_filled(
            thumb_rect,
            CornerRadius::same(SCROLL_BAR_CORNER_RADIUS),
            fade_color(p.scrollbar_fg, s.opacity),
        );
    }

    if s.fade > 0.0 {
        // 双箭头 12×12（条带两端；字形朝 thumb 侧偏 4 非几何居中——
        // 官方钮内 margin 四键直译；色档走探针分派 + fade·opacity 直乘）
        let dec_rect = Rect::from_min_max(
            pos2(visual.left(), visual.top()),
            pos2(visual.right(), visual.top() + SCROLL_ARROW_SIZE),
        );
        let inc_rect = Rect::from_min_max(
            pos2(visual.left(), visual.bottom() - SCROLL_ARROW_SIZE),
            pos2(visual.right(), visual.bottom()),
        );
        let glyph_x = visual.left() + (SCROLL_ARROW_SIZE - SCROLL_ARROW_GLYPH_SIZE) * 0.5;
        let dec_slot = Rect::from_min_size(
            pos2(glyph_x, dec_rect.top() + SCROLL_ARROW_GLYPH_MARGIN),
            vec2(SCROLL_ARROW_GLYPH_SIZE, SCROLL_ARROW_GLYPH_SIZE),
        );
        let inc_slot = Rect::from_min_size(
            pos2(glyph_x, inc_rect.top()),
            vec2(SCROLL_ARROW_GLYPH_SIZE, SCROLL_ARROW_GLYPH_SIZE),
        );
        let alpha = s.fade * s.opacity;
        paint_arrow(
            ui,
            p,
            dec_rect,
            dec_slot,
            icons::icon::SCROLL_ARROW_UP,
            !s.enabled,
            s.dec.0,
            s.dec.1,
            alpha,
        );
        paint_arrow(
            ui,
            p,
            inc_rect,
            inc_slot,
            icons::icon::SCROLL_ARROW_DOWN,
            !s.enabled,
            s.inc.0,
            s.inc.1,
            alpha,
        );
    }
}

/// 横向条绘制（几何轴互换——条带画视口下缘、箭头在左右端、thumb 横向
/// 旅行；官方五列 HorizontalRoot 对位）。横向 = 条带贴条带基矩形下缘、
/// 满基矩形宽（双向载体基矩形已在角部让位）。
fn paint_bar_h(ui: &Ui, s: &BarPaint<'_>) {
    if s.opacity <= 0.0 {
        return;
    }
    let p = s.p;
    // 条带视觉区 y = [B − MARGIN − SIZE, B − MARGIN]
    let visual = Rect::from_min_max(
        pos2(
            s.bar.left(),
            s.bar.bottom() - SCROLL_BAR_MARGIN - SCROLL_BAR_SIZE,
        ),
        pos2(s.bar.right(), s.bar.bottom() - SCROLL_BAR_MARGIN),
    );
    let track_len = s.bar.width() - 2.0 * SCROLL_ARROW_SIZE;
    let max_offset = (s.content_len - s.viewport_len).max(0.0);
    let (thumb_len, thumb_pos) = thumb_geometry(
        s.offset,
        max_offset,
        s.viewport_len,
        s.content_len,
        track_len,
    );

    if s.fade > 0.0 {
        ui.painter().rect_filled(
            visual,
            CornerRadius::same(SCROLL_BAR_CORNER_RADIUS * 2),
            fade_color(p.scrollbar_track_bg, s.fade * s.opacity),
        );
    }

    // thumb：高随插值值（8..12）线性换位（thin 偏移 THUMB_OFFSET 2 /
    // expanded 0——同纵条补间式）；旅行区 x = [left+12, right−12]。禁用不画
    // （同纵条）
    let thumb_y = SCROLL_BAR_THUMB_OFFSET
        * ((SCROLL_BAR_SIZE - s.width) / (SCROLL_BAR_SIZE - SCROLL_BAR_THIN_WIDTH));
    let thumb_rect = Rect::from_min_size(
        pos2(
            visual.left() + SCROLL_ARROW_SIZE + thumb_pos,
            visual.top() + thumb_y,
        ),
        vec2(thumb_len, s.width),
    );
    if s.enabled {
        ui.painter().rect_filled(
            thumb_rect,
            CornerRadius::same(SCROLL_BAR_CORNER_RADIUS),
            fade_color(p.scrollbar_fg, s.opacity),
        );
    }

    if s.fade > 0.0 {
        // 左 Decrease / 右 Increase（字形横向占位随 margin：左钮 [4,12]、
        // 右钮 [0,8]；纵向居中 [2,10]）
        let dec_rect = Rect::from_min_max(
            pos2(visual.left(), visual.top()),
            pos2(visual.left() + SCROLL_ARROW_SIZE, visual.bottom()),
        );
        let inc_rect = Rect::from_min_max(
            pos2(visual.right() - SCROLL_ARROW_SIZE, visual.top()),
            pos2(visual.right(), visual.bottom()),
        );
        let glyph_y = visual.top() + (SCROLL_ARROW_SIZE - SCROLL_ARROW_GLYPH_SIZE) * 0.5;
        let dec_slot = Rect::from_min_size(
            pos2(dec_rect.left() + SCROLL_ARROW_GLYPH_MARGIN, glyph_y),
            vec2(SCROLL_ARROW_GLYPH_SIZE, SCROLL_ARROW_GLYPH_SIZE),
        );
        let inc_slot = Rect::from_min_size(
            pos2(inc_rect.left(), glyph_y),
            vec2(SCROLL_ARROW_GLYPH_SIZE, SCROLL_ARROW_GLYPH_SIZE),
        );
        let alpha = s.fade * s.opacity;
        paint_arrow(
            ui,
            p,
            dec_rect,
            dec_slot,
            icons::icon::SCROLL_ARROW_LEFT,
            !s.enabled,
            s.dec.0,
            s.dec.1,
            alpha,
        );
        paint_arrow(
            ui,
            p,
            inc_rect,
            inc_slot,
            icons::icon::SCROLL_ARROW_RIGHT,
            !s.enabled,
            s.inc.0,
            s.inc.1,
            alpha,
        );
    }
}

/// 箭头钮单件绘制（12×12 底色档 + 字形 8px 按压缩放 0.875 瞬切——
/// pips nav_button 手绘 galley 同法；底色档与前景档走 [`arrow_bg_color`]
/// / [`arrow_glyph_color`] 探针分派，绘制路径与单测同源；alpha 因子 =
/// fade·opacity 直乘——expanded 淡入淡出与 hidden 整条淡出合成）。
#[allow(clippy::too_many_arguments)]
fn paint_arrow(
    ui: &Ui,
    p: &Palette,
    rect: Rect,
    glyph_slot: Rect,
    glyph: char,
    disabled: bool,
    pressed: bool,
    hovered: bool,
    alpha: f32,
) {
    if let Some(bg) = arrow_bg_color(p, disabled, pressed, hovered) {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(SCROLL_BAR_CORNER_RADIUS),
            fade_color(bg, alpha),
        );
    }
    let color = fade_color(arrow_glyph_color(p, disabled, pressed, hovered), alpha);
    let font_size = if pressed {
        SCROLL_ARROW_GLYPH_SIZE * SCROLL_ARROW_PRESSED_SCALE
    } else {
        SCROLL_ARROW_GLYPH_SIZE
    };
    let text: WidgetText = icon_text(glyph, font_size).color(color).into();
    let galley = text.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    ui.painter()
        .galley(glyph_slot.center() - galley.size() * 0.5, galley, color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DARK;
    use crate::widgets::progress::key_spline;

    /// A1 thumb 几何三锚（50-plan §3 值前置块逐字——viewport=300、
    /// content=900、track=276、max_offset=600：thumb_len =
    /// max(30, 276×300/900)=92、travel=184）
    #[test]
    fn a1_thumb_geometry_three_anchors() {
        assert_eq!(thumb_geometry(0.0, 600.0, 300.0, 900.0, 276.0), (92.0, 0.0));
        assert_eq!(
            thumb_geometry(300.0, 600.0, 300.0, 900.0, 276.0),
            (92.0, 92.0)
        );
        assert_eq!(
            thumb_geometry(600.0, 600.0, 300.0, 900.0, 276.0),
            (92.0, 184.0)
        );
    }

    /// A2 最小长钳制锚（50-plan §3 逐字——276×300/320=258.75 < 钳制不触
    /// ——len 258.75、travel 17.25；offset=20 → pos 17.25）
    #[test]
    fn a2_thumb_min_length_anchor() {
        assert_eq!(
            thumb_geometry(20.0, 20.0, 300.0, 320.0, 276.0),
            (258.75, 17.25)
        );
    }

    /// A3 无溢出满长锚（50-plan §3 逐字——max_offset ≤ 0 防御分支：
    /// (track_len, 0) 满长贴头；20-api 难点 #12 除零防御同源）
    #[test]
    fn a3_thumb_full_length_no_overflow() {
        assert_eq!(thumb_geometry(0.0, 0.0, 300.0, 300.0, 276.0), (276.0, 0.0));
        assert_eq!(thumb_geometry(0.0, -5.0, 300.0, 295.0, 276.0), (276.0, 0.0));
    }

    /// A4 small_change 双锚（50-plan §3 逐字——300/8 = 37.5；viewport=4
    /// → max(1, 0.5) = 1.0 下限直译）
    #[test]
    fn a4_small_change_anchors() {
        assert_eq!(small_change(300.0), 37.5);
        assert_eq!(small_change(4.0), 1.0);
    }

    /// A5 key_spline 复用四点锚（50-plan §3 逐字——本件消费参数组
    /// (0,0,0,1)，KeySpline "0,0,0,1" 直译，解析式 y=3t^(2/3)−2t 强
    /// ease-out；复用 progress::key_spline 不另立插值器）：0→0.0 /
    /// 0.25→0.6906 / 0.5→0.8899 / 1.0→1.0（±1e-3 牛顿迭代数值容差；
    /// 0/1 早退分支精确）
    #[test]
    fn a5_key_spline_reuse_anchors() {
        assert_eq!(key_spline(0.0, (0.0, 0.0, 0.0, 1.0)), 0.0);
        assert!(
            (key_spline(0.25, (0.0, 0.0, 0.0, 1.0)) - 0.6906).abs() <= 1e-3,
            "0.25 → 0.6906 ±1e-3"
        );
        assert!(
            (key_spline(0.5, (0.0, 0.0, 0.0, 1.0)) - 0.8899).abs() <= 1e-3,
            "0.5 → 0.8899 ±1e-3"
        );
        assert_eq!(key_spline(1.0, (0.0, 0.0, 0.0, 1.0)), 1.0);
    }

    /// A9 收缩后视口四分支表锚（egui-0.38.1 `scroll_area.rs:1291-1297`
    /// 同式——t8-r1 C1 修复面；申请矩形 340×464 @ (8,8)，四支各至少
    /// 一锚 + 左上角恒不动）：横向默认收缩（内容 1200×40）→ 340×40
    /// （滚动轴 min / 非滚动轴随内容）；全钉满 → 340×464（滚动轴原样 /
    /// 非滚动轴 max 不越申请）；纵向默认收缩（内容 36×600）→ 36×464
    /// （非滚动轴随内容 / 滚动轴 min）；纵向横轴钉满 + 宽内容 500 →
    /// 500×464（非滚动轴 max 扩到容下内容）；纵向纵轴钉满 + 短内容
    /// 36×100 → 36×464（滚动轴原样——空白留在区内）
    #[test]
    fn a9_shrunk_viewport_branch_table() {
        let requested = Rect::from_min_size(pos2(8.0, 8.0), vec2(340.0, 464.0));
        let min = requested.min;
        for (direction, auto_shrink, content, want) in [
            (
                Vec2b::new(true, false),
                Vec2b::TRUE,
                vec2(1200.0, 40.0),
                vec2(340.0, 40.0),
            ),
            (
                Vec2b::new(true, false),
                Vec2b::FALSE,
                vec2(1200.0, 40.0),
                vec2(340.0, 464.0),
            ),
            (
                Vec2b::new(false, true),
                Vec2b::TRUE,
                vec2(36.0, 600.0),
                vec2(36.0, 464.0),
            ),
            (
                Vec2b::new(false, true),
                Vec2b::new(false, true),
                vec2(500.0, 600.0),
                vec2(500.0, 464.0),
            ),
            (
                Vec2b::new(false, true),
                Vec2b::new(true, false),
                vec2(36.0, 100.0),
                vec2(36.0, 464.0),
            ),
        ] {
            let got = shrunk_viewport(requested, direction, auto_shrink, content);
            assert_eq!(got.min, min, "左上角恒 = 申请矩形左上角");
            assert_eq!(
                got.size(),
                want,
                "direction={direction:?} auto_shrink={auto_shrink:?} content={content:?}"
            );
        }
    }

    /// B5 箭头前景探针四格（50-plan §3 值前置块逐字——dark 具值锁定，
    /// 判定序 disabled → pressed → hovered → rest 家族总则）：
    /// (F,F,F)→scrollbar_fg(#98999A) / (F,F,T)→_fg_active(#CBCCCC) /
    /// (F,T,*)→_fg_active / (T,*,*)→_fg_disabled(#545658)
    #[test]
    fn b5_arrow_glyph_color_grid() {
        let p = &DARK;
        // (F,F,F) rest → scrollbar_fg #98999A
        assert_eq!(arrow_glyph_color(p, false, false, false), p.scrollbar_fg);
        assert_eq!(
            arrow_glyph_color(p, false, false, false),
            Color32::from_rgb(0x98, 0x99, 0x9A),
            "rest 档 dark #98999A"
        );
        // (F,F,T) hovered → _fg_active #CBCCCC
        assert_eq!(
            arrow_glyph_color(p, false, false, true),
            p.scrollbar_fg_active
        );
        assert_eq!(
            arrow_glyph_color(p, false, false, true),
            Color32::from_rgb(0xCB, 0xCC, 0xCC),
            "hover 档 dark #CBCCCC"
        );
        // (F,T,*) pressed → _fg_active 同槽（含复合档不另立第四值）
        assert_eq!(
            arrow_glyph_color(p, false, true, false),
            p.scrollbar_fg_active
        );
        assert_eq!(
            arrow_glyph_color(p, false, true, true),
            p.scrollbar_fg_active
        );
        // (T,*,*) disabled 盖全序 → _fg_disabled #545658
        assert_eq!(
            arrow_glyph_color(p, true, false, false),
            p.scrollbar_fg_disabled
        );
        assert_eq!(
            arrow_glyph_color(p, true, true, true),
            p.scrollbar_fg_disabled
        );
        assert_eq!(
            arrow_glyph_color(p, true, false, false),
            Color32::from_rgb(0x54, 0x56, 0x58),
            "disabled 档 dark #545658"
        );
    }

    /// B6 箭头底探针四格（50-plan §3 值前置块逐字——Option<Color32>，
    /// light 具值归 T7 复跑）：(F,F,F)→None / (F,F,T)→_button_hover_bg
    /// (#383838) / (F,T,*)→scrollbar_fg(#98999A) / (T,*,*)→None
    #[test]
    fn b6_arrow_bg_color_grid() {
        let p = &DARK;
        // (F,F,F) rest → None 透明
        assert_eq!(arrow_bg_color(p, false, false, false), None);
        // (F,F,T) hovered → _button_hover_bg #383838
        assert_eq!(
            arrow_bg_color(p, false, false, true),
            Some(p.scrollbar_button_hover_bg)
        );
        assert_eq!(
            arrow_bg_color(p, false, false, true),
            Some(Color32::from_rgb(0x38, 0x38, 0x38)),
            "hover 底 dark #383838"
        );
        // (F,T,*) pressed → scrollbar_fg 槽直填 #98999A（含复合档）
        assert_eq!(arrow_bg_color(p, false, true, false), Some(p.scrollbar_fg));
        assert_eq!(arrow_bg_color(p, false, true, true), Some(p.scrollbar_fg));
        // (T,*,*) disabled → None 透明（盖全序）
        assert_eq!(arrow_bg_color(p, true, false, false), None);
        assert_eq!(arrow_bg_color(p, true, true, true), None);
    }
}
