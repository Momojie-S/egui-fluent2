# tab_view

## 用途

标签视图（WinUI TabView 直译）：tab 条区（横排 tab 项：图标 + 标题
+ 关闭钮；可选尾部 Add 钮）+ 选中项内容区一体容器。用于多页签切换
场景——点击 tab 项切换内容区，关闭钮发关闭请求回调（删项归调用方），
恒有选中语义（selected 由控件内每帧钳制到项集范围）。

## 规格

### 条区

- 条区顶部 Padding 8（`STRIP_PADDING_TOP` 私有常量——官方
  TabViewHeaderPadding 顶分量）、底透明、底边 1px 通底线
  `border_default`（选中项段被选中底形状替代、左右邻段各让位 2px
  `TAB_BOTTOM_LINE_INSET`）
- tab 项横排；宽度按 `TabWidthMode`：Equal = 可用宽均分（on_add 在
  场时先扣除 Add 区 35 = padding 左 3 + 32）clamp
  [`TAB_ITEM_MIN_WIDTH`(100), `TAB_ITEM_MAX_WIDTH`(240)]；
  SizeToContent = 自然宽。超容溢出裁剪（无滚动钮——官方滚动钮全套
  规格坑注留档）
- 项间分隔线 1px `border_default`、上下 margin 8
  （`TAB_SEPARATOR_MARGIN_VERTICAL`）、右对齐；选中项与其左邻项、
  hover/pressed 态项的分隔线恒隐
- Add 钮（`on_add` 为 Some 时显示）：条区尾部 32×24、字形 `ADD`
  12px、容器 padding 左 3 下 3、点击回调不自动加项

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
  `paint_focus_ring`（环角 4）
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

## 使用的 token 与常量

token：`panel_bg`、`hover_bg`、`pressed_bg`、`border_default`、
`tab_selected_bg`、`text_primary`、`text_secondary`、`text_muted`、
`CORNER_CONTROL`、`FOCUS_RING_WIDTH`。

组件专有常量（住 src/widgets/tab_view.rs 旁，二十三枚 pub）：
`TAB_ITEM_MIN_HEIGHT`、`TAB_ITEM_CORNER_RADIUS`、`TAB_ITEM_MIN_WIDTH`、
`TAB_ITEM_MAX_WIDTH`、`TAB_WING_SIZE`、`TAB_BOTTOM_LINE_INSET`、
`TAB_SELECTED_OVERLAP`、`TAB_ICON_SIZE`、`TAB_ICON_MARGIN_RIGHT`、
`TAB_SEPARATOR_MARGIN_VERTICAL`、`TAB_ITEM_PADDING_LEFT`、
`TAB_ITEM_PADDING_VERTICAL`、`TAB_ITEM_PADDING_RIGHT_CLOSE`、
`TAB_ITEM_PADDING_RIGHT_PLAIN`、`TAB_ITEM_FONT_SIZE`、
`TAB_BUTTON_FONT_SIZE`、`TAB_CLOSE_WIDTH`、`TAB_CLOSE_HEIGHT`、
`TAB_CLOSE_MARGIN_LEFT`、`TAB_ADD_WIDTH`、`TAB_ADD_HEIGHT`、
`TAB_ADD_PADDING_LEFT`、`TAB_ADD_PADDING_BOTTOM`。
另有私有常量 `STRIP_PADDING_TOP`(8)——不入公开面（消费面仅在模块
内，expander 先例口径）。
icons：`ADD`(E710)、`CLOSE`(E711) 现役复用（零新增）。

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
- 官方滚动钮（超宽时现形：32×24、字号 8、步长 50px、Delay 50/
  Interval 100、两端贴边禁用）本库不做——超宽溢出裁剪收容（egui
  painter clip 语义自然达成）；
  官方 Equal 超容行为是列宽钉死出滚动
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
- 官方选中项自动滚入视区（StartBringIntoView）依赖滚动基建——本库
  无滚动，超宽时选中项可能被裁在视区外（调用方控项数收容）
- 官方条区头尾占位 Grid 各宽 4（含 1px 底线段）、选中首/末项时对应
  侧底线段缩短 2px——本库底线通长绘制 + 让位规则等效（首末项让位
  行为并入通长绘制，不做占位 Grid）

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
  选、焦点移动跳过、节点 enabled=false 透传）；全套绿门槛
- **快照**：9 张（dark rest/selected-hover/pressed/close-hover/focused/
  size-to-content + light rest/selected-hover/pressed）裸跑绿——官方瞬时四态
  无动画收敛负担
- **agent 读图**：9 张逐张（载体点名）——选中形态（实色带 + 顶两角圆角 + 翼片
  在场 + 底线让位缝）、未选中无装饰仅分隔线、hover/pressed 区分、关闭钮 hover
  淡底、焦点环环角 4、Equal vs SizeToContent 对比、深浅对比；字形判占位/位置/
  着色不判形状
- **人验收**：demo 实机切页、关闭钮删页（选中补选钳制实感）、Add 加页、两宽度
  档对比、深浅切换；**首例路径形状（翼片凸 quarter-disc 近似）观感拍板**
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
