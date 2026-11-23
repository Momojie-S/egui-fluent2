# navigation_view

## 用途

导航视图（WinUI NavigationView 直译）：左侧 pane（汉堡钮行 + 导航
项列表 + footer 项列表）+ 内容区闭包一体分栏容器。用于应用级侧边
导航——点击项选中（左缘 accent 指示器），有子项时内联展开（每层
缩进 31px），汉堡钮开合 pane（320 展开 ↔ 48 图标列）。选中路径由
调用方持（`Vec<usize>` 单选），内容区按选中态自排。

## 规格

### pane 两态

- `pane_open=true`：pane 宽 320（`NAV_PANE_OPEN_WIDTH`）停靠挤压内容
  区；底透明（官方展开档全透明直译——不画透窗底）；pane-内容区
  分界线由内容区左边框承担（pane 侧不画线——避免双线，坑注）
- `pane_open=false`：pane 宽 48（`NAV_PANE_COMPACT_WIDTH`）纯图标列
  （图标居中 + 选中指示器同款）；标题/箭头不画、子项不展开（官方
  flyout 形态后置）
- 切换瞬时（官方 pane 收展由 SplitView 承担——本库瞬切坑注）

### 汉堡钮行

- Min 40×36（`NAV_HAMBURGER_MIN_WIDTH`/`NAV_HAMBURGER_MIN_HEIGHT`）、
  图标 `NAV_MENU` 16×16、外距 4,2、圆角 4；Rest 透明 / hover
  `hover_bg` / pressed `pressed_bg`、前景 `text_primary`（pressed 退
  `text_secondary`）；点击翻 `*pane_open`（命中隔离独立 id）；不进
  键盘链（tab_view 关闭钮先例口径）；a11y `Role::Button` label
  「导航」

### 导航项

- 最小高 36（`NAV_ITEM_MIN_HEIGHT`）、外距水平 4 垂直 2
  （`NAV_ITEM_MARGIN_HORIZONTAL`/`NAV_ITEM_MARGIN_VERTICAL`）、圆角 8
  （`NAV_ITEM_CORNER_RADIUS`）
- 三列横排：图标区（16×16 `NAV_ITEM_ICON_SIZE`；无图标列收 8
  `NAV_ITEM_NO_ICON_COLUMN`）→ 标题列（`text_primary` 单行收容）→
  展开箭头列（有子项时：命中宽 40 `NAV_CHEVRON_HIT_WIDTH`、字形
  `CHEVRON_DOWN`/`CHEVRON_UP` 图标格 12×12 `NAV_CHEVRON_SIZE`、字形
  字号 8 `NAV_CHEVRON_FONT_SIZE`（两官方资源））
- 选中指示器：左缘 3×16 圆角 2（`NAV_INDICATOR_WIDTH`/`HEIGHT`/
  `RADIUS`）、Fill `accent`、垂直居中、仅选中项显示；焦点+选中时
  上移 3px 让位焦点环（官方直译）
- 子项内联展开：每层缩进 31（`NAV_ITEM_INDENT`）；层级建议 ≤2
  （官方 Learn）；展开态控件内自持（官方 IsExpanded 项级 DP 无逐项
  对位——UI 态非业务态）；chevron 点击只翻转展开不 invoke（官方
  独立命中元素直译）
- 键盘：项 Tab 可聚焦 + Space/Enter 选择白得（聚焦父项 = 翻转展开
  不移焦——官方左模式语义）+ ↑/↓ 移焦相邻项（跳过 disabled 回绕，
  `set_focus_lock_filter(vertical_arrows)` 逐帧锁）+ Home/End 焦点
  移首/尾项（官方确证存在）+ `paint_focus_ring`（环角 4）
- a11y：pane 项列表 `Role::List`、footer 项列表为独立 `Role::List`
  容器（与主列表构成双 List 分容器——官方 footer 独立列表结构
  直译）、外层容器 `Role::Navigation`、项 `Role::ListItem` + label=
  标题 + selected 态挂点（egui 落 Toggled——框架 gap 坑注）、内容区
  `Role::Main`；chevron 手绘无独立节点

### 内容区

- 底 `layer_bg` + 边框上1左1右0下0 `border_default` + 顶左角 8 其余
  0（`NAV_CONTENT_CORNER_RADIUS`——官方 ContentGrid 直译）；
  `content(ui)` 闭包占满剩余区（标题归调用方自排——官方 Header 28px
  超本库字阶，坑注）

## 使用的 token 与常量

token：`panel_bg`、`hover_bg`、`pressed_bg`、`border_default`、
`layer_bg`、`accent`、`text_primary`、`text_secondary`、`text_muted`、
`CORNER_CONTROL`、`FOCUS_RING_WIDTH`。

组件专有常量（住 src/widgets/navigation_view.rs 旁，十八枚 pub）：
`NAV_PANE_OPEN_WIDTH`、`NAV_PANE_COMPACT_WIDTH`、`NAV_ITEM_MIN_HEIGHT`、
`NAV_ITEM_MARGIN_HORIZONTAL`、`NAV_ITEM_MARGIN_VERTICAL`、
`NAV_ITEM_CORNER_RADIUS`、`NAV_ITEM_INDENT`、`NAV_ITEM_ICON_SIZE`、
`NAV_ITEM_NO_ICON_COLUMN`、`NAV_INDICATOR_WIDTH`、`NAV_INDICATOR_HEIGHT`、
`NAV_INDICATOR_RADIUS`、`NAV_CHEVRON_SIZE`、`NAV_CHEVRON_FONT_SIZE`、
`NAV_CHEVRON_HIT_WIDTH`、`NAV_HAMBURGER_MIN_WIDTH`、
`NAV_HAMBURGER_MIN_HEIGHT`、`NAV_CONTENT_CORNER_RADIUS`。
icons：`NAV_MENU`(E700) 新增；`CHEVRON_DOWN`/`CHEVRON_UP` 现役复用。

## 坑注

- **官方有动画，本库全瞬时是显式偏离**（勿照抄 tab_view「官方不存
  在」口径——两控件官方动画面相反）：选中指示器 600ms 滑动/缩放
  （NV.cpp 逐处核实）+ overlay 阴影 0.35s/0.12s + 项头淡入 0.2s；
  本库无动画基建全瞬时
- 官方选中项底 = Subtle Secondary 与 hover **同级同源**（Subtle 系
  半透明刷；现役 hover_bg 为其实算实色收敛）——选中
  辨识主锚是 accent 指示器而非底色；本库选中底复用 `hover_bg`（同
  源收敛，无独立语义位）、selected+hover 升深复用 `pressed_bg`（官方
  selected+hover=Tertiary 直译）——勿给选中项单独配色
- 官方前景三态（Rest/Selected/hover）全 TextFillColorPrimary——与
  TabView 项（Rest=Secondary）不同，两控件前景口径勿互推；pressed
  官方退 Secondary（本库 `text_secondary` 直译）
- 官方 pane 展开底 = ExpandedPaneBackground 全透明（#00202020）——
  本库不画透窗底；官方 DefaultPaneBackground 是亚克力刷
  （AcrylicInAppFillColorDefault），框架层材质 MUX 仓库无可复核实
  值——overlay 浮层形态（Minimal/Compact 档点汉堡浮出）依赖亚克力
  底，后置
- 官方五档 PaneDisplayMode（Auto/Left/Top/LeftCompact/LeftMinimal——
  注意 Compact 是 DisplayMode 三档枚举的成员，两枚举易混）收敛为
  单布局两态（pane_open 开合覆盖 Expanded/Compact 静态形态）；
  Auto 自适应阈值 641/1008 留档后置；Top 顶部条（高 48 + 溢出算法）
  留档后置
- 官方键盘集与 TabView **不同**（勿互推）：↑/↓ 移焦 + Home/End
  焦点首尾项（本控件确证存在）+ Enter/Space invoke + 父项 Enter/
  Space 翻转展开不移焦；Delete/Ctrl 系官方就没有；Esc 轻关 pane 归
  SplitView overlay light dismiss（本库 overlay 非目标连带不做）；
  **官方 ↑/↓ 到列表尾移焦 Settings 项、不回绕**（Learn 层级键盘表
  ——末项 → Settings 项）——本库回绕为 egui 化裁定（无内置
  Settings 项），显式偏离；
  SelectionFollowsFocus 官方默认 Disabled——移焦不自动选中（本库
  同口径）
- egui 0.37 内建方向键空间焦点导航会抢 ↑/↓——聚焦项须逐帧
  `set_focus_lock_filter(vertical_arrows)`（tab_view 水平锁镜像，
  slider 同款）；**filter 次帧生效**——focus 与按键间需 run 一帧
- `Response::has_focus()` 是活读——移焦循环内 `request_focus` 会同
  帧连跳：先一次性捕获聚焦项 position 再循环（tab_view 先例沿用）
- 项 hover 判定用 `contains_pointer` 而非 `hovered()`（hovered 集只
  收点击命中项——tab_view 先例沿用）
- chevron 命中区宽 40、右越界（官方 margin −14 越界直译）——命中
  隔离注册序：项本体先注册、chevron 后注册——egui hit_test 重叠
  同距 tie 取后注册者，chevron 后注册优先命中（点箭头只翻展开不
  invoke）
- 子项选中时官方指示器显示在第一个可见祖先（Learn 明文）——本库
  砍（子树收起时指示器随子项隐藏），显式偏离留档
- 官方 Settings 项内建（IsSettingsVisible 默认 true、追加 footer 尾、
  图标 E713）——本库不内建，调用方在 footer_items 自组（`icon(
  SETTINGS)` 完全等效），坑注留档官方默认行为
- **footer 项本库不参与选中**（点击只发 `on_invoke`、不改 selected、
  无指示器；回调 path 为哨兵编码 `[usize::MAX, k…]`——首元素
  usize::MAX 标识 footer、后续为 footer 内索引，与 items 树路径零
  冲突）——官方 MenuItems/FooterMenuItems/Settings 同一选择模型
  可选中；本库 selected 为索引路径、路径空间仅在 items 树上有
  定义，footer 索引与 items 撞车，收敛为非选中项（官方用对象引用
  无此缺口）——显式偏离留档——注意与 `nav_bar`（qfw
  NavigationBar 直译件）口径分歧：其 footer 项**参与选中**（跨两
  区连续索引单选——qfw routeKey 全局单选字典空间直译，平列表连续
  编码无路径撞车问题）；本件砍 footer 选中系树路径空间受限的裁定，
  两件各随正源勿互推（详见 navigation-bar.md 坑注）
- 官方 NavigationViewItemHeader/Separator 特化项类型（组头/分隔线）
  本库不做——项集纯 Item，后置
- 官方 Header 内容区大标题（28px SemiBold、区高 52）超本库字阶
  ramp——Header 槽不做，标题归 content 闭包自排
- pane 收起态官方由 SplitView CompactInline 承担（IsPaneOpen=false
  → pane 收到 CompactPaneLength）——本库单布局两态直译；官方
  LeftCompact/Minimal 档点汉堡的 overlay 浮层展开不做（亚克力依赖）
- 官方 FooterMenuItems 锚底部（VerticalAnchorRatio=1，与主列表间有
  滚动区隔离）——本库 footer 项紧随主列表纵排（无滚动基建简化），
  显式偏离留档
- 官方 ItemInvoked 恒发 / SelectionChanged 仅选中变化双事件——本库
  单 `on_invoke` 回调（差分归调用方）；SelectsOnInvoked=false 档
  （点项不选中，如「设置」入口）不做坑注——注意与 `nav_bar` 口径
  分歧：其 selectable=false 档**做**（项级语义位 + qfw demo 直译
  消费面在档）；本件砍档系 footer 机制已覆盖该消费面的裁定，两件
  各随正源勿互推（详见 navigation-bar.md 坑注）
- egui 0.37 WidgetInfo.selected 落 accesskit 是 Toggled 非 Selected
  （tab_view 先例框架 gap 沿用）；Role::Navigation/List/ListItem/
  Main 在档直通；官方 peer 左档现状恒 ListItem（TreeItem TODO 未决
  ——本库列表形态选 ListItem）
- 官方汉堡钮 a11y LandmarkType=Navigation + PaneTitle 文本——本库
  label「导航」（无 PaneTitle 槽）
- 官方建议层级 ≤2 层（Learn「two levels is ideal」）——本库递归
  无硬限，调用方自守
- 官方 `Expand(item)/Collapse(item)` 公开方法（NV.idl §301-302）——
  本库不做（展开态控件内自持无外部触发面；调用方翻转 = 点击项或
  chevron）
- 官方外框 BorderThickness 1 全向（BorderBrush=项分隔线同刷）——
  本库内容区边框 1,1,0,0 承担 pane-内容区分界（pane 侧不另画线，
  避免双线）
- footer 路径哨兵的 id 同源坑：footer 与 items 若同用根相对索引作
  a11y/交互 id 会同空间撞号（根项与 footer 首项同得 `[0]`，节点
  互相吞 label）——footer 路径自带哨兵首元素，id 命名空间与回调
  编码同源，冲突根除；调用方勿缓存 `selected` Vec 副本（越界路径
  由控件每帧清空写回）

## 验收标准

- **断言**：规格值（项高 36；pane 展开宽 320 / 折叠宽 48——状态袋捕获；十八
  常量值前置逐字）；icons `NAV_MENU=E700` 红先真新增；选择行为（点项置路径 +
  有子项项一体翻展开——展开载体 = 子项 label 在档性）；chevron 命中隔离（翻
  展开但 `*selected` 不变、on_invoke 未发——状态袋三证）；汉堡钮翻 `*pane_open`；
  折叠态收容（48 列无标题、子项展开态折叠后不展开）；子项缩进（子项 rect 左缘
  == 父项左缘 + 31——a11y rect 父子差）；键盘（↑/↓ 移焦——focus 后先 run 一帧
  落定 filter 再按键；Home/End；聚焦父项 Space 翻展开且焦点不动）；invoke 恒发
  （已选中再点仍回调；None 无 panic）；越界路径清空（`vec![99]` 不 panic、
  无指示器、状态袋读回空 Vec——控件每帧清空写回，后续点击照常）；a11y
  （Navigation/List/ListItem+label/Main 四 role、选中 toggled 通道、汉堡钮
  「导航」）；footer 项不参与选中（on_invoke 收哨兵路径 `[usize::MAX, k]` 且
  `*selected` 不变、无指示器移动）；全套绿门槛
- **快照**：10 张（dark rest-selected/pane-collapsed/hover/pressed/focused/
  children-expanded + light 四张）裸跑绿——无动画全直拍
- **agent 读图**：10 张逐张（载体点名）——展开形态（pane 列表 + 左缘 accent
  指示器 + 汉堡钮 + 内容区 layer 底顶左角圆角）、折叠形态（48 图标列）、
  hover/pressed 区分、焦点环 + 指示器让位、子项缩进 + chevron 翻转、深浅对比；
  字形判占位/位置/着色不判形状
- **人验收**：demo 实机切页（指示器随选）、开合 pane（320↔48）、子项展开收起、
  footer 项、深浅切换；**指示器观感与全瞬时切档手感拍板**
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
