# settings_card

## 用途

设置卡（Windows 11 设置应用形态；Windows Community Toolkit SettingsCard
官方规范直译）：左图标 + Header/Description 双行文本列 + 右侧动作区闭包
槽 + 可点击态右缘箭头。用于设置页/属性页的逐条设置项（展示或点击进
详情页）；动作区放任意控件（下拉/按钮/滑杆等现役控件——调用方闭包自组）。
双形态一函数：`clickable=false` 静态展示（无悬停反馈），`clickable=true`
可点击（悬停/按下/焦点档 + Enter/Space 提交）。

常见内件组合（开关/滑杆+值标签/按钮/主色按钮/超链接/下拉）有预装档
组装函数——见 [preset-setting-cards.md](preset-setting-cards.md)（卡面
全继承本卡现役面）。

## 规格

- 本体：最小 **148×68**（`SETTINGS_CARD_MIN_WIDTH/MIN_HEIGHT`）、宽度
  恒整行撑满（官方 stretch 直译）、圆角 `CORNER_CONTROL`(4)、边框 1px、
  内距 16 四向（`SETTINGS_CARD_PADDING`）；恒高 68（本库行高 16 双行
  文本居中位偏上 ≈2px 属预期——行高差异坑注）
- 四列流：图标区（字形 20px `SETTINGS_CARD_HEADER_ICON_MAX_SIZE`，
  margin 2,0,20,0）→ 文本列（Header 14px `FONT_SIZE_BODY`
  `text_primary` + Description 12px `FONT_SIZE_SMALL` `text_secondary`
  纵排，右沟 24 `SETTINGS_CARD_TEXT_RIGHT_GAP`）→ 动作区（右对齐垂直
  居中闭包槽，min 宽 120 归闭包内控件自守）→ 右缘箭头（字形 13px
  `SETTINGS_CARD_ACTION_ICON_MAX_SIZE`，margin left 14，仅可点击态）；
  卡片组间距官方样例 4px（StackPanel Spacing 直译）——使用方布局参数
  不进控件常量，demo 按 4 排列
- 双形态色面：静态与可点击 Rest 同底 `panel_bg` + `border_default`；
  可点击 hover `hover_bg`（`ANIM_FADE_SECS` 淡入）+ pressed `pressed_bg`
  + Header/Description/HeaderIcon 前景全退 `text_secondary`
  （ActionIcon 不退）；静态态无悬停反馈（官方 DisableButtonInteraction
  直译）；disabled 形态不做
- 文本列换行宽预算：横排 = `available_width − padding×2 − 图标区 − 右沟
  24 − Content 预算 120 − ActionIcon 区(可点击 27)`（Content 预算 =
  `SETTINGS_CARD_CONTENT_MIN_WIDTH` 语义复用）；文本列 wrap 宽按预算
  钉死下限保底，Content 实宽超预算向左侵入右沟、仍超则视觉重叠归
  调用方自管（官方星形列自适应无对应机制——坑注）
- 换向：`available_width < SETTINGS_CARD_WRAP_THRESHOLD`(476) 动作区
  落行 2（行距 `SETTINGS_CARD_WRAP_SPACING`=8；对齐文本列左缘——存档
  Grid 行 2 直译）；`< SETTINGS_CARD_WRAP_NO_ICON_THRESHOLD`(286) 再
  折叠左图标；换向态文本列右沟 24 回收为 0、ActionIcon 跨两行贴右缘
  垂直居中（RowSpan=2 直译）；纵向自然高（总高 = `max(68, padding×2 +
  行 1 实高 + 8 + 行 2 实高)`——官方 MinHeight 挂模板根直译，行 1 取
  内容实高、文本在其带内垂直居中，`Shape::Noop` 占位回填）
- 键盘：可点击态 Tab 可聚焦 + Enter/Space 提交白得（聚焦合成点击家族
  机制）+ `paint_focus_ring`；静态态不进 Tab 链、无焦点环
- a11y：可点击态本体 `Role::Button` + label=Header 文本、无 header 段
  级节点（撞名规避）、description 段节点保留（`Role::Label` + hover 级
  ——官方 Description 不标 Raw 仍可达）；静态态本体 `Role::Group` 无名
  （构造 = `WidgetInfo::labeled(Role::Group, ui.is_enabled(), "")`——
  egui 空 label 显式过滤，产物与 `WidgetInfo::new` 一致且保留 enabled
  槽）+ header/description 各一个 hover 级段节点（`Role::Label`——非
  Group 防本体多匹配；accesskit 0.25.2 在档，egui combo_box 先例）；
  图标手绘无节点（官方装饰图标 AccessibilityView=Raw 直译）；Content
  闭包内控件自带 a11y
- 动作区点击不触发卡片 `clicked()`（egui 命中层级隔离；闭包 Response
  不上浮，调用方闭包内自行消费）

## 使用的 token 与常量

token：`panel_bg`、`hover_bg`、`pressed_bg`、`border_default`、
`text_primary`、`text_secondary`、`CORNER_CONTROL`、`FONT_SIZE_BODY`、
`FONT_SIZE_SMALL`、`FOCUS_RING_WIDTH`、`ANIM_FADE_SECS`。

组件专有常量（住 src/widgets/setting_card.rs 旁，十二个）：
`SETTINGS_CARD_MIN_WIDTH`、`SETTINGS_CARD_MIN_HEIGHT`、
`SETTINGS_CARD_PADDING`、`SETTINGS_CARD_HEADER_ICON_MAX_SIZE`、
`SETTINGS_CARD_HEADER_ICON_MARGIN`、`SETTINGS_CARD_ACTION_ICON_MAX_SIZE`、
`SETTINGS_CARD_ACTION_ICON_MARGIN`、`SETTINGS_CARD_CONTENT_MIN_WIDTH`、
`SETTINGS_CARD_TEXT_RIGHT_GAP`、`SETTINGS_CARD_WRAP_SPACING`、
`SETTINGS_CARD_WRAP_THRESHOLD`、`SETTINGS_CARD_WRAP_NO_ICON_THRESHOLD`。
icons：`CHEVRON_RIGHT_MED`(E974) 真新增；demo HeaderIcon 用现役枚。

## 坑注

- 官方属性实名与常见转述不同：主文本槽叫 **Header**（不叫 Title）、
  左图标 **HeaderIcon**、动作区 **Content**——本库签名照官方实名直译
- 半透明官方值收敛实色：Rest 底官方 `CardBackgroundFillColorDefault`
  5%/70% 白叠加系收敛 `panel_bg`（卡片=面板层语义位，info_bg 实算
  先例同族不重算）；hover/pressed 官方 ControlFill Secondary/Tertiary
  半透明系收敛 `hover_bg`/`pressed_bg`（combo 坑注同款）；elevation
  3px 渐变 hover 边框收敛 `border_default` 实色（combo 同款）
- 可点击态本体 label=Header 文本与「给 Header 再设段级节点」互斥
  （kittest label 双匹配 panic，InfoBar 坑注同族）——本控件分流：可
  点击态无 **header** 段节点（description 段节点保留不撞名）、静态态
  本体无名靠段节点做查询通道
- 恒高 68 与本库行高：官方单行高恒等式 = padding 32 + Body 行高 20 +
  Caption 行高 16 = 68 恰满；本库内置字体行高 16 → 双行 32 + padding
  32 = 64，min 高 68 兜底后文本居中位偏上 ≈2px 属预期形态，勿按
  bug 修（combo 文本偏上坑注同族）
- **min 高兜底只画不占布局**：内容流高不足 68 时（如无 Content 单行
  卡流高 64）外层光标只推进流高，后继控件会与卡底重叠差值——流尾须
  补足 `max(0, 68 − 流高)` 占位（实现期实测修复；换向态总高 max 公式
  同理，`Shape::Noop` 占位回填先覆盖底色绘制序）
- 官方换向是 ControlSizeTrigger 按卡片实宽 476/286 双阈值触发；egui
  无自动换向容器——卡片恒整行撑满故宽度恒确定，直接 `available_width`
  对阈值判定（比 InfoBar 预算制简单且贴官方语义）
- 动作区 min 宽 120 官方是「重刷内容控件（Slider/ComboBox/TextBox）的
  MinWidth」= 内容控件属性非卡片属性——本库归闭包内控件自守，卡片级
  不强制
- `Option<impl Trait>` 实参 `None` 需 turbofish 类型标注
  （`None::<&str>` / `None::<fn(&mut Ui)>`）——推断限制（E0283），
  doc 注释已注明
- Content 闭包样式作用域隔离（`ui.scope_builder` 内执行——样式落外层
  ui 即泄漏，InfoBar 同款坑注）
- 官方默认箭头是 **E974 ChevronRightMed**（`SettingsCard.cs:71` 直引）
  ——现实误引源是 E76C（ChevronRight 小箭头）/E970（ChevronRightSmall）
  同族码位，勿按记忆 E76C 误引
- 官方 hover 边框是 ControlElevationBorderBrush 3px 纵向渐变（顶部亮
  档）——实色收敛 `border_default`（combo 弹层 elevation 同款收敛），
  渐变细节不保留
- 静态态悬停零反馈是官方语义（DisableButtonInteraction 移除 pointer
  处理器）——勿「补」hover 档
- disabled 形态官方有档（ControlFillColorDisabled 系），本库未做
  （家族口径）；ContentAlignment Left/Vertical 两变体官方有、本库未做
  （少数场景，坑注留档）；ActionIconToolTip / IsActionIconVisible=false
  同未做
- 官方 SetAccessibleContentName：Content 槽控件自动获得 Header 名（屏
  幕阅读器读「控件 + 所属设置名」）——egui 无挂点，闭包内控件命名
  归调用方自管
- 指针在 Content 控件上时本体 hover/pressed 档不亮（egui 单命中语义
  ——hovered/pressed 归最上层 click 命中控件即 Content 内控件）；
  官方内嵌控件悬停的卡片观感未存档核实，以 egui 命中语义为准
- 换向阈值边界含属未核实（ControlSizeTrigger 源码不在官方存档）——
  设计按模板注释 "less than" 取严格小于，宽度恰等于 476/286 时与官方
  存在 1px 级分歧，接受
- 官方 Header 可空（空则 Collapsed、AutomationPeer GetNameCore fall
  through 无名）；本库收敛必填——实用上 Header 是主语义，纯展示卡
  可传空串
- Content 实宽超文本列 wrap 宽预算（120）时右对齐锚定向左侵入右沟 24、
  仍超则与文本列视觉重叠——官方 Grid 星形列两遍测量自适应本库无对应
  机制，极端超预算归调用方自管（文案与控件宽度自守）；预算式下限
  clamp 0（极窄窗理论边界，文本列排版未定义性归调用方自管）；换向态
  行 2 内容实宽超 region 时 egui 不裁剪、向右溢出可压 ActionIcon 区
  （同族口径——调用方内容宽自守）

## 验收标准

- **断言**：规格值（本体高 68 恒等宽窗两形态；十二常量值前置逐字）；icons
  `CHEVRON_RIGHT_MED=E974` 红先真新增；可点击行为（clickable 本体 `clicked()`
  翻状态袋、静态态恒不触发）；键盘提交（Role+label 直连 focus → Enter 翻转；
  静态态无 Button 角色节点）；a11y 分流（可点击态本体 Button+Header label +
  description 段节点；静态态本体 Group 单匹配无名 + header/description 段
  节点 Label 在档）；双行文本（description 在档时两段 rect.top 不等；None 时
  仅 header 段）；换向（窄窗 420 Content 控件落行 2 / 宽窗 520 同行重叠——
  段节点 + 闭包内控件 rect 对比）；折图标（ultra-narrow 260 段节点左移——
  图标无节点，段 left 是唯一通道）；动作区命中隔离（Content 点击翻闭包 flag
  且卡片本体 flag 不翻）；全套绿门槛
- **快照**：11 张（dark card-rest/clickable-rest/-hover/-pressed/-focused/
  no-desc/no-content-clickable/narrow-wrap/ultra-narrow + light 两张 rest）
  裸跑绿
- **agent 读图**：11 张逐张（载体点名）——设置页观感（圆角/边框/双行/右对齐
  动作区）、hover 与 pressed 区分 + pressed 前景退档、焦点环醒目、换向两档
  布局、单行文本列形态、右缘箭头占位形（载体单点 card-no-content-clickable
  ——no-desc 是静态构造没有箭头，勿错配载体）、深浅对比（light 仅 2 张口径
  收窄）；PUA 字形判占位/位置/着色不判字形形状
- **人验收**：demo 实机四构造演示、悬停/按下反馈、点击进详情示例、窄窗换向、
  深浅切换
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
