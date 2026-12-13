# tab_view

## 用途

标签视图（WinUI TabView 直译）：tab 条区（横排 tab 项：图标 + 标题
+ 关闭钮；可选尾部 Add 钮）+ 选中项内容区一体容器。用于多页签切换
场景——点击 tab 项切换内容区，关闭钮发关闭请求回调（删项归调用方），
恒有选中语义（selected 由控件内每帧钳制到项集范围）。页签放不下条区时可横向滚动（两端滚动钮，不显示滚动条）。

## 规格

### 条区

- 条区顶部 Padding 8（`STRIP_PADDING_TOP` 私有常量——官方
  TabViewHeaderPadding 顶分量）、底透明、底边 1px 通底线
  `border_default`（选中项段被选中底形状替代、左右邻段各让位 2px
  `TAB_BOTTOM_LINE_INSET`）
- tab 项横排；宽度按 `TabWidthMode`：Equal = 可用宽均分（on_add 在
  场时先扣除 Add 区 35 = padding 左 3 + 32）clamp
  [`TAB_ITEM_MIN_WIDTH`(100), `TAB_ITEM_MAX_WIDTH`(240)]；
  SizeToContent = 自然宽。放得下时页签从条区左缘顺排；放不下时进
  滚动路径（见下节「溢出与滚动钮」）
- 项间分隔线 1px `border_default`、上下 margin 8
  （`TAB_SEPARATOR_MARGIN_VERTICAL`）、右对齐；选中项与其左邻项、
  hover/pressed 态项的分隔线恒隐
- Add 钮（`on_add` 为 Some 时显示）：条区尾部 32×24、字形 `ADD`
  12px、容器 padding 左 3 下 3、点击回调不自动加项

### 溢出与滚动钮

- **溢出判定**：项宽合计 + 加页签钮保留宽 − 可用宽 > 0.5（私有常量
  `TAB_OVERFLOW_TOLERANCE`，单精度舍入护栏）。官方 Equal 档的超容行为
  是列宽钉死出滚动——等分宽小于下限时项宽钳在下限 100，放不下的部分
  靠滚动收容；本库同。等分宽不扣滚动钮宽（官方只在关页签的立即路径
  里扣，`TabView.cpp` L1207-1228；扣了会成「钮显→页签窄→放得下→
  钮隐→又溢出」的反馈环）
- **滚动路径**：条区包进本库 `ScrollViewer`（Hidden 档、横向、
  `auto_shrink(false, true)`、`min_scrolled_width(0.0)`，显式给盐
  `id_salt(id_base.with(STRIP_SCROLL_SALT))`——不给盐会与页签内容里
  不给盐的滚动视图、同一父界面里别的 `tab_view` 的条区共用一份滚动
  状态）。视区左缘 =
  条区左缘 + 43、右缘 = 条区右缘 − 加页签钮保留宽 − 43（窄到放不下时
  视区宽取 0）。滚动内容 = 首端内距 7 + 页签 + 尾端内距 5。载体子界面
  内把项距清零（egui 最小滚动自带项距边距；egui 边缘渐隐由全局样式
  清零，载体不另设）。直排路径把父界面的自动 id 计数推进一格，与
  滚动路径一致——两条路径切换时内容里按自动 id 存的状态不丢
- **首端内距 7** = 官方外层左自定义内容列最小宽 2（本库没有这个槽，
  并入首端内距）+ 视区左内距 1 + 头占位 4（`TabView.xaml` L31、L162、
  L117）；**尾端内距 5** = 官方尾占位 4（L122）与本库选中底外扩量取大
  （末项右翼片要完整）
- **滚动钮**（溢出时两端各一枚）：32×24（`TAB_SCROLL_BUTTON_WIDTH` /
  `_HEIGHT`）、字形 `SCROLL_ARROW_LEFT`(EDD9) / `_RIGHT`(EDDA) 8px
  （`TAB_SCROLL_BUTTON_FONT_SIZE`）、圆角 `CORNER_CONTROL`、无边框。
  左钮左缘 = 条区左缘 + 8（`_PADDING_OUTER`）；右钮左缘 = 视区右缘 + 3
  （`_PADDING_INNER`）；钮顶 = 项底 − 3（`_PADDING_BOTTOM`）− 24，与
  Add 钮同式。容器占位 43 = 8 + 32 + 3
- **滚动钮色档**（四态瞬时）：平时透明底；hover `hover_bg`；pressed
  `pressed_bg`；前景启用 `text_secondary`、禁用 `text_muted`；禁用不
  呈现 hover 底
- **步进**：点一次滚 `TAB_SCROLL_STEP`(50)——按下与松开落在同一帧的点击
  也算一次（见坑注「同帧点击由 `clicked()` 承接」）；按住先步进一次，停
  `TAB_SCROLL_REPEAT_DELAY_SECS`(0.05) 后每
  `TAB_SCROLL_REPEAT_INTERVAL_SECS`(0.10) 滚一步（帧长超过间隔时一帧
  补多步）；直落无动画。按住 = 按下发生在本钮、主键按着、指针在窗口
  里、钮启用（由条区自己记，见坑注）；指针移出钮面、在钮面内移动都
  不暂停，直到松开（「按住重复」按钮移出钮面即暂停的说法未实机
  取证）；按到头钮转禁用、钮消失、指针离开窗口，按住重复随之
  停止（不再步进、不再请求重画）
- **两端禁用**：偏移离滚动上限不到 `TAB_SCROLL_EDGE_THRESHOLD`(0.1) 时
  左钮可用、右钮禁用；离 0 不到 0.1 时反过来；其余两个都可用（官方
  `TabView.cpp` L696-732 直译，先判贴右端）
- **滚入视区**：选中下标变化、或条区布局变化且未冻结 → 把选中项滚入
  视区；聚焦项变化 → 把聚焦项滚入视区；没有变化时不滚——用滚轮把选中项
  滚出视区，不会被拉回。目标矩形两侧各加宽 5
  （`TAB_SELECTED_OVERLAP` + `TAB_WING_SIZE`——选中底外扩量，焦点环
  也在这个范围内）；最小滚动。写回一帧只发一次，优先级是重入归零 >
  步进 > 滚入，只在「上一帧没有写回」的帧发出（写回要隔两帧才落到
  画面上）；发不出去的滚入请求顺延到下一帧，取出时复核下标还在范围
  内、焦点仍在那一项上；重新进入滚动路径时偏移归零（头两帧抵消旧
  偏移）
- **加页签钮**：溢出时钉在条区右端（条区右缘 − 保留宽 + 3），不随
  内容滚
- **底线**：滚动路径的底线画在滚动载体之外，条区左缘到右缘通长，
  只在选中项让位段断开；让位段只作用于视区之内（选中项滚出视区后
  底线通长，两枚滚动钮底下恒有线）
- **关页签后的宽度重算时机**：项数减少且指针在条区内 → 冻结（等分宽
  与溢出标志保持，滚动钮留显；放得下的直排条区同样冻结）；指针离开
  条区、项数增加、可用宽或宽度档变化 → 解除并重算。冻结期间按当前
  项数重算放得下时，两枚滚动钮都禁用、留显到指针离开（官方
  `TabView.cpp` L1100 → L1235-1272）
- **滚轮**：Shift + 纵向滚轮、横向滚轮滚条区；不带修饰键的纵向滚轮
  不滚条区（嵌在纵向滚动页里时去滚外层）；鼠标拖动不平移

### tab 项

- 最小高 32（`TAB_ITEM_MIN_HEIGHT`）；头内距左 8 上 3 下 3、右按
  closable 分档 4/8（`TAB_ITEM_PADDING_RIGHT_CLOSE` /
  `TAB_ITEM_PADDING_RIGHT_PLAIN`）
- 三列横排：图标区（16×16 `TAB_ICON_SIZE`、右距 10、无图标收起）→
  标题列（12px `TAB_ITEM_FONT_SIZE` 单行收容）→ 关闭钮列
- 选中项视觉（两层外扩）：
  - **选中底主体**：`CornerRadius` 顶两角 8（`TAB_ITEM_CORNER_RADIUS`）
    底两角 0、Fill `tab_selected_bg`，布局外扩 Margin −1,0,−1,1
    （`TAB_SELECTED_OVERLAP`——左右各压邻位 1px、下移 1px 盖底线与
    内容区无缝）+ 边框左1上1右1下0 `border_default`
  - **翼片**：左右两片 4×4（`TAB_WING_SIZE`）、Fill `border_default`，
    形状为圆心在主体底角的凸 quarter-disc（`PathShape::convex_polygon`
    8 段采样）、各自外扩压邻位 4px（形状层外扩）——官方 TabGeometry
    反弧为凹形、弧向相反（显式偏离坑注）
  - **命中区不外扩**（各项 interact 只认自身 rect）
- 键盘：项 Tab 可聚焦 + Space/Enter 选择白得 + ←/→ 移焦点相邻项
  （回绕跳过 disabled——控件内建 `request_focus`）+
  `paint_focus_ring`（环角 4）；聚焦页签在视区外时自动滚入视区（目标矩形加宽 5，焦点环不被视区裁掉）
- a11y：条区 `Role::TabList`（容器无名——role-only 查询）；项
  `Role::Tab` + label=标题 + selected 态挂点（egui 落 accesskit 为
  Toggled 语义——框架 gap 坑注）；内容区 `Role::TabPanel`

### 关闭钮 / Add 钮

- 关闭钮：32×24（`TAB_CLOSE_WIDTH`/`TAB_CLOSE_HEIGHT`）margin 左 4、
  字形 `CLOSE` 12px、圆角 4；Rest 透明底、hover `hover_bg`、pressed
  `pressed_bg`、前景 `text_primary`；独立 id 命中隔离（点关不切换
  所在 tab）；closable 即恒显（官方 Auto 与 Always 行为合并直译）；
  不进键盘焦点链
- 两钮色档同构（Subtle 透明/hover/pressed + Primary 前景 + pressed
  退 `text_secondary`）；a11y `Role::Button`（关闭钮 label「关闭」、
  Add 钮 label「新建标签页」）
- 滚动钮与两钮的区别：不进无障碍树（不注册节点）、三个可用状态前景
  都是 `text_secondary`（Add 钮平时 `text_primary`）；没有提示文字

## 使用的 token 与常量

token：`panel_bg`、`hover_bg`、`pressed_bg`、`border_default`、
`tab_selected_bg`、`text_primary`、`text_secondary`、`text_muted`、
`CORNER_CONTROL`、`FOCUS_RING_WIDTH`。

组件专有常量（住 src/widgets/tab_view.rs 旁，三十三枚 pub）：
`TAB_ITEM_MIN_HEIGHT`、`TAB_ITEM_CORNER_RADIUS`、`TAB_ITEM_MIN_WIDTH`、
`TAB_ITEM_MAX_WIDTH`、`TAB_WING_SIZE`、`TAB_BOTTOM_LINE_INSET`、
`TAB_SELECTED_OVERLAP`、`TAB_ICON_SIZE`、`TAB_ICON_MARGIN_RIGHT`、
`TAB_SEPARATOR_MARGIN_VERTICAL`、`TAB_ITEM_PADDING_LEFT`、
`TAB_ITEM_PADDING_VERTICAL`、`TAB_ITEM_PADDING_RIGHT_CLOSE`、
`TAB_ITEM_PADDING_RIGHT_PLAIN`、`TAB_ITEM_FONT_SIZE`、
`TAB_BUTTON_FONT_SIZE`、`TAB_CLOSE_WIDTH`、`TAB_CLOSE_HEIGHT`、
`TAB_CLOSE_MARGIN_LEFT`、`TAB_ADD_WIDTH`、`TAB_ADD_HEIGHT`、
`TAB_ADD_PADDING_LEFT`、`TAB_ADD_PADDING_BOTTOM`、
`TAB_SCROLL_BUTTON_WIDTH`(32)、`TAB_SCROLL_BUTTON_HEIGHT`(24)、
`TAB_SCROLL_BUTTON_FONT_SIZE`(8)、`TAB_SCROLL_BUTTON_PADDING_OUTER`(8)、
`TAB_SCROLL_BUTTON_PADDING_INNER`(3)、`TAB_SCROLL_BUTTON_PADDING_BOTTOM`(3)、
`TAB_SCROLL_STEP`(50)、`TAB_SCROLL_REPEAT_DELAY_SECS`(0.05)、
`TAB_SCROLL_REPEAT_INTERVAL_SECS`(0.10)、`TAB_SCROLL_EDGE_THRESHOLD`(0.1)。
另有私有常量不入公开面：`STRIP_PADDING_TOP`(8)、
`TAB_SCROLL_CONTAINER_WIDTH`(43)、`TAB_SCROLL_LEAD`(7)、
`TAB_SCROLL_TRAIL`(5)、`TAB_SCROLL_BRING_GROW`(5)、
`TAB_OVERFLOW_TOLERANCE`(0.5)、`TAB_SCROLL_ZERO_FRAMES`(2)；私有 id 盐里
条区与滚动钮用的四枚 `STRIP_TEMP_SALT`、`SCROLL_DEC_SALT`、`SCROLL_INC_SALT`、
`STRIP_SCROLL_SALT`（都由条区的 `id_base` 派生，每个 tab_view 实例
唯一）；另有项 / 关闭钮 / Add 钮节点用的三枚 `ITEM_ID_SALT`、
`CLOSE_ID_SALT`、`ADD_ID_SALT`，不在上列。
icons：`ADD`(E710)、`CLOSE`(E711)、`SCROLL_ARROW_LEFT`(EDD9)、
`SCROLL_ARROW_RIGHT`(EDDA) 现役复用（零新增）。

## 坑注

- 「选择指示器滑动动画」「关闭钮淡入」在 WinUI TabView 源码不存在
  （CommonStates 全 Setter 瞬时、CloseIconStates 直接 Visibility——
  无 Storyboard）；社区转述来自其他框架（Web Fluent UI 等），勿引入
  动画设计
- 官方选中底形状是单条贝塞尔路径（TabGeometry）：顶两角 =
  OverlayCornerRadius(8)、底两角 = 4px 向外**凹形**反弧、整体外扩
  −4 压邻位。本库拆为主体 rect（CornerRadius 顶 8 底 0，u8 四角
  独立）+ 两片翼片，翼片为**凸 quarter-disc 近似**：epaint 扇形
  分片只正确填充凸多边形、凹形反弧直接填充会破——凸近似弧向与官方
  相反、远观等效（底角圆滑过渡到底线），显式偏离；不接受时的候选
  路径 = 自画 tessellation。命中区不随视觉外扩（各 interact 只认
  自身 rect）；外扩拆两层：选中底布局外扩 −1,0,−1,1 + 翼片形状层
  外扩压邻 4px
- 官方 Rest 底（项与条区）与项边框均为透明刷（LayerOnMica 系
  Transparent）——未选中项无任何装饰，仅分隔线与条区底线可见；
  勿给未选中项补底色
- 官方 hover/pressed 底是 LayerOnMicaBaseAlt 系半透明刷（hover
  #0FFFFFFF/pressed #733A3A3A dark），本库收敛为现役
  `hover_bg`/`pressed_bg`（Subtle 系实算、差异快照噪声级）——改
  交互反馈档时两族同步评估
- 选中底官方 SolidBackgroundFillColorTertiary（#282828/#F9F9F9 实
  色）——与现役 `selected_bg`（ListView accent 系淡底
  #1B3345/#DDEBF8）不同源不同值，独立槽 `tab_selected_bg` 保留
- 官方分隔线 DividerStrokeColorDefault（#15FFFFFF/#0F000000）实算
  与 `border_default` 仅 1 级差——复用统一家族分隔线口径；
  官方分隔线隐藏规则：选中项与其左邻恒隐（代码置 Opacity）+ hover/
  pressed 态亦隐
- 官方关闭钮可见性 CloseButtonOverlayMode 三档（Auto/OnPointerOver/
  Always）中 Auto 与 Always 代码行为合并（default 分支——closable
  即恒显）；本库只做恒显，OnPointerOver 档（仅选中或 hover 显）留档
- 官方键盘集：←/→ 移焦点（**焦点序含关闭钮与 Add 钮**：tab→关闭钮
  →下一 tab→…→Add→回绕——移焦时对关闭钮临时置 IsTabStop=true；
  ↑/↓ 因 tab 重叠干扰被官方取消）、Space/Enter 选择、Ctrl+Tab/
  Shift+Tab 选择移动、Ctrl+F4 关闭选中项；**无 Home/End/Delete**。
  本库做 ←/→ 移焦点（tab 项间）+ Space/Enter 白得；**关闭钮/Add 钮
  不进 ←/→ 焦点链——显式简化偏离**（官方焦点序三站简化为 tab 项
  一站）；Ctrl 系加速键归应用层（egui 无加速键基建——显式偏离）
- 官方关闭触发面四路：关闭钮点击、Ctrl+F4、中键点击、
  `RequestClose()` 方法——本库只做关闭钮一路（中键/方法后置坑注）；
  官方本就无 Cancel 槽（事件名 CloseRequested 非 Closing）——调用方
  在回调里不删项即取消
- 官方「恒有选中」：删选中项自动补选后邻（Learn 明文 always an
  active tab）——本库等效 = 控件内每帧 clamp selected 到项集范围
  （删项归调用方、钳制归控件）；**项集为空时 selected 不动、content
  闭包不执行**（无选中项即无内容——条区仅底线 + Add 钮）
- 官方 TabWidthMode 三档：Equal（默认，等分 clamp 100..240）、
  SizeToContent（自然宽）、Compact（未选中折纯图标 16 宽）——本库
  两档，Compact 留档后置；官方明文 TabWidthMode 生效时项 Width 被忽略
- 官方滚动钮的超宽行为本库照做（规格见「溢出与滚动钮」节）。与官方的
  显式差异十六条：步进无动画（官方带动画、时长未取证）；不带修饰键的
  纵向滚轮不转成横向滚动（官方未取证，保持 egui 默认）；鼠标拖动条区
  不平移（egui 默认只有触摸拖动才平移）；触摸拖动按 egui 默认平移
  （官方未取证）；官方的两条立即重算路径（关的是末项时立即重算、
  指针不在条区时按占着的空间算项宽）取统一规则简化；滚动钮没有提示
  文字（官方两条，与关闭钮提示一并后置）；滚动钮色档取家族四槽，
  与官方合成值有差；极窄条区（窗宽约 100）右滚动钮与加页签钮命中区
  重叠；宿主起点带小数时滚动路径里页签纵向位置可能差不到 1 像素
  （egui 内容原点取整）；条区不做从右往左；点击滚动钮后页签交出
  键盘焦点（egui 默认，官方未取证）；冻结且放得下期间两枚滚动钮
  保持禁用，不随偏移重新点亮（官方在滚动视图变化时按判定式刷新）；
  滚入视区的触发比官方宽两种情形——项宽夹在下限时拉宽窗口、关过
  页签后的推迟期间加项，本库都把选中项滚回视区（官方只在项呈现器
  尺寸变了且不在推迟状态时滚入，静态读档推断；取宽的原因是选中项
  的可见性优先，滚回只动偏移、不改项宽与选中项）；按住滚动钮期间指针
  移出钮面、在钮面内移动，重复都不暂停（「按住重复」按钮移出钮面
  即暂停、移回恢复的说法未实机取证）；滚动路径的焦点环先于底线画
  （两条路径的环都是整圈，只在底线那一行直排是环盖住底线、滚动是
  底线盖住环的两侧竖边）；溢出时左钮与视区的左缘各比官方靠左 2
  像素（官方外层左自定义内容列最小宽 2，本库没有这个槽、并入首端
  内距，页签位置相同；静态读档推断）。重新进入滚动路径时偏移归零，
  与官方一致（官方滚动容器常驻、放得下时归零——静态读档推断）
- 选中字重官方 SemiBold（Selected/PointerOverSelected/PressedSelected
  三态 Setter）——本库砍（内置字体链无 SemiBold、打包字体单静态、
  替换形环境不可断言）；文字色档 secondary→primary 已承担选中辨识
- 官方选中项外扩 −1px 视觉重叠是 WinUI 翼片衔接设计——本库视觉
  直译、命中不重叠（相邻项 hover 分界不受 1px 侵占）
- 官方拖拽重排（CanReorderTabs）/ tear-out（CanTearOutTabs 开新窗）/
  拖拽动画（0.2s/0.24s——模板内唯有时长项）整体不可达（egui 单窗
  + 无 DnD 基建），非目标
- 官方 a11y 关闭钮名 "Close Tab"/tooltip "Close tab (Ctrl+F4)"——
  本库 label「关闭」（info_bar 关闭钮先例口径）；tooltip 后置
- egui 0.37 WidgetInfo.selected 落 accesskit 是 set_toggled 非
  set_selected（response.rs 实读）——tab 选中态屏幕阅读器读作
  「已切换」非「已选中」，框架 gap；Role::Tab/TabList/TabPanel 三
  角色在档直通
- egui 0.37 内建**方向键空间焦点导航会抢走 ←/→**（键盘相邻单元格
  导航语义）——聚焦 tab 项须逐帧 `set_focus_lock_filter(
  horizontal_arrows)` 锁定水平方向键；**filter 次帧生效**——focus
  与按键之间需 run 一帧落定（slider 焦点锁同款手法）
- `Response::has_focus()` 是**活读**——移焦循环内调用 `request_focus`
  会让下一项的真值跟着变、造成同帧连跳：须先一次性捕获当前聚焦项
  position 再循环
- 项 hover 判定用 `contains_pointer` 而非 `hovered()`——egui
  `hovered` 集只收点击命中项，条区整行命中设计下会误吞邻项；关闭钮
  hover 时所在项 hover 保持（官方「项悬停关闭钮显」语义等效）
- 标题排版走 `TextStyle::Small` 实现路径（12px = `FONT_SIZE_SMALL`
  同值恰合——token 12 与 Small 字号档同源，勿另起 FontId）
- 滚入视区的加宽量取 5 而不是官方的目标矩形加宽 2
  （`TabViewItem.h` L120；注释只说略宽于页签免得端部被裁）：本库要
  保住的是自己的选中底外扩量（主体左右各外扩 1 + 翼片再外扩 4）；
  焦点项同样加宽——焦点环画在项矩形外 1.5 到 3 像素，只按项矩形贴边
  会被视区裁掉
- 官方条区头尾占位 Grid 各宽 4（含 1px 底线段）、选中首/末项时对应
  侧底线段缩短 2px——本库放得下时底线通长绘制 + 让位规则等效（首末项
  让位行为并入通长绘制，不做占位 Grid）；放不下时在滚动内容里补等量
  内距（首端 7、尾端 5，见「溢出与滚动钮」节）
- **egui 最小滚动自带项距边距**：`scroll_to_rect_animation(矩形, None)`
  在贴边时多留一个 `item_spacing`（本库默认 8）——滚动路径的载体子界面
  把项距归零，边距只由加宽量 5 决定（实测不归零时滚入后偏移多 8）
- **步进写回的符号**：`scroll_with_delta_animation` 的参数是内容位移
  方向，偏移加 50 要写 `vec2(-50, 0)`；写成 +50 会被夹回 0，表现为
  「点右钮不动」
- **写回要隔两帧才落到画面上**：按下事件帧 `is_pointer_button_down_on()`
  已为真；步进量要到下一帧的载体闭包尾部才写回（滚动钮在闭包之后
  处理）；写回经 egui 的 `offset_target` 中转——次帧状态落地、再次帧
  排版落地。读数晚一帧、画面晚两帧，节奏断言的取样帧要避开落位帧。
  滚入视区的位移按本帧排版算，上一次写回没落到排版上时算出来的量会
  多一个步进量——滚入只在「上一帧没有写回」的帧发出
- **控件刚出现的那一帧读不到悬停**：egui 拿上一帧登记的控件矩形做
  命中测试（egui 0.37.0 `src/context.rs`:516-547）。重入归零头一帧
  两枚滚动钮刚出现，悬停落不上去——「没有悬停底」在钮启用时同样
  成立，钮态断言要读字形色
- **按住重复两枚钮各自计时**：共用一份计时，没按住的那枚每帧把它清掉，
  重复只跳一次就停
- **按住期间靠重画预约续帧**：每帧调 `request_repaint_after`，预约到下一次
  重复的时刻；到点帧调 `request_repaint()`；演示程序有常驻动画会盖住这类
  帧驱动缺陷，手感要在无常驻动画的验收台上验。按到头后必须停：egui 的
  「指针按在这个控件上」标记不随钮中途转禁用而清——按住判定要再带上
  「钮启用」，否则按到头之后每帧都在预约重画。按下沿那一句
  `request_repaint()` 不是冗余：钮到头转禁用后、在按下后 0.8 秒内重新启用
  时，按住重新起头的那一帧可能没有别的重画来源——那一帧没有输入事件，
  选中项还在视区内时滚动区也不滚、不请求重画；去掉它，下一帧要等 50 毫秒
  的重复预约才来
- **egui 的按住标记有窗口，长按重复不能只读它**：
  `is_pointer_button_down_on()` 对只感测点击的控件，只在按下后的 0.8 秒内、
  且指针离按下位置不超过 6 点时为真——超时或移远，egui 就把「这次按下算
  在哪个控件上」清掉，直到松开都不重建（egui 0.37.0
  `src/input_state/mod.rs`:114-115 两项默认值 6.0 与 0.8、:1150-1153 记
  「移得太远」、:1539-1555 判「还算不算一次点击」；
  `src/interaction.rs`:229-231 据此清点击归属）。只读它做按住判定，长按到
  0.8 秒、指针移出钮面、或在钮面内移动超过 6 点，重复都会自己停（实测最多
  走 9 步）。做法：按住由控件自己记——上一帧算按住、主键还按着
  （`pointer.primary_down()`）、指针还在窗口里
  （`pointer.latest_pos().is_some()`）、钮还在且启用，四个条件都成立就
  接着算按住，松开即断；egui 的按住标记只在按下那一刻用来起头。「钮还在」
  查的是在不在，「启用」查的是能不能点，是两个条件：钮不在时启用标记必然
  为假，去掉前一个判定结果也不变，但它是防御性条件，不要当冗余删掉。现役
  滚动视图的细箭头没有暴露这个问题，是因为它整条条带带拖动感测——egui
  对带拖动感测的控件在整个按住期间保留拖动归属，按住标记跟着为真；普通
  按钮（只感测点击）没有这层保护，凡是「按住重复」语义的控件都要自己记
  按住。窗口失焦时 egui 只清按键与修饰键，不清指针的按下状态；按住期间
  切走窗口又收不到松开事件时，按住会一直走到到头、钮转禁用才停（后果
  有界，最多滚到一端）。按到头、钮转禁用后按住判定断开；钮在按下后
  0.8 秒内重新启用时按住会重新起头，过了这 0.8 秒才重新启用的不接着
  滚，要松开再按
- **同帧点击由 `clicked()` 承接**：按下与松开落在同一帧时（一帧长于一
  次点击——卡顿、低帧率、远程桌面），egui 在松开那一刻就清掉按住标记，
  这一帧标记没有为真过；只认按住标记的上升沿，这个点击就被吞掉。按下
  沿判定是「上一帧没按住，且（这一帧按着，或这一帧 `clicked()`）」。
  「上一帧没按住」不能省——省了的话按住的每一帧都算一次新的按下，一帧
  一步直到到头；普通点击在松开那一帧还会再走一步。
  禁用的钮只感测悬停，`clicked()` 不会为真，冻结期双禁不受影响。两次
  完整点击落在同一帧时只走一步（`clicked()` 是一个标记，分不出两下）
- **重新进入滚动路径时偏移归零**：载体不实例化时 egui 还记着旧偏移；
  重入头一帧在闭包尾部写回 0，头两帧把内容右移「本帧排版偏移」
  抵消——不抵消的话头一帧视区里可能一个页签都没有。抵消的头一帧钮态
  要按抵消后的画面判（egui 状态还是旧值）；抵消一结束（第三帧起）
  靠的是头一帧写回的 0 已经落地，只抵消不写回会跳回旧偏移
- **入队的步进量不能带出滚动路径**：步进量在滚动钮处理时入队、下一帧的
  载体闭包尾部才写回；那一帧条区恰好回直排的话没有写回通道，直排路径
  要把它清掉——留着的话它要等下次重入才被写出去，重入的偏移就不是 0
- **冻结期间放得下时两枚滚动钮都禁用**（官方 `TabView.cpp` L1100 →
  L1235-1272，官方测试期望 "False;False;"）：只读判定式那一条分支
  （L1235-1243）会误以为「左钮可用貌、点不动」——放得下时走的是另一条
  分支（L1244-1272），两枚都禁用
- **两条路径的自动 id 必须对齐**：egui 每建一个子界面，父界面的自动
  id 计数加一；滚动路径多一个载体子界面。直排路径要
  `skip_ahead_auto_ids(1)`，否则条区切换路径时内容里按自动 id 存的
  状态全丢。直排路径因此也多占一格——升级后，同一个界面里排在
  `tab_view` 之后的控件、内容闭包里的控件，凡靠自动 id 存进 egui 内存的
  状态都会重置一次（内容区子界面的 id 由父界面的计数派生，跟着后移）；
  作用域 id 与 `make_persistent_id` 派生的持久 id 不受影响
- **条区滚动视图必须显式给盐**：egui 给子界面算 scope id 时不区分同一个
  父界面下的多个「不给盐」的子界面（一律是父 scope id 加固定盐 `child`），
  而滚动状态按「所在界面的 scope id + 盐」定键——不给盐时，条区的滚动
  视图会和页签内容里不给盐的滚动视图、同一个父界面里别的 `tab_view`
  的条区共用一份滚动状态（点钮条区不动、内容页滚不动，或者两个条区
  联动）。写法固定为
  `ScrollViewer::id_salt(id_base.with(STRIP_SCROLL_SALT))`，只加这一处——
  载体子界面不另加盐（两处都加是互为保险，测试就钉不住「盐必须在」）
- **滚动路径的页签纵向以取整后的内容原点为准**：egui 滚动区把内容
  原点取整到物理像素——宿主起点带小数时页签纵向位置可能比条区项顶
  差不到 1 像素；直排路径不经过滚动区，不受影响
- **滚动路径的焦点环先于底线画**：环在载体闭包里画（受视区裁剪），
  底线在闭包之后画——底线那一行环的两侧竖边被底线盖住；直排路径的
  环画在最后，是环盖住底线。两条路径的环都是整圈，差别只有这一行
- **放得下的直排条区也会冻结**：关页签时指针在条区内，页签宽度等指针
  离开才变——官方行为，两条路径一致
- **kittest 帧步默认 0.25 秒**：测 50 / 100 毫秒的按住重复要用
  `HarnessBuilder::with_step_dt` 把步长调小（如 0.005）；按住期间只用
  `step()`，`run()` 会超步
- **kittest 滚动动作的名字与方向相反**：`Node::scroll_right()` 让内容
  右移（偏移减 100）、`scroll_left()` 让偏移加 100——egui 把无障碍的
  「向右滚」换算成「内容向右移动」；`scroll_to_me()` 是居中对齐。本
  控件的断言不走这三个动作，走页签节点矩形的位移
- **滚动载体必须用 Hidden 档**：`ScrollViewer` Auto / Visible 档自绘
  滚动条的命中带有 16 像素高，条区只有 41 高，会盖住页签下半的点击
- **egui 横向滚动区不响应不带修饰键的纵向滚轮**：条区嵌在纵向滚动
  页里时滚轮穿透去滚外层（Shift + 纵向滚轮才滚条区）——官方怎么做
  未取证，保持 egui 默认
- **滚动钮没有无障碍节点**（官方 `AccessibilityView="Raw"` 直译）：
  测试靠「条区矩形 + 常量」推出钮的坐标去点，钮态与几何靠像素取色。
  取色范围用半开整数区间——不用闭区间，闭区间会多带一行；深色下
  `pressed_bg` 与 `border_default` 同值，按住底的取色范围不能带底线行，
  断言写成包围盒等式
- **兜底字体钉不了箭头方向**：EDD9、EDDA 在内置字体链下都是替换形，
  入库快照只能钉钮的几何与底色；箭头朝向只在系统字体轨读图
- **视区外的页签节点仍在档**：无障碍树不裁剪，节点矩形随偏移平移
  （可为负坐标）；命中区才裁剪——整条在视区外的点不到、半露的只有
  露出部分能点
- **极窄条区**：视区宽取 `max(0, …)`；窗宽约 100 时右滚动钮与加页签钮
  命中区重叠（后注册的加页签钮在上），不为它另做布局
- **官方孤儿资源**：`TabViewItemScrollButtonPadding`(7,3,7,3) 在模板
  里没有消费点，勿用；官方资源名 `TabViewItemScrollButonFontSize`
  少一个 o 是源码笔误

## 验收标准

- **断言**：规格值（tab 项 rect 高 32；二十三常量值前置逐字；`tab_selected_bg`
  两值逐字）；选择行为（初始选中 0、点击第二项 `*selected==1` + toggled 通道
  翻转、点击不触发 on_close）；恒有选中钳制（越界 5/usize::MAX 钳到 len−1；
  空集不 panic 不写 0 且 content 闭包不执行——状态袋计数为 0）；关闭回调（点
  关闭钮 on_close 收该项索引且 `*selected` 不变——命中隔离；on_close=None 无
  副作用）；Add 回调（计数 +1；None 时 Add 钮不渲染）；宽度档（Equal 等分
  clamp / SizeToContent 长标题更宽——逐项 rect 捕获）；键盘（←/→ 移焦回绕、
  Space 白得选择——移焦非选择 `*selected` 不变）；a11y（TabList 唯一 / Tab +
  label / 关闭钮「关闭」/ Add「新建标签页」/ TabPanel）；disabled 项（点击不变
  选、焦点移动跳过、节点 enabled=false 透传）；全套绿门槛；溢出（放得下走直排：页签 0 左缘 16；溢出几何：视区 [59,24] 147×32、
左钮 [24,29]、右钮 [209,29]、Add 钮 [252,29]；窗宽 960 点「+」加页
成功；两条路径的自动 id 一致：条区在直排与滚动间切换，内容里按自动
id 存的计数不归零；条区的滚动状态独立：页签内容里放一个不给盐的
滚动视图、同一个父界面里并排两个 tab_view，三处滚动互不影响）；
滚动钮（步进 50：页签 0 左缘 66 → 16 → −34 →
−84，按下与松开落在同一帧的点击也走一步；贴左端左钮禁用、中部双可用、贴右端右钮禁用——钮态走像素取色；
悬停底与按住底的精确色包围盒等于钮矩形；按住重复：步长 5 毫秒时第
7 / 20 / 42 / 62 帧偏移 50 / 100 / 150 / 200；按住期间逐帧预约重画、
松开并收敛后零请求、按到头后零请求、钮到头后加一项重新启用的那一帧
请求立即重画；按住由条区自己记：按住超过
0.8 秒仍步进且按压底色仍在、指针移出钮面与钮面内移动 14 点到钮中心
都不断、松开、钮消失或指针离开窗口即停且不恢复；重新进入滚动路径
头三帧页签 0 左缘都是 66、头一帧钮态按字形色读）；滚入视区（初始选中
末项落 [101,24]、方向键聚焦项落 [101,24]、点半露页签滚入、离开再回到
滚动路径偏移归零且入队的步进量不带到重入、SizeToContent 档溢出、同帧步进优先且滚入落点正确、
滚到偏移 300 后加一项选中项滚回页签 0 左缘 64）；冻结（指针在条区内
关页签等分宽保持 100、指针离开后 116.5、指针不在条区当帧重算、冻结
期间放得下时两枚滚动钮都禁用且留显、冻结期间宽度档变化即解除、冻结
期间加项即解除、放得下的直排条区同样冻结）；极窄条区不 panic；底线
分段；Shift + 滚轮滚条区、普通滚轮不滚；十枚 `TAB_SCROLL_*` 常量值
前置逐字
- **快照**：17 张（9 张常规态 dark rest/selected-hover/pressed/close-hover/
  focused/size-to-content + light rest/selected-hover/pressed；8 张溢出态
  `tab-view-overflow-{dark-start,dark-mid,dark-end,dark-inc-hover,dark-dec-pressed,dark-focused,dark-size-to-content,light-start}`）
  裸跑绿——官方瞬时四态无动画收敛负担
- **agent 读图**：9 张逐张（载体点名）——选中形态（实色带 + 顶两角圆角 + 翼片
  在场 + 底线让位缝）、未选中无装饰仅分隔线、hover/pressed 区分、关闭钮 hover
  淡底、焦点环环角 4、Equal vs SizeToContent 对比、深浅对比；字形判占位/位置/
  着色不判形状；溢出 8 张逐张——钮位与几何、禁用 / 启用字形明暗、悬停 / 按下底、
贴端时选中底翼片不被裁、聚焦项停在视区右缘时焦点环完整、SizeToContent
溢出、深浅对比；箭头朝向只在系统字体轨读（左钮尖朝左、右钮尖朝右）
- **人验收**：demo 实机切页、关闭钮删页（选中补选钳制实感）、Add 加页、两宽度
  档对比、深浅切换；**首例路径形状（翼片凸 quarter-disc 近似）观感拍板**；验收台（临时示例程序、无常驻动画，不入库）上连点「+」到溢出——
点滚动钮的手感、按住连滚的节奏、方向键滚入、关页签时页签不跳动、
指针离开后页签才变宽；按住滚动钮时切走窗口再切回来，滚到头才停是预期
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
