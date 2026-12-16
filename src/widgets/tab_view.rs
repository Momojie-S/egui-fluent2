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
//! - **溢出滚动**（迭代㊻）：页签放得下走直排（画法与从前逐像素相同）；
//!   放不下进滚动载体（本库 `ScrollViewer`，横向、Hidden 档——不显示
//!   滚动条，页签可横向滚动），两端出现滚动钮，加页签钮钉在条区右端；
//!   选中页签与键盘聚焦的页签自动滚入视区；关页签时指针还在条区内，页签
//!   宽度等指针离开才重算（冻结）。规格见组件页「溢出与滚动钮」节
//! - **滚动载体取 Hidden 档**：官方模板里没有滚动条；Auto / Visible 档
//!   的 16 像素命中带会吞页签下半的点击
//! - **滚动路径的页签纵向以取整后的内容原点为准**：egui 滚动区把内容
//!   原点取整到物理像素——宿主起点带小数时页签纵向位置可能比条区项顶
//!   差不到 1 像素；直排路径不经过滚动区，不受影响
//! - **载体子界面的项距归零**：egui 的最小滚动在贴边时会多留一个
//!   `item_spacing`（本库默认 8）——载体子界面把项距归零（写时复制，只
//!   影响载体），滚动落点只由目标矩形决定
//! - **条区滚动视图显式给盐**：egui 不区分同一个父界面下多个不给盐的
//!   子界面（scope id 相同），滚动状态按「所在界面的 scope id + 盐」定键
//!   ——不给盐会与页签内容里不给盐的滚动视图、并排的另一个 tab_view
//!   的条区共用一份滚动状态（设计期探针实测互串：条区滚不动、点一个
//!   另一个跟着动）。盐 `STRIP_SCROLL_SALT` 由条区的 id 基值派生，每个
//!   实例唯一
//! - **自动 id 跨路径对齐**：滚动路径比直排多建一个载体子界面，父界面
//!   的自动 id 计数多一格——不补的话条区在两条路径间切换时，内容里按
//!   自动 id 存的状态会丢；直排路径调 `skip_ahead_auto_ids(1)` 把计数
//!   推平。代价：直排路径从此也多占一格——升级后，同一个界面里排在
//!   `tab_view` 之后的控件、内容闭包里的控件，凡靠自动 id
//!   （`auto_id_with` / `next_auto_id`；egui 自带控件多是）存进 egui 内
//!   存的状态都会重置一次（内容区子界面的 id 由父界面的计数派生，跟着
//!   后移）；作用域 id 与 `make_persistent_id` 派生的持久 id 不受影响
//! - **滚动钮不注册无障碍节点**（官方 AccessibilityView="Raw" 直译）：
//!   测试靠「条区矩形 + 常量」推出钮的坐标，钮态与几何靠像素取色——启
//!   用读 `text_secondary`、禁用读 `text_muted`，悬停底 / 按住底的精确色
//!   包围盒恰等于钮矩形。启用时只感测点击（不可聚焦，官方
//!   IsTabStop="False"）
//! - **步进写回的符号与帧序**：写回通道是
//!   `scroll_with_delta_animation(内容位移, ScrollAnimation::none())`，参
//!   数是内容位移方向，与偏移增量相反（偏移加 50 写 `vec2(-50, 0)`；写
//!   成 +50 会被夹回 0，表现为「点右钮不动」）。写回只在载体闭包里有通
//!   道，滚动钮在闭包之后处理——按下事件帧按住标记已为真、步进量入队，
//!   下一帧的闭包尾部才写回；写回经 egui 的 `offset_target` 中转，次帧
//!   状态落地、再次帧排版落地（读数晚一帧、画面晚两帧）。滚入视区走同一
//!   个出口，一帧只发一次，优先级是重入归零 > 步进 > 滚入；滚入的位移按
//!   本帧排版算，上一次写回还没落到排版上时算出来的量会多出一个步进量
//!   ——滚入只在「上一帧没有写回」的帧发出，发不出去的请求顺延，取出时
//!   复核下标还在范围内、焦点仍在那一项上
//! - **入队的步进量不能带出滚动路径**：步进量在滚动钮处理时入队、下一帧
//!   的载体闭包尾部才写回；那一帧条区恰好回直排的话没有写回通道，直排
//!   路径要把它清掉——留着的话它要等下次重入才被写出去，重入的偏移就
//!   不是 0
//! - **滚入视区的触发**：选中下标变了、条区布局变了（项数、可用宽、宽度
//!   档、等分宽、溢出标志任一变化，或冻结解除）就把选中项滚进来；聚焦落
//!   到另一个页签上就把那一项滚进来；没有变化时不滚——用滚轮把选中项滚
//!   出去不会被拉回。目标矩形左右各加宽（[`TAB_SCROLL_BRING_GROW`]），
//!   取 egui 的最小滚动
//! - **关页签后的宽度重算推迟到指针离开条区（冻结）**：项数减少且指针在
//!   条区内才冻结；指针离开条区、项数增加、可用宽或宽度档变了即解除；
//!   冻结期间沿用冻结那一刻的等分宽与溢出标志（滚动载体与滚动钮留显，
//!   用户还能继续滚、继续关）。指针在不在条区内用上一帧登记的条区矩形
//!   判——控件首次出现的那一帧按不在处理
//! - **放得下的直排条区也会冻结**：关页签时指针在条区内，页签宽度等指针
//!   离开才变——官方行为，两条路径一致
//! - **冻结期间放得下时两枚滚动钮都禁用**（官方 `TabView.cpp` L1100 →
//!   L1235-1272）：按当前项数重算放得下，走的是「钮 IsEnabled(false)、
//!   滚动条可见性不动」那一条分支，两枚都禁用、保持显示；只读判定式那
//!   一条分支（L1235-1243）会误以为「左钮可用貌、点不动」。冻结且放得下
//!   期间保持双禁，不随偏移重新点亮
//! - **按住重复每钮独立计时**：两枚钮共用一份计时的话，没按住的那枚每
//!   帧把它清掉，重复只跳一次就停
//! - **按住期间靠重画预约续帧**：每帧 `request_repaint_after`（到下一次
//!   重复的时刻），到点帧 `request_repaint()`；演示程序有常驻动画会盖住
//!   这类帧驱动缺陷。按到头必须停：钮转禁用后按住判定要跟着断，否则每
//!   帧都在预约。按下沿那一句 `request_repaint()` 不是冗余：钮到头转禁用
//!   后、在按下后 0.8 秒内重新启用时，按住重新起头的那一帧可能没有别的
//!   重画来源——那一帧没有输入事件，选中项还在视区内时滚动区也不滚、不
//!   请求重画；去掉它，下一帧要等 50 毫秒的重复预约才来
//! - **egui 的按住标记有窗口，长按不能只读它**：
//!   `is_pointer_button_down_on()` 对只感测点击的控件，只在按下后 0.8 秒
//!   内、且指针离按下位置不超过 6 点时为真——超时或移远，egui 就把
//!   「这次按下算在哪个控件上」清掉，直到松开都不重建。做法：按住由控
//!   件自己记——上一帧算按住、主键还按着（`pointer.primary_down()`）、
//!   指针还在窗口里（`pointer.latest_pos().is_some()`）、钮还在且启用，
//!   四个条件都成立就接着算按住；松开、钮消失、指针离开窗口即断，回来
//!   不恢复；egui 的按住标记只在按下那一刻用来起头。「钮还在」查的是在
//!   不在、「启用」查的是能不能点，是两个条件（防御性，勿当冗余删）。
//!   窗口失焦时 egui 只清按键与修饰键、不清指针的按下状态——按住期间
//!   切走窗口又收不到松开事件时，按住会走到到头、钮转禁用才停（后果有
//!   界）。按到头、钮转禁用后按住判定断开；钮在按下后 0.8 秒内重新启用
//!   时按住会重新起头，过了这 0.8 秒才重新启用的不接着滚，要松开再按
//! - **同帧点击由 `clicked()` 承接**：按下与松开落在同一帧时（一帧长于一
//!   次点击——卡顿、低帧率、远程桌面），egui 在松开那一刻就清掉按住标记，
//!   这一帧标记没有为真过；只认按住标记的上升沿，这个点击就被吞掉。按下
//!   沿判定是「上一帧没按住，且（这一帧按着，或这一帧 `clicked()`）」。
//!   「上一帧没按住」不能省——省了的话按住的每一帧都算一次新的按下，一帧
//!   一步直到到头；普通点击在松开那一帧还会再走一步。
//!   禁用的钮只感测悬停，`clicked()` 不会为真，冻结期双禁不受影响。两次
//!   完整点击落在同一帧时只走一步（`clicked()` 是一个标记，分不出两下）
//! - **重新进入滚动路径时偏移归零**：载体不实例化时 egui 还记着旧偏
//!   移。重入头一帧在闭包尾部写回 0，头两帧把内容右移「本帧排版偏移」
//!   抵消——不抵消的话头一帧视区里可能一个页签都没有；抵消一结束（第三
//!   帧起）靠的是头一帧写回的 0 已经落地，只抵消不写回会跳回旧偏移。
//!   抵消的头一帧钮态按抵消后的画面判（egui 状态还是旧值）
//! - **控件刚出现的那一帧读不到悬停**：egui 拿上一帧登记的控件矩形做命
//!   中测试。重入归零头一帧两枚滚动钮刚出现，悬停落不上去——「没有悬
//!   停底」在钮启用时同样成立，钮态断言要读字形色
//! - **两条路径的画序只差在焦点环与底线的先后**：滚动路径的焦点环在载
//!   体闭包里画（受视区裁剪），先于闭包之后的底线——底线那一行环的两侧
//!   竖边被底线盖住；直排路径的环画在最后（加页签钮之后），是环盖住底
//!   线。两条路径的环都是整圈，差别只有这一行
//! - **不带修饰键的纵向滚轮不滚条区**：egui 横向滚动区不响应它（Shift +
//!   纵向滚轮才滚）；条区嵌在纵向滚动页里时滚轮穿透去滚外层。官方怎么
//!   做未取证，保持 egui 默认
//! - **选中态悬停/按下不变档**：选中项 hover/pressed 均保持选中底
//!   `tab_selected_bg` + 前景 `text_primary`（官方 Selected /
//!   PointerOverSelected / PressedSelected 态底同 SelectedBackground 直
//!   译）；选中字重 SemiBold 砍（内置字体链无档——色档区分，决策 13）
//! - **关闭钮悬停项底保档**：关闭钮自身 hover/pressed 只作用于自身
//!   32×24 区（Subtle 档），所在 tab pressed 时关闭钮底/前景不变档
//!   （官方 TabViewItemHeaderPressedCloseButton* 透明 + Primary 直译）；
//!   disabled tab 的关闭钮不呈现交互档、点击不回调
//! - **键盘 ←/→ = 焦点移动非选择**（官方直译）：项聚焦时 request_focus
//!   兄弟项（回绕、跳过 disabled 项）；egui 0.38 内建方向键空间焦点导航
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
//! - **a11y selected 落 Toggled 非 Selected**（egui 0.38 框架 gap——
//!   research C.3 实源核对 response.rs:1063-1072）：tab 项选中态经
//!   `WidgetInfo::selected` 落 accesskit 为 Toggled 语义，屏幕阅读器读
//!   作「已切换」非「已选中」；kittest 断言走 `accesskit_node().toggled()`
//!   通道
//! - **Compact 宽度档未做**（官方三档中两档——未选中折纯图标的视觉态
//!   组复杂，接口稳定后加档，research B.5 留档）；中键关闭（官方触发面
//!   留档，后置——egui 的 Response::middle_clicked() 可用，本库未接线）；
//!   Ctrl+点选（官方绕过拖选语义的特化——无对应场景）、拖拽重排/
//!   tear-out（egui 单窗模型 + 无 DnD 基建，整体不可达）均非目标
//! - **官方无 Home/End/Delete 键绑定**（源码 grep 核实——勿被其他框架
//!   习惯带偏，research A.9）
//! - **条区顶 padding 8 私有常量**：官方 TabViewHeaderPadding 0,8,0,0
//!   顶分量直译，不在三十三枚公开常量清单内（20-api 计数封顶）——
//!   expander HEADER_PADDING 私有先例同口径

use std::sync::Arc;
use std::time::Duration;

use egui::style::ScrollAnimation;
use egui::{
    Align, Color32, CornerRadius, Galley, Key, Layout, Pos2, Rect, Response, Role, Sense, Shape,
    Stroke, StrokeKind, TextWrapMode, Ui, UiBuilder, Vec2, Vec2b, WidgetInfo, WidgetText,
    epaint::PathShape, pos2, vec2,
};

use crate::icons;
use crate::palette::palette;
use crate::spec::CORNER_CONTROL;
use crate::widgets::scroll_viewer::{ScrollViewer, ScrollViewerScrollBarVisibility};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----
// 官方资源名 → 具名常量直译（research A.1-A.5；三十三枚全 pub——20-api 计数封顶）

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

/// 滚动钮宽（官方 TabViewItemScrollButtonWidth）
pub const TAB_SCROLL_BUTTON_WIDTH: f32 = 32.0;
/// 滚动钮高（官方 TabViewItemScrollButtonHeight）
pub const TAB_SCROLL_BUTTON_HEIGHT: f32 = 24.0;
/// 滚动钮字形字号（官方 TabViewItemScrollButonFontSize——官方资源名少一个 o）
pub const TAB_SCROLL_BUTTON_FONT_SIZE: f32 = 8.0;
/// 滚动钮容器外侧内距（左容器的左、右容器的右）
pub const TAB_SCROLL_BUTTON_PADDING_OUTER: f32 = 8.0;
/// 滚动钮容器内侧内距（朝视区一侧：左容器的右、右容器的左）
pub const TAB_SCROLL_BUTTON_PADDING_INNER: f32 = 3.0;
/// 滚动钮容器下内距
pub const TAB_SCROLL_BUTTON_PADDING_BOTTOM: f32 = 3.0;
/// 滚动钮单次步进（官方 TabView::c_scrollAmount）
pub const TAB_SCROLL_STEP: f32 = 50.0;
/// 滚动钮按住重复延迟（官方 RepeatButton Delay="50"）
pub const TAB_SCROLL_REPEAT_DELAY_SECS: f64 = 0.05;
/// 滚动钮按住重复间隔（官方 RepeatButton Interval="100"）
pub const TAB_SCROLL_REPEAT_INTERVAL_SECS: f64 = 0.10;
/// 滚动钮两端判定阈值（官方 TabView::minThreshold）
pub const TAB_SCROLL_EDGE_THRESHOLD: f32 = 0.1;

/// 条区顶 padding 8px（官方 `TabViewHeaderPadding` 0,8,0,0 顶分量直译；
/// 私有不入公开常量面——三十三枚封顶，模块坑注）
const STRIP_PADDING_TOP: f32 = 8.0;

/// 滚动钮容器占位宽 = 外侧内距 + 钮宽 + 内侧内距（10-ui §6.1）
const TAB_SCROLL_CONTAINER_WIDTH: f32 =
    TAB_SCROLL_BUTTON_PADDING_OUTER + TAB_SCROLL_BUTTON_WIDTH + TAB_SCROLL_BUTTON_PADDING_INNER;
/// 滚动内容首端内距：官方外层左自定义内容列最小宽 2（本库没有这个槽，并入
/// 内距）加视区左内距 1 与头占位 4
const TAB_SCROLL_LEAD: f32 = 2.0 + 1.0 + 4.0;
/// 滚动内容尾端内距：官方尾占位 4 与本库选中底外扩量取大（末项右翼片要完整）
const TAB_SCROLL_TRAIL: f32 = (TAB_SELECTED_OVERLAP + TAB_WING_SIZE).max(4.0);
/// 滚入视区时目标矩形两侧的加宽量 = 本库选中底外扩量（主体左右各外扩 1 + 翼片
/// 再外扩 4）：贴边滚入时选中底与聚焦项的焦点环不被视区裁掉
const TAB_SCROLL_BRING_GROW: f32 = TAB_SELECTED_OVERLAP + TAB_WING_SIZE;
/// 溢出判定容差（单精度舍入护栏——恰好放得下时不让极小的正数进滚动路径）
const TAB_OVERFLOW_TOLERANCE: f32 = 0.5;
/// 重入归零要抵消的帧数：闭包尾的写回帧末才入队，次帧 egui 状态落地（内容
/// 原点已按旧偏移算好），第三帧排版才落地——头两帧的画面都还是旧偏移
const TAB_SCROLL_ZERO_FRAMES: u8 = 2;

/// 节点 id salt（由 `next_auto_id` 派生——裸 next_auto_id 撞号会吞 a11y
/// 节点，info_bar 先例）：项/关闭钮/Add 钮节点全部由同一基值加盐派生；
/// 条区容器与内容区面板沿 allocate 自动 id（单命中无撞号面）
const ITEM_ID_SALT: &str = "fluent2_tab_view_item";
const CLOSE_ID_SALT: &str = "fluent2_tab_view_close";
const ADD_ID_SALT: &str = "fluent2_tab_view_add";
/// 条区滚动视图的 id 盐（喂给 `ScrollViewer::id_salt`）：由 `id_base` 派生，
/// 每个 `tab_view` 实例唯一。不给的话它落在载体子界面的 scope id 下，与页签
/// 内容里不给盐的滚动视图、同一父界面里别的 `tab_view` 的条区撞号
const STRIP_SCROLL_SALT: &str = "fluent2_tab_view_strip_scroll";
/// 左 / 右滚动钮的 id 盐（带显式 id 的 interact——不占自动 id 计数；钮不注册
/// 无障碍节点，没有撞号吞节点的一面）
const SCROLL_DEC_SALT: &str = "fluent2_tab_view_scroll_dec";
const SCROLL_INC_SALT: &str = "fluent2_tab_view_scroll_inc";
/// 条区跨帧状态的键盐（egui 临时数据，键 = `id_base` 加本盐）
const STRIP_TEMP_SALT: &str = "fluent2_tab_view_strip";

/// 关闭钮 a11y label（组件内联——20-api 零独立 label 常量，info_bar 先例
/// 口径；官方 a11y 名 "Close Tab" 中文化）
const CLOSE_BUTTON_LABEL: &str = "关闭";
/// Add 钮 a11y label（官方 a11y 名 "Add New Tab" 直译中文化）
const ADD_BUTTON_LABEL: &str = "新建标签页";

/// 滚入视区请求：选中项、聚焦项（下标）。发不出去时顺延，存在条区跨帧状态里
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Bring {
    #[default]
    None,
    Sel,
    Focus(usize),
}

/// 条区跨帧状态（egui 临时数据，键 = `id_base` 加 [`STRIP_TEMP_SALT`]）：冻结判定
/// 要比的上一帧数据（项数、可用宽、宽度档、等分宽、溢出标志、选中项、聚焦项、
/// 条区矩形），滚动钮的按住计时与待写回的步进量，「上一帧在不在滚动路径」的
/// 重入判定，滚入视区的顺延请求
#[derive(Clone, Default)]
struct StripTemp {
    /// 上一帧的项数（冻结判定：项数减少且指针在条区内才冻结）
    last_n: usize,
    /// 上一帧的可用宽（变了就解除冻结）
    last_available: f32,
    /// 上一帧的宽度档（变了就解除冻结）
    last_mode: Option<TabWidthMode>,
    /// 上一帧的等分宽（布局变没变的判据之一）
    last_equal_width: f32,
    /// 上一帧在不在滚动路径（离开后再进来，偏移归零）
    last_overflow: bool,
    /// 关页签后宽度重算是否推迟中（到指针离开条区、项数增加、可用宽或宽度档
    /// 变化为止）
    frozen: bool,
    /// 冻结那一刻的等分宽（冻结期间沿用）
    frozen_equal_width: f32,
    /// 冻结那一刻的溢出标志（冻结期间沿用——滚动载体与滚动钮留显）
    frozen_overflow: bool,
    /// 上一帧是否在冻结中（解除冻结的那一帧算布局变化，要把选中项滚回来）
    last_frozen: bool,
    /// 重入归零剩余帧数
    zeroing: u8,
    /// 上一帧的选中项（变了就把选中项滚入视区）
    last_selected: Option<usize>,
    /// 上一帧的聚焦控件 id（聚焦落到另一个页签上就把那一项滚入视区）
    last_focused: Option<egui::Id>,
    /// 上一帧的条区矩形（判指针在不在条区内）
    last_strip_rect: Option<Rect>,
    /// 两枚滚动钮上一帧算不算按住（下标 0 左钮、1 右钮）
    down_last: [bool; 2],
    /// 两枚滚动钮各自的下一次重复时刻（没按住的那枚为 None——每钮独立计时）
    repeat_at: [Option<f64>; 2],
    /// 待写回的步进量（带符号；下一帧的载体闭包尾部写回）
    pending_step: f32,
    /// 上一帧没发出去、顺延到这一帧的滚入请求
    pending_bring: Bring,
    /// 上一帧的载体闭包尾部有没有写回（有——上一次写回还没落到排版上，滚入
    /// 要再等一帧）
    wrote_last: bool,
}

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
/// 偏离坑注）；选中字重 SemiBold 砍（内置字体链无档——色档区分）。页签
/// 放不下条区时：两端出现滚动钮（32×24，点一次滚 50 像素，按住先滚一
/// 步，停 50 毫秒后每 100 毫秒再滚一步，贴端的那一枚禁用），页签可横向
/// 滚动、不显示滚动条，加页签钮停在条区右端；离开滚动状态再回来时偏移
/// 从 0 开始；选中页签与键盘聚焦的页签自动滚入视区。关页签时指针还在
/// 条区内，页签宽度等指针离开后才重算（放得下、放不下都一样）。放得下
/// 且不在这种「等指针离开」的状态里时，条区画法与从前逐像素相同。返回
/// 条区 `Response`（TabList 容器节点）。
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
    // 帧时间（滚动钮按住重复的计时基准——每帧取一次）
    let now = ui.input(|i| i.time);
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

    // ---- 条区跨帧状态：冻结判定要比的上一帧数据、重入判定、滚动钮的按住
    //      计时、待写回的步进量、顺延的滚入请求 ----
    let temp_key = id_base.with(STRIP_TEMP_SALT);
    let mut temp: StripTemp = ui
        .ctx()
        .memory(|mem| mem.data.get_temp(temp_key))
        .unwrap_or_default();
    // ---- 冻结判定：关页签后宽度更新推迟到指针离开条区（官方
    //      m_updateTabWidthOnPointerLeave）。指针在不在条区内用上一帧登记的
    //      条区矩形判——控件首次出现的那一帧还没有，按不在处理 ----
    let pointer = ui.input(|i| i.pointer.latest_pos());
    let pointer_in_strip = temp
        .last_strip_rect
        .is_some_and(|r| pointer.is_some_and(|pt| r.contains(pt)));
    if n > temp.last_n || temp.last_available != available || temp.last_mode != Some(width_mode) {
        // 项数增加、可用宽变了、宽度档变了：解除冻结，当帧按新数据重算
        temp.frozen = false;
    } else if n < temp.last_n {
        // 项数减少：指针在条区内才冻结（两条路径同一规则——放得下的直排
        // 条区，指针停在条区内关页签时同样冻结）
        temp.frozen = pointer_in_strip;
    } else {
        // 数据没变：原本冻结且指针仍在条区内才保持
        temp.frozen &= pointer_in_strip;
    }
    let frozen = temp.frozen;

    // Equal 等分宽（与逐项内容无关，先算——标题 galley 预算按最终项宽；
    // 冻结期间取存档值）
    let equal_width = if width_mode == TabWidthMode::Equal && n > 0 {
        if frozen {
            temp.frozen_equal_width
        } else {
            ((available - add_reserve) / n as f32).clamp(TAB_ITEM_MIN_WIDTH, TAB_ITEM_MAX_WIDTH)
        }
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
    let items_w: f32 = item_widths.iter().sum();

    // ---- 溢出判定（带容差——单精度舍入护栏）：项宽合计 + 加页签钮保留宽 −
    //      可用宽。三项都不随滚动钮出没而变，不会在两条路径间来回抖；冻结
    //      期间沿用冻结那一刻的标志（滚动载体与滚动钮留显，用户还能继续滚、
    //      继续关）----
    let overflow_natural = items_w + add_reserve - available > TAB_OVERFLOW_TOLERANCE;
    let overflow = if frozen {
        temp.frozen_overflow
    } else {
        overflow_natural
    };
    // 冻结期间按当前项数重算会不会放得下——官方关页签路径末尾那次状态刷新用的
    // 式子（TabView.cpp L1100 UpdateTabWidths → L1235-1272）：放得下时两枚
    // 滚动钮都禁用（钮态在滚动钮一段消费）
    let recomputed_fits = if width_mode == TabWidthMode::Equal && n > 0 {
        let w =
            ((available - add_reserve) / n as f32).clamp(TAB_ITEM_MIN_WIDTH, TAB_ITEM_MAX_WIDTH);
        w * n as f32 + add_reserve - available <= TAB_OVERFLOW_TOLERANCE
    } else {
        !overflow_natural
    };
    // 条区布局变没变（未冻结时才可能变）：上一帧还在冻结、这一帧解除了也算
    let layout_changed = !frozen
        && (temp.last_frozen
            || n != temp.last_n
            || temp.last_available != available
            || temp.last_mode != Some(width_mode)
            || temp.last_equal_width != equal_width
            || temp.last_overflow != overflow);

    // ---- 滚入视区触发：选中变化或布局变化 → 选中项；聚焦项变化 → 聚焦项；
    //      否则取出上一帧顺延的请求（只有滚动路径消费它）----
    let focused_id = ui.ctx().memory(|mem| mem.focused());
    let focus_idx = focused_id.and_then(|id| (0..n).find(|&i| item_id(i) == id));
    let sel_changed = sel != temp.last_selected;
    let mut bring = if sel.is_some() && (sel_changed || layout_changed) {
        Bring::Sel
    } else if let Some(i) = focus_idx
        && focused_id != temp.last_focused
    {
        Bring::Focus(i)
    } else {
        // 顺延的请求取出时复核：下标还在范围内、焦点仍在那一项上；不成立就丢弃
        match temp.pending_bring {
            Bring::Focus(i) if i < n && focused_id == Some(item_id(i)) => Bring::Focus(i),
            Bring::Sel if sel.is_some() => Bring::Sel,
            _ => Bring::None,
        }
    };

    // ---- 条区容器（TabList；hover 级不抢命中——hit-test click 只在
    //      senses_click 控件里解析，info_bar 本体先例；高 = 顶 padding 8
    //      + 项高 + 底线行 1）----
    let strip_h = STRIP_PADDING_TOP + content_height + 1.0;
    let (strip_rect, strip) = ui.allocate_exact_size(vec2(available, strip_h), Sense::hover());
    strip.widget_info(|| WidgetInfo::labeled(Role::TabList, ui_enabled, String::new()));

    let items_top = strip_rect.top() + STRIP_PADDING_TOP;
    // ---- 条区分流：放得下走直排（旧画法原样），放不下进滚动载体。两条路径
    //      都产出六个量：页签矩形、项响应、关闭钮响应、项区顶、视区矩形、
    //      滚动读数 (偏移, 上限)——后两个只有滚动路径有，直排路径给空值 ----
    let (item_rects, item_responses, close_responses, items_top_used, vp_rect, scroll) = if overflow
    {
        // ---- 滚动路径 ----
        // 重新进入滚动路径（上一帧不在）→ 偏移归零：官方滚动容器常驻，放得下
        // 时偏移自然归零；本库放得下时载体不实例化，egui 还记着旧偏移
        if !temp.last_overflow {
            temp.zeroing = TAB_SCROLL_ZERO_FRAMES;
        }
        // 视区 = 条区扣掉左右两个滚动钮容器与加页签钮保留宽（极窄守卫：视区
        // 宽钳到 0）
        let vp_left = strip_rect.left() + TAB_SCROLL_CONTAINER_WIDTH;
        let vp_right = (strip_rect.right() - add_reserve - TAB_SCROLL_CONTAINER_WIDTH).max(vp_left);
        let vp_rect = Rect::from_min_max(
            pos2(vp_left, items_top),
            pos2(vp_right, items_top + content_height),
        );
        let mut carrier = ui.new_child(
            UiBuilder::new()
                .max_rect(vp_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        // egui 最小滚动在贴边时会多留一个项距边距——载体子界面内归零（写时
        // 复制，只影响载体）。egui 边缘渐隐已由 install_styles 全局清零，
        // 载体不另设
        carrier.spacing_mut().item_spacing = Vec2::ZERO;
        let viewer = ScrollViewer::new()
            .horizontal()
            .scroll_bar_visibility(ScrollViewerScrollBarVisibility::Hidden)
            .auto_shrink(Vec2b::new(false, true))
            .min_scrolled_width(0.0)
            // 显式给盐：不给 = 与页签内容里缺省盐的滚动视图、并排的另一个
            // 条区共用一份滚动状态（模块坑注）
            .id_salt(id_base.with(STRIP_SCROLL_SALT));
        let mut item_rects = Vec::new();
        let mut item_responses = Vec::new();
        let mut close_responses = Vec::new();
        // 归零抵消量、本帧排版实际用的偏移——在闭包里量出来，闭包外读
        let mut compensate = 0.0f32;
        let mut layout_off = 0.0f32;
        let out = viewer.show(&mut carrier, |ui| {
            // 本帧排版实际用的偏移 = 视区左缘到内容原点（egui 已取整到像素）
            layout_off = (vp_rect.left() - ui.max_rect().min.x).max(0.0);
            // 归零头一帧单独记下来：不要在递减之后用「剩余帧数 == 常量 − 1」
            // 反推——常量被改动时那个等式会在普通帧上恒真，步进会被当成归零
            // 写回冲掉
            let zero_first = temp.zeroing == TAB_SCROLL_ZERO_FRAMES;
            if temp.zeroing > 0 {
                temp.zeroing -= 1;
                // 头两帧把内容整体右移同样的量，画面等同偏移 0
                compensate = layout_off;
            }
            ui.set_min_size(vec2(
                TAB_SCROLL_LEAD + compensate + items_w + TAB_SCROLL_TRAIL,
                content_height,
            ));
            let origin = ui.max_rect().min; // 已取整到像素
            item_rects = item_rects_from(
                origin.x + TAB_SCROLL_LEAD + compensate,
                origin.y,
                content_height,
                &item_widths,
            );
            (item_responses, close_responses) = place_items(
                ui,
                strip_rect,
                &item_rects,
                tabs,
                &galleys,
                &icon_galleys,
                &icon_areas,
                sel,
                &item_id,
                &close_id,
            );
            // 焦点环在载体内画（受视区裁剪；先于下面的底线）
            paint_focus_rings(ui, tabs, &item_responses, &item_rects);
            // 闭包尾的写回出口（写回只有内容闭包里的 scroll_to 系通道——载体
            // 不实例化时没有）。一帧只发一次，优先级：重入归零 > 步进 > 滚入
            // 视区（归零头一帧因此不滚入，请求顺延）。参数是内容位移方向，与
            // 偏移增量相反。帧末入队、次帧 egui 状态落地、再次帧排版落地
            let mut wrote = false;
            if zero_first && layout_off > 0.0 {
                // 归零头一帧：写回量 = 本帧排版偏移，偏移减到 0
                ui.scroll_with_delta_animation(vec2(layout_off, 0.0), ScrollAnimation::none());
                wrote = true;
            } else if temp.pending_step != 0.0 {
                // 步进量在这里写回：滚动钮在闭包之后处理，只能下一帧写
                ui.scroll_with_delta_animation(
                    vec2(-temp.pending_step, 0.0),
                    ScrollAnimation::none(),
                );
                temp.pending_step = 0.0;
                wrote = true;
            } else if bring != Bring::None && !temp.wrote_last {
                // 滚入视区：只在「上一帧没有写回」的帧发出——位移按本帧排版
                // 算，上一次写回还没落到排版上时算出来的量会多出一个步进量
                // （同帧既有步进又有滚入时，步进先写、滚入顺延）。目标矩形左右
                // 各加宽，取 egui 的最小滚动（哪一侧露出去就朝那一侧滚）
                let rect = match bring {
                    Bring::Sel => widen(item_rects[sel.unwrap()]),
                    Bring::Focus(i) => widen(item_rects[i]),
                    Bring::None => unreachable!(),
                };
                ui.scroll_to_rect_animation(rect, None, ScrollAnimation::none());
                bring = Bring::None;
                wrote = true;
            }
            // 这一步没能发出的滚入请求顺延到下一帧
            temp.pending_bring = bring;
            temp.wrote_last = wrote;
            origin
        });
        let items_top_used = out.inner.y;
        // 滚动读数（偏移, 上限）：两端判定的依据，取「有效偏移 / 有效上限」——
        // 归零抵消的头一帧，egui 状态与内容宽都还是抵消前的值，钮态要按抵消
        // 后的画面判。步进不做夹取运算：egui 把偏移夹在 0 到上限之间，贴端
        // 自动停
        let (off, content_w) = if compensate > 0.0 {
            (layout_off - compensate, out.content_size.x - compensate)
        } else {
            (out.state.clamped_offset().x, out.content_size.x)
        };
        let max = (content_w - out.inner_rect.width()).max(0.0);
        // 底线画在载体之外（不随内容滚）；让位段只作用于视区之内
        if ui.is_rect_visible(strip_rect) {
            paint_line_scrolled(
                ui,
                strip_rect,
                vp_rect,
                &item_rects,
                sel,
                items_top_used + content_height,
            );
        }
        (
            item_rects,
            item_responses,
            close_responses,
            items_top_used,
            vp_rect,
            Some((off, max)),
        )
    } else {
        // ---- 直排路径（旧画法原样：页签从条区左缘顺排，底线三段）----
        // 自动 id 计数对齐：滚动路径多建了一个载体子界面（占父界面一格自动
        // id 计数）；直排路径把计数推进一格，两条路径一致——条区在两条路径
        // 间切换时，内容里按自动 id 存的状态不丢
        ui.skip_ahead_auto_ids(1);
        // 直排路径没有载体闭包：不存在还没落到排版上的写回
        temp.wrote_last = false;
        // 也没有写回通道——上一帧入队的步进量在这里丢掉。留着的话它要等下次
        // 重新进入滚动路径才会被写出去，重入的偏移就不是 0
        temp.pending_step = 0.0;
        let item_rects =
            item_rects_from(strip_rect.left(), items_top, content_height, &item_widths);
        if ui.is_rect_visible(strip_rect) {
            paint_line_direct(ui, strip_rect, &item_rects, sel);
        }
        let (item_responses, close_responses) = place_items(
            ui,
            strip_rect,
            &item_rects,
            tabs,
            &galleys,
            &icon_galleys,
            &icon_areas,
            sel,
            &item_id,
            &close_id,
        );
        (
            item_rects,
            item_responses,
            close_responses,
            items_top,
            Rect::NOTHING,
            None,
        )
    };

    // Add 钮 rect（on_add 在场才注册/绘制——None 时零占位；rect 与绘制/交互
    // 两处共用同一算式）：直排 = 项集右端 + 3；溢出时钉在条区右端（不随内容
    // 滚）。纵向下内距 3，项区顶取 items_top_used
    let items_right = item_rects.last().map_or(strip_rect.left(), |r| r.right());
    let add_x = if overflow {
        strip_rect.right() - add_reserve + TAB_ADD_PADDING_LEFT
    } else {
        items_right + TAB_ADD_PADDING_LEFT
    };
    let add_rect = Rect::from_min_max(
        pos2(
            add_x,
            items_top_used + content_height - TAB_ADD_HEIGHT - TAB_ADD_PADDING_BOTTOM,
        ),
        pos2(
            add_x + TAB_ADD_WIDTH,
            items_top_used + content_height - TAB_ADD_PADDING_BOTTOM,
        ),
    );

    // ---- 交互注册（注册序 = 命中隔离前提：项 → 关闭钮 → 滚动钮 → Add 钮，
    //      重叠同距后注册者在上——前两者在 place_items 里注册，滚动钮与 Add
    //      钮在这里；本层绘制全部在注册之后——painter 借用与 interact 的 &mut
    //      冲突前置规避，info_bar 关闭钮先注册后画的同型解法）----

    // ---- 滚动钮（溢出且拿到滚动读数时在场；贴端的那一枚禁用）。钮顶与加页
    //      钮同式；左钮贴条区左缘加外侧内距，右钮贴视区右缘加内侧内距 ----
    let mut dec = None;
    let mut inc = None;
    let mut dec_rect = Rect::NOTHING;
    let mut inc_rect = Rect::NOTHING;
    let mut dec_enabled = false;
    let mut inc_enabled = false;
    if overflow && let Some((off, max)) = scroll {
        let btn_top = items_top_used + content_height
            - TAB_SCROLL_BUTTON_PADDING_BOTTOM
            - TAB_SCROLL_BUTTON_HEIGHT;
        dec_rect = Rect::from_min_size(
            pos2(strip_rect.left() + TAB_SCROLL_BUTTON_PADDING_OUTER, btn_top),
            vec2(TAB_SCROLL_BUTTON_WIDTH, TAB_SCROLL_BUTTON_HEIGHT),
        );
        inc_rect = Rect::from_min_size(
            pos2(vp_rect.right() + TAB_SCROLL_BUTTON_PADDING_INNER, btn_top),
            vec2(TAB_SCROLL_BUTTON_WIDTH, TAB_SCROLL_BUTTON_HEIGHT),
        );
        // 两端判定（官方判定式直译：先判贴右端）
        let at_end = (off - max).abs() < TAB_SCROLL_EDGE_THRESHOLD;
        let at_start = off.abs() < TAB_SCROLL_EDGE_THRESHOLD;
        (dec_enabled, inc_enabled) = if at_end {
            (true, false)
        } else if at_start {
            (false, true)
        } else {
            (true, true)
        };
        // 冻结期间按当前项数重算放得下：两枚都禁用、保持显示，直到指针离开
        // 条区（官方 TabView.cpp L1100 → L1235-1272——放得下走的是「钮
        // IsEnabled(false)、滚动条可见性不动」那一条分支，不是判定式那条）。
        // 冻结且放得下期间保持双禁，不随偏移重新点亮
        if frozen && recomputed_fits {
            dec_enabled = false;
            inc_enabled = false;
        }
        let dec_en = dec_enabled && ui_enabled;
        let inc_en = inc_enabled && ui_enabled;
        // 启用时只感测点击（纯 click、不可聚焦——官方 IsTabStop="False"）；禁用
        // 时只留悬停感测。不调 widget_info——官方 AccessibilityView="Raw"，
        // 不进无障碍树
        dec = Some(ui.interact(
            dec_rect,
            id_base.with(SCROLL_DEC_SALT),
            if dec_en { Sense::CLICK } else { Sense::hover() },
        ));
        inc = Some(ui.interact(
            inc_rect,
            id_base.with(SCROLL_INC_SALT),
            if inc_en { Sense::CLICK } else { Sense::hover() },
        ));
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

    // 聚焦项锁横向方向键（slider keyboard_steps 同款机制）：egui 0.38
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

    // ---- 按住判定（两枚滚动钮的绘制与步进同读）----
    // egui 的按住标记只在按下后的 0.8 秒内、且指针离按下位置不超过 6 点时为
    // 真，之后为假直到松开。长按重复、按住期间指针移出钮面继续重复，都靠条区
    // 自己记（自持按住）：上一帧算按住、主键还按着、指针还在窗口里、钮还在且
    // 启用，就接着算按住；松开那一帧清（egui 当帧就不把刚松开的键算按着）。
    // 自持部分只在「egui 按住标记曾为真的那次按住」里接续——按下发生在别的
    // 控件上、再移到滚动钮上不算
    // 「&& en && ui_enabled」不能省：钮中途转禁用时自持部分要跟着断，省了的话
    // 按到头之后每帧都在预约重画
    // 「resp.is_some()」是存在性检查、「en」是可用性检查，语义各自独立：钮不
    // 在场时 en 必为假，行为上分不出差别，但这是防御性条件，不要当冗余删掉
    let (primary_down, pointer_in) =
        ui.input(|i| (i.pointer.primary_down(), i.pointer.latest_pos().is_some()));
    let down_last = temp.down_last;
    let is_down = |side: usize, resp: &Option<Response>, en: bool| {
        resp.is_some()
            && en
            && ui_enabled
            && (resp.as_ref().is_some_and(|r| r.is_pointer_button_down_on())
                || (down_last[side] && primary_down && pointer_in))
    };
    let dec_down = is_down(0, &dec, dec_enabled);
    let inc_down = is_down(1, &inc, inc_enabled);

    // ---- 绘制（本层）：滚动钮 → Add 钮 → 焦点环（只有直排路径在这里画
    //      焦点环）。条区底线、分隔线、项底、选中底形状、前景/关闭钮已在
    //      条区分流里画完。两条路径的插入序——
    //      滚动路径：分隔线 → 未选中项底 → 选中底形状 → 前景/关闭钮 →
    //                焦点环（载体内）→ 底线 → 滚动钮 → Add 钮
    //      直排路径：底线 → 分隔线 → 未选中项底 → 选中底形状 → 前景/关
    //                闭钮 → Add 钮 → 焦点环
    //      差别只在焦点环与底线的先后（模块坑注）----
    if ui.is_rect_visible(strip_rect) {
        let painter = ui.painter();

        // 滚动钮底与字形（画在加页签钮之前）
        if let (Some(dec), Some(inc)) = (&dec, &inc) {
            paint_scroll_button(
                ui,
                dec_rect,
                dec,
                dec_down,
                dec_enabled && ui_enabled,
                icons::icon::SCROLL_ARROW_LEFT,
            );
            paint_scroll_button(
                ui,
                inc_rect,
                inc,
                inc_down,
                inc_enabled && ui_enabled,
                icons::icon::SCROLL_ARROW_RIGHT,
            );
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
        // enabled 项可聚焦）。滚动路径的焦点环已在载体闭包里画（受视区
        // 裁剪、先于底线）；直排路径在这里画——与旧画法同序（Add 钮之后）
        if !overflow {
            paint_focus_rings(ui, tabs, &item_responses, &item_rects);
        }
    }

    // ---- 滚动钮步进与按住重复（首发即时；延迟后按间隔累进）。offset_dir =
    //      偏移增量方向：左钮 −1、右钮 +1。步进量入队，下一帧的载体闭包尾部
    //      写回（滚动钮在闭包之后处理）；egui 把偏移夹在 0 到上限之间，贴端
    //      自动停 ----
    for (side, offset_dir) in [(0usize, -1.0f32), (1, 1.0f32)] {
        let down = if side == 0 { dec_down } else { inc_down };
        // 按下与松开落在同一帧的点击：egui 在松开那一刻清掉按住标记，这一帧 down 为假
        // ——这一下由 clicked() 承接。down_last 为真说明这次按下已经步进过，松开那一帧
        // 的 clicked() 不再补一步（短按后松开也算一次点击）
        let clicked = if side == 0 {
            dec.as_ref().is_some_and(|r| r.clicked())
        } else {
            inc.as_ref().is_some_and(|r| r.clicked())
        };
        let just_pressed = !temp.down_last[side] && (down || clicked);
        if just_pressed {
            // 按下沿先步进一次
            temp.pending_step += offset_dir * TAB_SCROLL_STEP;
            temp.repeat_at[side] = Some(now + TAB_SCROLL_REPEAT_DELAY_SECS);
            ui.ctx().request_repaint();
        } else if down
            && let Some(at) = temp.repeat_at[side]
            && now >= at
        {
            // 帧长超过间隔：一帧补多步
            let mut t = at;
            while now >= t {
                temp.pending_step += offset_dir * TAB_SCROLL_STEP;
                t += TAB_SCROLL_REPEAT_INTERVAL_SECS;
            }
            temp.repeat_at[side] = Some(t);
            ui.ctx().request_repaint();
        }
        if !down {
            // 每钮独立计时：没按住的那枚把自己的计时清掉
            temp.repeat_at[side] = None;
        }
        temp.down_last[side] = down;
        // 按住期间靠重画预约续帧：预约到下一次重复的时刻
        if let Some(at) = temp.repeat_at[side] {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64((at - now).max(0.0)));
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

    // ---- 条区跨帧状态回写（点击处理之后、内容区之前）：冻结判定要比的量
    //      存「点击处理之前」的选中项——点击换了选中，下一帧才比得出变化 ----
    temp.last_n = n;
    temp.last_available = available;
    temp.last_mode = Some(width_mode);
    temp.last_equal_width = equal_width;
    temp.last_overflow = overflow;
    temp.frozen_equal_width = equal_width;
    temp.frozen_overflow = overflow;
    temp.last_frozen = frozen;
    temp.last_selected = sel;
    temp.last_focused = focused_id;
    temp.last_strip_rect = Some(strip_rect);
    ui.ctx()
        .memory_mut(|mem| mem.data.insert_temp(temp_key, temp));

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

/// 页签矩形：从 `items_left` 起按各项宽顺排（直排路径 = 条区左缘；滚动路径 =
/// 内容原点 + 首端内距——旧画法的矩形算式原样搬运）
fn item_rects_from(
    items_left: f32,
    items_top: f32,
    content_height: f32,
    item_widths: &[f32],
) -> Vec<Rect> {
    let mut item_rects = Vec::with_capacity(item_widths.len());
    let mut x = items_left;
    for w in item_widths {
        item_rects.push(Rect::from_min_size(
            pos2(x, items_top),
            vec2(*w, content_height),
        ));
        x += w;
    }
    item_rects
}

/// 滚入视区的目标矩形：项矩形左右各加宽 [`TAB_SCROLL_BRING_GROW`]（本库选中底
/// 外扩量——只按项矩形贴边，选中底的翼片会被视区裁掉；聚焦项的焦点环画在项
/// 矩形外 1.5 到 3 像素，同样靠它留出来）
fn widen(r: Rect) -> Rect {
    Rect::from_min_max(
        pos2(r.left() - TAB_SCROLL_BRING_GROW, r.top()),
        pos2(r.right() + TAB_SCROLL_BRING_GROW, r.bottom()),
    )
}

/// 直排路径的条区底线（旧画法原样搬运）：1px 通长（官方 TabViewBorderBrush =
/// CardStrokeColorDefault 直译）；选中段让位三段绘制（research B.9——选中段被
/// 选中底 +1 下移覆盖替代，左右邻段各缩 2px，首末项让位并入）
fn paint_line_direct(ui: &Ui, strip_rect: Rect, rects: &[Rect], sel: Option<usize>) {
    let p = palette(ui.ctx().theme());
    let n = rects.len();
    let line_top = strip_rect.bottom() - 1.0;
    let line_rect =
        |x0: f32, x1: f32| Rect::from_min_max(pos2(x0, line_top), pos2(x1, line_top + 1.0));
    match sel {
        Some(s) => {
            if s > 0 {
                ui.painter().rect_filled(
                    line_rect(strip_rect.left(), rects[s].left() - TAB_BOTTOM_LINE_INSET),
                    CornerRadius::ZERO,
                    p.border_default,
                );
            }
            if s + 1 < n {
                ui.painter().rect_filled(
                    line_rect(rects[s].right() + TAB_BOTTOM_LINE_INSET, strip_rect.right()),
                    CornerRadius::ZERO,
                    p.border_default,
                );
            }
        }
        None => {
            ui.painter().rect_filled(
                line_rect(strip_rect.left(), strip_rect.right()),
                CornerRadius::ZERO,
                p.border_default,
            );
        }
    }
}

/// 滚动路径的条区底线：画在滚动载体之外（不随内容滚），从条区左缘到右缘通长；
/// 让位段只作用于视区之内（= 选中项让位段 ∩ 视区）——选中项整条滚出视区时
/// 底线通长，两枚滚动钮底下恒有线
fn paint_line_scrolled(
    ui: &Ui,
    strip_rect: Rect,
    vp: Rect,
    rects: &[Rect],
    sel: Option<usize>,
    line_top: f32,
) {
    let p = palette(ui.ctx().theme());
    let line = |x0: f32, x1: f32| {
        if x1 > x0 {
            ui.painter().rect_filled(
                Rect::from_min_max(pos2(x0, line_top), pos2(x1, line_top + 1.0)),
                CornerRadius::ZERO,
                p.border_default,
            );
        }
    };
    match sel {
        Some(s) => {
            let gap_l = rects[s].left() - TAB_BOTTOM_LINE_INSET;
            let gap_r = rects[s].right() + TAB_BOTTOM_LINE_INSET;
            // 左段的右端：让位段左缘落在视区左侧（含）→ 画到视区左缘；否则
            // 画到让位段左缘（不超过视区右缘）
            let left_end = if gap_l <= vp.left() {
                vp.left()
            } else {
                gap_l.min(vp.right())
            };
            // 右段的左端：让位段右缘落在视区右侧（含）→ 从视区右缘起；否则
            // 从让位段右缘起（不早于视区左缘）
            let right_start = if gap_r >= vp.right() {
                vp.right()
            } else {
                gap_r.max(vp.left())
            };
            line(strip_rect.left(), left_end);
            line(right_start, strip_rect.right());
        }
        None => line(strip_rect.left(), strip_rect.right()),
    }
}

/// 项区：注册（项 → 关闭钮）+ 绘制（分隔线 → 未选中项底 → 选中底形状 → 前景 /
/// 关闭钮）。两条路径共用——直排路径由条区所在界面调，滚动路径由滚动载体的
/// 内容闭包调（绘制受视区裁剪）。`strip_rect` 只作可见性门。焦点环不在这里画
/// （[`paint_focus_rings`]——滚动路径要先于底线，直排路径在 Add 钮之后）
#[allow(clippy::too_many_arguments)]
fn place_items(
    ui: &mut Ui,
    strip_rect: Rect,
    item_rects: &[Rect],
    tabs: &[TabItem],
    galleys: &[Arc<Galley>],
    icon_galleys: &[Option<Arc<Galley>>],
    icon_areas: &[f32],
    sel: Option<usize>,
    item_id: &dyn Fn(usize) -> egui::Id,
    close_id: &dyn Fn(usize) -> egui::Id,
) -> (Vec<Response>, Vec<Option<Response>>) {
    let n = tabs.len();
    let p = palette(ui.ctx().theme());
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
    if ui.is_rect_visible(strip_rect) {
        let painter = ui.painter();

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

        // ---- 前景层：图标 + 标题 + 关闭钮底/字形 ----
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
    }

    (item_responses, close_responses)
}

/// 焦点环（家族化 Outside accent；环角 4——40-acceptance #12；仅 enabled 项可
/// 聚焦）。滚动路径在载体闭包里调（受视区裁剪、先于底线）；直排路径在 Add 钮
/// 绘制之后调——与旧画法同序
fn paint_focus_rings(ui: &Ui, tabs: &[TabItem], item_responses: &[Response], item_rects: &[Rect]) {
    for (i, tab) in tabs.iter().enumerate() {
        if tab.enabled && item_responses[i].has_focus() {
            crate::paint_focus_ring(ui, &item_responses[i], item_rects[i], 4);
        }
    }
}

/// 滚动钮底与字形（官方四态瞬时、无动画）：按住 `pressed_bg` → 悬停（仅启用）
/// `hover_bg`，圆角 `CORNER_CONTROL`；前景启用 `text_secondary`、禁用
/// `text_muted`（三个可用状态前景同色，不变档——与加页签钮的一处不同），字形
/// 居中。`pressed` 是按住判定的结果，不直接读 egui 的按住标记
fn paint_scroll_button(
    ui: &Ui,
    rect: Rect,
    resp: &Response,
    pressed: bool,
    enabled: bool,
    glyph: char,
) {
    let p = palette(ui.ctx().theme());
    if pressed {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(CORNER_CONTROL), p.pressed_bg);
    } else if enabled && resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(CORNER_CONTROL), p.hover_bg);
    }
    let color = if enabled {
        p.text_secondary
    } else {
        p.text_muted
    };
    let text: WidgetText = icons::icon_text(glyph, TAB_SCROLL_BUTTON_FONT_SIZE).into();
    let galley = text.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Small,
    );
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, color);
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
