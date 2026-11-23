# breadcrumb_bar

## 用途

路径显示 + 回跳辅助的轻导航件（WinUI 3 BreadcrumbBar 直译；官方
正役控件）：横排层级路径，末位为当前项（静态文本），其余项可点击
回跳——点击只发回调、路径数据（items 切片）由调用方持有与管理
（回跳截断路径 = 调用方在回调里截断 items，下帧即时生效）。官方
推荐场景 = 多层级导航且用户需回跳任意层级（文件系统 / 菜单系统，
Win11 Explorer 地址栏同语言）；两级以内官方不建议使用（简单返回
足够）。与 `pivot` / `segmented` / `nav_bar` 的分工：本件无选中
概念（当前项 = items 末位是数据事实而非控件状态）、纯路径展示回
跳；分区切换用 pivot/segmented、应用级页面单选用 nav_bar /
navigation_view。溢出时左侧项折叠进 ellipsis（E712），点击开下拉
（逆序——最靠近可见段的隐藏项在首行）点击行回跳。

## 规格

### bar 容器

- 横排、占满可用宽、高 = 内容高（max(ellipsis 高【在场时】, 项高)
  ）；底透明不画；项间无额外 gap（缝由 chevron padding 承担）
- 元素序：ellipsis（仅溢出时在最左）+ 可见项段；当前项（末位）恒
  可见
- 空集（items 为空）零尺寸占位；单项 = 单静态文本（无 chevron 无
  ellipsis 无可交互项）

### 项

- 命中区 = 文本列（padding 横 1 纵 3 + 文本自然宽），**不含尾挂
  chevron**（`BREADCRUMB_ITEM_PADDING`）；hover 视觉区与命中区一致
  （chevron 上无反馈——分隔符语义不可点）
- 文本 14px（`FONT_SIZE_BODY`）regular、行高随字体自然（官方
  LineHeight 20，本库内置字体行高较低——见坑注）；超容器宽单行
  省略
- 尾挂 chevron（非末项后挂）：`CHEVRON_RIGHT_MED`（E974）12px
  （`FONT_SIZE_SMALL`）+ padding 横 2（`BREADCRUMB_CHEVRON_PADDING`
  ）；**恒 `text_primary` 不随项状态变**（官方 chevron 列独立于项
  按钮状态档）；无交互无焦点
- 当前项（末位）：静态文本（同 padding 同字号）、恒 `text_primary`、
  **不可交互无事件**（点击不触发回调）、不进 Tab 序
- ellipsis（溢出时最左）：`MORE`（E712）14px（与项同字号）+ padding
  四周 3（`BREADCRUMB_ELLIPSIS_PADDING`）；前景随项三档（与项文本同
  档同槽）；其后尾挂 chevron；可点击可聚焦（a11y label "More"——
  官方自动化名直译）
- 焦点环：家族环（Outside + 圆角 4）贴命中区（文本列）

### 溢出（无状态每帧重算——窗口拖拽即时收敛/展开）

- 宽度口径：祖先与 ellipsis 的预算宽 = 命中区宽 + 尾挂 chevron 块宽
  （官方 item DesiredSize = 内容列 + chevron 列两列模板直译；ellipsis
  态 chevron 保留）；末项预算宽 = 命中区宽（LastItem 态 chevron 塌
  缩）——预算单位与渲染步进单位一致，是「可见段 + ellipsis ≤ 容器
  宽」保证的成立前提
- 末项槽位约束：溢出决策前末项先按「可用宽 − min(祖先总宽, ellipsis
  宽)」截断预算（官方主路径直译）——双条件、折叠累计与最终渲染宽
  均消费约束后的末项宽，保证溢出态「可见段 + ellipsis ≤ 容器宽」
- 双条件判定：祖先总宽 > ellipsis 自身宽 **且** 祖先总宽 + 末项宽 >
  可用宽（「藏了也不省地方则不藏」语义在第一条件——官方源码直译）
- keep-from-end：初始累计 = 末项宽 + ellipsis 宽，从倒数第二项往前
  逐项累计，累计超可用宽时**被判项自身及其之前（更靠左）全部隐藏**
  （官方 `return i + 1` 直译）；**首项可隐**（无根项保护）、末项恒
  可见
- 隐藏列表进下拉；溢出判定无记忆（每帧重算）
- 超宽祖先项 = 单行省略到容器宽（官方 min(width, available) 收敛的
  等价物）；超宽末项 = 按槽位约束截断（见首条）

### 下拉（ellipsis 弹层）

- presenter：`layer_bg` 底（官方 Acrylic 换算）、1px `border_default`
  边、圆角 8（`CORNER_WINDOW`）、padding 横 0 纵 2
  （`BREADCRUMB_DROPDOWN_PRESENTER_PADDING`）、最小高 40
  （`BREADCRUMB_DROPDOWN_MIN_HEIGHT`）、高度上限 504 滚动
  （`BREADCRUMB_DROPDOWN_MAX_HEIGHT`）、无阴影、gap 0；点外 / Escape
  关闭（light dismiss）；宽度 = 内容自适应上限 456
  （`BREADCRUMB_DROPDOWN_MAX_WIDTH`——官方 FlyoutThemeMaxWidth 直译）
- 行（隐藏项逆序——items 靠近可见段的隐藏项在首行）：外 margin 横 5
  纵 3（`BREADCRUMB_DROPDOWN_ITEM_MARGIN`——行命中区不含沟，点沟
  不关层，见坑注「下拉底色换算」条）+
  内 padding 11,7,11,9（`BREADCRUMB_DROPDOWN_ITEM_PADDING`）+ 圆角
  4（`CORNER_CONTROL`）
- 点击行 = 关层 + 回调该隐藏项的原始索引（消费方无需感知溢出态）
- 溢出解除（窗口放宽至不溢出）：ellipsis 消失即关闭弹层并清开态
  （容器再变窄时弹层不自行复开）
- 下拉项 Tab 可达 + Enter/Space 激活；层内方向键无导航（官方亦无）

### 色面（inline 前景三档递减——「向背景收敛」变淡型）

| 态 | 项/ellipsis 前景 | chevron | 底块 |
|---|---|---|---|
| rest | `text_primary` | `text_primary` | 无 |
| hover | `breadcrumb_fg_hover` | `text_primary` | 无 |
| pressed | `breadcrumb_fg_pressed` | `text_primary` | 无 |
| focus | `text_primary`（反馈走焦点环） | `text_primary` | 无 |
| disabled | `text_muted`（框架弱化单重承载） | `text_muted` | 无 |

- **dark**：rest → hover → pressed 逐档**变暗**（#E8EAED → #CBCCCC →
  #949597，接近深色背景）；**light**：逐档**变浅**（#24292F →
  #616161 → #8D8D8D，接近白色背景）——前景 α 阶递减型（style.md
  总则第三型，官方 TextFill 系语义：hover 变淡不显底块），判读按
  「接近背景」单向
- hover 变淡与桌面常见 hover 变实直觉相反（官方形态）——预期差
  坑注（下）
- 下拉行色面（Subtle 底块系，与 inline 前景系不同型）：rest 无底 /
  hover `hover_bg` / pressed `pressed_bg`（dark 更亮 / light 更深
  ——Subtle 两型总则）；前景 hover/pressed 恒 `text_primary`

### 键盘与焦点

- ←/→ 移焦上一/下一**可见**项（ellipsis ↔ 首可见项直跳——隐藏段
  无焦点节点天然跳过）；**到端停不回绕**；**移焦不换选不移位**
  （方向键语义 = 纯移焦）
- Tab 逐项停靠（可交互项 + ellipsis；当前项静态文本不进 Tab 序）
- Enter/Space 聚焦项激活（项发回调 / ellipsis 开下拉 / 下拉行发
  回调关层）
- Home/End 无动作（官方无此处理——与 pivot / nav_bar /
  navigation_view 各有 Home/End 语义相反，各随正源勿互推）
- 聚焦项逐帧锁横向方向键（`set_focus_lock_filter(horizontal_arrows)`
  ——filter 次帧生效）
- 四方键盘对照（各随正源勿互推）：本件 ←/→ 水平移焦跳隐藏段 +
  到端停；pivot ←/→ 直接换选 + 焦点随迁；nav_bar ↑/↓ 竖直移焦
  不换选 + 回绕；segmented ←/→ 移焦不换选 + 不回绕

### 回调与路径管理

- `on_item_clicked(原始索引)`：点击 inline 项 / 下拉行均发，索引恒
  为 items 切片原始值；`None` = 只展示不导航（合法消费面）
- 当前项点击不发（无事件通道）；路径截断由调用方在回调里自行截断
  items 切片（qfw demo 与官方 Gallery 的「面包屑 + 内容区配对」
  消费同构——demo 演示组含截断示范）

## 使用的 token 与常量

token：`text_primary`、`text_muted`、`breadcrumb_fg_hover`、
`breadcrumb_fg_pressed`、`hover_bg`、`pressed_bg`、`layer_bg`、
`border_default`、`accent`（焦点环）、`FONT_SIZE_BODY`、
`FONT_SIZE_SMALL`、`CORNER_CONTROL`、`CORNER_WINDOW`、
`FOCUS_RING_WIDTH`。

组件专有常量（住 src/widgets/breadcrumb_bar.rs 旁，九枚 pub）：
`BREADCRUMB_ITEM_PADDING`、`BREADCRUMB_CHEVRON_PADDING`、
`BREADCRUMB_ELLIPSIS_PADDING`、`BREADCRUMB_DROPDOWN_ITEM_PADDING`、
`BREADCRUMB_DROPDOWN_ITEM_MARGIN`、
`BREADCRUMB_DROPDOWN_PRESENTER_PADDING`、`BREADCRUMB_DROPDOWN_MIN_HEIGHT`、
`BREADCRUMB_DROPDOWN_MAX_HEIGHT`、`BREADCRUMB_DROPDOWN_MAX_WIDTH`
（456——官方 FlyoutThemeMaxWidth 直译）。
另有私有常量（不入公开面，segmented/pivot 先例口径）：下拉行文本
Truncate 预算宽 `MAX_ROW_TEXT_WIDTH`（422 = 456 − 34——presenter
宽度钉定的预算基，见坑注「presenter 宽度钉定三件套」条）、节点
salt 三枚（`ITEM_ID_SALT` 项节点 peek 链 / `BAR_ID_SALT` 容器 /
`ELLIPSIS_ID_SALT` ellipsis 稳定键——开态真源派生基，见坑注「溢出
解除清锚的通道」条）。
icons：零新增（`CHEVRON_RIGHT_MED` / `MORE` 现役直消费）。

## 坑注

- **hover/pressed 是前景变淡、无底块**（官方 TextFill α 阶直译）：
  反馈通道只有文字深浅——hover 比静止淡、pressed 比 hover 更淡，
  方向 = 向背景色收敛（dark 逐档变暗 / light 逐档变浅——两主题
  同型反向）。与桌面常见 hover 变实直觉相反、与 qfw（hover 变实
  0.61→1.0）方向相反——消费方拿 qfw 或常见桌面控件当预期时勿报
  「hover 写反」；与 Subtle 底块两型（hover_bg/pressed_bg——dark
  更亮 / light 更深）是两套语义，勿互串判读
- **chevron 恒主色**：项文字 hover/pressed 变淡时其后 chevron 深浅
  不变（官方 chevron 列 Foreground 独立于项按钮状态档直译）——
  唯一「同项内两色差」形态是官方特征非 bug
- **当前项不可交互**：末位是静态文本，点击无任何事件（官方 LastItem
  态按钮塌缩直译——官方 Current\* 状态系资源在本件无消费面）；防
  reload 语义（官方设计页 Recommendations：不希望点击当前项触发导
  航）；a11y 分流 = 可交互项 Button、当前项 TextRun（静态文本语义
  位——accesskit 0.16 起 `StaticText` 更名 `Label`、0.25 无旧名变体；
  `TextRun` 为 `InlineTextBox` 后身非其更名后身，选它因 egui 管线对
  Label 节点 label 走 value 通路断按名查询，TextRun 走 name 通路正
  常且同属不可点击分类）
- **命中区不含尾挂 chevron**：chevron 上约 2px padding + 字形宽的
  区域无反馈不可点（官方命中面 = 内容列直译）——分隔符语义不可点
  是官方形态自然属性；焦点环同样贴文本列
- **首项可隐、末项恒可见**：溢出折叠无根项保护（官方同——路径根
  也会被藏进下拉）；折叠边界由「祖先总宽必须大于 ellipsis 自身宽」
  条件托底（藏了不省地方则不藏）
- **行高差**：官方项行高 20 / 下拉行本体 36 + margin 6 = 42 总高；
  本库内置字体行高较低，项高 = 文字自然高 + padding（几何断言锁
  恒等式不锁绝对值）——直译 padding 维持，勿按 bug 修
- **presenter 宽度钉定三件套**（弹层宽度失控三坑，缺一即溃）：①最长
  行文本预算在 builder 链前逐项预算（`Truncate(422)`——预算封顶即
  上限封顶，超长行文本官方 TextTrimming 对位）；②builder
  `.width(钉定值)` 钉 sizing-pass 宽——`set_min_width` 单独使用只封
  下限，首帧顶满未钉定的 `default_area_size`(600) 自锁超宽（首版实
  测 ≈586）；③内容闭包 `set_min_width(同值)` 稳态锚——egui
  `Area::end` 每帧以内容 min_size 无条件回写 state.size，行满宽分
  配下无锚则 area 每帧 −5 失控收缩（combo 同款自锁机制）。钉定值 =
  预算值 + chrome 32、cap 454（内容区口径，+ stroke 2 =
  `BREADCRUMB_DROPDOWN_MAX_WIDTH` 456）——预算/钉定/稳态锚三处同源
  成闭环
- **溢出解除清锚的通道**：下拉开态真源唯一 = open 态的 popup id 键
  （ellipsis 节点 id 派生 `with("popup")`——egui default_response_id
  公开规则，open_memory 同键）；**ellipsis 节点 id 走官方稳定通道
  `ui.make_persistent_id(salt)`**——`next_auto_id` 官方文档明示禁则
  「勿用于存状态 widget」（前置 widget 数变化即键漂移：漂移窗口内
  close_id 幂等空关、开态挂旧键无人 keep 被 egui abandoned cleanup
  每帧清——弹层意外关闭、开态丢失；漂回时槽已空、「无点击自复开」
  不可达）；溢出解除帧（ellipsis 不注册 interact、builder 链不可构
  造）经公开静态 API `Popup::close_id(ctx, 同键)` 幂等关闭——防
  open 记忆残留（显式清锚的价值 = 当帧清与语义显式，勿依赖
  cleanup 内部细节）；勿另行引入第二份开态 temp（必漂移）。家族
  对照：combo_box 的 anchor id 同为 allocate 自动分配、同等暴露此
  面（anchor 恒在场故键漂时行为自愈）——本件因缺席帧跨帧清锚通道
  而升级为显式稳定通道，家族张力申报在档
- **同 id scope 单实例约束**：下拉开合态持久键的 salt 为固定字面
  量、派生基 scope_id 兄弟 Ui 共享（同一父 Ui 上先后调用的两个
  breadcrumb_bar 共享同一 scope；各自包一层无 salt 子 `Ui` 亦共享
  父 scope）⇒ **同一 id scope 内仅支持一个实例**。多实例失效面（全
  述）：同 scope 非溢出实例的缺席帧清锚逐帧无条件调用，会永久压制
  同 scope 溢出实例的弹层（即开即关）；双溢出实例同帧撞节点 id +
  弹层跨实例串线互开。单实例覆盖官方推荐场景主流消费（一应用一路
  径栏）；多实例场景（如双栏文件管理器的双路径栏）当前不做。隔离
  两通道：**短期规避（现役可用）** = 各自包一层带 salt 的子 Ui
  （scope 隔离），**各包裹 salt 须互异**——salt 相同或均缺省仍同
  scope（官方要求「give each `Ui` an `id_salt` that is unique
  within the parent」；本库 gallery 的 BreadcrumbBar 演示两载体并
  存即按此各自互异 salt 隔离，为该手法的库内实证）；**回补口（未
  来）** = 控件原生 salt 参数，是否引入随多实例消费实证评估。
- **超宽祖先二次收敛不复刻**：官方对「祖先项宽超容器」有二次测量收
  敛分支（XAML 测量缓存的一次性所致）；本库每帧无状态重算天然等
  价，超宽祖先项直接单行省略到容器宽、超宽末项按槽位约束截断（见
  「溢出」节首条——主路径已直译）——观感等价，官方 Viewbox 缩放
  场景的二次判定路径不复刻（egui 无 Viewbox）
- **键盘集官方直译、Home/End 无**：←/→ 移焦跳隐藏段 + 到端停不回
  绕 + 移焦不换选；官方源码无 Home/End 处理——与 pivot（Home/End
  直切首末）/ nav_bar（Home/End 移焦首尾）/ navigation_view（同
  nav_bar）各有 Home/End 相反，各随正源勿互推；四方对照见「键盘
  与焦点」节
- **qfw 对照警示**：qfw BreadcrumbBar 是自有简化形态（MORE 固定
  16×16 盒 / 8px 分隔符盒随字号伸缩 / RoundMenu 32px 行 / hover
  变实 / addItem+setCurrentIndex 路径栈 API / 零键盘零 a11y）——
  消费方拿 qfw 当预期时勿对照本件报「缺 XX」「行为写反」；本件
  形态正源 = 官方 mux 源码
- **RTL 不做**：官方双向支持（E973 ChevronLeftMed + RTL visual
  state）——家族砍档；对位字形 E973 码位留档，回补口 = 布局方向
  参数
- **a11y 砍档**：官方可见项重编号 PositionInSet/SizeOfSet（含下拉
  项）与焦点首次落入编排（落 ellipsis 否则首项）——前者 egui 无
  对应通道砍档；后者由 Tab 序注册次序天然达成（ellipsis 注册最前
  ），行为等价无专门编排
- **弹层容器 a11y role = Dialog**（kind 换档差面申报）：下拉 kind 取
  `PopupKind::Popup` 非 Menu（官方 EllipsisDropDown 无层内方向键导
  航——Menu kind 白得层内 ↑/↓ 行间移焦回绕不符官方，裁掉换档），
  egui 容器级 a11y role 缺省派生随 kind 换档（Popup →
  `Role::Dialog`、Menu → `Role::Menu`）——弹层容器 role = Dialog。
  官方下拉属 Flyout 族非 Menu 族，Dialog 比 Menu 更贴官方形态；
  行级 role 不受影响（行 = `Role::Button` + label，断言走行级通道）
- **下拉行 galley 宽不可观测**（断言边界申报）：下拉行命中区定宽分
  配（行宽 = presenter 内容宽），行内文本 galley 宽无独立断言通道
  ——Truncate 预算失效面（截断失效时行宽仍被钉定值兜住）断言测不
  出，兜底 = agent 读图层（判行宽逼近预算顶形态）
- **「常量面 = 消费面」是终态口径**（防误判申报）：九常量随断言值
  前置一步预落（`BREADCRUMB_DROPDOWN_MAX_WIDTH` 456 亦在官方资源核
  实确认前以预设值立位），下拉面五常量（`BREADCRUMB_DROPDOWN_*`）
  的消费点随弹层装配段才出现——该口径约束终态（每常量必有消费点、
  无死常量），不约束引入时序，勿按消费面出现时序倒推常量引入历史
- **下拉底色换算**：官方 presenter 底 = AcrylicBackgroundFillColorDefault
  （acrylic 材质）、边 = SurfaceStrokeColorFlyout 半透明——本库以
  `layer_bg` 实色 + `border_default` 实色承担（popup 家族换算口径
  先例）；下拉项 margin 沟 5（行命中区不含沟——**点沟不关层**：点
  击落在弹层 area 全 rect 内被吞掉、层保持开，egui 内建 Popup 的
  全 rect 判定语义；官方 light dismiss 行间点击同样不关——与
  menu_flyout 自实现 shell 的「点沟关层」家族语义不同源勿互引）
- **弹层不继承 bar disabled**（家族同源暴露申报）：整 bar
  `ui.disable()` 框架通道只压制 inline 面的点击与档位——已开的弹层
  不在该弱化链内，动态 disable 时弹层内行仍可点、回调仍发（combo_item
  同源暴露，家族张力在档）；静态 disabled 消费面层开不了（无点击源
  ）故无实测差异面；官方 flyout 同面行为未深究（light dismiss 语义
  维度）
- **a11y label 语言**：ellipsis 自动化名 "More" 是官方资源 en-us
  逐字直译（与其他件 label 语言并存——各件正源不同）
- 快照字体：内置字体链（夹具英文路径词）——生产 CJK 消费场景字形
  随字体栈，快照判占位形/位置/着色不判字形形状
- **正源层级**：WinUI 3 框架核心件（官方正役）——实机对照入口 =
  WinUI Gallery 应用 BreadcrumbBar 页 + Win11 Explorer 地址栏
  （同视觉语言）

## 验收标准

- **断言**：规格值（九常量值前置逐字：项 padding (1.0,3.0) /
  chevron padding (2.0,0.0) / ellipsis padding 3.0 / 下拉行 padding
  (11,7,11,9) / 下拉行 margin (5.0,3.0) / presenter padding (0,2) /
  MinHeight 40 / MaxHeight 504 / MaxWidth 456）；palette 两槽四值（dark #CBCCCC/
  #949597、light #616161/#8D8D8D）；溢出探针（双条件三态：不溢出
  全显无 ellipsis / 溢出折叠 keep-from-end / 祖先宽 ≤ ellipsis 宽
  不藏；首项可隐；末项恒可见；ellipsis 宽计入初始累计）；布局锚
  （bar 宽 = available_width、项高恒等式 = 文字高 + padding 纵和、
  命中区与 chevron 块等值邻接；**划分完备性锚：inline 可见项按 rect
  x 升序的 name 序列 == 夹具 items 序列的后缀**；**溢出态相对断
  言：ellipsis 在场（"More" 节点）+ 隐藏集非空 + 末可见项 rect 右
  缘 ≤ bar rect 右缘**）；行为（点击回调原始索引 / 当前项点击无事
  件 / 下拉逆序 / 下拉行点击关层发回调 / Escape 关层 / **点层外安
  全位 → 关层且该位控件照常触发** / **溢出解除 → 层关，再收窄至重
  新溢出 → 弹层不自行复开** / 空集 / 单项 / ui 级 disabled 不响
  应）；键盘（←/→ 移焦跳隐藏段 / 到端停 / Tab 逐项 / Enter·Space
  激活 / 无聚焦 no-op）；a11y（Navigation 容器 + Button/TextRun
  分流 + ellipsis label "More" + enabled 透传）；命令门槛（smoke
  重生成裸跑绿 + `cargo test` / `cargo clippy --all-targets` /
  `cargo build --example demo` 全绿零警告）
- **快照**：12 张（dark 8 + light 4）裸跑绿——构造直拍（瞬时切换
  无动画态），多快照 RENDER_LOCK 串行
- **agent 读图**：12 张逐张——前景三档方向随主题（dark 逐档变暗 /
  light 逐档变浅——「接近背景」单向判读）；hover/pressed 无底块；
  chevron 恒主色（项 hover 态下 chevron 深浅不变）；ellipsis 溢出
  态（最左 + 隐藏段不在场）；下拉逆序行 + Subtle 底块 + 沟 5 +
  presenter 8 圆角 1px 边框层级差无阴影；焦点环贴文本列；当前项静
  态感区分；深浅对比；替换形口径
- **人验收**：demo 实机点击回跳 + 截断示范、窗口拖窄/拖宽溢出收敛
  展开、下拉开合手感、键盘走查（←/→/Tab/Enter）
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本
  节为准）
