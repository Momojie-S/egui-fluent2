//! Fluent NavigationBar（静态图标导航栏；qfw NavigationBar 直译件——
//! 规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/navigation-bar.md 文档阶段）。
//!
//! **qfw 自有形态——WinUI 3 官方不存在名为 NavigationBar 的控件**（六面
//! 检索证据在档——research A.1），非官方形态件收录（独立控件、零默认
//! 路径侵入——不装不用对既有消费者行为面零影响：palette 零新槽、icons
//! 零新增、spec.rs 零触碰）。形态正源 = qfw navigation_bar.py（vendor
//! 逐行）；色面 / 键盘 / a11y 亲缘锚 = 官方 NavigationView 左 pane 语言
//! （α 口径：布局/几何/堆叠项形态/动效行为跟 qfw，色面/前景/指示器色换
//! 官方——坑注申报色面预期差）。
//!
//! 竖排两区堆叠项侧边栏：图标上、文字下（64×58 项格）+ 左缘 4×24
//! accent 竖胶囊指示器；`selected: Option<usize>` 调用方持（**跨两区
//! 连续索引**：items=[0,n)、footer_items=[n,n+m)——qfw routeKey 全局
//! 单选字典空间直译；初始 None 无选中；Some 越界每帧 clamp 到 n+m−1）；
//! 空两区不渲染不动。`on_invoke(k)` 恒发（含已选中再点、含
//! selectable=false 项、含 footer 项——qfw onClick 槽直连直译）。
//! 内容切换归调用方（本件无内容区——qfw demo 自配 QStackedWidget 同
//! 构）；需要树形层级 / 汉堡开合 pane / 内容区一体容器用
//! [`crate::navigation_view`]。
//!
//! 坑注（设计 review 三轮 + 实现期机制结论，随实现留档）：
//!
//! - **栏宽三数并存收敛**：qfw 源码 48（ctor `resize` 遗传初值）/
//!   64（项格 `setFixedSize` 定宽）/ 72（布局实宽）三数并存不收敛——
//!   本件栏宽为推导值（2×[`NAV_BAR_MARGIN_HORIZONTAL`] +
//!   [`NAV_BAR_ITEM_WIDTH`] = 72），不立栏宽常量（防双真源——NB-5）
//! - **11px 字号落官方字阶 ramp 外**：官方 ramp 九档（12/14/16/18/20/
//!   28/40/68）无 11，qfw 自有值直译住控件旁不进共享字阶（NB-6——与
//!   26px 文字区、58px 项高是配套设计的一组）；图标透明度 0.6 / 存档
//!   0.4 同为 qfw 形态行为（0.4 **不参与绘制**——disabled 弱化由框架
//!   disabled_alpha 单重承载，qfw 仅图标弱化 vs 本库全项弱化的形态差
//!   申报）
//! - **色面是官方语言、非 qfw 色还原**（换系申报）：qfw 原貌 = 选中
//!   文字/图标/指示器三处同染主题色（默认 #009faa 青）+ 强选中块（dark
//!   白 42α / light 纯白——light 纯白在本库白 panel_bg 上不可见）+
//!   pressed 底比 hover 弱一档的反递进档（hover α9 / pressed α6，叠加
//!   色随主题换白/黑）；本件 = 官方 NavigationView 语言（指示器
//!   accent、选中底 Subtle 系、前景恒主色、pressed 官方 Subtle 递进
//!   校正——**随主题两型：dark 下更亮 / light 下更深**）。qfw 的
//!   disabled 选中项有完整选中视觉（三处绘制均不判 enabled），本件裁
//!   定全灰化档（官方 Disabled 态弱化亲缘校正——选中事实由索引与 a11y
//!   selected 通道保持）
//! - **dark 档选中底与 hover 底同值**（同 `hover_bg`——官方选中底 =
//!   Subtle Secondary 与 hover 同源直译）：选中辨识主锚 = 左缘指示器
//!   非底色，勿以底块深浅判选中
//! - **指示器按下收缩瞬切无动画**（qfw paintEvent 即时分支直译）：
//!   y 16→19、高 24→18，释放瞬回；官方亲缘无按下指示器形变——qfw
//!   形态行为保留（NB-8）；圆角 qfw 内部分裂（静态 r2 / 栏级动画
//!   r1.5）收敛 r2 全态恒定
//! - **栏级滑动动画 = squash-stretch 两段式**（qfw ScaleSlideAnimation
//!   Vertical 直译——qfw_animation.py §535-620 上批 segmented vendor 存
//!   档复用）：出段 200ms（顶/底边一钉一扫伸长覆盖两目标间距）+ 入段
//!   400ms（收缩落位），两段衔接几何连续；锚 = per-container Memory 三
//!   元组 `(旧目标项索引, 新目标项索引, 起点时刻)`（segmented 三元组锚
//!   先例 Vertical 改型——核实项 1 定案：索引非几何，布局换算在消费点
//!   重取 item_rects 抗帧间布局漂移），边沿触发（prev 锚 = 上帧 *selected
//!   ——首滑直落 qfw prevItem None 分支直译 / 同值无迁移 / 中断重设 =
//!   停旧锚重设新锚自旧目标几何起步 qfw stop+restart 直译）；动画期目
//!   标项 = 选中底立即显 + 自身指示器不画（isAboutSelected 过渡态直译
//!   ——同一锚双重消费：插值几何绘制 + 过渡态判定）；点击处理前置到绘
//!   制前（T2 语义变更——T1 写回在绘制后换选次帧才见新态，本件同帧锚
//!   在场前提 = 写回前置），调用方程序写回与点击同通道
//!   （`.indicator_animation(false)` 瞬切档：锚不设不消费，换选同帧直
//!   落——qfw setIndicatorAnimationEnabled(False) 分支直译）
//! - **键盘集取自官方亲缘**（qfw Bar 无自定义键盘处理——来源申报）：
//!   ↑/↓ 移焦不换选（官方 SelectionFollowsFocus 默认 Disabled 直译——
//!   与 pivot ←/→ 直接换选语义相反，三件键盘互不套用）、回绕 egui 化
//!   裁定（官方不回绕）、Home/End 移焦首尾（navigation_view 直译）、
//!   Space/Enter 合成点击白得；聚焦项逐帧
//!   `set_focus_lock_filter(vertical_arrows)` 锁竖直方向键（filter
//!   次帧生效）；has_focus 是活读——焦点定位一次性捕获 position
//!   （同帧连跳坑注）
//! - **selectable=false 档与 navigation_view 砍档口径分歧**（坑注互
//!   引）：navigation_view 砍 SelectsOnInvoked 档（其 footer 机制已覆
//!   盖「不选中项」消费面）；本件做（qfw demo 直译消费面在档——Help
//!   项用法；项级语义位）
//! - **footer 项参与选中**（与 navigation_view footer 不参与选中口径
//!   分歧，坑注互引）：qfw 选中语义不分区（BOTTOM 区项可选中——demo
//!   直译）；navigation_view 是树路径空间撞车砍 footer 选中，本件平
//!   列表连续索引无此问题
//! - **越界 clamp 换算申报**：qfw 字典键空间缺键 no-op（setCurrentItem
//!   对不合法键直接返回）；本库索引空间 Some 越界每帧 clamp——两语义
//!   换算申报（clamp 保「Some⇒有效」不变量）
//! - **hover 判定用 contains_pointer**（家族坑注——hovered 集只收点击
//!   命中项）；色面判定序 disabled → pressed → hovered → selected 组合
//!   分支（navigation_view 探针 2 同构）；hover/pressed 块色与图标透
//!   明度切换瞬时（qfw paintEvent 即时分支直译——快照单 run 直拍确定
//!   性前提）
//! - **图标透明度档与前景档正交合成**（qfw 形态行为直译，NB-8 保留项
//!   ）：文字色走官方递进档、图标 alpha 走 qfw 档（未选中 rest/pressed
//!   0.6、hover 全强度、选中恒全强度——qfw 条件第二括号排除
//!   isSelected）；合成通道 = `with_alpha(文字色, alpha)` galley tint
//!   直算（实现期核实项 2 定案：手绘 galley tint 无框架 disabled_alpha
//!   干扰——框架弱化只作用于 disabled Ui 整体，本件 disabled 判定在
//!   项级显式分流，非 disabled 链路 rest 0.6 档无叠加弱化，10-ui 核
//!   实项 2 回填）
//! - **a11y selected 落 Toggled 非 Selected**（egui 0.37 框架 gap——
//!   tab_view/segmented/navigation_view 同口径；kittest 断言走
//!   `accesskit_node().toggled()` 通道）；selectable=false 项落
//!   `Role::Button`（官方 UIA 项恒 ListItem——本库语义化偏离申报：
//!   以 Button 表达「点击即 invoke、无选中参与」）
//! - **指示器/图标手绘无独立 a11y 节点**（家族口径）——几何判定值经
//!   [`indicator_rect`] / [`indicator_pressed_rect`] / [`icon_rect`] /
//!   [`text_rect`] 四探针纯函数锁定（绘制路径消费 + 模块内单测——
//!   segmented 探针方案甲先例）
//! - **压缩档 / selectedIcon 变体 / themeColor 可配置 / SCROLL 滚动区
//!   缓做不做留档**（回补口与数值链在档——overview 非目标节；本件
//!   SCROLL 砍后项超可用高 = 纵向裁剪——家族无滚动基建口径；裁剪
//!   通道 = 父容器 clip rect（CentralPanel 内容区）非栏 rect——紧张
//!   窗下两区互不覆盖由区间距下限托起保证，溢出 footer 才走裁剪）
//! - **返回栈缺失申报**：qfw Bar 的 `history = qrouter` 字段本身无
//!   push/pop 行为（仅 removeWidget 时清路由）——egui 无窗口导航栈
//!   基建，缺失申报
//! - `Option<impl Trait>` 实参 None 需 turbofish 类型标注
//!   （`None::<fn(usize)>`）——推断限制（E0283），navigation_view
//!   先例口径
//! - **正源层级**：qfw 形态件（非官方）——本件布局/几何/动效正源 =
//!   qfw navigation_bar.py；色面/键盘/a11y 亲缘锚 = 官方
//!   NavigationView 左 pane 语言

use egui::{
    CornerRadius, EventFilter, Key, Rect, Response, Role, Sense, TextStyle, TextWrapMode, Ui,
    WidgetInfo, WidgetText, lerp, pos2, vec2,
};

use super::indicator::with_alpha;
use super::progress::key_spline;
use crate::icons;
use crate::palette::palette;
use crate::spec::CORNER_CONTROL;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律；
//      qfw nb.py / qfw_animation.py 逐值直译，二十二枚全 pub——§0.3
//      command_bar 教训全数覆盖口径：常量面 = 消费面）----

/// 项格宽 64px（qfw nb.py L65 `setFixedSize(64, 58)` 宽分量直译）
pub const NAV_BAR_ITEM_WIDTH: f32 = 64.0;
/// 项格高 58px（qfw nb.py L65 同上高分量的直译）
pub const NAV_BAR_ITEM_HEIGHT: f32 = 58.0;
/// 图标格 20×20px（qfw nb.py L127 `QRectF(22, 13, 20, 20)` 边长直译）
pub const NAV_BAR_ICON_SIZE: f32 = 20.0;
/// 图标顶锚 y 13px（qfw nb.py L127 同上 y 分量直译——非居中位：
/// (58−20)/2=19 才居中，13 是「图标上」堆叠布局的顶锚设计值；x=22 =
/// (64−20)/2 居中非自由度不立常量，按居中计算表达）
pub const NAV_BAR_ICON_TOP: f32 = 13.0;
/// 文字区顶 y 32px（qfw nb.py L151 `QRect(0, 32, w, 26)` y 分量直译）
pub const NAV_BAR_TEXT_TOP: f32 = 32.0;
/// 文字区高 26px（qfw nb.py L151 同上高分量直译；文字区内居中）
pub const NAV_BAR_TEXT_HEIGHT: f32 = 26.0;
/// 项文字字号 11px（qfw nb.py L66 `setFont(self, 11)` 直译——官方字阶
/// ramp 九档无 11、qfw 自有值，坑注申报；住控件旁不进 spec.rs 共享
/// 字阶——NB-6）
pub const NAV_BAR_ITEM_FONT_SIZE: f32 = 11.0;
/// 项块圆角 5px（qfw nb.py L105 `drawRoundedRect(self.rect(), 5, 5)`
/// 直译；官方亲缘项圆角 8 不取——qfw 形态值优先申报）
pub const NAV_BAR_ITEM_CORNER_RADIUS: f32 = 5.0;
/// 选中指示器宽 4px（qfw nb.py L87-89 `QRectF(0, 16, 4, 24)` 直译）
pub const NAV_BAR_INDICATOR_WIDTH: f32 = 4.0;
/// 选中指示器高 24px（qfw nb.py L87-89 同上直译）
pub const NAV_BAR_INDICATOR_HEIGHT: f32 = 24.0;
/// 选中指示器顶距 16px（qfw nb.py L87-89 同上 y 分量直译——非居中位：
/// (58−24)/2=17 才居中，qfw 上偏 1px 设计值直译）
pub const NAV_BAR_INDICATOR_TOP: f32 = 16.0;
/// 选中指示器圆角 2px（qfw nb.py L110 `drawRoundedRect(..., 2, 2)` 直译
/// ——qfw 内部圆角分裂（静态 r2 / 栏级动画 r1.5）收敛 r2 全态恒定，
/// 静态正源 nb.py 优先——NB-8③）
pub const NAV_BAR_INDICATOR_RADIUS: f32 = 2.0;
/// 指示器按下收缩顶距 19px（qfw nb.py L112 `drawRoundedRect(0, 19, 4,
/// 18, 2, 2)` 直译；瞬切无动画——paintEvent 即时分支直译，释放瞬回）
pub const NAV_BAR_INDICATOR_PRESSED_TOP: f32 = 19.0;
/// 指示器按下收缩高 18px（qfw nb.py L112 同上直译）
pub const NAV_BAR_INDICATOR_PRESSED_HEIGHT: f32 = 18.0;
/// 栏左右边距 4px（qfw nb.py L212-214 三区 margins (4,0,4,0) 水平分量
/// 直译；栏宽 = 本值×2 + [`NAV_BAR_ITEM_WIDTH`] = 72 推导值不立常量
/// ——NB-5）
pub const NAV_BAR_MARGIN_HORIZONTAL: f32 = 4.0;
/// 栏垂直 padding 5px（qfw nb.py L211 vBoxLayout margins (0,5,0,5) 上下
/// 分量直译）
pub const NAV_BAR_PADDING_VERTICAL: f32 = 5.0;
/// 区间距 4px = 两区并存时的最小间距（qfw nb.py L215 vBox spacing 直译
/// ；qfw 原语义靠中间 scrollArea 吃弹性恒 4，本件砍弹性件后 footer 锚
/// 底 + 栏高占满形态下两区实距随栏高伸缩、常量保证下限——布局消费点 =
/// footer_top 下限托起（`footer_top_anchored.max(主区末项底 + 本值)`
/// ：宽窗锚底生效实距伸缩、紧张窗锚底让位于下限、托起后实距恒 = 本
/// 值恰值，溢出 footer 由父容器 clip rect 纵向裁剪——t1-r1 T1-C1 落
/// 实），恰值仅贴底临界与紧张窗托起出现——r1-R1-I3 语义申报；与项间
/// 距同值恰合两常量分开立，语义位不同，Pivot「同值两资源两常量」先例）
pub const NAV_BAR_SECTION_SPACING: f32 = 4.0;
/// 项间距 4px（qfw nb.py L216-218 三区内部 spacing 直译）
pub const NAV_BAR_ITEM_SPACING: f32 = 4.0;
/// 图标 rest/pressed 透明度 0.6（qfw nb.py L121-123 `setOpacity(0.6)`
/// 直译——未选中 rest 与 pressed 两态共用；hover 全强度 1.0 恒等值不
/// 立常量；与官方前景档正交合成——文字色走官方递进、图标 alpha 走
/// qfw 档）
pub const NAV_BAR_ICON_REST_OPACITY: f32 = 0.6;
/// disabled 图标透明度 0.4（qfw nb.py L124 直译——**存档断言值，不参
/// 与绘制**：disabled 弱化由框架 disabled_alpha 单重承载，segmented
/// `SEGMENTED_DISABLED_OPACITY` 先例同口径；0.4 vs 框架 0.5 差 + qfw
/// 仅图标弱化 vs 本库全项弱化两处申报，坑注）
pub const NAV_BAR_ICON_DISABLED_OPACITY: f32 = 0.4;
/// 栏级指示器滑动出段时长 200ms（qfw_animation.py §535-620 出段直译
/// ——squash-stretch 两段式之一；消费点 = [`slide_indicator_geometry`]
/// 出段相位分界与 [`NavBar::show`] 锚维护——出段内消费
/// `KEY_SPLINE_SLIDE_OUT` 插值）
pub const NAV_BAR_SLIDE_OUT_SECS: f32 = 0.2;
/// 栏级指示器滑动入段时长 400ms（qfw_animation.py §535-620 入段直译
/// ——总程 600ms；消费点 = [`slide_indicator_geometry`] 入段相位与锚
/// 清除判定的总程界——入段内消费 `KEY_SPLINE_SLIDE_IN` 插值）
pub const NAV_BAR_SLIDE_IN_SECS: f32 = 0.4;

/// 节点 id salt（由 `next_auto_id` 派生——裸 next_auto_id 撞号会吞 a11y
/// 节点，info_bar/navigation_view 先例）：项（跨两区连续索引）、双
/// List 容器节点全部由同一基值加盐派生
const ITEM_ID_SALT: &str = "fluent2_navigation_bar_item";
/// 主区列表容器节点 salt（Role::List——navigation_view 双 List 先例）
const LIST_ID_SALT: &str = "fluent2_navigation_bar_list";
/// footer 区列表容器节点 salt（独立 Role::List）
const FOOTER_LIST_ID_SALT: &str = "fluent2_navigation_bar_footer_list";
/// 栏级滑动锚 temp salt（per-container Memory 三元组
/// `(from_idx, to_idx, start_time)`——旧/新目标项索引 + 起点时刻；segmented
/// `SLIDE_ANIM_SALT` 三元组锚先例同构；索引非几何——布局换算在消费点
/// 重取 item_rects，抗帧间布局漂移，陈旧索引 `get` 回退防越界 I-s4-1
/// 同款；私有不入公开面）
const SLIDE_ANIM_SALT: &str = "fluent2_navigation_bar_slide_anim";
/// prev 选中锚 temp salt（容器级边沿触发——segmented
/// `advance_selection_anchor` 手法直取：帧首读上帧值、帧末写本帧值，
/// 缺失 = 首帧；私有不入公开面）
const PREV_SEL_SALT: &str = "fluent2_navigation_bar_prev_sel";
/// 滑动动画出段缓动（qfw_animation.py §535-620 出段
/// `createBezierCurve(0.9, 0.1, 1, 0.2)` 逐字——私有常量不入公开面，
/// segmented `SLIDE_KEY_SPLINE` 先例；消费点唯一 = [`slide_indicator_geometry`]）
const KEY_SPLINE_SLIDE_OUT: (f32, f32, f32, f32) = (0.9, 0.1, 1.0, 0.2);
/// 滑动动画入段缓动（qfw_animation.py §535-620 入段
/// `createBezierCurve(0.1, 0.9, 0.2, 1.0)` 逐字——私有；消费点唯一 =
/// [`slide_indicator_geometry`]）
const KEY_SPLINE_SLIDE_IN: (f32, f32, f32, f32) = (0.1, 0.9, 0.2, 1.0);

/// 导航栏项参数集（qfw `addItem(routeKey, icon, text, ...)` 直译——
/// icon 必带：堆叠项格 64×58 内 20×20 图标格是形态核心，无图标项形态
/// 残缺，qfw icon 必填参数直译；与 [`crate::SegmentedItem`] 的
/// `icon: Option<char>` 不同物——官方 SegmentedItem.Icon 是可选属性）。
///
/// pub 字段直接构造 + [`NavBarItem::new`] 构造器链（NavigationItem/
/// SegmentedItem 家族口径）。qfw `selectedIcon` 变体参数不做（NB-4
/// ——官方亲缘无此概念 + icons.rs 无 FILL 变体系，坑注留回补口
/// `.selected_icon(char)`）。
#[derive(Clone)]
pub struct NavBarItem {
    /// 图标码位（qfw icon 直译；`icons::icon::*` 码位，调用方自选——
    /// 本控件不新增 icons.rs 常量）
    pub icon: char,
    /// 项文字（qfw text 直译；a11y label 同源；超 64px 单行省略）
    pub text: WidgetText,
    /// 点击是否换选（qfw addItem selectable=True 默认直译；false =
    /// 点击只发 `on_invoke` 不写 `selected`、无指示器、a11y 落
    /// `Role::Button`——NB-10；与 navigation_view 砍 SelectsOnInvoked
    /// 档口径分歧，坑注互引申报）
    pub selectable: bool,
    /// 是否可用（false 时点击不响应、焦点跳过、渲染落 disabled 档
    /// ——本库家族扩展，qfw Qt IsEnabled 继承面对位）
    pub enabled: bool,
}

impl NavBarItem {
    /// 构造导航项：selectable 与 enabled 默认 true（qfw addItem 默认
    /// 值直译）
    pub fn new(icon: char, text: impl Into<WidgetText>) -> Self {
        Self {
            icon,
            text: text.into(),
            selectable: true,
            enabled: true,
        }
    }

    /// 设置点击是否换选（false = 纯回调项）
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// 设置是否可用（false = disabled 项）
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// qfw 自有形态静态图标导航栏 builder（**非官方形态件——官方无对位
/// 控件，非官方形态件收录**：独立控件、零默认路径侵入——不装不用对
/// 既有消费者行为面零影响；非官方身份申报见 [`nav_bar`] 模块坑注与
/// README 行内标注。形态正源 qfw navigation_bar.py；色面官方
/// NavigationView 语言——NB-1/NB-2）。
///
/// 竖排两区（items 主区 + footer_items 底区锚底）堆叠项栏；`selected`
/// 调用方持（**跨两区连续索引**：items=[0,n)、footer_items=[n,n+m)
/// ——qfw routeKey 全局单选字典空间直译；初始 `None` 无选中——qfw
/// `_currentRouteKey=None` 直译；`Some` 越界每帧 clamp 到 n+m-1）；
/// 空两区不渲染不动。
///
/// `on_invoke(k)` **恒发**（含已选中再点、含 selectable=false 项、含
/// footer 项——qfw onClick 槽直连直译；`k` 为跨两区连续索引，调用方
/// 以 `items.len()` 分界）。`Option` 直译 qfw onClick=None 默认；
/// `None` 实参需 turbofish 类型标注 `None::<fn(usize)>`（E0283——
/// navigation_view 先例坑注）。
pub struct NavBar {
    items: Vec<NavBarItem>,
    footer_items: Vec<NavBarItem>,
    indicator_animation: bool,
}

impl NavBar {
    /// 主区项集构造（builder 收集一次，逐帧复用——无 combo
    /// `alternatives` 耗尽坑）。
    pub fn new(items: impl IntoIterator<Item = NavBarItem>) -> Self {
        Self {
            items: items.into_iter().collect(),
            footer_items: Vec::new(),
            indicator_animation: true,
        }
    }

    /// 底区项集（锚底——qfw BOTTOM 区 AlignBottom 直译；footer 项参与
    /// 选中，与 navigation_view footer 不参与选中口径分歧，坑注互引）。
    pub fn footer_items(mut self, items: impl IntoIterator<Item = NavBarItem>) -> Self {
        self.footer_items = items.into_iter().collect();
        self
    }

    /// 栏级指示器滑动动画开关（默认 true 开——qfw
    /// `_isIndicatorAnimationEnabled=True` 直译；false = 换选瞬切档：
    /// 选中底/指示器同帧直落新项、不设滑动锚，qfw
    /// `setIndicatorAnimationEnabled` 分支直译 nb.py L411-415）。
    pub fn indicator_animation(mut self, on: bool) -> Self {
        self.indicator_animation = on;
        self
    }

    /// 渲染（细则见 [`NavBar`] 模块/类型 doc）。
    pub fn show(
        self,
        ui: &mut Ui,
        selected: &mut Option<usize>,
        mut on_invoke: Option<impl FnMut(usize)>,
    ) -> Response {
        let n = self.items.len();
        let m = self.footer_items.len();
        // 空两区：零尺寸占位早退（不进栏分配分支——r3-R3-M2 carve-out
        // 与「空两区不渲染不动 *selected」对齐；segmented 空集先例同构）
        if n + m == 0 {
            let (_, response) = ui.allocate_exact_size(vec2(0.0, 0.0), Sense::hover());
            return response;
        }
        // Some 越界每帧 clamp n+m-1（保「Some⇒有效」不变量——家族口径；
        // 坑注申报 qfw 缺键 no-op 的索引空间换算）；None 透传不动
        if let Some(s) = *selected {
            *selected = Some(s.min(n + m - 1));
        }

        let ui_enabled = ui.is_enabled();
        let p = palette(ui.ctx().theme());
        // id 预查（peek 不消费——全部节点由同一基值加盐派生，杜绝撞号
        // 吞 a11y 节点）；项 id 跨两区连续索引（footer 第 k 项 id =
        // salt + n+k——与 selected 连续编码同一空间）
        let id_base = ui.next_auto_id();
        let item_id = |i: usize| id_base.with(ITEM_ID_SALT).with(i);

        // ---- 栏容器（手绘容器零绘制——qfw 栏自身透明、无 qss 槽直译；
        //      navigation_view pane 底透明先例同构；栏宽 = 推导值 72
        //      ——NB-5；栏高占满可用高——侧边栏形态）----
        let bar_w = NAV_BAR_MARGIN_HORIZONTAL * 2.0 + NAV_BAR_ITEM_WIDTH;
        let bar_h = ui.available_height();
        let (bar_rect, bar) = ui.allocate_exact_size(vec2(bar_w, bar_h), Sense::hover());
        bar.widget_info(|| WidgetInfo::labeled(Role::Navigation, ui_enabled, String::new()));

        // ---- 两区项 rect 预算（一次算全）：主区纵排起 = 栏顶 + 垂直
        //      padding 5；footer 区锚底 = 栏底 − padding 5 − footer 列
        //      总高（qfw bottomLayout AlignBottom 直译），且受区间距下
        //      限约束（见 footer_top 段）；项超可用高 = 纵向裁剪（家族
        //      无滚动基建口径——SCROLL 区砍；裁剪通道见绘制段注）----
        let item_step = NAV_BAR_ITEM_HEIGHT + NAV_BAR_ITEM_SPACING;
        let content_left = bar_rect.left() + NAV_BAR_MARGIN_HORIZONTAL;
        let main_top = bar_rect.top() + NAV_BAR_PADDING_VERTICAL;
        let item_at = |top: f32| {
            Rect::from_min_size(
                pos2(content_left, top),
                vec2(NAV_BAR_ITEM_WIDTH, NAV_BAR_ITEM_HEIGHT),
            )
        };
        let mut item_rects = Vec::with_capacity(n + m);
        for i in 0..n {
            item_rects.push(item_at(main_top + i as f32 * item_step));
        }
        let main_bottom = if n > 0 {
            item_rects[n - 1].bottom()
        } else {
            main_top
        };
        let footer_col_h = if m > 0 {
            m as f32 * NAV_BAR_ITEM_HEIGHT + (m as f32 - 1.0) * NAV_BAR_ITEM_SPACING
        } else {
            0.0
        };
        // footer_top = max(锚底位, 主区末项底 + 区间距)——
        // [`NAV_BAR_SECTION_SPACING`] 的布局消费点（10-ui「常量只保证
        // 下限（实距 ≥ 4）」的落实，t1-r1 T1-C1）：宽窗（锚底位 >= 下
        // 限线）锚底生效、两区实距随栏高伸缩；紧张窗（栏高 < 主区 +
        // SECTION_SPACING + footer 列总高 + padding×2）锚底位低于下限
        // 线，footer 被托起至下限线——实距恒 = SECTION_SPACING 恰值
        // （r1-R1-I3「恰值仅在贴底临界出现」的紧张侧对偶），footer 底
        // 部超出栏底的部分溢出（由父容器 clip rect 纵向裁剪——绘制段
        // 注），两区项格互不重叠
        let footer_top_anchored = bar_rect.bottom() - NAV_BAR_PADDING_VERTICAL - footer_col_h;
        let footer_top = footer_top_anchored.max(main_bottom + NAV_BAR_SECTION_SPACING);
        for k in 0..m {
            item_rects.push(item_at(footer_top + k as f32 * item_step));
        }
        let footer_rect = Rect::from_min_max(
            pos2(bar_rect.left(), footer_top),
            pos2(
                bar_rect.right(),
                bar_rect.bottom() - NAV_BAR_PADDING_VERTICAL,
            ),
        );

        // ---- 双 List 容器 a11y 节点（navigation_view 双 List 分容器
        //      先例；hover 级不抢命中）----
        if n > 0 {
            ui.interact(
                Rect::from_min_max(
                    pos2(bar_rect.left(), main_top),
                    pos2(bar_rect.right(), main_bottom),
                ),
                id_base.with(LIST_ID_SALT),
                Sense::hover(),
            )
            .widget_info(|| WidgetInfo::labeled(Role::List, ui_enabled, String::new()));
        }
        if m > 0 {
            ui.interact(
                footer_rect,
                id_base.with(FOOTER_LIST_ID_SALT),
                Sense::hover(),
            )
            .widget_info(|| WidgetInfo::labeled(Role::List, ui_enabled, String::new()));
        }

        // ---- 跨两区连续视图（键盘/注册/绘制/交互共用——footer 项索引
        //      = n+k，与 selected 连续编码同一空间）----
        let all: Vec<&NavBarItem> = self.items.iter().chain(self.footer_items.iter()).collect();
        let total = n + m;

        // ---- galley 预算（图标 galley 无布局影响——项格定宽定高，随
        //      绘制前统一预算；11px 经 [`WidgetText::size`] 施加——
        //      pivot `label_title` 24px 同型通道，TextStyle 只供 family
        //      解析；长词预算 64 单行省略——Truncate）----
        let mut icon_galleys = Vec::with_capacity(total);
        let mut text_galleys = Vec::with_capacity(total);
        for item in &all {
            let glyph: WidgetText = icons::icon_text(item.icon, NAV_BAR_ICON_SIZE).into();
            icon_galleys.push(glyph.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            ));
            text_galleys.push(item.text.clone().size(NAV_BAR_ITEM_FONT_SIZE).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                NAV_BAR_ITEM_WIDTH,
                TextStyle::Body,
            ));
        }

        // ---- 交互注册（项格三分——与 segmented 两分不同，本件
        //      selectable=false 项是可交互项）：enabled+selectable →
        //      Sense::click + ListItem + selected 挂点；enabled+
        //      selectable=false → Sense::click + Role::Button（无
        //      selected 挂点）；disabled → Sense::hover（点击不响应、
        //      焦点结构性跳过）。Sense::click 自带 FOCUSABLE + Space/
        //      Enter 合成点击白得 ----
        let mut responses = Vec::with_capacity(total);
        for (i, item) in all.iter().enumerate() {
            let enabled = ui_enabled && item.enabled;
            let sense = if enabled {
                Sense::click()
            } else {
                Sense::hover()
            };
            let resp = ui.interact(item_rects[i], item_id(i), sense);
            if item.selectable {
                resp.widget_info(|| {
                    WidgetInfo::selected(
                        Role::ListItem,
                        enabled,
                        *selected == Some(i),
                        item.text.text().to_string(),
                    )
                });
            } else {
                // Role::Button：无选中态的列表项语义化——官方 UIA 对位
                // 项恒 ListItem 的本库偏离申报（NB-14）
                resp.widget_info(|| {
                    WidgetInfo::labeled(Role::Button, enabled, item.text.text().to_string())
                });
            }
            responses.push(resp);
        }

        // ---- 键盘 ↑/↓ + Home/End（navigation_view.rs L550-606 逐字
        //      同款直引改型——语义仅移焦：↑/↓ 移焦相邻 enabled 项不写
        //      selected；跨两区连续序列 + 回绕（egui 化裁定）+ 无聚焦
        //      no-op + 跳过 disabled；qfw 无键盘——键盘集来源申报官方
        //      亲缘）----

        // 聚焦项锁竖直方向键：egui 0.37 内建方向键空间焦点导航会抢先
        // 把 ↑/↓ 移到空间上相邻的任意控件——不锁则项间移焦失效
        // （navigation_view 逐字同款；filter 聚焦次帧起生效——
        // set_focus_lock_filter 要求 had_focus_last_frame）
        for (i, item) in all.iter().enumerate() {
            if item.enabled && responses[i].has_focus() {
                ui.memory_mut(|mem| {
                    mem.set_focus_lock_filter(
                        item_id(i),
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
            // 聚焦项一次性捕获（has_focus 是活读——循环内 request_focus
            // 后真值跟着变会同帧连跳；navigation_view 坑注同款）
            let focused_idx = responses.iter().position(|resp| resp.has_focus());
            if let Some(i) = focused_idx {
                let next = if key_home {
                    // Home → 首个 enabled 项（跨两区、跳过 disabled——
                    // navigation_view 直译）
                    (0..total).find(|&j| all[j].enabled)
                } else if key_end {
                    // End → 末个 enabled 项
                    (0..total).rev().find(|&j| all[j].enabled)
                } else {
                    // ↑/↓ 相邻 enabled 项，回绕（egui 化裁定——navigation_view
                    // 同款申报：官方到端不回绕）
                    let dir: isize = if arrow_down { 1 } else { -1 };
                    let mut j = i;
                    for _ in 0..total {
                        j = (j as isize + dir).rem_euclid(total as isize) as usize;
                        if all[j].enabled || j == i {
                            break;
                        }
                    }
                    (j != i).then_some(j)
                };
                if let Some(j) = next {
                    ui.ctx().memory_mut(|mem| mem.request_focus(item_id(j)));
                }
            }
        }

        // ---- 点击处理（前置到绘制前——栏级滑动动画「同帧锚在场」的前
        //      提：release 帧写回后紧接锚维护与绘制，换选帧即飞行起点帧
        //      ；qfw setCurrentItem 亦即时生效直译。点击写回 + on_invoke
        //      恒发——qfw onClick 槽直连独立于 setCurrentItem 直译；
        //      selectable 分流：selectable=false 只回调不写 selected；
        //      disabled 项 Sense::hover 无 clicked 通道结构性不响应）----
        for (i, item) in all.iter().enumerate() {
            if ui_enabled && item.enabled && responses[i].clicked() {
                if item.selectable {
                    *selected = Some(i);
                }
                if let Some(cb) = on_invoke.as_mut() {
                    cb(i);
                }
            }
        }

        // ---- prev 选中锚（容器级边沿触发——segmented
        //      advance_selection_anchor 手法直取：帧首读上帧值、随即写本
        //      帧值；temp 缺失 = 首帧）----
        let prev_sel: Option<Option<usize>> = ui
            .ctx()
            .memory(|mem| mem.data.get_temp(id_base.with(PREV_SEL_SALT)));
        ui.ctx()
            .memory_mut(|mem| mem.data.insert_temp(id_base.with(PREV_SEL_SALT), *selected));

        // ---- 栏级滑动锚维护（squash-stretch 两段式——qfw
        //      ScaleSlideAnimation(Vertical) 直译，10-ui「动效」表；边沿
        //      触发：仅「上帧选中 ≠ 本帧选中」的帧间迁移起动画）：
        //      · 首滑直落（prev = None / 首帧 temp 缺失——qfw prevItem is
        //        None 分支直译 nb.py L411-415）：无滑行起点不编造，不设锚
        //        ，绘制走项级 settled 路径；
        //      · 同值无迁移（prev == cur——qfw 同键 no-op 直译 L402）：不
        //        清不设——进行中动画不被同项点选打断；
        //      · 中断重设（飞行中再迁移）：停旧锚 + 重设新锚，新锚起点 =
        //        旧目标项（prev = 上帧 *selected = 在飞迁移目标）指示器几
        //        何——qfw `_stopIndicatorAnimation` 先瞬时 settle 旧迁移再
        //        restart 直译 L405/L423-427；
        //      · `.indicator_animation(false)` 瞬切档 / 写回 None：锚无人
        //        消费应清（segmented 清锚通道 N-s4-1 同构——qfw 无 None 写
        //        回对位，家族 selected: Option 语义的守卫扩展）；
        //      · 陈旧 prev/cur 防越界（动态项集收缩——I-s4-1 同款 get 回
        //        退：任一目标项已不存在即不设锚，走无锚直落通道）
        let slide_id = id_base.with(SLIDE_ANIM_SALT);
        if !self.indicator_animation || selected.is_none() {
            ui.ctx()
                .memory_mut(|mem| mem.data.remove::<(usize, usize, f64)>(slide_id));
        } else if let (Some(Some(prev)), Some(cur)) = (prev_sel, *selected)
            && prev != cur
            && item_rects.get(prev).is_some()
            && item_rects.get(cur).is_some()
        {
            let now = ui.ctx().input(|input| input.time);
            ui.ctx()
                .memory_mut(|mem| mem.data.insert_temp(slide_id, (prev, cur, now)));
        }

        // ---- 绘制（插入序：逐项底块 → 指示器 → 前景（图标+文字）→
        //      焦点环；栏底透明零绘制——透窗底。裁剪通道真实口径（t1-r1
        //      T1-C1 注释勘正）：ui.painter() 的裁剪面是父容器 clip
        //      rect（CentralPanel 内容区）而非 bar_rect——紧张窗下限托
        //      起后 footer 溢出栏底的部分由此通道纵向裁剪；栏内两区互
        //      不覆盖由布局期下限保证承担（见两区预算段 footer_top，
        //      手绘无栏内 clip）----
        if ui.is_rect_visible(bar_rect) {
            let painter = ui.painter();
            let corner = CornerRadius::same(NAV_BAR_ITEM_CORNER_RADIUS as u8);

            // ---- 栏级滑动锚消费（读一次、双重消费：插值几何绘制 + 过渡
            //      态目标判定）。入段到位（elapsed ≥ 总程）→ 锚清除（qfw
            //      _onIndicatorAniFinished 直译——目标项 setAboutSelected(
            //      False) + setSelected(True)，自身指示器自此接管；同帧起
            //      走项级路径，插值终态几何 == 项级几何，无跳变）；飞行期
            //      request_repaint 逐帧推进；锚目标索引陈旧（项集收缩）→
            //      get 回退走 None（无锚直落通道）----
            let slide_id = id_base.with(SLIDE_ANIM_SALT);
            let now = ui.ctx().input(|input| input.time);
            let anchor = ui
                .ctx()
                .memory(|mem| mem.data.get_temp::<(usize, usize, f64)>(slide_id));
            let slide_rect = anchor.and_then(|(from, to, start)| {
                let (from_r, to_r) = (item_rects.get(from)?, item_rects.get(to)?);
                let elapsed = (now - start) as f32;
                if elapsed >= NAV_BAR_SLIDE_OUT_SECS + NAV_BAR_SLIDE_IN_SECS {
                    ui.ctx()
                        .memory_mut(|mem| mem.data.remove::<(usize, usize, f64)>(slide_id));
                    return None;
                }
                ui.ctx().request_repaint();
                let (top, len) = slide_indicator_geometry(
                    elapsed,
                    from_r.top() + NAV_BAR_INDICATOR_TOP,
                    to_r.top() + NAV_BAR_INDICATOR_TOP,
                );
                Some(Rect::from_min_size(
                    pos2(content_left, top),
                    vec2(NAV_BAR_INDICATOR_WIDTH, len),
                ))
            });
            // 过渡态目标（isAboutSelected 守卫直译）：锚在场且目标 = 此项
            // → 选中底已由 is_selected 分支立即显（*selected 已写回——qfw
            // newItem.setAboutSelected(True) 对位），自身指示器不画（栏级
            // 指示器在飞接管）；迁移目标为 disabled 项时过渡态预亮底被
            // disabled 判定最先压制——色面表判定序「含动画期过渡态」注
            let flight_target = anchor.and_then(|(_, to, _)| slide_rect.is_some().then_some(to));

            for (i, item) in all.iter().enumerate() {
                let rect = item_rects[i];
                let resp = &responses[i];
                let enabled = ui_enabled && item.enabled;
                let is_selected = *selected == Some(i);
                // hover 判定 contains_pointer（家族坑注——hovered 集只收
                // 点击命中项）；判定序 disabled → pressed → hovered →
                // selected 组合分支（navigation_view 探针 2 同构）
                let hovered = enabled && resp.contains_pointer();
                let pressed = enabled && resp.is_pointer_button_down_on();

                // 底色档（10-ui 色面表逐字；selected+hover 升深
                // pressed_bg（官方 Tertiary 直译）/ selected+pressed 回
                // 退 hover_bg（官方 Secondary 直译）；rest 透明不涂底；
                // disabled 全灰化档——无选中底，官方 Disabled 态弱化亲缘
                // 校正 NB-8④）
                let fill = if !enabled {
                    None
                } else if is_selected {
                    if pressed {
                        Some(p.hover_bg) // selected+pressed 回退 Secondary
                    } else if hovered {
                        Some(p.pressed_bg) // selected+hover 升深 Tertiary
                    } else {
                        Some(p.hover_bg) // selected = Secondary 与 hover 同源
                    }
                } else if pressed {
                    Some(p.pressed_bg)
                } else if hovered {
                    Some(p.hover_bg)
                } else {
                    None
                };
                if let Some(fill) = fill {
                    painter.rect_filled(rect, corner, fill);
                }

                // 指示器（选中且 enabled 且 selectable 项画——探针即实
                // 现本体：显隐判定并入 [`indicator_rect`]；按下收缩
                // 瞬切（[`indicator_pressed_rect`]——qfw paintEvent 即时
                // 分支直译，释放瞬回）；过渡态目标项自身指示器不画（锚
                // 在飞接管——qfw `if not self.isAboutSelected` 守卫直译
                // nb.py L108；锚清后自身指示器显）
                if let Some(ind_rest) = indicator_rect(rect, is_selected, enabled, item.selectable)
                    && !flight_target.is_some_and(|t| t == i)
                {
                    let ind = if pressed {
                        indicator_pressed_rect(rect)
                    } else {
                        ind_rest
                    };
                    painter.rect_filled(
                        ind,
                        CornerRadius::same(NAV_BAR_INDICATOR_RADIUS as u8),
                        p.accent,
                    );
                }

                // 前景档（官方递进：恒主色 / pressed 退 Secondary /
                // disabled muted；图标 alpha 走 qfw 档正交合成——未选中
                // rest/pressed 0.6、hover 全强度、选中恒全强度（qfw
                // 条件第二括号排除 isSelected 直译）；disabled 不分档
                // （框架弱化单重承载——0.4 存档值不参与绘制））
                let text_color = if !enabled {
                    p.text_muted
                } else if pressed {
                    p.text_secondary
                } else {
                    p.text_primary
                };
                // 图标 alpha 档：disabled 不分档（框架弱化单重承载）/
                // 选中恒全强度（qfw 条件第二括号排除 isSelected 直译）/
                // hover 全强度；其余（rest/pressed 未选中）0.6
                let icon_color = if !enabled || is_selected || hovered {
                    text_color
                } else {
                    // rest/pressed 未选中 0.6（qfw L121-123 直译——与
                    // 前景档正交合成，无框架干扰——核实项 2 定案）
                    with_alpha(text_color, NAV_BAR_ICON_REST_OPACITY)
                };

                // 图标：20×20 格顶锚 y13、x 居中（[`icon_rect`] 探针即
                // 实现本体）；文字：区内水平垂直居中（[`text_rect`]
                // 探针——qfw AlignCenter 直译）
                let ir = icon_rect(rect);
                let ig = &icon_galleys[i];
                painter.galley(
                    pos2(ir.center().x - ig.size().x * 0.5, ir.top()),
                    ig.clone(),
                    icon_color,
                );
                let tr = text_rect(rect);
                let tg = &text_galleys[i];
                painter.galley(
                    pos2(
                        tr.center().x - tg.size().x * 0.5,
                        tr.center().y - tg.size().y * 0.5,
                    ),
                    tg.clone(),
                    text_color,
                );

                // 焦点环（家族化 Outside accent；环角 CORNER_CONTROL 4
                // ——10-ui「焦点环」节；仅 enabled 项可聚焦）
                if enabled && resp.has_focus() {
                    crate::paint_focus_ring(ui, resp, rect, CORNER_CONTROL);
                }
            }

            // 栏级滑动指示器（动画期唯一在飞指示器——qfw
            // indicator.raise_() 顶层直译：绘制序在各项底块与前景之后；
            // 圆角恒 r2——qfw 动画 r1.5 分裂收敛裁定 NB-8③；贴项格左缘
            // x = content_left 与项级指示器同列）
            if let Some(slide) = slide_rect {
                painter.rect_filled(
                    slide,
                    CornerRadius::same(NAV_BAR_INDICATOR_RADIUS as u8),
                    p.accent,
                );
            }
        }

        bar
    }
}

/// Fluent 静态图标导航栏薄函数 = `NavBar::new(items.iter().cloned())
/// .footer_items(footer.iter().cloned()).show(ui, selected, on_invoke)`
/// 的便捷入口（qfw 自有形态件——非官方形态收录申报见 [`NavBar`]；
/// builder 形态钮 ≥2 才立——本件 footer_items + indicator_animation 两
/// 钮，segmented 薄函数先例同构）。
///
/// `selected: Option<usize>` 跨两区连续索引（items=[0,n)、footer_items=
/// [n,n+m)）；初始 None 无选中；Some 越界每帧 clamp；空两区不渲染不动。
/// `on_invoke(k)` 恒发；`None` 实参需 turbofish `None::<fn(usize)>`
/// （E0283——navigation_view 先例）。
pub fn nav_bar(
    ui: &mut Ui,
    selected: &mut Option<usize>,
    items: &[NavBarItem],
    footer_items: &[NavBarItem],
    on_invoke: Option<impl FnMut(usize)>,
) -> Response {
    NavBar::new(items.iter().cloned())
        .footer_items(footer_items.iter().cloned())
        .show(ui, selected, on_invoke)
}

/// 指示器 rect 探针（显隐判定并入——探针即实现本体）：选中且 enabled
/// 且 selectable 项 → `Some`（贴项格左缘、4×24、顶距 16——qfw nb.py
/// L87-89 直译）；未选中 / disabled 选中项（NB-8④ 全灰化档——指示器
/// 隐）/ selectable=false 项（无选中态无指示器）→ `None`。绘制路径
/// 消费本函数，显隐与 rest 几何经模块内单测锁定（手绘元素无 a11y 节点
/// ——segmented 探针方案甲先例）。
///
/// `pub(crate)`（T2 动画锚行为断言消费本探针通道）。
pub(crate) fn indicator_rect(
    item_rect: Rect,
    is_selected: bool,
    enabled: bool,
    selectable: bool,
) -> Option<Rect> {
    if !(is_selected && enabled && selectable) {
        return None;
    }
    Some(Rect::from_min_size(
        pos2(item_rect.left(), item_rect.top() + NAV_BAR_INDICATOR_TOP),
        vec2(NAV_BAR_INDICATOR_WIDTH, NAV_BAR_INDICATOR_HEIGHT),
    ))
}

/// 指示器按下收缩 rect 探针：贴左缘不变、顶距 16→19、高 24→18（qfw
/// nb.py L112 直译；瞬切无动画——paintEvent 即时分支直译）。绘制路径
/// 消费（选中项按下帧替换 rest 几何），几何经模块内单测锁定。
///
/// `pub(crate)`（同 [`indicator_rect`]）。
pub(crate) fn indicator_pressed_rect(item_rect: Rect) -> Rect {
    Rect::from_min_size(
        pos2(
            item_rect.left(),
            item_rect.top() + NAV_BAR_INDICATOR_PRESSED_TOP,
        ),
        vec2(NAV_BAR_INDICATOR_WIDTH, NAV_BAR_INDICATOR_PRESSED_HEIGHT),
    )
}

/// 图标格 rect 探针：20×20 @ 顶距 13、x 水平居中（x=22 = (64−20)/2 居
/// 中非自由度——实现按居中计算表达，不立 x 常量；qfw nb.py L127
/// `QRectF(22, 13, 20, 20)` 直译）。绘制路径消费本函数，几何经模块内
/// 单测锁定。
///
/// `pub(crate)`（探针交付四件之一）。
pub(crate) fn icon_rect(item_rect: Rect) -> Rect {
    Rect::from_min_size(
        pos2(
            item_rect.left() + (NAV_BAR_ITEM_WIDTH - NAV_BAR_ICON_SIZE) * 0.5,
            item_rect.top() + NAV_BAR_ICON_TOP,
        ),
        vec2(NAV_BAR_ICON_SIZE, NAV_BAR_ICON_SIZE),
    )
}

/// 文字区 rect 探针：水平全宽、顶距 32、高 26（qfw nb.py L151
/// `QRect(0, 32, self.width(), 26)` AlignCenter 直译——文字区内居中）。
/// 绘制路径消费本函数，几何经模块内单测锁定。
///
/// `pub(crate)`（探针交付四件之一）。
pub(crate) fn text_rect(item_rect: Rect) -> Rect {
    Rect::from_min_size(
        pos2(item_rect.left(), item_rect.top() + NAV_BAR_TEXT_TOP),
        vec2(item_rect.width(), NAV_BAR_TEXT_HEIGHT),
    )
}

/// 栏级滑动指示器 squash-stretch 两段几何解算（纯函数无内部状态无时钟
/// ——快照 byte 级确定性前提，[`progress::key_spline`] 同款约束）：
/// `elapsed` 秒 → 指示器 `(top_y, height)`。
///
/// qfw_animation.py §535-620 `ScaleSlideAnimation._startSlideAnimation`
/// Vertical 直译（WinUI 3 squash-and-stretch 逻辑——出段 200ms 消费
/// `KEY_SPLINE_SLIDE_OUT`、入段 400ms 消费 `KEY_SPLINE_SLIDE_IN`，
/// 位置与高度双通道同锚插值；`from_y`/`to_y` = 旧/新项指示器顶 y）：
///
/// - **forward（to > from）**：出段顶边钉旧位、底边伸长掠过
///   （dim → dim+dist——「A 钉 B 扫」，覆盖两目标间距）；入段顶边推进
///   至新位、高度收缩归位（dim+dist → dim）
/// - **backward（to < from）**：出段顶边伸长推进至新位、底边钉旧位
///   （「A 扫 B 钉」）；入段顶边钉新位、高度收缩归位
/// - **两段衔接连续**（核实项 1 实测点①）：出段终态几何 == 入段起点
///   几何（forward：顶 from 高 mid / backward：顶 to 高 mid——不跳变）
/// - 中段伸长量 mid = dist + dim（qfw `midLength = dist + dimension`
///   直译——中段覆盖两目标间距）
///
/// `pub(crate)`（探针即实现本体——绘制路径消费，端点/衔接连续性/钉位
/// 通道/时长常量消费经模块内单测锁定；锚索引 → 几何的换算在
/// `NavBar::show` 绘制段消费点重取 item_rects）。
pub(crate) fn slide_indicator_geometry(elapsed: f32, from_y: f32, to_y: f32) -> (f32, f32) {
    let dist = (to_y - from_y).abs();
    let mid_len = dist + NAV_BAR_INDICATOR_HEIGHT;
    let forward = to_y > from_y;
    if elapsed < NAV_BAR_SLIDE_OUT_SECS {
        // 出段（qfw posAni1/lengthAni1——时长 200ms）
        let k = key_spline(
            (elapsed / NAV_BAR_SLIDE_OUT_SECS).clamp(0.0, 1.0),
            KEY_SPLINE_SLIDE_OUT,
        );
        if forward {
            // 顶钉旧位、底边伸长掠过（posAni1 start==endValue 直译）
            (from_y, lerp(NAV_BAR_INDICATOR_HEIGHT..=mid_len, k))
        } else {
            // 顶边推进、底边钉旧位（lengthAni1 dim→midLength 直译）
            (
                lerp(from_y..=to_y, k),
                lerp(NAV_BAR_INDICATOR_HEIGHT..=mid_len, k),
            )
        }
    } else {
        // 入段（qfw posAni2/lengthAni2——时长 400ms）
        let k = key_spline(
            ((elapsed - NAV_BAR_SLIDE_OUT_SECS) / NAV_BAR_SLIDE_IN_SECS).clamp(0.0, 1.0),
            KEY_SPLINE_SLIDE_IN,
        );
        if forward {
            // 顶边推进至新位、高度收缩归位（posAni2 start→end 直译）
            (
                lerp(from_y..=to_y, k),
                lerp(mid_len..=NAV_BAR_INDICATOR_HEIGHT, k),
            )
        } else {
            // 顶钉新位、高度收缩归位（posAni2 start==endValue 直译）
            (to_y, lerp(mid_len..=NAV_BAR_INDICATOR_HEIGHT, k))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 指示器 rest 几何与显隐探针（40-acceptance #3——载体 = 探针纯
    /// 函数）：选中+enabled+selectable → Some（贴左缘 / 4×24 / 顶距 16
    /// ——非居中位锚 (58−24)/2=17 勿写）；未选中 → None；disabled 选中
    /// → None；selectable=false 选中 → None；ui 级 disabled 同 disabled
    /// 项口径。
    #[test]
    fn indicator_rect_geometry_and_visibility() {
        let item = Rect::from_min_max(pos2(100.0, 50.0), pos2(164.0, 108.0));
        // rest 几何：贴左缘 / 4×24 / 顶距 16
        let ind = indicator_rect(item, true, true, true).expect("选中项指示器在场");
        assert_eq!(ind.left(), item.left(), "指示器贴项格左缘（x=0）");
        assert_eq!(ind.width(), NAV_BAR_INDICATOR_WIDTH, "宽 4");
        assert_eq!(ind.height(), NAV_BAR_INDICATOR_HEIGHT, "高 24");
        assert_eq!(ind.top(), item.top() + NAV_BAR_INDICATOR_TOP, "顶距 16");
        // 显隐三分：未选中 / disabled / selectable=false 均无产出
        assert_eq!(
            indicator_rect(item, false, true, true),
            None,
            "未选中项无指示器产出"
        );
        assert_eq!(
            indicator_rect(item, true, false, true),
            None,
            "disabled 选中项无指示器产出（全灰化档 NB-8④）"
        );
        assert_eq!(
            indicator_rect(item, true, true, false),
            None,
            "selectable=false 选中无指示器产出（无选中态）"
        );
    }

    /// 指示器按下收缩几何探针（40-acceptance #3）：顶距 19 / 高 18 /
    /// 宽与左缘不变。
    #[test]
    fn indicator_pressed_rect_geometry() {
        let item = Rect::from_min_max(pos2(100.0, 50.0), pos2(164.0, 108.0));
        let pressed = indicator_pressed_rect(item);
        assert_eq!(
            pressed.top(),
            item.top() + NAV_BAR_INDICATOR_PRESSED_TOP,
            "按下顶距 19（16→19 收缩）"
        );
        assert_eq!(
            pressed.height(),
            NAV_BAR_INDICATOR_PRESSED_HEIGHT,
            "按下高 18（24→18）"
        );
        assert_eq!(pressed.left(), item.left(), "按下左缘不变（贴左缘）");
        assert_eq!(pressed.width(), NAV_BAR_INDICATOR_WIDTH, "按下宽 4 不变");
    }

    /// 项格内部几何探针（40-acceptance #4）：图标 rect 20×20、顶距 13、
    /// 水平中心 == 项格水平中心（x=22 居中恒等）；文字区 y 距 32、高 26、
    /// 宽 == 项格宽（水平全宽）。
    #[test]
    fn icon_text_rect_probes() {
        let item = Rect::from_min_max(pos2(100.0, 50.0), pos2(164.0, 108.0));
        let ir = icon_rect(item);
        assert_eq!(ir.width(), NAV_BAR_ICON_SIZE, "图标格宽 20");
        assert_eq!(ir.height(), NAV_BAR_ICON_SIZE, "图标格高 20");
        assert_eq!(ir.top(), item.top() + NAV_BAR_ICON_TOP, "图标顶距 13");
        assert_eq!(
            ir.center().x,
            item.center().x,
            "图标水平中心 == 项格水平中心（x=22 居中恒等）"
        );
        assert_eq!(
            ir.left(),
            item.left() + (NAV_BAR_ITEM_WIDTH - NAV_BAR_ICON_SIZE) * 0.5,
            "图标左距 22（(64−20)/2）"
        );
        let tr = text_rect(item);
        assert_eq!(tr.top(), item.top() + NAV_BAR_TEXT_TOP, "文字区顶距 32");
        assert_eq!(tr.height(), NAV_BAR_TEXT_HEIGHT, "文字区高 26");
        assert_eq!(tr.width(), item.width(), "文字区宽 == 项格宽（水平全宽）");
        assert_eq!(tr.left(), item.left(), "文字区贴项格左缘（x=0）");
    }

    // ---- squash-stretch 两段几何解算探针（40-acceptance #7 端点/连续性/
    //      时长锁定断言——qfw_animation.py §535-620 ScaleSlideAnimation
    //      Vertical 直译：出段 [0, OUT) 消费 KEY_SPLINE_SLIDE_OUT、入段
    //      [OUT, OUT+IN) 消费 KEY_SPLINE_SLIDE_IN，位置与高度双通道同锚
    //      插值；fixture 几何取项 0→1 指示器顶 37→99（dist 62、dim 24、
    //      mid 86）与反向 99→37）----

    /// 端点：elapsed 0 = 起点几何（顶 from / 高 dim——飞行起点无跳变）；
    /// settled（elapsed ≥ 总程）= 终点几何（顶 to / 高 dim——落位）。
    #[test]
    fn slide_geometry_endpoints() {
        let (top, len) = slide_indicator_geometry(0.0, 37.0, 99.0);
        assert_eq!(top, 37.0, "forward 起点：顶钉旧位");
        assert_eq!(len, NAV_BAR_INDICATOR_HEIGHT, "起点高 dim（无预伸长）");
        let (top, len) =
            slide_indicator_geometry(NAV_BAR_SLIDE_OUT_SECS + NAV_BAR_SLIDE_IN_SECS, 37.0, 99.0);
        assert_eq!(top, 99.0, "forward settled：顶落新位");
        assert_eq!(len, NAV_BAR_INDICATOR_HEIGHT, "settled 高 dim（收缩归位）");
        // 总程之后再推进仍 settled（t2 钳位 1）
        let (top, len) = slide_indicator_geometry(10.0, 37.0, 99.0);
        assert_eq!(
            (top, len),
            (99.0, NAV_BAR_INDICATOR_HEIGHT),
            "超总程恒 settled"
        );
    }

    /// 出段终点伸长顶点（40-acceptance #7 squash-stretch 中段语义锚）：
    /// elapsed == OUT 时 forward 顶钉旧位、高 == dim+dist（底边扫到新项
    /// 底——中段覆盖两目标间距）；backward 顶已到新位、高同 mid。
    #[test]
    fn slide_geometry_stretch_peak_at_out_boundary() {
        // forward 0→1（37→99）：mid = 62 + 24 = 86
        let (top, len) = slide_indicator_geometry(NAV_BAR_SLIDE_OUT_SECS, 37.0, 99.0);
        assert_eq!(top, 37.0, "forward 出段终点：顶钉旧位（A 不动 B 扫）");
        assert_eq!(
            len, 86.0,
            "出段终点高 == dim+dist（伸长覆盖两目标间距——顶 37 底 123 == 新项指示器底）"
        );
        // backward 1→0（99→37）：出段终点顶已到新位（37）、高 mid
        let (top, len) = slide_indicator_geometry(NAV_BAR_SLIDE_OUT_SECS, 99.0, 37.0);
        assert_eq!(top, 37.0, "backward 出段终点：顶已扫到新位（A 扫 B 钉）");
        assert_eq!(
            len, 86.0,
            "backward 出段终点高 == dim+dist（底边钉旧位 123 == 旧项指示器底）"
        );
    }

    /// 两段衔接处连续性（50-plan 核实项 1 实测点①）：出段终态几何 ==
    /// 入段起点几何——相位分界处两段公式值恒等（forward: (from, mid) /
    /// backward: (to, mid)），出段高度单调有界逼近边界值不越界。
    ///
    /// 判据注：出段曲线 (0.9, 0.1, 1, 0.2) 在 u→1 处 dy/dx→∞（切线竖直
    /// ——「蓄力末段弹射」authentic qfw 形态），邻域采样差值不是连续性
    /// 判据，边界恒等才是（红档期曾以 ±10ms 邻域差 < 2px 为断言——假红
    /// 修正，曲线本性非跳变）。
    #[test]
    fn slide_geometry_continuous_at_phase_boundary() {
        let dim = NAV_BAR_INDICATOR_HEIGHT;
        for (from, to) in [(37.0_f32, 99.0), (99.0, 37.0)] {
            let dist = (to - from).abs();
            let mid = dist + dim;
            // 相位分界处：入段起点（k2(0)=0）== 出段终态（k1(1)=1 极限）
            let at = slide_indicator_geometry(NAV_BAR_SLIDE_OUT_SECS, from, to);
            let want_top = if to > from { from } else { to };
            assert_eq!(
                at.0, want_top,
                "分界顶边（{from}→{to}）：出段终态 == 入段起点"
            );
            assert_eq!(at.1, mid, "分界高度 == dim+dist（出段终态 == 入段起点）");
            // 出段末（u<1）单调有界逼近：高度在 [dim, mid) 内、顶边在
            // 两目标之间向目标推进——不越界不回缩
            let before = slide_indicator_geometry(NAV_BAR_SLIDE_OUT_SECS - 1e-3, from, to);
            assert!(
                before.1 >= dim && before.1 < mid,
                "出段末高度单调有界逼近 mid（不越界）：{before:?}"
            );
            if to > from {
                assert_eq!(before.0, from, "forward 出段顶边恒 from");
            } else {
                assert!(
                    before.0 > to && before.0 < from,
                    "backward 出段顶边在两目标间向 to 推进：{before:?}"
                );
            }
        }
    }

    /// 钉位通道（qfw 分支语义）：forward 出段顶恒 from（L535-540
    /// posAni1 start==end）；backward 入段顶恒 to（L546-552 posAni2
    /// start==end）——钉位断言锁方向语义防两分支混淆。
    #[test]
    fn slide_geometry_pinned_channel_per_direction() {
        // forward 出段中段（elapsed 0.1）：顶恒 from
        let (top, _) = slide_indicator_geometry(0.1, 37.0, 99.0);
        assert_eq!(top, 37.0, "forward 出段顶钉旧位（qfw isForward posAni1）");
        // backward 入段中段（elapsed 0.3）：顶恒 to
        let (top, _) = slide_indicator_geometry(0.3, 99.0, 37.0);
        assert_eq!(
            top, 37.0,
            "backward 入段顶钉新位（qfw posAni2 start==endPos）"
        );
    }

    /// 时长常量锁定（消费面证明——T1-M1 对账）：出段时长 drives 相位分界
    /// （elapsed == OUT 命中伸长顶点——OUT 换值此断言真红）；入段时长
    /// **参与**总程（elapsed 到 OUT+IN−ε 未落位）。IN 侧判别面为结构级
    /// （探针点随常量自移——IN 换值不红，仅「IN 被移出总程 / 总程被砍
    /// 短到探针点前」才红；值级由集成面 `twenty_two_constants_match_spec`
    /// == 0.4 锁死——t2-r1 T2-M3 措辞降级勘正）：本单测锁「常量进解算
    /// 真实消费」，不锁「常量值决定总程恰值」。
    #[test]
    fn slide_geometry_consumes_duration_constants() {
        // OUT 消费：出段终点恰为伸长顶点（若时长常量缺席/为 0，此处已落位）
        let (_, len) = slide_indicator_geometry(NAV_BAR_SLIDE_OUT_SECS, 37.0, 99.0);
        assert_eq!(len, 86.0, "OUT_SECS drives 相位分界（伸长顶点在出段终点）");
        // IN 消费：总程前一瞬仍在飞行（高度 > dim——未收缩完；结构级
        // 判别面——t2-r1 T2-M3 措辞降级）
        let (_, len) = slide_indicator_geometry(
            NAV_BAR_SLIDE_OUT_SECS + NAV_BAR_SLIDE_IN_SECS - 0.01,
            37.0,
            99.0,
        );
        assert!(
            len > NAV_BAR_INDICATOR_HEIGHT,
            "IN_SECS 参与总程（总程末端仍在入段相位未落位——结构级判别，\
             值级归集成面 22 常量断言）：{len}"
        );
    }
}
