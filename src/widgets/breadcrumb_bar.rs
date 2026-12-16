//! Fluent BreadcrumbBar（WinUI 3 BreadcrumbBar 直译件——**官方正役控件**
//! ，形态正源 = mux 源码；规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/breadcrumb-bar.md 文档阶段）。
//!
//! 路径显示 + 回跳辅助的轻导航件：items 末位 = 当前项（**静态文本、不可
//! 交互、无事件通道**——官方 LastItem 态塌缩直译）；其余项可点击，点击发
//! `on_item_clicked(原始索引)`（溢出态对消费方透明——下拉隐藏项点击经
//! 下拉路径透传其原始索引，BB-12；**无 `selected` 参数**：面包屑无选中
//! 态，「点击回跳截断路径」由调用方在回调里自行截断 items 切片——官方
//! ItemsSource 数据驱动模式直译，每帧重读切片即时生效）。
//!
//! 交付面（50-plan 阶段划分）：T1 栏本体（布局预算 + 项/chevron/
//! ellipsis/当前项 + 键盘 + a11y + 点击回调）+ T2 ellipsis 下拉（Popup
//! 自构造 + 自定义行 + 溢出解除清锚）；gallery/快照归 T3。
//!
//! 坑注（设计 review 六轮 + 实现期机制结论，随实现留档；= 30-spec 组件
//! 页坑注节蓝本——T1 面 + T2 下拉面）：
//!
//! - **hover/pressed 是前景变淡、无底块**（官方 TextFill α 阶直译）：
//!   反馈通道只有文字深浅——hover 比静止淡（[`Palette::breadcrumb_fg_hover`]
//!   ）、pressed 比 hover 更淡（[`Palette::breadcrumb_fg_pressed`]），
//!   方向 = 向背景色收敛（dark 逐档变暗 / light 逐档变浅——两主题同型
//!   反向）。与桌面常见 hover 变实直觉相反、与 qfw（hover 变实
//!   0.61→1.0）方向相反——消费方拿 qfw 或常见桌面控件当预期时勿报
//!   「hover 写反」；与 Subtle 底块两型（hover_bg/pressed_bg）是两套
//!   语义，勿互串判读（style.md 总则第三型——前景 α 阶递减系）
//! - **chevron 恒 `text_primary`**：项文字 hover/pressed 变淡时其后
//!   chevron 深浅不变（官方 chevron 列 Foreground 独立于项按钮状态档
//!   直译，BB-14）——唯一「同项内两色差」形态是官方特征非 bug；ellipsis
//!   字形则随项前景三档（在按钮内容 Grid 内继承 Foreground 直译）
//! - **当前项不可交互**：末位是静态文本，点击无任何事件（官方 LastItem
//!   态按钮塌缩直译——官方 Current\* 状态系资源五键在本件无消费面，
//!   申报留档勿按「缺 Current 态」报）；a11y 分流 = 可交互项
//!   [`Role::Button`]、当前项 [`Role::TextRun`]（静态文本语义位——
//!   accesskit 0.16 起 `StaticText` 更名 `Label`、0.25 无旧名变体；
//!   `TextRun` 为 `InlineTextBox` 后身非其更名后身，选它因 egui 管线
//!   对 Label 节点 label 走 value 通路断按名查询，TextRun 走 name 通路
//!   正常且同属不可点击分类）
//! - **命中区不含尾挂 chevron（交互面口径）**：chevron 上 2px padding +
//!   字形宽的区域无反馈不可点（官方命中面 = PART_ItemButton 内容列直译
//!   ，BB-3）——分隔符语义不可点是官方形态自然属性；焦点环同样贴文本列。
//!   预算面口径与之分立（v7 勘正 I-t1-1）：溢出预算宽 = 命中区宽 +
//!   尾挂 chevron 块宽（官方 DesiredSize = 内容列 + chevron 列两列）——
//!   交互面「不含」与预算面「含」两口径勿混（下条）
//! - **首项可隐、末项恒可见**：溢出折叠无根项保护（官方同——路径根也
//!   会被藏进下拉）；折叠边界由「祖先总宽必须大于 ellipsis 自身宽」条件
//!   托底（藏了不省地方则不藏——官方双条件 L83-84 直译）
//! - **行高差**：官方项行高 LineHeight 20（项 26 / 下拉行本体 36 总高 42
//!   ）；本库内置字体行高较低，项高 = 文字自然高 + padding 纵和 6（几何
//!   断言锁恒等式不锁绝对值，BB-16）——直译 padding 维持，勿按 bug 修。
//!   内置字体实测：项文字 galley 自然高 ≈16px（项命中区高 ≈22px vs 官方
//!   26px；bar_h 恒等式断言承载，绝对值不进断言面）
//! - **溢出判定无状态每帧重算**（官方 MeasureOverride 亦每帧纯计算——
//!   无 Memory 锚）：窗口拖拽逐帧收敛/展开；超宽祖先二次收敛分支不随
//!   直译（BB-6——egui 每帧无状态重算天然等价；祖先项 galley 统一
//!   Truncate(available_width)、末项按 [`last_item_constraint`] 槽位约束
//!   截断，官方 L74-81 主路径已由 BB-17 补直译；官方 Viewbox 缩放场景
//!   二次判定路径不复刻——egui 无 Viewbox）
//! - **末项槽位约束测量与预算宽口径**（BB-17，v7 勘正 I-t1-1）：溢出
//!   决策前末项先按「可用宽 − min(祖先总宽, ellipsis 宽)」截断预算
//!   （galley Truncate 于 constraint − padding 横和——约束作用于含
//!   padding 的整项，与官方 DesiredSize 语义对位）——双条件、折叠累计
//!   与最终渲染宽均消费约束后的末项宽。**探针入参 = 预算宽口径**：
//!   祖先/ellipsis = 命中区宽 + 尾挂 chevron 块宽（非末项与 ellipsis
//!   ——官方 DesiredSize 两列直译；ellipsis 态 chevron 保留 xaml
//!   L96-102）、末项 = 命中区宽（LastItem 态 chevron 塌缩 xaml L89-95
//!   ）——**预算单位 = 渲染步进单位**，keep-from-end 接受判定直接保证
//!   渲染右缘不超容器（纯命中宽口径下渲染超右缘
//!   (1+可见祖先数)×chevron 块宽、该保证形同虚设——I-t1-1 修正面，
//!   tests 紧张态夹具钉宽 250 为判别载体）
//! - **节点 id 派生两通道**（BB-18/r3-I-C）：inline 项/bar 容器不存跨帧
//!   状态、走 `next_auto_id` peek + salt（peek 链 salt 两枚字面量互异 +
//!   项节点序号层 = 派生空间互斥零撞号——裸 next_auto_id 撞号会吞 a11y
//!   节点，info_bar/navigation_view 先例）；**ellipsis 节点存跨帧状态
//!   （下拉开态，T2 点亮），走官方稳定通道
//!   `ui.make_persistent_id`**——`next_auto_id` 官方禁则「勿用于存状态
//!   widget」（前置 widget 数变化即键漂移：漂移窗口内清锚失效、开态挂
//!   旧键无人 keep 被 egui abandoned cleanup 每帧清——弹层意外关闭一帧
//!   、开态丢失；漂回时旧键槽必已空、「无点击自复开」不可达，t2-r1
//!   M-t2-1 勘正——稳定键防的是键漂致开态意外关闭）；popup id =
//!   `ellipsis_id.with("popup")` 随之
//!   稳定（T2 消费）。家族对照申报：combo_box 的 anchor id 同为 allocate
//!   自动分配、同等暴露此面（anchor 恒在场故键漂时行为自愈）——本件因
//!   缺席帧跨帧清锚通道而升级为显式稳定通道，家族张力申报在档
//! - **同 id scope 单实例约束**（BB-19/r4-I-D）：ellipsis 持久键 salt 为
//!   固定字面量、派生基 scope_id 兄弟 `Ui` 共享（同一父 Ui 上先后调用的
//!   两个 breadcrumb_bar 共享同一 scope；各自包一层无 salt 子 `Ui` 亦
//!   共享父 scope）⇒ **同一 id scope 内仅支持一个实例**。多实例失效面：
//!   同 scope 非溢出实例的缺席帧清锚逐帧压制溢出实例弹层（即开即关）；
//!   双溢出实例同帧撞节点 id + 弹层跨实例串线。单实例覆盖官方推荐场景
//!   主流消费（一应用一路径栏）；多实例场景（如双栏文件管理器双路径栏）
//!   当前不做。隔离两通道：**短期规避（现役可用）** = 各自包一层带 salt
//!   的子 Ui（`UiBuilder::id_salt`——**各包裹 salt 须互异**，salt 相同或
//!   均缺省仍同 scope；gallery 两载体并存即按此隔离）；**回补口（未来）**
//!   = 控件原生 salt 参数（随多实例消费实证评估）。测试夹具全单实例与
//!   约束一致（c 案不设多实例断言——约束排除的行为不断言其不撞）
//! - **下拉开态清锚双通道**（BB-18/r2-I-B/r1-M3）：`SetOpenCommand` 唯
//!   一消费点在 `Popup::show()` 内部——缺席帧无锚 `Response`、builder
//!   链不可构造，命令无处交付。故：①在场帧 = `.open_memory(Toggle/
//!   None)`；②缺席帧（溢出解除）= 公开静态 API [`Popup::close_id`]
//!   逐帧无条件调用（幂等——对未开 popup 无副作用），popup id =
//!   `ellipsis_id.with("popup")`（egui `default_response_id` 公开派生
//!   规则——与 open_memory 同键单一真源，无第二份 temp 存储）。行为面：
//!   弹层随锚件消失当帧不渲染、清锚防开态与历史耦合残留（开态记忆挂
//!   旧键无人 keep 会被 egui abandoned cleanup 每帧兜底清、漂回「自复
//!   开」不可达——显式清锚的价值 = 当帧清 + 语义显式、勿依赖 cleanup
//!   内部细节，t2-r1 M-t2-1 勘正口径；官方 flyout 随宿主重排 light
//!   dismiss 的同位语义）
//! - **下拉行点击沟不关层**：命中区 = 行本体（含 padding），行间
//!   margin 沟（横 5）与 presenter padding 区的点击落在 popup area 全
//!   rect 内被弹层吞掉、层保持开（egui 内建 Popup 全 rect 判定——官方
//!   light dismiss 行间点击同样不关）——**与 menu_flyout 自实现 shell
//!   的「点沟关层」家族语义不同源，勿互引**（r3-M-iii）；层外控件点击
//!   照常触发（CloseOnClickOutside 语义随基建，popup 家族坑注）
//! - **下拉 presenter MinHeight 恒等差**（实现期核实项 2）：官方
//!   MinHeight 40 为 presenter **总高**语义；本库 `set_min_height(40)`
//!   施加于内容层——总高 = 内容 40 + presenter padding 纵和 4 + stroke
//!   2 = **46 起步**（恒等差 6，egui Frame 尺寸公式 = content_size +
//!   inner_margin + 2 × stroke.width——frame.rs 尺寸 doc；t2-r1 独立
//!   实测 3 行 case 总高 120 = 内容 114 + 6 恒等式成立）；内容超 40 时
//!   总高 = 内容 + 6。官方 40 vs 本库 46 的 6px 视觉差申报，勿按 bug 修
//! - **下拉 presenter 宽度钉定（内容自适应 + 456 上限）**（实现期核实
//!   项 1 得值 + t2-r1 I-t2-1 修复面）：官方 `FlyoutThemeMaxWidth` =
//!   456 直译（mux 仓 XbfResourceDictionaryTest.v2.1.xaml 三主题字典
//!   一致 + FlyoutPresenter_themeresources L31 ThemeResource 引用）。
//!   宽度 = 最长隐藏行文本（Truncate(`MAX_ROW_TEXT_WIDTH` 422 预算）
//!   加 chrome 34，经 builder `.width()` 钉定 sizing-pass 宽与闭包
//!   `set_min_width` 同值稳态锚——**缺一不可**：`.width` 缺席则首帧顶
//!   满未钉定的 default_area_size（600）自锁 ≈586；`set_min_width`
//!   缺席则 Area::end 每帧按内容 min_size 覆盖尺寸、行满宽分配下每帧
//!   −5 失控收缩（两者均实测踩坑，combo_box 同款自锁）。行文本超预算
//!   截断在 422 内（官方 TextTrimming 对位）——预算封顶即上限封顶
//! - **下拉 sizing pass 纪律**（popup.md 坑注先例同型）：开层首帧 =
//!   sizing pass（不可见、`ui.is_enabled()` 恒 false）——下拉行色档
//!   判定/回调不依赖该帧（contains_pointer 恒 false 天然 rest 档、
//!   sizing pass 无交互事件回调不可达）；关闭当帧层仍渲染（egui
//!   `set_close` 当帧渲染完才关），kittest 关闭类断言统一双帧推进
//! - **键盘集官方直译、Home/End 无**：←/→ 移焦上一/下一**可见**项
//!   （ellipsis ↔ 首可见项直跳——隐藏项无 interact 节点天然跳段）+ 到
//!   端停不回绕 + 移焦不换选不移位（不写任何状态不发回调）；Tab 逐项
//!   停靠（当前项静态文本不进 Tab 序）；Enter/Space 合成点击白得；官方
//!   源码无 Home/End 处理——与 pivot（Home/End 直切首末）/ nav_bar
//!   （Home/End 移焦首尾）/ navigation_view（同 nav_bar）各有 Home/End
//!   相反，**各随正源勿互推**；四方对照（本件 ←/→ 水平移焦跳隐藏段 +
//!   到端停；pivot ←/→ 直接换选 + 焦点随迁；nav_bar ↑/↓ 竖直移焦不换选
//!   + 回绕；segmented ←/→ 移焦不换选 + 不回绕）互引归组件页（T4）
//! - **溢出态 a11y**：隐藏项不注册 interact（结构性不在焦点链与 a11y
//!   树——官方 arrange 零矩形 + ellipsis 降 Raw 的等价更干净形态，BB-11
//!   申报）；官方可见项重编号 PositionInSet/SizeOfSet 与焦点首次落入编排
//!   砍档申报（前者 egui 0.38 / accesskit 无通道；后者由 Tab 序注册次序
//!   天然达成——ellipsis 注册最前，行为等价无专门编排）
//! - **焦点锁 filter 次帧生效**：聚焦项逐帧
//!   `set_focus_lock_filter(horizontal_arrows)`（egui 内建方向键空间焦点
//!   导航会抢先移焦——navigation_bar.rs 竖直锁水平镜像）；focus() 后须
//!   先 run 一帧再按键（kittest 驱动时序，tab_view 教训同款）；has_focus
//!   是活读——聚焦位一次性捕获（同帧连跳坑注，navigation_bar 手法直引）
//! - **无动画面**（BB-13）：状态切换瞬时（官方模板 VisualState 纯 setter
//!   无 storyboard 直译）——快照单 run 直拍确定性前提
//! - **RTL 不做**（官方 E973 ChevronLeftMed + RTL visual state 双向支持
//!   ——家族砍档）；对位字形 E973 码位留档，回补口 = 布局方向参数
//! - `Option<impl Trait>` 实参 None 需 turbofish 类型标注
//!   （`None::<fn(usize)>`）——推断限制（E0283），navigation_view 先例
//!   口径（doc 见 [`breadcrumb_bar`]）
//! - **正源层级**：WinUI 3 框架核心件（官方正役）——实机对照入口 =
//!   WinUI Gallery 应用 BreadcrumbBar 页 + Win11 Explorer 地址栏（同
//!   视觉语言）；快照字体：内置字体链（夹具英文路径词）——生产 CJK 消费
//!   场景字形随字体栈，快照判占位形/位置/着色不判字形形状

use egui::{
    Align, CornerRadius, EventFilter, Id, Key, Layout, Margin, Popup, PopupCloseBehavior,
    PopupKind, Rect, Response, Role, ScrollArea, Sense, SetOpenCommand, TextStyle, TextWrapMode,
    Ui, Vec2, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::icons;
use crate::palette::palette;
use crate::spec::{CORNER_CONTROL, FONT_SIZE_BODY, FONT_SIZE_SMALL};

use super::popup::popup_frame;

// ---- 组件专有常量（八枚全 pub——§0.3 command_bar 教训口径：常量面 =
//      消费面；官方 xaml 资源逐字直译，出处见各条）----

/// 项命中区 padding 横 1 纵 3（官方 xaml L168 `Padding="1,3"` 直译；
/// 消费点 = 项命中区宽预算（x 步进）+ 命中区 rect 构造 + 文本绘制锚）
pub const BREADCRUMB_ITEM_PADDING: Vec2 = Vec2::new(1.0, 3.0);
/// chevron 块 padding 横 2 纵 0（官方 themeresources L7
/// `BreadcrumbBarChevronPadding=2,0` 直译；消费点 = chevron 块宽预算
/// （步进 = 命中宽 + 字形宽 + 横和 4）+ [`chevron_rect`] 探针 + 字形
/// 绘制锚）
pub const BREADCRUMB_CHEVRON_PADDING: Vec2 = Vec2::new(2.0, 0.0);
/// ellipsis 命中区 padding 四周 3（官方 xaml L277 `Padding="3"` 直译；
/// 消费点 = ellipsis 命中区宽预算（字形宽 + 6）+ rect 构造 + 字形绘制锚）
pub const BREADCRUMB_ELLIPSIS_PADDING: f32 = 3.0;
/// 下拉行内 padding（左 11 上 7 右 11 下 9——官方 xaml L31 `11,7,11,9`
/// 逐字直译；T2 消费点 = 下拉行本体（行高 = galley 高 + 纵和 16））
pub const BREADCRUMB_DROPDOWN_ITEM_PADDING: (f32, f32, f32, f32) = (11.0, 7.0, 11.0, 9.0);
/// 下拉行外 margin 横 5 纵 3（官方 xaml L32 `Margin="5,3"` 逐字直译；
/// T2 消费点 = 行命中区不含沟（沟 5）+ 行间纵距 6）
pub const BREADCRUMB_DROPDOWN_ITEM_MARGIN: Vec2 = Vec2::new(5.0, 3.0);
/// 下拉 presenter padding 横 0 纵 2（官方 xaml L119 `Padding="0,2"` 逐字
/// 直译；T2 消费点 = `popup_frame` 换参——presenter 内容区）
pub const BREADCRUMB_DROPDOWN_PRESENTER_PADDING: Margin = Margin {
    left: 0,
    right: 0,
    top: 2,
    bottom: 2,
};
/// 下拉 presenter 最小总高（官方 xaml L127 `MinHeight="40"` 逐字直译；
/// T2 消费点 = 内容层 `set_min_height`——总高恒等差实测对账随 T2）
pub const BREADCRUMB_DROPDOWN_MIN_HEIGHT: f32 = 40.0;
/// 下拉滚动上限（家族收敛值——combo_box `COMBO_MAX_DROPDOWN_HEIGHT` 同
/// 值恰合、语义位独立保留互不引用（pivot padding 先例申报法）；官方本面
/// 无显式资源（窗内约束）；T2 消费点 = `ScrollArea::max_height`）
pub const BREADCRUMB_DROPDOWN_MAX_HEIGHT: f32 = 504.0;
/// 下拉 presenter 宽度上限（官方 `FlyoutThemeMaxWidth` = 456 直译——
/// mux 仓 `XbfResourceDictionaryTest.v2.1.xaml` 三主题字典一致值 +
/// `FlyoutPresenter_themeresources.xaml` L31 ThemeResource 引用，BB-5
/// 预设「得值后立常量」兑现；T2 消费点 = `MAX_ROW_TEXT_WIDTH` 文本
/// Truncate 预算封顶（预算封顶即上限封顶——I-t2-1 修复面）+ presenter
/// 钉定宽 cap 454（内容区口径，+ stroke 2 = 456））
pub const BREADCRUMB_DROPDOWN_MAX_WIDTH: f32 = 456.0;

// ---- 私有 salt（不入公开面——家族先例口径；20-api 私有常量节）----

/// 项节点 id salt（peek 链——裸 next_auto_id 撞号会吞 a11y 节点，
/// info_bar/navigation_view 先例；与容器 salt 字面量互异 + `.with(i)`
/// 序号层 = 派生空间互斥零撞号，r3-M-i 区分层）
const ITEM_ID_SALT: &str = "fluent2_breadcrumb_bar_item";
/// bar 容器节点 id salt（peek 链独立字面量——与项 salt + 序号层互斥）
const BAR_ID_SALT: &str = "fluent2_breadcrumb_bar_container";
/// ellipsis 节点 id salt（**官方稳定通道 `make_persistent_id`**——存跨
/// 峰状态节点禁 peek 链，BB-18/r3-I-C；自有字面量与 peek 链两 salt 语义
/// 位互异；popup id = `ellipsis_id.with("popup")` 随之稳定，T2 消费）
const ELLIPSIS_ID_SALT: &str = "fluent2_breadcrumb_bar_ellipsis";
/// 下拉行文本 Truncate 预算宽（= presenter 上限 456 − 行 chrome 34——
/// 行 padding 横和 22 + margin 横和 10 + stroke 2）：预算封顶即上限封
/// 顶——超长隐藏项文本截断到 422、popup 钉定宽 = 422 + 34 = 456 恰合
/// 上限（官方 FlyoutPresenter MaxWidth + TextTrimming 组合的对位——
/// I-t2-1 修复面；消费点 = 下拉行 galley 预算 + presenter 宽度钉定
/// 预算两处同值）
const MAX_ROW_TEXT_WIDTH: f32 = BREADCRUMB_DROPDOWN_MAX_WIDTH - 34.0;

/// 面包屑项参数集（官方 ItemsSource 项的文本面直译——官方 Item 是任意
/// 对象 + ItemTemplate 渲染，egui 化首版取文本面；单字段参数集留富模板
/// 扩展位（回补口 = 加内容闭包或富文本字段——overview 非目标节）。家族
/// 项参数集口径（PivotItem/SegmentedItem/NavBarItem 同构——pub 字段直接
/// 构造 + [`BreadcrumbItem::new`] 构造器链）。
///
/// 项级 enabled 不做（官方无项级来源属性——Disabled 档属 ItemTemplate
/// 自定义面 = 富模板面的一部分；整条 bar disabled 走 `ui.is_enabled()`
/// 框架通道，BB-8 申报）。
#[derive(Clone)]
pub struct BreadcrumbItem {
    /// 项文本（a11y label 同源；超容器宽单行省略——galley Truncate 预算）
    pub text: WidgetText,
}

impl BreadcrumbItem {
    /// 构造面包屑项
    pub fn new(text: impl Into<WidgetText>) -> Self {
        Self { text: text.into() }
    }
}

/// WinUI 3 BreadcrumbBar 直译件（**官方正役控件**——形态正源 mux 源码，
/// 非官方形态件收录条款不适用本件）。
///
/// 路径显示 + 回跳辅助的轻导航件：items 末位 = 当前项（**静态文本、不可
/// 交互、无事件通道**——官方 LastItem 态直译）；其余项可点击，点击发
/// `on_item_clicked(原始索引)`（溢出态下被隐藏项的点击经下拉路径透传其
/// 原始索引——索引恒为 items 切片原始值，溢出态对消费方透明，BB-12）。
///
/// **无 `selected` 参数**：面包屑无选中态，当前项 = items 末位是调用方
/// 数据的事实（items 顺序即路径）——「点击回跳截断路径」由调用方在回调
/// 里自行截断 items 切片（官方 ItemsSource 数据驱动模式直译：控件只通知
/// 点击、路径管理归调用方；每帧重读切片 = 数据变更即时生效）。
///
/// 溢出：总宽超容器时左侧项折叠进 ellipsis（keep-from-end——末项恒可见、
/// 首项可隐、判定无状态每帧重算）；点击 ellipsis 开下拉（**隐藏项逆序**
/// 列表——items[first_visible−1] 在首行；点击下拉行关层并回调其原始
/// 索引）；溢出解除（拖宽）时 ellipsis 消失即关闭弹层并清开态（不自行
/// 复开——清锚双通道见模块坑注）。
///
/// `on_item_clicked` 为 `Option`（官方 ItemClicked 事件可选订阅直译——
/// 只展示不导航是合法消费面）；`None` 实参需 turbofish 类型标注
/// `None::<fn(usize)>`（E0283——navigation_view 先例坑注）。
///
/// **同 id scope 单实例约束**（BB-19）：下拉开合态的持久键按官方稳定
/// 通道 `make_persistent_id` 派生（scope_id 基——兄弟 `Ui` 共享 scope），
/// salt 为固定字面量 ⇒ **同一 id scope 内仅支持一个实例**（同 scope 不
/// 限于同父 Ui 直接调用——各自包一层无 salt 子 `Ui` 仍共享父 scope）。
/// 多实例场景（如双栏文件管理器的双路径栏）当前不做；隔离短期规避 =
/// 调用方 `UiBuilder::id_salt` 子 `Ui` 包裹（各包裹 salt 须互异——salt
/// 相同或均缺省仍同 scope）；回补口 = 控件原生 salt 参数（随多实例消费
/// 实证评估）。全述见模块坑注。
///
/// 返回 bar 容器 `Response`（`Sense::hover`——项级交互经回调承载，容器
/// 本身无点击语义）。
pub fn breadcrumb_bar(
    ui: &mut Ui,
    items: &[BreadcrumbItem],
    mut on_item_clicked: Option<impl FnMut(usize)>,
) -> Response {
    let n = items.len();
    // ellipsis 独立走官方稳定通道（存跨帧状态节点——下拉开态，BB-18；
    // next_auto_id 官方禁则「勿用于存状态 widget」）；popup id 派生链
    // 单一真源：`ellipsis_id.with("popup")`（egui `default_response_id`
    // 公开派生规则——与在场帧 `.open_memory` 同键，BB-18/BB-19 申报面）
    let ellipsis_id = ui.make_persistent_id(ELLIPSIS_ID_SALT);
    let popup_id = ellipsis_id.with("popup");
    // 空集：零尺寸占位早退（不进栏分配分支、不渲染不动——segmented/
    // navigation_bar 空集先例）；空集帧语义上也是 ellipsis 缺席帧（双
    // 条件必 false）——缺席清锚幂等通道照常（items 由有清空的弹层残
    // 挂面兜底）
    if n == 0 {
        Popup::close_id(ui.ctx(), popup_id);
        let (_, response) = ui.allocate_exact_size(vec2(0.0, 0.0), Sense::hover());
        return response;
    }

    let ui_enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    let available_width = ui.available_width();

    // ---- 节点 id 派生两通道（BB-18/r3-I-C）----
    // peek 不消费（全部 peek 链节点由同一基值加盐派生，杜绝撞号吞 a11y
    // 节点）：项 id = salt + 序号层、bar 容器 = 独立 "bar" salt——两 salt
    // 字面量互异 + 序号层，派生空间互斥零撞号（r3-M-i）
    let id_base = ui.next_auto_id();
    let item_id = |i: usize| id_base.with(ITEM_ID_SALT).with(i);
    let bar_id = id_base.with(BAR_ID_SALT);

    // ---- galley 预算（BB-17 顺序：ellipsis → 祖先项 Truncate(available)
    //      → ancestors 累计 → constraint → 末项 Truncate(constraint) →
    //      visible_suffix 溢出判定）----
    // ellipsis 字形（MORE 14px——与项同字号，官方 FontSize TemplateBinding
    // 直译；每帧恒预算——约束测量输入，与在场无关）
    let ellipsis_glyph: WidgetText = icons::icon_text(icons::icon::MORE, FONT_SIZE_BODY).into();
    let ellipsis_galley = ellipsis_glyph.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    let ellipsis_hit_w = ellipsis_galley.size().x + BREADCRUMB_ELLIPSIS_PADDING * 2.0;
    let ellipsis_content_h = ellipsis_galley.size().y + BREADCRUMB_ELLIPSIS_PADDING * 2.0;

    // chevron 字形（CHEVRON_RIGHT_MED 12px——FONT_SIZE_SMALL 现役直消费，
    // 官方 BreadcrumbBarChevronFontSize 直译同值）
    let chevron_glyph: WidgetText =
        icons::icon_text(icons::icon::CHEVRON_RIGHT_MED, FONT_SIZE_SMALL).into();
    let chevron_galley = chevron_glyph.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    // 尾挂 chevron 块宽（预算宽合成的第二分量——v7 勘正 I-t1-1：预算宽 =
    // 命中区宽 + 尾挂 chevron 块宽，官方 item DesiredSize = 内容列 +
    // chevron 列两列模板直译，xaml L154-157）。块宽与 hit 位置无关
    // （[`chevron_rect`] 只贴 hit 右缘、宽 = 字形宽 + padding 横和 4），
    // 合成只取 width 维度——一份宽度两处消费：此处预算期合成 + 渲染期
    // x 步进消费同一块宽（无重复计算面，v7-check §三.4 合成时序）
    let chevron_block_w = chevron_rect(Rect::ZERO, chevron_galley.size()).width();

    // 祖先项（非末位）统一 Truncate(available_width)——超宽祖先单行省略
    // 到容器宽（官方 L64 min(width, availableWidth) 收敛的 egui 对位，
    // BB-6）；命中区宽 = galley + padding 横和（交互面不含尾挂 chevron
    // ——BB-3）；预算宽 = 命中区宽 + chevron 块宽（v7——喂探针口径）
    let mut ancestor_galleys = Vec::with_capacity(n - 1);
    let mut ancestor_hit_widths = Vec::with_capacity(n - 1);
    let mut ancestor_budgets = Vec::with_capacity(n - 1);
    for item in &items[..n - 1] {
        let galley = item.text.clone().size(FONT_SIZE_BODY).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            available_width,
            TextStyle::Body,
        );
        let hit_w = galley.size().x + BREADCRUMB_ITEM_PADDING.x * 2.0;
        ancestor_hit_widths.push(hit_w);
        ancestor_budgets.push(hit_w + chevron_block_w);
        ancestor_galleys.push(galley);
    }
    let ancestors_width: f32 = ancestor_budgets.iter().sum();

    // ellipsis 预算宽 = 命中区宽 + 尾挂 chevron 块宽（Ellipsis 态 chevron
    // 保留 xaml L96-102——官方 ellipsisWidth = ellipsis 按钮整体
    // DesiredSize，cpp L56）
    let ellipsis_budget_w = ellipsis_hit_w + chevron_block_w;

    // 末项槽位约束（BB-17——官方 L74-81 主路径直译）；末项 galley
    // Truncate(constraint − padding 横和)（约束作用于含 padding 的整项，
    // 与官方 DesiredSize 语义对位——溢出态末项命中宽 ≤ constraint；末项
    // 预算 = 命中宽——LastItem 态 chevron 塌缩 xaml L89-95，v7 例外口径）
    let constraint = last_item_constraint(ancestors_width, ellipsis_budget_w, available_width);
    let last_galley = items[n - 1].text.clone().size(FONT_SIZE_BODY).into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        (constraint - BREADCRUMB_ITEM_PADDING.x * 2.0).max(0.0),
        TextStyle::Body,
    );
    let last_hit_width = last_galley.size().x + BREADCRUMB_ITEM_PADDING.x * 2.0;

    // 溢出判定（探针即实现本体——绘制路径消费 [`visible_suffix`]；
    // 无状态每帧重算，BB-10。预算单位 = 渲染步进单位——keep-from-end
    // 接受判定直接保证渲染右缘不超容器，BB-17 v7）
    let (first_visible, ellipsis_rendered) = visible_suffix(
        &ancestor_budgets,
        last_hit_width,
        ellipsis_budget_w,
        available_width,
    );

    // bar_h = max(ellipsis 内容高【在场时】, 项内容高)——官方
    // GetBreadcrumbBarItemsHeight 直译；内容高 = max galley 高 + padding
    // 纵和（恒等式断言不锁绝对值——BB-16）
    let item_content_h = ancestor_galleys
        .iter()
        .map(|g| g.size().y)
        .chain(std::iter::once(last_galley.size().y))
        .fold(f32::NEG_INFINITY, f32::max)
        + BREADCRUMB_ITEM_PADDING.y * 2.0;
    let bar_h = if ellipsis_rendered {
        item_content_h.max(ellipsis_content_h)
    } else {
        item_content_h
    };

    // ---- bar 容器（底透明零绘制——官方 Background/BorderBrush 全
    //      Transparent 直译；占满可用宽——官方 Stretch 直译）----
    // 空间预留（返回的原生 auto id 消费即弃——容器节点走 "bar" salt，
    // 与项 salt 互斥）
    let (_, bar_rect) = ui.allocate_space(vec2(available_width, bar_h));
    let bar = ui.interact(bar_rect, bar_id, Sense::hover());
    bar.widget_info(|| WidgetInfo::labeled(Role::Navigation, ui_enabled, String::new()));

    // ---- 项 rect 构造（x 累计步进 = 命中宽 + chevron 块宽【非末项】；
    //      项间无额外 gap——缝全由 chevron padding 横和承担；egui 默认
    //      item_spacing 不参与，自算 rect 排布。步进单位 ≡ 预算单位
    //      （v7 I-t1-1——同一 chevron 块宽两处消费：预算期合成 + 此处
    //      渲染期步进，keep-from-end 接受判定直接保证渲染右缘不超容器
    //      ，BB-17 渲染保证的成立前提））----
    // 各元素垂直居中（同字号单行下两者相等——top 恒 = 栏顶）
    let item_top = bar_rect.top() + (bar_h - item_content_h) * 0.5;
    let ellipsis_top = bar_rect.top() + (bar_h - ellipsis_content_h) * 0.5;
    let mut x = bar_rect.left();
    let mut ellipsis_hit: Option<Rect> = None;
    let mut ellipsis_block: Option<Rect> = None;
    if ellipsis_rendered {
        // ellipsis 在最左（官方元素序——元素 0 = ellipsis，BB-12 在控件
        // 内消化），其后尾挂 chevron（Ellipsis 态保留——xaml L96-102 直译）
        let hit = Rect::from_min_size(
            pos2(x, ellipsis_top),
            vec2(ellipsis_hit_w, ellipsis_content_h),
        );
        let block = chevron_rect(hit, chevron_galley.size());
        ellipsis_hit = Some(hit);
        ellipsis_block = Some(block);
        x = block.right();
    }
    // 可见项 rect（rects[k] ↔ items[first_visible + k]——末位无 chevron）
    let mut rects = Vec::with_capacity(n - first_visible);
    for &hit_w in &ancestor_hit_widths[first_visible..] {
        let hit = Rect::from_min_size(pos2(x, item_top), vec2(hit_w, item_content_h));
        x = chevron_rect(hit, chevron_galley.size()).right();
        rects.push(hit);
    }
    let last_hit = Rect::from_min_size(pos2(x, item_top), vec2(last_hit_width, item_content_h));
    rects.push(last_hit);

    // ---- 交互注册（分流——BB-7/BB-11）：可交互项（非末位且可见）→
    //      Sense::click + Role::Button + label = text；当前项（末位）→
    //      Sense::hover + 静态文本节点 + label = text（结构性无事件通道，
    //      不注册 click——官方塌缩按钮语义）；ellipsis（在场时）→
    //      Sense::click + Role::Button + label = "More"（官方自动化名
    //      en-us resw 逐字直译）；隐藏项不注册（结构性不在焦点链与 a11y
    //      树——BB-11）；ui 级 disabled 注册照常——`ui.disable()` 框架
    //      通道令 clicked() 恒 false + enabled=false 透传（navigation_bar
    //      家族先例，r2-M-D——不设 disabled 特支）。ui.interact 级静态
    //      文本 role 载体 = Role::TextRun（accesskit 0.16 起 StaticText
    //      更名 Label、0.25 无旧名变体；TextRun 为 InlineTextBox 后身
    //      非其更名后身——选它因 egui 管线对 Label 节点 label 走 value
    //      通路断按名查询，TextRun 走 name 通路正常且同属不可点击分类
    //      ，坑注申报）----
    let interactive_count = n - 1 - first_visible;
    let mut responses = Vec::with_capacity(rects.len());
    for (k, &rect) in rects.iter().enumerate() {
        let i = first_visible + k;
        let resp = if i + 1 < n {
            let r = ui.interact(rect, item_id(i), Sense::click());
            r.widget_info(|| {
                WidgetInfo::labeled(Role::Button, ui_enabled, items[i].text.text().to_string())
            });
            r
        } else {
            let r = ui.interact(rect, item_id(i), Sense::hover());
            r.widget_info(|| {
                WidgetInfo::labeled(Role::TextRun, ui_enabled, items[i].text.text().to_string())
            });
            r
        };
        responses.push(resp);
    }
    let ellipsis_resp = ellipsis_hit.map(|rect| {
        let r = ui.interact(rect, ellipsis_id, Sense::click());
        r.widget_info(|| WidgetInfo::labeled(Role::Button, ui_enabled, "More".to_string()));
        r
    });

    // ---- 键盘 ←/→（官方集直译——BB-9：移焦跳隐藏段 + 到端停不回绕 +
    //      不写任何状态不发回调；Home/End 官方无不做）----
    // 焦点序列（显示序）：ellipsis（若在场）+ 可见交互项——当前项静态
    // 文本不进 Tab/方向键链（官方 LastItem 态塌缩等价）
    let focus_ids: Vec<Id> = ellipsis_rendered
        .then_some(ellipsis_id)
        .into_iter()
        .chain((first_visible..n - 1).map(&item_id))
        .collect();
    let focus_responses: Vec<&Response> = ellipsis_resp
        .iter()
        .chain(responses[..interactive_count].iter())
        .collect();

    // 聚焦项锁横向方向键：egui 0.38 内建方向键空间焦点导航会抢先移焦——
    // 不锁则项间移焦失效（navigation_bar.rs L522-534 竖直锁水平镜像；
    // filter 次帧生效——focus 后先 run 一帧再按键）
    for (pos, resp) in focus_responses.iter().enumerate() {
        if resp.has_focus() {
            ui.memory_mut(|mem| {
                mem.set_focus_lock_filter(
                    focus_ids[pos],
                    EventFilter {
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
        // 聚焦位一次性捕获（has_focus 是活读——request_focus 后真值跟着
        // 变会同帧连跳；navigation_bar.rs L541-543 手法直引）
        let focused_pos = focus_responses.iter().position(|resp| resp.has_focus());
        if let Some(pos) = focused_pos {
            // 移焦相邻可见项：隐藏项无节点天然跳段（ellipsis ↔ 首可见项
            // 直跳）；到端停不回绕（官方无回绕——checked 加减 + get 出界
            // 即 None no-op）
            let target = if arrow_right {
                pos.checked_add(1)
                    .and_then(|next| focus_ids.get(next))
                    .copied()
            } else {
                pos.checked_sub(1)
                    .and_then(|prev| focus_ids.get(prev))
                    .copied()
            };
            if let Some(id) = target {
                ui.ctx().memory_mut(|mem| mem.request_focus(id));
            }
        }
    }

    // ---- 点击处理（恒发——无选中过滤，BB-8；索引 = items 切片原始值，
    //      BB-12；当前项无 clicked 通道——结构性，Sense::hover；ellipsis
    //      点击 = 开/关下拉（toggle）——编排归下方下拉链的 open_memory
    //      通道；ui 级 disabled 由框架通道令 clicked() 恒 false，
    //      ui_enabled 守卫为家族口径双保险）----
    for (k, resp) in responses.iter().enumerate() {
        let i = first_visible + k;
        if i + 1 < n
            && ui_enabled
            && resp.clicked()
            && let Some(cb) = on_item_clicked.as_mut()
        {
            cb(i);
        }
    }

    // ---- 绘制（底透明零绘制——只画前景；判定序 disabled → pressed →
    //      hovered → focus 不参与前景判定【与 rest 同槽——反馈走焦点环】；
    //      hover 判定 contains_pointer 家族坑注——hovered 集只收点击命中
    //      项；前景三档 = 向背景收敛变淡型，坑注申报方向）----
    if ui.is_rect_visible(bar_rect) {
        let painter = ui.painter();
        // chevron 恒主色（BB-14——不随项档；ui 级 disabled 随整 bar 弱化
        // 落 text_muted——10-ui 色面表 disabled 行）
        let chevron_color = if ui_enabled {
            p.text_primary
        } else {
            p.text_muted
        };

        // ellipsis（在场时）：字形随项三档（BB-14——按钮内容继承
        // Foreground 直译）+ 尾挂 chevron + 焦点环贴命中区
        if let (Some(hit), Some(block), Some(resp)) =
            (ellipsis_hit, ellipsis_block, ellipsis_resp.as_ref())
        {
            let color = if !ui_enabled {
                p.text_muted
            } else if resp.is_pointer_button_down_on() {
                p.breadcrumb_fg_pressed
            } else if resp.contains_pointer() {
                p.breadcrumb_fg_hover
            } else {
                p.text_primary
            };
            let g = &ellipsis_galley;
            painter.galley(
                pos2(
                    hit.left() + BREADCRUMB_ELLIPSIS_PADDING,
                    hit.center().y - g.size().y * 0.5,
                ),
                g.clone(),
                color,
            );
            let cg = &chevron_galley;
            painter.galley(
                pos2(
                    block.left() + BREADCRUMB_CHEVRON_PADDING.x,
                    block.center().y - cg.size().y * 0.5,
                ),
                cg.clone(),
                chevron_color,
            );
            if ui_enabled && resp.has_focus() {
                crate::paint_focus_ring(ui, resp, hit, CORNER_CONTROL);
            }
        }

        // 可见项（前景 galley tint 直涂；末项恒 text_primary——rest 档，
        // 无交互档；焦点环贴命中区【文本列——BB-3】，角 CORNER_CONTROL）
        for (k, &rect) in rects.iter().enumerate() {
            let i = first_visible + k;
            let is_last = i + 1 == n;
            let resp = &responses[k];
            let color = if is_last {
                // 当前项：rest 恒主色（无 hover/pressed 档——BB-7），
                // disabled 随整 bar 弱化
                if ui_enabled {
                    p.text_primary
                } else {
                    p.text_muted
                }
            } else if !ui_enabled {
                p.text_muted
            } else if resp.is_pointer_button_down_on() {
                p.breadcrumb_fg_pressed
            } else if resp.contains_pointer() {
                p.breadcrumb_fg_hover
            } else {
                p.text_primary
            };
            let galley = if is_last {
                &last_galley
            } else {
                &ancestor_galleys[i]
            };
            painter.galley(
                pos2(
                    rect.left() + BREADCRUMB_ITEM_PADDING.x,
                    rect.center().y - galley.size().y * 0.5,
                ),
                galley.clone(),
                color,
            );
            // 尾挂 chevron（非末项——恒主色；无 interact 节点，BB-3）
            if !is_last {
                let block = chevron_rect(rect, chevron_galley.size());
                let cg = &chevron_galley;
                painter.galley(
                    pos2(
                        block.left() + BREADCRUMB_CHEVRON_PADDING.x,
                        block.center().y - cg.size().y * 0.5,
                    ),
                    cg.clone(),
                    chevron_color,
                );
            }
            if !is_last && ui_enabled && resp.has_focus() {
                crate::paint_focus_ring(ui, resp, rect, CORNER_CONTROL);
            }
        }
    }

    // ---- ellipsis 下拉（T2——BB-4：Popup 自构造 + 自定义行）----
    // 清锚双通道（BB-18/r2-I-B/r1-M3）：①在场帧 = builder 链 `.open_
    // memory(Toggle/None)`（SetOpenCommand 唯一消费点在 Popup::show 内
    // 部——缺席帧无锚 Response、builder 链不可构造，命令无处交付）；
    // ②缺席帧（双条件转 false）= 公开静态 API `Popup::close_id` 逐帧
    // 无条件调用（幂等——对未开 popup 无副作用），popup_id 与
    // open_memory 同键单一真源（无第二份 temp 存储）。行为面：弹层随
    // 锚件消失当帧不渲染、清锚当帧清开态（t2-r1 待裁①实勘：egui
    // `Memory::end_pass` 每帧 abandoned cleanup 兜底清无人 keep 的
    // popup——清锚的独立价值 = 语义显式 + 当帧清 + 不依赖 abandoned
    // cleanup 实现细节；稳定键防的真实后果 = 漂移窗口内弹层意外关闭
    // 一帧，非旧文「自复开」——t2-r1 M-t2-1 勘正，设计文档面归设计
    // 收口员随动）
    if let Some(ellipsis_resp) = &ellipsis_resp {
        // 隐藏集 = 当帧 `visible_suffix` 产出（闭包同帧借引用——每帧
        // 重算，溢出态变化下拉内容即时跟随，BB-12 数据驱动）
        let hidden = &items[..first_visible];
        // 宽度钉定预算（I-t2-1——t2-r1）：最长行文本宽**在 builder 链
        // 前预算**（Truncate([`MAX_ROW_TEXT_WIDTH`])——预算封顶即上限
        // 封顶），经 builder `.width(...)` 钉定 sizing-pass 宽（combo_
        // box.rs L448 通道——`set_min_width` 只封下限，sizing pass 会
        // 消费未钉定的 default_area_size 顶宽自锁 ≈586，实测踩坑）。
        // 钉定值 = 最长行文本 + 行 chrome 34（padding 横和 22 + margin
        // 横和 10 + stroke 2），上限 456（BB-5 兑现）
        let mut max_text_w = 0.0_f32;
        for item in hidden {
            let galley = item.text.clone().size(FONT_SIZE_BODY).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                MAX_ROW_TEXT_WIDTH,
                TextStyle::Body,
            );
            max_text_w = max_text_w.max(galley.size().x);
        }
        // 内容区宽钉定值（set_min_width/.width 的 x 语义 = frame 内容区
        // 宽——不含 stroke 2，area 实宽 = 此值 + 2；chrome 32 = 行 padding
        // 横和 22 + margin 横和 10）。cap = 454 → area 实宽 456 恰合上限
        let popup_width = (max_text_w + 32.0).min(BREADCRUMB_DROPDOWN_MAX_WIDTH - 2.0);
        let content = |ui: &mut Ui| {
            // MinHeight 40 施加于内容层（官方 MinHeight 为 presenter 总
            // 高语义——总高 = 内容 40 + padding 纵和 4 + stroke 2 恒等差
            // 6 申报，坑注）
            ui.set_min_height(BREADCRUMB_DROPDOWN_MIN_HEIGHT);
            // 宽度稳态锚（I-t2-1——与 builder `.width(popup_width)` 同值
            // 双保险）：Area::end 每帧 `state.size = content min_size` 无
            // 条件覆盖（egui area.rs L739）——行本体 = area − 12、内容
            // min_size 只含 margin.left → 无锚则 area 每帧 −5 失控收缩
            // （逐帧实测 578 → 每帧 −5 递减踩坑）；min_width 顶底后
            // min_size ≥ 钉定宽恒成立、area 稳定在钉定值（combo_box 同
            // 款自锁——L452 `ui.set_min_width(ui.available_width())` 的
            // 家族机制，行号随 egui 0.38.1 实勘勘正——t2-r2 Minor 4）
            ui.set_min_width(popup_width);
            // 行距全由 margin 纵和 6 承担（popup.md「勿叠 egui 默认项距」
            // 坑注同款）
            ui.spacing_mut().item_spacing.y = 0.0;
            ScrollArea::vertical()
                .max_height(BREADCRUMB_DROPDOWN_MAX_HEIGHT)
                .show(ui, |ui| {
                    // 行序 = 隐藏项逆序（items[first_visible−1] 在首行
                    // ——官方 hidden 升序经逆序复制的自然排列直译）；
                    // 枚举值 = items 原始索引（BB-12——点击回调收原始
                    // 索引，溢出态对消费方透明）
                    for (i, item) in hidden.iter().enumerate().rev() {
                        let resp = dropdown_row(ui, item);
                        // 点击行 → 关层 + 回调原始索引同帧（官方「先关
                        // flyout 后发事件」单帧等价——BreadcrumbBarItem
                        // .cpp L712-733 直译）；ui 级 disabled 由框架通
                        // 道令 clicked() 恒 false
                        if resp.clicked() {
                            ui.close();
                            if let Some(cb) = on_item_clicked.as_mut() {
                                cb(i);
                            }
                        }
                    }
                });
        };
        let _ = Popup::from_response(ellipsis_resp)
            .open_memory(ellipsis_resp.clicked().then_some(SetOpenCommand::Toggle))
            // kind = Popup 非 Menu（M-t2-2 裁定 a）：egui Menu kind 白得
            // `MenuState::handle_keyboard` 层内 ↑/↓ 行间移焦且回绕
            // （egui menu.rs L233-287），与官方 EllipsisDropDown 无层内
            // 方向键导航不符（10-ui §5 申报）；Popup kind 层级同
            // Foreground（PopupKind::order 两者同支）、Escape/light
            // dismiss 行为不变——裁掉白得即归位官方直译
            .kind(PopupKind::Popup)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .layout(Layout::top_down(Align::LEFT))
            .gap(0.0)
            .frame(popup_frame(p, BREADCRUMB_DROPDOWN_PRESENTER_PADDING))
            .width(popup_width)
            .show(content);
    } else {
        Popup::close_id(ui.ctx(), popup_id);
    }

    bar
}

// ---- 下拉行（T2——官方 BreadcrumbBarItem EllipsisDropDown 态直译：
//      Subtle 底块系——与 inline 前景递减型两型并存勿互串，10-ui 色面
//      表下拉节）----

/// 下拉单行构造（Subtle 底块系三档：rest 零涂 / hover `hover_bg` /
/// pressed `pressed_bg`——判定序 pressed → hovered；前景 disabled
/// `text_muted`、其余恒 `text_primary`——官方 ForegroundPointerOver/
/// Pressed = Primary 直译）。行几何 = 外 margin 横 5 纵 3 +
/// `BREADCRUMB_DROPDOWN_ITEM_MARGIN` + 内 padding 左 11 上 7 右 11 下 9
/// （`BREADCRUMB_DROPDOWN_ITEM_PADDING`）+ 圆角 `CORNER_CONTROL`；行
/// 本体高 = galley 高 + padding 纵和 16（BB-16 恒等式申报——官方 36
/// 本体 + margin 6 = 42 总高）。命中区 = 行本体（含 padding）；行间
/// margin 沟与 presenter padding 区不关层（egui 内建 Popup 全 rect 判
/// 定——与 menu_flyout 自实现 shell 的「点沟关层」家族语义不同源，
/// 勿互引，r3-M-iii）。返回行命中区 `Response`（点击关层与回调由调用
/// 侧编排——`ui.close()` + `on_item_clicked(原始索引)` 同帧）。
///
/// 行内横向用 `with_layout(left_to_right(Align::TOP))`（menu_item 先例
/// 同款——`ui.horizontal()` 的 Center 对齐会 fill 弹层剩余可用高把行
/// rect 垂直居中，实测踩坑见 popup.rs 行布局注释）。
///
/// sizing pass 纪律（popup.md 坑注先例同型）：首帧 sizing pass 不可见
/// 且 `ui.is_enabled()` 恒 false——色档判定/回调不依赖该帧（contains_
/// pointer 在 sizing pass 恒 false 天然 rest 档；sizing pass 无交互事
/// 件回调不可达）。
fn dropdown_row(ui: &mut Ui, item: &BreadcrumbItem) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    let label = item.text.text().to_string();
    // 文本 Truncate([`MAX_ROW_TEXT_WIDTH`] 422)——超长隐藏项文本截断在
    // presenter 上限内不溢出行本体（官方 TextTrimming 对位，I-t2-1；
    // 与 presenter 宽度钉定预算同值同口径——两处同预算同宽）
    let galley = item.text.clone().size(FONT_SIZE_BODY).into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        MAX_ROW_TEXT_WIDTH,
        TextStyle::Body,
    );
    let natural_height =
        BREADCRUMB_DROPDOWN_ITEM_PADDING.1 + BREADCRUMB_DROPDOWN_ITEM_PADDING.3 + galley.size().y;

    // 行外 margin 纵 3（XAML margin 上下不折叠：相邻行 3+3 = 6——行距
    // 全由这里承担，item_spacing.y = 0 已设）
    ui.add_space(BREADCRUMB_DROPDOWN_ITEM_MARGIN.y);
    let resp = ui
        .with_layout(Layout::left_to_right(Align::TOP), |ui| {
            // 左沟 5（命中区不含沟——点沟 = 点弹层体 = 不关层，r3-M-iii）
            ui.add_space(BREADCRUMB_DROPDOWN_ITEM_MARGIN.x);
            let (rect, resp) = ui.allocate_exact_size(
                vec2(
                    ui.available_width() - BREADCRUMB_DROPDOWN_ITEM_MARGIN.x,
                    natural_height,
                ),
                // Sense::click 自带 FOCUSABLE：Tab 可达 + Enter/Space 合
                // 成点击白得（官方 L228-232 直译）
                Sense::click(),
            );
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label.clone()));
            if ui.is_rect_visible(rect) {
                // 底色档（判定序 pressed → hovered——家族口径；rest 零涂
                // = 官方 SubtleFillColorTransparent 直译；disabled 不涂
                // ——官方 SubtleFillColorTransparent L22 直译）
                let fill = if !enabled {
                    None
                } else if resp.is_pointer_button_down_on() {
                    Some(p.pressed_bg)
                } else if resp.contains_pointer() {
                    Some(p.hover_bg)
                } else {
                    None
                };
                if let Some(fill) = fill {
                    ui.painter()
                        .rect_filled(rect, CornerRadius::same(CORNER_CONTROL), fill);
                }
                // 前景（disabled text_muted；hover/pressed 恒主色——
                // 官方 ForegroundPointerOver/Pressed = Primary 直译）
                let color = if enabled {
                    p.text_primary
                } else {
                    p.text_muted
                };
                ui.painter().galley(
                    pos2(
                        rect.left() + BREADCRUMB_DROPDOWN_ITEM_PADDING.0,
                        rect.center().y - galley.size().y * 0.5,
                    ),
                    galley.clone(),
                    color,
                );
                // 焦点环贴行本体（家族口径；官方 FocusVisualMargin −3
                // 外扩不复刻——申报）
                if enabled && resp.has_focus() {
                    crate::paint_focus_ring(ui, &resp, rect, CORNER_CONTROL);
                }
            }
            resp
        })
        .inner;
    ui.add_space(BREADCRUMB_DROPDOWN_ITEM_MARGIN.y);
    resp
}

// ---- 溢出探针（纯函数两枚——探针即实现本体：绘制路径消费 + 模块内
//      单测锁定；`pub(crate)` 家族口径 = segmented/navigation_bar 探针
//      先例。语义 = 官方 BreadcrumbLayout.cpp 逐字，BB-10/BB-17）----

/// 末项槽位约束宽（官方 BreadcrumbLayout.cpp L74-81 主路径直译——BB-17）：
/// `max(0, available_width − min(ancestors_width, ellipsis_width))`。
/// 入参口径（v7 勘正 I-t1-1——官方预算变量 = 含-chevron 总宽）：
/// `ancestors_width` = 各祖先**预算宽**累计、`ellipsis_width` = ellipsis
/// **预算宽**——预算宽 = 命中区宽 + 尾挂 chevron 块宽（官方 item
/// DesiredSize = 内容列 + chevron 列两列模板直译，xaml L154-157；ellipsis
/// 态 chevron 保留 → 其 DesiredSize 同含-chevron，官方 ellipsisWidth =
/// ellipsis 按钮整体 DesiredSize，cpp L56）。消费点 = 末项 galley
/// Truncate 预算（[`breadcrumb_bar`] 布局期）。
///
/// `pub(crate)`（模块内单测锁定 + 绘制路径消费——探针方案甲先例）。
pub(crate) fn last_item_constraint(
    ancestors_width: f32,
    ellipsis_width: f32,
    available_width: f32,
) -> f32 {
    (available_width - ancestors_width.min(ellipsis_width)).max(0.0)
}

/// keep-from-end 溢出判定（官方 BreadcrumbLayout.cpp L83-84 双条件 +
/// L158-190 逐字直译——BB-10）：返回
/// `(first_visible, ellipsis_rendered)`。
///
/// 入参口径（v7 勘正 I-t1-1）：`ancestor_widths` = 各祖先**预算宽**
/// （命中区宽 + 尾挂 chevron 块宽）、`ellipsis_width` = ellipsis 预算宽
/// ——**预算单位 = 渲染步进单位**（官方 DesiredSize 两列直译），keep-
/// from-end 接受判定直接保证渲染右缘不超容器；`last_width` = 末项命中
/// 区宽（无尾挂 chevron——LastItem 态 chevron 塌缩 xaml L89-95，BB-17
/// 约束截断后）。
///
/// - 双条件：祖先总宽（Σ min(w_i, available)——L64 min 收敛直译；预算宽
///   口径下超宽祖先（galley 截断后 + chevron 块可略超 available）由此
///   收敛，且 keep-from-end 内 min 触发即必拒（w_j > available 时
///   new = accum + available > available 恒拒）→ 可见祖先恒
///   w_j ≤ available、min 值恒 = 真值 → 渲染贡献 ≡ 预算贡献）须大于
///   ellipsis 自身宽（藏了不省地方则不藏），且祖先总宽 + 末项宽
///   （BB-17 约束截断后）须超可用宽
/// - keep-from-end：初始累计 = 末项宽 + **ellipsis 预算宽**（L164-165——
///   ellipsis 从一开始计入），从倒数第二项往前逐项累计，累计超可用宽时
///   **被判项自身及其之前（更靠左）全部隐藏——first_visible = 被判项
///   items 索引 + 1**（官方 `return i + 1` 元素空间换算 items 空间直译
///   ，r1-C1 勘正）；首项可隐无根项保护、末项恒可见（末项初始即入累计）
/// - 官方 L172-177 受限重测子分支（`accumLength == 0 && itemWidth >
///   available` 时按 available 重测 + 置 constrainedAncestor）在本件
///   输入域结构性不可达——**恒假的是 `accumLength == 0` 半支**（初始
///   累计 = 末项宽 + ellipsis 预算宽，两项各含 padding 恒 > 0，前半支
///   前提不满足、子分支不触达）；`itemWidth > available` 半支本身可为真
///   （#3⑦ 即传未截断 300——t1-r1 M-t1-2 归因勘正）；其置位的
///   constrainedAncestor 只服务 BB-6 豁免的 L92-123 二次收敛——不译，
///   行为等价性随 BB-6 申报（r2-M-E）
///
/// `pub(crate)`（同 [`last_item_constraint`]）。
pub(crate) fn visible_suffix(
    // 各祖先预算宽（命中区宽 + 尾挂 chevron 块宽——v7 I-t1-1，官方
    // DesiredSize = 内容列 + chevron 列两列直译）
    ancestor_widths: &[f32],
    // 末项命中区宽（无尾挂 chevron——LastItem 态塌缩；约束截断后）
    last_width: f32,
    // ellipsis 预算宽（命中区宽 + 尾挂 chevron 块宽——Ellipsis 态保留）
    ellipsis_width: f32,
    available_width: f32,
) -> (usize, bool) {
    let n = ancestor_widths.len();
    let ancestors_width: f32 = ancestor_widths.iter().map(|w| w.min(available_width)).sum();
    // 双条件（L83-84）：last_width 为 BB-17 约束截断后的末项宽（官方
    // lastItemSize 同语义——约束测量产出）
    let ellipsis_rendered =
        ancestors_width > ellipsis_width && ancestors_width + last_width > available_width;
    if !ellipsis_rendered {
        return (0, false);
    }
    // keep-from-end（L158-190）：ellipsis 计入初始累计
    let mut accum = last_width + ellipsis_width;
    for j in (0..n).rev() {
        let new = accum + ancestor_widths[j].min(available_width);
        if new > available_width {
            // 被判项 j 自身及其之前（更靠左）全部隐藏——first_visible =
            // 被判项 items 索引 + 1（官方 return i + 1 直译，r1-C1）
            return (j + 1, true);
        }
        accum = new;
    }
    (0, true)
}

/// 尾挂 chevron 块 rect 探针（r2-M-C 钉形）：**块左缘 == 命中区右缘**
/// （右贴等值邻接）、垂直居中于命中区、宽 = 字形宽 + padding 横和 4
/// （含 padding 的块 rect，非字形裸 rect）。绘制路径消费（chevron 字形
/// 绘制锚 + 布局期 x 累计步进），几何经模块内单测锁定。
///
/// 签名注（申报）：任务书 50-plan 记 `chevron_rect(hit_rect) -> Rect`，
/// 块宽 = 字形 galley 宽 + 横和 4（10-ui §2 语义）随字体而变——探针须
/// 接字形尺寸入参方能产出该宽度，故补 `glyph_size` 形参（语义零偏离，
/// 签名补全申报归 t1 评审对账）。
///
/// `pub(crate)`（探针交付三件之一）。
pub(crate) fn chevron_rect(hit_rect: Rect, glyph_size: Vec2) -> Rect {
    Rect::from_min_size(
        pos2(hit_rect.right(), hit_rect.center().y - glyph_size.y * 0.5),
        vec2(
            glyph_size.x + BREADCRUMB_CHEVRON_PADDING.x * 2.0,
            glyph_size.y,
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- 溢出探针数值面（40-acceptance #3——载体 = 探针纯函数，夹具
    //      数值自构造无 kittest 依赖；kittest 集成面相对断言归
    //      tests/breadcrumb_bar.rs——两层载体分离口径）。宽度入参口径
    //      （v7 勘正 I-t1-1）：祖先/ellipsis = 预算宽（命中区宽 + 尾挂
    //      chevron 块宽）、末项 = 命中区宽——探针单测自构造 chevron 块宽
    //      c = 6（与渲染无关的构造痕迹值）：祖先预算 = hit+6、ellipsis
    //      预算 = hit+6、末项 = hit。夹具值 = 40 #3 v7 重推表逐字（夹具
    //      是决策）----

    /// 约束探针 `last_item_constraint`（BB-17 逐字——40 #3 v7 六值）：
    /// `max(0, available − min(ancestors, ellipsis))`；含超宽祖先 min
    /// 收敛仍取 ellipsis 小值、负值钳 0 边界。
    #[test]
    fn last_item_constraint_official_values() {
        // ellipsis 侧 min——4 祖先预算和 264 > 28
        assert_eq!(last_item_constraint(264.0, 28.0, 400.0), 372.0);
        // 同锚不同可用宽
        assert_eq!(last_item_constraint(264.0, 28.0, 200.0), 172.0);
        // 判别夹具 ⑥ 的 constraint——末项 210 截到 208
        assert_eq!(last_item_constraint(42.0, 28.0, 236.0), 208.0);
        // ancestors 侧 min——26 < 28，③ 的 constraint
        assert_eq!(last_item_constraint(26.0, 28.0, 90.0), 64.0);
        // 超宽祖先收敛后和 min(300,200)+50 = 250，min 仍取 ellipsis 小值
        assert_eq!(last_item_constraint(250.0, 28.0, 200.0), 172.0);
        // 负值钳 0 边界：20 − 28 = −8
        assert_eq!(last_item_constraint(34.0, 28.0, 20.0), 0.0);
    }

    /// #3① 不溢出：constraint 372 ≥ 80 末项无截断、双条件 264 > 28 ✓
    /// 但 264+80=344 > 400 ✗ → 全显无 ellipsis（渲染几何 344 ≤ 400）。
    #[test]
    fn visible_suffix_no_overflow() {
        assert_eq!(
            visible_suffix(&[66.0, 66.0, 66.0, 66.0], 80.0, 28.0, 400.0),
            (0, false)
        );
    }

    /// #3②/④ 溢出折叠（首项可隐）：constraint 172 ≥ 80 无截断、双条件
    /// 264 > 28 ✓ 且 264+80=344 > 200 ✓ → rendered；初始累计 80+28=108
    /// ≤ 200、j=3 加 66 → 174 ≤ 200 收、j=2 加 66 → 240 > 200 拒 →
    /// (3, true)——被判项 items[2] 自身隐藏（前三项隐、可见 = 第 4/5
    /// 项；可见段预算和 = ellipsis 28 + 66 + 80 = 174 ≤ 200——含-chevron
    /// 口径下预算即渲染单位，渲染几何保证随判定直接成立）；
    /// first_visible=3 > 0 即首项可隐锚（无根项保护）。
    #[test]
    fn visible_suffix_overflow_folds_prefix() {
        assert_eq!(
            visible_suffix(&[66.0, 66.0, 66.0, 66.0], 80.0, 28.0, 200.0),
            (3, true)
        );
    }

    /// #3③ 祖先预算 ≤ ellipsis 预算不藏（第一条件托底锚 + 恰等边界锚）：
    /// `[26]`（hit 20+6）+ 末项 70 按 constraint 64 截到 64（BB-17 输入
    /// 语义——传截断后值）+ 28 / 90 → 双条件 26 > 28 ✗ 第一条件 false →
    /// (0, false)（第二条件 26+64 = 90 > 90 ✗ 恰等亦 false；渲染几何
    /// 26+64 = 90 恰满不溢——constraint 截断吸收超宽）。
    #[test]
    fn visible_suffix_ancestors_not_worth_hiding() {
        assert_eq!(visible_suffix(&[26.0], 64.0, 28.0, 90.0), (0, false));
    }

    /// #3⑤ 末项恒可见：任意夹具 first_visible < len（len = 祖先数 + 1
    /// ——末项 items[len-1] 恒可见，官方 L164 初始即入累计直译）。
    #[test]
    fn visible_suffix_last_item_always_visible() {
        let cases: [(&[f32], f32, f32, f32); 5] = [
            (&[66.0, 66.0, 66.0, 66.0], 80.0, 28.0, 400.0),
            (&[66.0, 66.0, 66.0, 66.0], 80.0, 28.0, 200.0),
            (&[26.0], 64.0, 28.0, 90.0),
            (&[14.0, 14.0, 14.0], 208.0, 28.0, 236.0),
            (&[300.0, 50.0], 50.0, 28.0, 200.0),
        ];
        for (widths, last, ellipsis, available) in cases {
            let (first_visible, _) = visible_suffix(widths, last, ellipsis, available);
            assert!(
                first_visible < widths.len() + 1,
                "{widths:?}+{last}+{ellipsis}/{available}：末项恒可见
                 （first_visible {first_visible} 越过末项索引 {} 即违例）",
                widths.len()
            );
        }
    }

    /// #3⑥ ellipsis 预算宽计入初始累计（判别夹具——判别力前置锚）：
    /// `[14,14,14]`（hit 8+6）+ 末项 210 按 constraint 208 截到 208
    /// （BB-17 输入语义——传截断后值）+ 28 / 236 → 双条件 42 > 28 ✓ 且
    /// 42+208=250 > 236 ✓ → rendered；初始累计 208+28=236 ≤ 236 恰等
    /// 不拒、j=2 加 14 → 250 > 236 拒 → **(3, true)**（仅末项可见）。
    /// 漏初始含 ellipsis 的实现：初始 208、j=2 → 222 ≤ 236 收、j=1 →
    /// 236 ≤ 236 恰等收、j=0 → 250 > 236 拒 → (1, true)——判别红、
    /// 错位 2（本断言恒 (3, true) 即锁该缺陷）。
    #[test]
    fn visible_suffix_ellipsis_width_in_initial_accum() {
        assert_eq!(
            visible_suffix(&[14.0, 14.0, 14.0], 208.0, 28.0, 236.0),
            (3, true)
        );
    }

    /// #3⑦ 超宽祖先 min 收敛：`[300,50]`+50+28 / 200——**故意传未截断
    /// 原始宽 300**（测探针内部 min(·, available) 鲁棒路径；widget 调用
    /// 方实际传预截断宽，min 保留 = 10-ui §3「官方逐字与输入鲁棒」口径）
    /// → ancestors = min(300,200)+50 = 250、constraint 172 ≥ 50 无截断、
    /// 双条件过（250 > 28 且 250+50=300 > 200）、初始 50+28=78、j=1 加
    /// 50 → 128 ≤ 200 收、j=0 加 min(300,200)=200 → 328 > 200 拒 →
    /// (1, true)（被判项 items[0] 隐藏——不 panic 不越界）。
    #[test]
    fn visible_suffix_oversized_ancestor_min_converges() {
        assert_eq!(visible_suffix(&[300.0, 50.0], 50.0, 28.0, 200.0), (1, true));
    }

    /// chevron 块 rect 探针（r2-M-C 钉形——40 #4「命中区右缘 ==
    /// chevron 块 rect 左缘」结构邻接锚的数值面）：块左缘 == 命中区右缘
    /// （右贴等值邻接）、块宽 = 字形宽 + padding 横和 4（含 padding 的
    /// 块 rect）、垂直居中。
    #[test]
    fn chevron_rect_adjacent_and_centered() {
        let hit = Rect::from_min_max(pos2(100.0, 50.0), pos2(160.0, 76.0));
        let block = chevron_rect(hit, Vec2::new(16.0, 12.0));
        assert_eq!(
            block.left(),
            hit.right(),
            "块左缘 == 命中区右缘（右贴等值邻接）"
        );
        assert_eq!(
            block.width(),
            16.0 + BREADCRUMB_CHEVRON_PADDING.x * 2.0,
            "块宽 = 字形宽 + padding 横和 4（含 padding 的块 rect）"
        );
        assert_eq!(block.height(), 12.0, "块高 = 字形高");
        assert_eq!(block.center().y, hit.center().y, "垂直居中于命中区");
    }
}
