# flyout / menu_flyout / flyout_with_placement / menu_flyout_with_placement（含 MenuItem builder / menu_item / menu_item_accelerator / menu_separator / edit_menu_flyout）

## 用途

flyout：任意内容弹层（轻量非模态，light dismiss——点外部/Escape 关）；
menu_flyout：菜单弹层（点任意处关，项点执行即关）。这两个函数的方位固定
（锚件下方左缘对齐）；`flyout_with_placement` / `menu_flyout_with_placement`
是带方位参数的变体——弹层出现在锚件的哪一侧由 `FlyoutPlacement`（官方
`FlyoutPlacementMode` 十二档）指定，落位按官方 `FlyoutBase` 规则（四序
回退 + 沿缘滑动 + 间距 `FLYOUT_MARGIN`，见「方位」节）。ComboBox 等下游组件
踩 flyout 容器。ContentDialog 已独立封装（egui modal 层直建、不走本容器，
见 content-dialog.md）。CommandBar 双形态消费本页基建：`command_bar`
溢出菜单 = menu_flyout 直出、`command_bar_view` 自构造 Popup 复用
popup_frame——规格见 [command-bar.md](command-bar.md)。menu_item 家族
支持图标位 / 勾选标记 / 快捷键 /
子菜单四能力（[`MenuItem`] builder 全参数化组合）。**编辑动作预设
`edit_menu_flyout`**（menu_item 家族动作预设封装，非新控件）规格独立
成页见 [edit-menu.md](edit-menu.md)。

## 规格

### 容器（两容器同构）

- 底 `layer_bg`、边框 1px `border_default`、圆角 `CORNER_WINDOW`(8)、无阴影
- flyout 内容 padding 15/16/17/16（上右下左，官方栅格）、内容最小宽 96
  （官方 96 为 presenter 总宽含 padding，封装施加在内容层，实际总宽 ≥130）
- menu presenter padding 上 2 下 2、内容**固定宽 = 基宽 96 + 占位增量 + Δ**
  （`set_width` = min = max；布局非 justified）、项距 4px（item margin 上下
  2+2 承担，内容 `item_spacing.y = 0`）
- 定位：`flyout` / `menu_flyout` 锚件下方始端（BOTTOM_START），备选对齐取
  egui 缺省链（首选的三个镜像 + `MENU_ALIGNS` 十二档，整个弹层矩形落进
  窗口才算装得下），gap 0；带方位的两个入口按「方位」节落位，gap
  `FLYOUT_MARGIN`；子层 RIGHT_START + gap −4（父行右缘重叠 4px、顶对齐）
- 关闭：flyout=点外/Escape（层内不关）；menu=点任意处（项点执行即关），
  **链含子菜单行时关闭语义由编排接管**（见子菜单节）；层外控件点击=关层且
  该控件照常触发（egui 无层外点击吸收，坑注）；弹层覆盖区点击被弹层吞掉
  （不关层不落下层）

### 方位（带方位的两个入口怎么落位）

`flyout_with_placement` / `menu_flyout_with_placement` 的方位参数
`FlyoutPlacement` 取官方 `FlyoutPlacementMode` 的十二个几何方位（不收
`Full`、`Auto`——前者是弹层占满可用区并居中，后者在官方源码里只表示
「单次打开不覆盖」）：

| 档位 | 出现在 | 对齐方式 | egui 对齐常量（首选） |
|---|---|---|---|
| `Top` | 上 | 居中 | `TOP` |
| `Bottom` | 下 | 居中 | `BOTTOM` |
| `Left` | 左 | 居中 | `LEFT` |
| `Right` | 右 | 居中 | `RIGHT` |
| `TopEdgeAlignedLeft` | 上 | 左缘对齐 | `TOP_START` |
| `TopEdgeAlignedRight` | 上 | 右缘对齐 | `TOP_END` |
| `BottomEdgeAlignedLeft` | 下 | 左缘对齐 | `BOTTOM_START` |
| `BottomEdgeAlignedRight` | 下 | 右缘对齐 | `BOTTOM_END` |
| `LeftEdgeAlignedTop` | 左 | 顶缘对齐 | `LEFT_START` |
| `LeftEdgeAlignedBottom` | 左 | 底缘对齐 | `LEFT_END` |
| `RightEdgeAlignedTop` | 右 | 顶缘对齐 | `RIGHT_START` |
| `RightEdgeAlignedBottom` | 右 | 底缘对齐 | `RIGHT_END` |

- **选侧在本库、落位交回 egui**：每帧开层前，本库按官方判据算出弹层落在
  哪一侧，只把该侧的对齐常量交给 egui（备选列表传空）；沿缘滑动与贴窗口
  边由 egui 的四边推回承担
- **装得下的判据**（两轴，不含间距）：弹层出现的那一侧，锚件边到窗口边
  的空档不小于弹层厚度；另一个轴上窗口比弹层长。判据里的锚件命中矩形与
  窗口内容区取 egui 落位用的同一个量；尺寸取上一帧回写的弹层尺寸（见
  「时序」）
- **四序回退**：首选 → 对侧 → 剩下两侧（上 / 下之后是左、右；左 / 右之后
  是上、下）；对齐方式随回退带过去，回退到左、右两侧时左缘对齐按顶缘
  对齐算、右缘对齐按底缘对齐算。四侧都装不下时取首选侧
- **沿缘滑动**：首选一侧装得下、另一个轴放不下时不换侧——锚件贴窗口边
  时弹层沿锚件的边平移到整个进窗口（现役档在同样场景下改成另一个角档）
- **间距**（`FLYOUT_MARGIN`，官方 `FlyoutBase::FlyoutMargin`），只加在
  弹层出现的那一侧；选侧判据里不含间距
- **时序**：开层第一帧是不可见的测量帧，这一帧还没有尺寸、按首选侧算；
  egui 定弹层位置发生在内容排版之前、用的是上一帧的弹层尺寸。flyout
  变体的内容尺寸一次量定，首个可见帧起落位就是终位；内容尺寸在测量帧
  之后才变时，下一帧到终位，开层期间内容尺寸变化时同样晚一帧跟上。菜单
  变体的容器宽要等上一帧的扫描结果才定得下来，测量帧只能按基宽量——带
  方位的菜单入口因此在测量帧之后**再量一帧**（同样不可见）：选侧与定位
  用的都是量出来的终宽，首个可见帧起落位就是终位。代价是首次开层多一帧
  不可见、内容闭包多跑一次，不加宽的菜单同样多等这一帧，淡入的头一段
  落在不可见帧里；关层期间菜单内容没变的再次开层不多量，首个可见帧即
  终位；关层期间内容变了（勾选或图标占位、快捷键项增减）的再次开层，
  第一个可见帧按上次的宽度定位置，下一帧才到终位。再量帧自己也不可见，
  所以只量一次——触发靠一次性标记，标记读到即消；连着再量会让弹层一直
  不可见
- **与官方的差异**：收敛之后弹层整个矩形在窗口内（egui 把位置取整到
  像素，弹层宽高不是整像素时贴窗口边一侧可能差不到半像素；官方贴窗口
  右缘 / 下缘时可能伸出一段间距）；四侧都放不下不缩小弹层（官方
  `ResizeToFit`）；菜单不能越出应用窗口（官方 `MenuFlyout` 以显示器为
  界）；开层期间改窗口大小不关层（官方关闭）；不做方位滑入动画（官方按
  生效方位从锚件背后滑入，时长未开源）。子菜单层不随根层方位变（恒在
  父行右侧展开）

### 菜单项（MenuItem builder 四能力）

- **行几何**：padding **11,4,11,5**（官方窄档——鼠标/笔/键盘调用档直译，
  Win11 实机右键菜单形态；默认档 11,8,11,9 是触摸档，留档不设值）+
  margin 4,2,4,2、圆角 `CORNER_CONTROL`、自然高 ≈26（padding 纵和 9 + 文本
  行 ≈16.7；含 item margin 的视觉占位 ≈30）；文本 `text_primary`；hover 底
  `hover_bg`、pressed 底 `pressed_bg`；focused 焦点环（`has_focus()` →
  `paint_focus_ring` Outside）；disabled 文字 `text_muted`；**沟宽 inset**：
  item 块浮于容器内、命中区不含沟与项间空档（点沟/空档=点容器=关层）；
  `Sense::click()`；Response rect = item 本体
- **图标位 `.icon(char)`**：文本左 16×16 槽（官方 IconRoot Viewbox 等价——
  MDL2 码位 16px 字号满槽）、色随文字列；ImageIcon/BitmapIcon 无载体
  （字体链只承载 char 码位，坑注）
- **勾选标记 `.checked(&mut bool)`**：最左恒占位 28px 槽（12px E73E 对勾 +
  右 16px 隙）；勾选只切 **Opacity 0→1**（未勾选画全透明、几何与行高不动——
  官方 Opacity 门控直译）；字形色 `text_secondary`（disabled 弱化
  `text_muted`）；点击**翻转后照常关层**（官方 ToggleMenuFlyoutItem 语义——
  不保开）；a11y 带 Toggle 语义（accesskit selected 态）
- **快捷键 `.accelerator(text)`**：右列（列距 24、**Caption 12px 字阶**——
  官方 KeyboardAcceleratorTextBlock Caption 阶直译（res §392），egui 0.38 无
  Caption 档由 Small 档 12px 同值承载、右对齐、`text_secondary`、
  margin 24,4,0,0）；accelerator 菜单容器按 **Δ 轴加宽**（见宽度模型），
  加速键列恒完整且文本列不再裁剪；无 accelerator 长文本走现役裁剪申报不变；
  子菜单行不显示 accelerator 列（官方 SubItem 模板无该 part——与 `.submenu`
  同用时 accelerator 忽略）
- **子菜单 `.submenu(闭包)`**：行右缘 E974 chevron 12px、色 `text_secondary`
  （pressed 时 `text_muted`——官方 SubItemChevron Pressed 档唯一变档）；子层
  编排内置（见下节）；不暴露编程开合 API（官方 SubItem 无公开 IsOpen，
  纯交互驱动）
- 旧函数 `menu_item` / `menu_item_accelerator` 是 builder 的单能力便捷入口，
  签名零变化（内部走新路径）；`menu_separator` 色源已换轨：1px `divider`
  （官方 MenuFlyoutSeparator 与 DividerStrokeColorDefault 同源——SE-1 换轨
  治本对齐）、a11y 挂 `Role::Splitter`（SE-4——与 separator.md 同视觉元素
  同语义无分叉）、**全宽通边**、纵向前后各 `add_space(1.0)`——项↔分隔线
  间隙 3px

### 占位对齐（两帧自锁——全菜单统一）

- 官方四档占位（CheckPlaceholderStates 直译）：无占位 0 / 勾选槽 28 /
  图标槽 28 / 双槽 56——**文本左缘按菜单内最宽占位统一右移**，全菜单文本
  对齐（普通项与带勾选/图标项文本同 x）
- egui 单 pass 无预扫描 → **两帧自锁**：首帧（sizing pass 不可见）扫描
  contents 收集三布尔（含图标/含勾选/含子菜单行）+ accelerator 行自然宽，
  次帧起统一应用；动态增删项即时跟随（每帧重扫、次帧生效）
- 脱离 menu_flyout 单独调用 item 时按本项自身档（无跨项对齐需求）

### 容器宽度模型（Q11）

- 内容固定宽 = **基宽 96 + 占位增量（0/28/28/56）+ Δ**；总宽 = 内容 + stroke
  2（98/126/126/154；accelerator 菜单另加 Δ）
- **Δ = max(0, 54 + max_i(text_i + accel_i) − 96)**：i 遍历菜单内 accelerator
  项（text_i/accel_i = 文本/加速键 galley 自然宽）；54 = 沟 8 + padding 22 +
  列距 24；与占位增量无交叉项。含 accelerator 菜单加速键列恒完整且文本列
  不再裁剪；无 accelerator 菜单 Δ=0 公式自门控、基宽档零变化
- **edit_menu_flyout 按本公式消费**（menu_popup_shell 共壳——同一份
  `set_width` 公式行与两帧扫描，无独立宽度常量）：预设六项全带
  accelerator 串 → 非空集恒 accelerator 档；占位档两可：含任一图标行
  （28）/ SelectAll 独行（0）——区间断言与三档形态见 edit-menu.md
- 宽度过渡落在不可见首帧（两帧自锁——`set_width` 钉死 = min = max 的防首帧
  翻屏手法保留、钉值随档变）；容器宽固定与方位无关——`menu_flyout` 的
  下方左缘对齐档下宽度向右延展、左缘不动，带方位的入口锚定边随档位走
- 子层同款公式（子层自己的两帧扫描；子层行无 accelerator 列 → Δ 恒 0）
- 本组件是宽度模型真源（Δ 动态测量自内容）；其他容器按公式消费（宽度模型
  以本组件为真源，消费方按公式计算）

### 子菜单编排（路径乙：自管 open_item 状态机 + 显式 Popup 子层）

- **hover 开**：指针进入父行 400ms（`MENU_SHOW_DELAY_SECS`，进入边沿启动——
  Escape/超时关后驻留原地不重开）后开，同层互斥（open_item 单槽置新即关旧）
- **hover 关**：指针移出「父行 ∪ 子层」命中区延迟 400ms 关、期间回链上取消；
  键盘开的子层挂起 hover 关（egui ignore_hover 同语义，指针移动/点击解除）
- **点击行**：未开即开（跳 400ms，显式意图优先）/ 已开保持开（无点击关闭
  语义）；置豁免位（该点击归行处理、根层不关链）
- **键盘**：焦点在父行 Right 开；焦点在子层 Left 关回父行；Escape 逐层消费
  （子层关、根层保持——仲裁协议见坑注）；Up/Down 焦点所在层内循环（wrap、
  跳分隔线——egui Menu kind 白得）
- **开层焦点**：开即焦点入子层首项（hover/点击/键盘三通道同轨——Q16；首个
  可聚焦 item 兜底：disabled 项与分隔线天然不上报）；关侧焦点回父行；开层
  瞬间子层首项焦点环可见（官方焦点在 presenter 无项高亮——申报差异）；整链
  关闭焦点随层消散（官方档案无记录、本库裁消散——申报）
- **整链关闭 = 根层收尾几何路由 + 一比特豁免标记**：点击（press 起于链已开）
  且未命中任何子菜单行 rect → 全关链——覆盖根层项/子层项/根层空档/子层
  空档/链外点击全部情形；项动作由控件自身 `clicked()` 同帧承担（官方 Invoke
  「先 CloseSubMenu 再 Close」的单帧等价）；**子层空档点击关整链是与官方
  no-op 的申报差异**（家族「点容器=关层」语义一致）
- **子层**：显式 Popup 构造（kind=Menu 白得 egui 层内键盘导航与 mark_shown），
  close_behavior 恒 IgnoreClicks；视觉 = 顶层菜单同款；父行交互帧
  `move_to_top` 保居顶；可嵌套（各层同规则）；展开态行底 = hover 档（官方
  SubMenuOpened 直译）；disabled 子菜单行不编排不展开
- **根层 close_behavior 分档**：链含子菜单行（帧 1 布尔）→ IgnoreClicks
  （关链由编排接管）；不含 → CloseOnClick 现役原样（既有菜单零行为变化）；
  档位切换次帧生效

## 使用的 token 与常量

token：`layer_bg`、`border_default`、`divider`、`text_primary`、
`text_secondary`、`text_muted`、`hover_bg`、`pressed_bg`、`CORNER_WINDOW`、
`CORNER_CONTROL`。

组件专有常量（住 src/widgets/popup.rs 旁，十七个）：`FLYOUT_PADDING`、
`FLYOUT_MIN_WIDTH`、`FLYOUT_MARGIN`（4，带方位的两个入口与锚件的间距——
官方 `FlyoutBase::FlyoutMargin`）、`MENU_PRESENTER_PADDING`、`MENU_ITEM_PADDING`、
`MENU_ITEM_MARGIN`、`MENU_ACCELERATOR_MARGIN`、`MENU_SEPARATOR_HEIGHT`、
`POPUP_GAP`（=0）、`MENU_CHECK_PLACEHOLDER`（28）、`MENU_ICON_PLACEHOLDER`
（28，=勾选槽同宽别名）、`MENU_ICON_SLOT`（16，槽=字号双语义）、
`MENU_GLYPH_SIZE`（12，对勾/chevron 字形）、`MENU_SUBMENU_OVERLAP`（4）、
`MENU_SHOW_DELAY_SECS`（0.4）、`MENU_CHEVRON_GAP`（24）、
`MENU_WIDTH_FORMULA_FIXED`（54，Δ 公式固定开销；Δ 本体动态测量无常量）。
全部控件专有，不进 tokens.md 共享面（§5.2 分层）。

## 坑注

- **弹层家族圆角官方自分档**：Flyout/Menu 用 OverlayCornerRadius(8)，官方
  ToolTip 特例用 ControlCornerRadius(4)——官方自身分档，两处各跟官方勿
  「统一」；本容器 8（`CORNER_WINDOW`）、tooltip 4（`CORNER_CONTROL`），
  坑注互见 tooltip.md
- `layer_bg` 为官方半透明 `LayerFillColorDefault` 叠窗底的线性实算（egui 无
  acrylic）：dark #4C3A3A3A 叠 #17181A → `#212223`、light #80FFFFFF 叠
  #F6F7F8 → `#FAFBFC`（舍入口径）——官方材质化引入前以此为准；Win11 深色
  acrylic 实机观感偏亮（≈#2C2C2C 系），实色承担不复制该亮度，取官方半透明
  值的数学等价保 token 组合方向正确（hover/pressed 白叠加提亮语义）；
  与 panel_bg 的层级辨析弱于与窗底（dark 差 (4,3,1)/通道、light 差 (5,4,3)）
  ——官方该辨析由 acrylic 材质+阴影承担，本库靠 1px 边框，浮于 panel 的弹层
  场景读图/人验收留意；正典值见 tokens.md
- egui 无「层外点击吸收」（WinUI tap absorption 语义在 egui hit-test 单目标
  模型下不可达，interaction.rs 无层外压制路径）：flyout 开时点击层外控件=
  关层**且该控件照常触发**；只有被弹层覆盖的区域才吞击（不关层不触发）。
  改语义需自建遮挡层，成本风险不值，egui ComboBox/Menu 生态同此行为
- 边框官方为 SurfaceStrokeColorFlyout 半透明（dark 20%/light 6% black）、
  分隔线官方为 DividerStrokeColorDefault 半透明（dark #15FFFFFF / light
  #0F000000）——两者同性质，本库分别以 `border_default` / `divider`
  实色承担，弹层轮廓与分隔线比官方略重
- **menu_separator 换轨 `divider` + Splitter 同轨（迭代㉔ SE-1/SE-4）**：
  色源 border_strong → `divider`（官方 MenuFlyoutSeparator 与
  DividerStrokeColorDefault 同源——治本对齐；几何不动、像素仅随色漂）；
  a11y 同批挂 `Role::Splitter`（与新 separator 同视觉元素同语义无分叉）。
  kittest 消费方注意：egui 0.38 `is_input` 把 Splitter 判 input——默认
  check_accessibility 对无名 Splitter 必 panic（slider 先例同型），测试
  harness 需 `with_accessibility_check(false)` 豁免（tests/popup.rs 同款）
- 弹层阴影已清零（`popup_shadow = NONE`，install_styles）——本库层级=
  色块差+描边，勿给弹层加回阴影
- gap=0 是现役档的取值、不是官方值：官方弹层与锚件的间距是
  `FlyoutBase::FlyoutMargin`——本库取同值 `FLYOUT_MARGIN`（数值见常量
  名单），加在弹层出现的那一侧；现役 `flyout` / `menu_flyout` 保持 0
  紧贴（egui menu 先例），带方位的两个入口取官方值。两类入口的其余差别
  （回退顺序、沿缘滑动）见「方位」节
- `FLYOUT_MIN_WIDTH`（96）两容器共用同一官方数值（FlyoutThemeMinWidth）、
  方向随容器：flyout 作内容下限（`set_min_width`）、menu 作固定宽基值
  （`set_width` = min = max）——常量名作双向值源，勿按名字误会方向
- 弹层至少两帧可见（首帧 sizing pass 不可见，egui 框架事实）；关闭当帧弹层
  仍渲染（show 先渲染后判关，a11y 树仍含层内容）——测试统一「开 → run()
  收敛 → 断言/快照」时序，关闭类断言统一双帧推进 `run(); run()`。占位档/
  容器宽/根层 close_behavior 档的两帧自锁正是借用该框架事实：宽度与档位
  过渡落在不可见帧，用户无感
- 弹层内容含 TextEdit 时按 Escape 关层（TextEdit 不消费 Escape）——与 WinUI
  light dismiss 行为一致
- **窄档翻案（迭代⑳）**：官方 MenuFlyoutItemThemePadding 默认档 11,8,11,9 是
  **触摸输入档**，鼠标/笔/键盘调用切 Narrow 11,4,11,5（ItemBase
  GetShouldBeNarrow）——Win11 实机右键菜单形态即窄档；本库桌面定位切窄档
  （行高 ≈33→≈26），触摸档数值留档：11,8,11,9（不设常量，无消费位）
- **菜单行布局必须显式 `left_to_right(Align::TOP)`**：`ui.horizontal()`
  （=Center 对齐）会 fill 弹层剩余可用高并把 widget rect 垂直居中——窄档行
  高 25 < 可用高 32 时相邻项间距被撑到 7px（现役 33 高恰好盖过可用高从未
  暴露，窄档切换时实测踩坑；egui next_frame_ignore_wrap 的 Center fill 语义）
- **accelerator 文本色 enabled 档恒 `text_secondary`**：官方
  MenuFlyoutItemKeyboardAcceleratorTextForeground* 含 Pressed→Tertiary 变体，
  本库 pressed 档不随动；disabled 档随主文本 `text_muted`（官方 Disabled
  色直译）；官方 Item/Toggle 两模板 accelerator margin 有 4px 顶部分叉
  （24,4,0,0 vs 24,0,0,0），本库收敛单值 24,4,0,0（现役先例优先）
- **accelerator 列宽两遍扫描的 egui 等价物**：官方 presenter 两遍扫描统一下发
  KeyboardAcceleratorTextMinWidth；本库等价物 = 两帧自锁扫描的 Δ 轴（item
  系 sizing pass 上报本行自然宽、扫描取 max、次帧容器宽生效）——钉死文本列
  裁剪手法保留（文本列预算 = 预算 − 24 − 加速键宽，零宽守卫整列不画），但
  Δ 加宽后 accelerator 菜单行内预算恒 ≥ 需求、文本列不再裁剪；无 accelerator
  长文本仍走裁剪申报不变
- accelerator 文本列裁剪需显式零宽守卫：egui Painter 的 clip rect 零宽时仍判
  相交，直接画会渗出字形边缘细缝——文本列宽算出 0 时须整列不画
  （`with_clip_rect` 语义不可依赖，实现期实测）
- **分隔线全宽通边**：官方 `Margin::symmetric(-4,1)` 负横向 padding 是 XAML
  「抵消 item margin」手段，egui 等价实现为直接 allocate 容器全宽——
  −4 在本布局下无操作，常量不设；纵向前后各 1px = 官方
  MenuFlyoutSeparatorThemePadding 纵向半边的直译（项↔分隔线 3px = item
  margin 2 + sep padding 1）
- **egui Menu kind 层内方向键导航/Escape 为 egui 内建**，本封装不重复实现；
  但 **Escape 无层间门控**（`Popup::show` 收尾的 Escape 判定读全局输入）——
  两层弹层同帧都判 should_close，子菜单链不仲裁则一次 Escape 关整链（违官方
  KeyP「子层 Escape 关当前子层」）。仲裁 = 子层编排收到 Escape → 清本层
  open_item（关子层）+ 置已处理位（共享 temp、键=链根弹层 Id、帧级清零）；
  根层收尾见位 → Bool 轨代理恢复（`*open = true`——egui show 收尾已按全局
  Escape 写回 false，恢复在同帧收尾完成）。子层轨道无需代理（`from_response`
  默认 OpenKind::Open、写回分支对 Open 为空操作——子层生命周期纯编排驱动，
  逐层仲裁对任意嵌套深度天然成立）
- **menu_flyout 显式构造，不走 `Popup::menu`**——其 `.style(menu_style)` 注入
  会污染内容 Style，与 Fluent 显式 palette 取色打架；子层同款显式构造。
  open_item 状态机借用 egui `MenuState` 公开 temp 槽位（`open_item` 公开字段；
  子层 kind=Menu 自动 `mark_shown` 维护隔帧自清判定的新鲜度）；焦点链字段
  （focus_first/arrow_focus）私有不借用——焦点转移自写（编排置 pending 标志、
  子层首个主 pass 帧落点）
- **sizing pass 的 `ui.is_enabled()` 恒 false**（egui 全局禁用交互）——首项
  上报与焦点落点不能在该帧做 enabled 判定（首项上报缺失、焦点丢失，实测
  踩坑）；焦点待执行标志由编排置位、子层首个主 pass 帧落点
- **方向键与 egui 默认焦点导航**：方向键挂起在 memory（`focus_direction`）、
  end_pass 全局消费——子菜单编排的 Right 开/Left 关须显式
  `move_focus(None)` 取消（egui SubMenu 同款手法）；Left 帧子层 handle_keyboard
  不跑（子层已关）、根层对层外焦点早退，挂起方向无人取消会覆盖焦点回移
  （实测踩坑）
- **kittest 惯例（测试面）**：`drop_at` 释放自带 `remove_cursor`（PointerGone，
  模拟鼠标离场）——点击行释放后需补 `hover_at` 还原真实鼠标驻留，否则 hover
  关定时误启动；400ms 时序用 `with_step_dt` 钉 time（`run()` 是跑到收敛、
  时序断言用 `run_steps` 精确步进）；像素断言持 RENDER_LOCK
- **子菜单 chevron pressed 变档**：E974 12px、Normal/hover `text_secondary`、
  pressed `text_muted`（官方 SubItemChevron Pressed 档唯一变档——本库前景
  官方 Tertiary『更弱』档语义收敛，number_box spin 钮 pressed 同型先例）
- **a11y 申报**：菜单项 role=MenuItem；勾选项带 Toggle 语义（accesskit
  selected 态）；子菜单项 ExpandCollapse 语义 egui 无直接通道（坑注留档）；
  子层不进 Tab 序（弹层 sense 纪律）
- **ImageIcon/BitmapIcon 无载体**：本库字体链只承载 char 码位，图片图标通道
  不立项（官方 IconElement 五通道中 Font/Symbol 两通道的 char 等价已覆盖）
- **RadioMenuFlyoutItem 互斥组不立项**：官方库侧实验性质控件 + 勾选最小闭环
  已覆盖（`.checked`）；互斥选择是消费方未来需求时再评估
- **子菜单位置**：官方「item 右缘 −4px 重叠 + 顶对齐」——egui gap 为纯线性
  算术（`pos + gap_vector * gap`，无钳制）负值可行；空间不足翻左/上下钳制
  跟 egui 内建（官方 GetPositionAndDirection 语义等价物）
- **方位变体：选侧在本库、落位交回 egui**（现象：把官方四序回退直接译成
  egui 的备选对齐列表时，锚件贴窗口边会换侧甚至盖住锚件——无头实测 360
  组落位里 68 组与官方不同，其中 12 组盖住锚件。根因：egui 要整个弹层
  矩形落进窗口才算这一档装得下，官方只要主轴空档够、另一个轴挪一挪
  就行；四个候选都不满足时 egui 取首选再整体推回，沿主轴推回去就盖住
  锚件。解法：选侧在本库按官方两轴判据算，只把选中的那一档对齐交给
  egui、备选列表传空，窗口钳制由 egui 的四边推回承担）
- **选侧的三个量必须与 egui 落位同源**（现象：选侧用锚件的绘制矩形、
  egui 落位用命中矩形时，命中区被撑大的控件上会选错侧。根因：egui
  `PopupAnchor::from(&Response)` 取的是 `interact_rect` 变换到全局坐标。
  解法：锚矩形取 `Popup::get_anchor_rect()`、窗口取 `ctx.content_rect()`
  ——与 egui 选位和推回读同一个量；尺寸取
  `Popup::get_expected_size()`，即上一帧回写的值）
- **备选列表必须显式传空**（现象：漏掉 `align_alternatives(&[])` 时，
  锚件贴窗口边的滑动与钳制场景全部落错——egui 回到缺省的 15 档链、改成
  另一个角档。根因：egui `Popup` 的备选缺省是 `None`，含义是「首选的三
  个镜像 + 十二个菜单常量」全参与。解法：`.align(…)` 之后紧跟
  `.align_alternatives(&[])`——egui 对唯一候选无条件采用）
- **贴窗口边时间距被吃掉**（现象：弹层贴窗口右缘或下缘、且出现在右侧或
  下侧时，弹层与锚件的可见缝是 0，比官方少伸出一段间距。根因：官方先
  定位置后加间距、只钳左上两边，弹层可以伸出窗口；egui 先加间距再四边
  推回。解法：接受——egui 弹层画不出窗口外；属申报差异）
- **四侧都放不下不缩小弹层**（现象：弹层厚度超过锚件每一侧的空档时，
  弹层取首选侧、被推回后可能盖住锚件；官方会换到空档大的一侧并缩小
  弹层。根因：egui 不会自动缩小内容。解法：申报；调用方保证内容不超
  窗口）
- **菜单不能越出应用窗口**（现象：菜单贴着应用窗口底边时翻到上方，而
  不是伸出窗口。根因：官方 `MenuFlyout` 恒按独立窗口弹层打开、以显示器
  为界；egui 的 Area 只能画在本窗口内。解法：申报——带方位的菜单入口
  与 flyout 走同一套规则）
- **测量帧不判尺寸、选侧晚一帧**（现象：开层第一帧选侧按首选侧算——两个
  带方位的入口这一帧都没有尺寸，按零尺寸判、四侧都装得下；这一帧不可
  见。开层期间内容尺寸变化时下一帧才换侧。根因：选侧读的是 egui 上一帧
  回写的弹层尺寸，测量帧没有尺寸。解法：接受；测试读数须在测量帧之后，
  读到从原点起的矩形就是读到了测量帧）
- **egui 弹层自带 0.2 秒淡入**（现象：真机上 flyout 开层有约 0.2 秒的
  淡入，测试与快照里看不到。根因：egui 的 Area 默认带淡入，时长取
  `style.animation_time`（egui 缺省 0.2 秒），`Popup` 没有关它的开关；
  egui_kittest 构建时把 `animation_time` 钉成 0。解法：接受，不当成本库
  的设计——本库不做方位滑入动画（官方时长未开源），陈述弹层动效时以
  这条框架事实为准；勿把 `animation_time` 全局改成 0，那会波及 egui 所有
  动画）
- **演示行的切档钮在弹层外**（现象随字体源分两轨：内置字体下演示行切到
  「左侧居中」后切档钮点不动——该档弹层把切档钮整个盖住，被弹层覆盖的
  区域吞点击（见上方「层外点击吸收」条）；真字形（系统字体）下弹层只盖
  住切档钮的大部分，左侧约 52 逻辑点露在外面，点那一小条会一次完成关层
  和切档。根因：该档弹层正落在切档钮的位置上，两种字体源下切档钮宽度不
  同——真字形下切档钮更宽，弹层够不到它的左端。解法：要点它，先按 Esc
  或点弹层外面关层，或者直接点露出来的左边一小条——一次完成关层和切档；
  上、下、右三档的弹层不盖切档钮，弹层开着时点切档钮属于点弹层外面——
  弹层关、档位照常切换，要看新档位再点一次锚件）
- **菜单首次开层：再量一帧**（现象：带占位项或快捷键项的菜单，容器宽在
  测量帧按基宽量、下一帧才加宽，而 egui 定位置发生在内容排版之前、手里
  只有基宽——第一个可见帧是按基宽定的位置。现役 `menu_flyout` 只有一个
  方位、不选侧：锚件在中部时第一个可见帧与终位相同，贴着窗口边时第一
  个可见帧会伸出窗口，下一帧才换角档；带方位的入口只量一次时还会按基宽
  选错侧、越出窗口。根因：egui 定位置用的尺寸是上一帧回写的，测量帧记
  下的是基宽。解法：带方位的菜单入口在首次开层的测量帧之后用
  `Popup::sizing_pass` 再量一帧——同样不可见，量完 egui 回写的就是终宽，
  选侧与定位用的都是它，首个可见帧即终位。代价是首次开层多一帧不可见、
  内容闭包多跑一次，不加宽的菜单同样多等这一帧；淡入从测量帧起算，再量
  帧占掉淡入的头一段——弹层晚一帧出现，出现时比不再量更实一些（不透明
  度是按 egui 0.38 的淡入式子从时钟算出来的、不是从像素读出来的：60
  赫兹下第一个可见帧约 0.37，不再量约 0.23），到完全不透明的时刻
  不变。触发必须只做一次：再量帧自己也不可见，写成「上一帧不可见就再
  量」会让弹层一直出不来——用一次性标记，标记读到即消。关层期间菜单
  内容没变的再次开层不多量；关层期间内容变了（勾选或图标占位、快捷键项
  增减）的再次开层，第一个可见帧按上次的宽度定位置，下一帧才到终位）

## 验收标准

- **断言**：flyout 开关（`*open=true` 层渲染可查、Escape 后关且层消失）；menu
  项点动作（点击 `clicked()` 真 + 层自动关）；层外/覆盖区点击语义（flyout 开时
  点层外按钮 → 关层**且该按钮照常触发**；点弹层覆盖区按钮位 → 不关层不触发，
  Escape 关层后同位点击触发）；`layer_bg` 断言表（tests/palette.rs 全绿）；
  Escape 关 menu 层 + 点层内非项区域关层（CloseOnClick 口径）；窄档行高
  （24..=28，本体口径）；容器宽四档（96/124/124/152）+ item 本体宽
  （88/116/116/144）+ rich accelerator 宽轴（Caption 12px 档 Δ≈11.3 → 容器
  ≈107.3、文本列完整）；占位对齐双帧收敛；勾选翻转+关层+字形 Opacity 切换（像素断言）；
  子菜单时序全链（hover 400ms 开/延迟关、互斥、Right-Left 键盘链、Escape 链、
  点击子层项关整链、点击行开且链不关、空档与链外点击关整链、父层其他项点击
  关整链+动作执行、层序、开层焦点三通道）；方位变体 33 条（模块内单测 6：
  间距常量取官方 FlyoutMargin、十二档拆成侧别与对齐方式、四条回退顺序、
  侧别 × 对齐方式 → 对齐常量、装得下判据真值表、选侧取四序里第一个装得下
  的侧；集成 27：19 条（期望矩形 17 + 按帧读数 2）——九行官方对照 +
  边缝 + 弹层比窗口大 + 左侧装得下 + 十二档总表 + 上下都装不下回退左右 +
  菜单五行（钉尺寸三行 + 带真实快捷键项的按帧两行：首次开层首个可见帧即终位、关层期间内容不变
  的再次开层不多量），契约继承锚 8——弹层 id 派生 ×2、关闭继承 ×3（层外点击关 / 菜单项点关 /
  层内点击不关）、子菜单链编排两条通道、拆分按钮开合检测）；全套绿门槛（tests/popup.rs +
  tests/menu_item.rs）
- **快照**：38 张（方位变体 21 张：十二档图鉴 12 + 滑动 / 角位回退不压锚
  / 角位回退钳制 / 贴窗口缘 4 + light 2 + 菜单 3；flyout dark/light
  closed+open 4 张——menu 系不设 closed
  张目，两容器 closed 基准恒等由 flyout-dark-closed 承载；menu dark
  open/item-hover/pressed/focused/disabled/rich 6 张 + light open/rich 2 张；
  迭代⑳新增 dark icon/checked-off/checked-on/combo/submenu-open 5 张）裸跑绿
- **agent 读图**：逐张——layer_bg 与窗底层级差可辨、容器 8 圆角、item
  hover/pressed 档且 **dark 侧相对 layer_bg 为提亮方向**（官方 Subtle 白叠加
  语义，不得呈反向暗块）、disabled 文字 `text_muted`、item 高亮块与容器边
  4px 沟宽、accelerator 列右对齐且不换行无叠印（Δ 加宽后「动作乙」文本列
  完整渲染）、分隔线全宽通边、无阴影、弹层窄条不横贯窗口不翻屏、键盘聚焦
  item 有焦点环；新增 5 张——图标项替换形字形非豆腐块系替换形预期、勾选
  对勾 Opacity 两态、双槽 56 三段对齐、子菜单开态父行 hover 底 + chevron +
  子层重叠 + 首项焦点环；方位变体 21 张——十二档逐张（弹层在档位所指
  一侧、对齐方式对、与锚件之间有间距缝、不压锚件）、滑动到窗口边、角位回退
  不压锚件、角位回退钳制、贴窗口缘（缝为 0 属预期）、light 弹层底与窗底
  可辨、菜单三张（容器宽不随方位变、子层仍在父行右侧展开）；smoke 弹层
  基建行「切档钮 + 锚件」两钮与行高不变
- **人验收**：demo 实机 flyout 开关/层内交互、层外点击关层且控件触发、覆盖区
  吞击、菜单项 hover/pressed 手感/键盘导航焦点环/disabled 呈现/点击关层；
  子菜单 hover 400ms 开/移出延迟关的时序手感、勾选翻转与关层观感、键盘链
  Right/Left/Escape 实机走查、图标/勾选/accelerator 三档容器宽实机形态；
  方位变体 5 条——demo 弹层基建行五档观感与间距缝的观感、切档即关层与
  左档先关层、开层淡入观感、锚件贴窗口边时的滑动与回退、拆分按钮行现役
  弹层位置不变
