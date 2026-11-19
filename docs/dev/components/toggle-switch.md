# toggle_switch / toggle_switch_labeled

## 用途

开关（WinUI 3 ToggleSwitch 直译）：40×20 胶囊轨道 + 圆 knob，点击在
On/Off 双态间切换。用于**立即生效**的二元设置（官方设计指南口径：
需提交步骤才生效的用 check_box）。

两形态：

- `toggle_switch`——**纯开关件**：命中区 40×30（官方
  SwitchAreaGrid Margin "0,5" 直译），精确占位不拉宽；用于设置卡片
  右缘、列表行内等独立命中位（label 组合交调用方）
- `toggle_switch_labeled`——**整行带 label 形态**（官方 Header 角
  色对应）：命中区拉满 `available_width`、轨道贴行左缘、label 跟随
  右 12；check_box 家族同构口径，text 参数即标签与 a11y label

## 规格

- 轨道：40×20（`TOGGLE_SWITCH_WIDTH/HEIGHT`）、胶囊圆角 10、描边 1px
  （On 态厚 0 不画）；knob 12×12 圆角 7（pressed 恒 7——官方 Pressed
  帧只动画宽高）——hover 14、pressed 17×14（**锚定直译：Off pressed
  向右伸**（右缘贴容器右）、**On pressed 向左伸**（左缘贴容器左）
  ——官方 Pressed 态锚定 SwitchKnobOff→Left + margin 3 /
  SwitchKnobOn→Right + margin 0,0,3,0）；On 态 knob
  位移 20（`TOGGLE_SWITCH_TRAVEL`）
- 命中（纯件）：40（`TOGGLE_SWITCH_WIDTH`）× 高 30
  （`TOGGLE_SWITCH_HIT_HEIGHT`——官方命中区上下扩 5 直译、水平不
  外扩）；轨道贴命中区左缘、垂直居中；精确占位
- 命中（labeled）：整行 × 高 30；轨道贴左、text 跟随右 12
  （`TOGGLE_SWITCH_TEXT_GAP`）、垂直居中
- 双态色面：Off 底 `toggle_off_bg`（hover/pressed 档
  `toggle_off_hover_bg`/`toggle_off_pressed_bg`）+ 描边 `border_strong`；
  On 底 `accent`（hover/pressed 走官方 opacity 阶梯
  `mix_colors(panel_bg, accent, 0.9/0.8)`——ACCENT_HOVER_OPACITY/
  ACCENT_PRESSED_OPACITY 单源；dark `#026FC2`/`#0566B0`、light
  `#196FBF`/`#337FC6`，描边不画）；knob Off `text_secondary` /
  On `on_accent_fg`；文本 `text_primary`
- disabled：Off 底不画（官方全透明直译）+ 描边
  `with_alpha(border_strong, 0.5)`；On 底 `accent_disabled_bg` 官方静态灰
  直填（官方灰丢 accent 色相，现役褪色蓝观感身份变化——换系申报，迭代㉑）；
  disabled·On knob `accent_fg` 原值（官方
  TextOnAccentFillColorDisabled 白系——与 On 态黑反向）、disabled·Off
  knob `text_muted` 原值，均不叠 alpha（egui `Ui::disable` 自动乘
  0.5）、尺寸恢复 12
- 动效：knob **位移** 83ms `TOGGLE_SWITCH_KEY_SPLINE`(0,0,0,1) 边沿
  触发动画（官方位移走 RepositionThemeAnimation——本库 83ms spline
  是家族简化 combo pill 同型，偏离坑注）；**尺寸档静态三档直切**
  （官方尺寸帧 83ms / disabled 恢复 250ms——有意偏离 slider 取舍
  先例，坑注）；**颜色档直切无淡入**（家族 check_box/radio 直切同
  口径；官方颜色帧 83ms 线性是有意偏离，坑注）
- 键盘：Tab 可聚焦 + Enter/Space 提交白得（聚焦合成点击家族机制）+
  `paint_focus_ring`（目标 = 轨道 rect、环角 10 随胶囊形态——官方
  焦点目标钉整命中区含文本列 + 外扩，收敛差异坑注；两形态焦点环同
  构——环画轨道 40×20 外沿，与命中区形状解耦）
- a11y：单节点 `Role::Switch` + selected(bool)——set_toggled 直达
  （accesskit `Toggled::True/False`；断言走
  `accesskit_node().toggled()`）；labeled 形态 label 即 a11y label，
  纯件无 label（a11y label 交调用方——节点 role 通道恒在）

## 使用的 token 与常量

token：`accent`、`accent_fg`、`on_accent_fg`、`accent_disabled_bg`、
`toggle_off_bg`、`toggle_off_hover_bg`、`toggle_off_pressed_bg`、
`border_strong`、`text_primary`、`text_secondary`、`text_muted`、
`panel_bg`（mix 起点）、`ACCENT_HOVER_OPACITY`、`ACCENT_PRESSED_OPACITY`
（indicator.rs 单源）、`INDICATOR_BORDER_WIDTH`（描边 1px 口径）、
`FOCUS_RING_WIDTH`。

组件专有常量（住 src/widgets/toggle_switch.rs 旁，十一个）：
`TOGGLE_SWITCH_WIDTH`、`TOGGLE_SWITCH_HEIGHT`、
`TOGGLE_SWITCH_CORNER_RADIUS`、`TOGGLE_SWITCH_KNOB_SIZE`、
`TOGGLE_SWITCH_KNOB_SIZE_HOVER`、`TOGGLE_SWITCH_KNOB_PRESSED_WIDTH`、
`TOGGLE_SWITCH_TRAVEL`、`TOGGLE_SWITCH_HIT_HEIGHT`、
`TOGGLE_SWITCH_TEXT_GAP`、`TOGGLE_SWITCH_ANIM_SECS`、
`TOGGLE_SWITCH_KEY_SPLINE`。icons：零改动（标准版模板无字形）。

## 坑注

- 官方键盘语义**仅 Space（+ 手柄 A）触发、Enter 不切换**
  （ToggleSwitch::HandlesKey 实读）——egui clicked() 白得机制
  Space+Enter 皆触发，本库接受偏离（家族 check_box 同口径，不拦 Enter）
- 官方 On 底 rest/hover/pressed 是 AccentFill 系同一条变体色的 opacity
  阶梯（1.0→0.9→0.8）+ disabled 独立静态灰——本库钉值 = 官方 Default
  本值语义（rest 槽 `accent` 不动，hover/pressed 走 opacity 阶梯 mix
  等价式、disabled 直填官方灰，迭代㉑换轨对齐；变体值派生与「官方 On 底
  是 Light2 浅变体」的完整直译归解读 A 另立迭代）
- knob Off 前景官方是 TextFillColorSecondary（`text_secondary`）——
  与 check_box 对勾色 accent_fg **不同源**，勿照搬对勾色
- knob On 前景官方深色主题是**黑**（TextOnAccentFillColorPrimary
  dark=#000000）——accent_fg 深浅恒白不可复用，故新增 `on_accent_fg`
  字段
- Off 底官方 ControlAltFill 系半透明叠加——over panel_bg 线性实算
  收敛实色（info_bg 先例同法；三档实算值见 tokens.md 语义注）；收敛
  语境取 panel_bg（卡片场景优先）
- knob On 描边官方 CircleElevationBorderBrush 纵向渐变——egui 单色圆
  stroke 无渐变，且官方该描边视觉弱，收敛省略
- 拖拽 knob 官方全链（DragStarted/Delta/Completed + 过半判定 + 量程
  20px）本库未做——点击切换 + Space 键盘语义完整，触控增强场景留档
  备将来
- OnContent/OffContent 文本槽（官方默认 "On"/"Off" 自动本地化）
  两形态均未做——开关内文字留档后置
- 官方 MinWidth 154 两形态均无消费：labeled 整行拉满、纯件固定 40
  ——留档
- 纯件命中区 40×30 **水平不外扩**（官方 SwitchAreaGrid 仅 Margin
  "0,5" 上下扩）——卡片/行内装配的外距交调用方（`ui.add_space` 或
  布局控制）；**宽度维度的 40 取轨道自宽系本库推导**：官方命中区
  含文本槽、无纯轨道命中形态可直译——纯件是本库对官方 Header 可选
  结构的拆分演绎（非直译面留档）
- pressed 17×14 锚定变化：官方 Pressed 态把 knob 锚定从 Center 改为
  **SwitchKnobOff→Left（向右伸）/ SwitchKnobOn→Right（向左伸）**
  （xaml:284-287）——净效果 Off pressed knob 右缘贴容器右、On 左缘
  贴容器左；rest 档 margin
  ±1 是 knob Center 对齐的 1px 偏心修正（非方向语义），本库整像素制
  忽略；本库无拖拽但保留 pressed 视觉档直译
- knob **尺寸档静态三档直切**是有意偏离：官方尺寸帧 83ms
  (0,0,0,1) / disabled 恢复 250ms 动画——slider「尺寸动画不做」家族
  取舍先例（快照确定性）
- knob **位移** 83ms (0,0,0,1) 是本库家族简化：官方位移走
  RepositionThemeAnimation（内置默认时长、无该 spline）——combo pill
  同型边沿触发动画（83ms 值本身是官方 ControlFasterAnimationDuration）
- 焦点环官方钉整命中区（SwitchAreaGrid 含文本列）+
  FocusVisualMargin -7,-3,-7,-3 外扩——本库收敛画轨道 rect 40×20、
  环角 10 随胶囊形态（家族环画本体视觉件口径；两形态焦点环同构）
- `OFF 底三档收敛语境是 panel_bg`：开关落在 window_bg 直上时实算底
  语境与官方容器透明叠加语义存在层差——家族全实色制下的既有取舍
  （info_bg 同判）
- 官方 Enter 不切 / 拖拽 / 文本槽 / MinWidth 四项未做均有官方出处
  （research A 节），后续需要时按官方值补

## 验收标准

labeled 形态（迭代⑫）：

- **断言**：十一常量值前置逐字（WIDTH 40/HEIGHT 20/CORNER 10/knob 12·14·17/
  TRAVEL 20/HIT 30/GAP 12/ANIM 0.083/KEY_SPLINE）；palette 四新字段八值逐字；
  点击切换双态往返；键盘 Space+Enter 白得现状断言（官方仅 Space——偏离已
  接受坑注）；Role::Switch 唯一命中 + `toggled()` 随 checked 翻转；disabled
  点击不翻转；全套绿门槛
- **快照**：13 张（dark off/on × rest/hover/pressed/focused + disabled-on/off +
  light off-rest/off-hover/on-rest）动画收敛后拍、裸跑绿
- **agent 读图**：13 张逐张——Off 胶囊+描边、On accent+knob 位移到右（**On 态
  knob 深色主题是黑**勿误报）、hover/pressed 两态底色差 + pressed knob 17×14
  **方向正确**（Off 向右伸/On 向左伸）、焦点环醒目、disabled 形态（On knob 白
  系反向；Off 底不画+0.5 描边）、深浅对比
- **人验收**：demo 实机双态切换、悬停/按下反馈、键盘 Space、深浅切换

纯件形态（compact 迭代）：

- **断言**：命中区 40×30 精确占位（Response rect）；点击/Space/disabled 全口径
  同 labeled；布局无整行侵入（垂直容器 min_rect 宽 == 40、水平并排 label 左缘
  == 容器左+40，item_spacing 归零构造）；labeled 迁移等价（原断言在新名下全绿）；
  两形态 a11y 同为 Switch 单节点
- **快照**：追加 4 张 `toggle-compact-{dark,light}-{off,on}`，现役 13 张基线
  零漂移（byte 级）
- **agent 读图**：4 张逐张——轨道/knob/色档与 labeled 同形态（仅无文本列）、
  双主题对比度
- **人验收**：装配演示两处实机——卡片 Content 槽右缘纯开关（点卡片与点开关
  互不串扰）、行内并排不换行

权威全文：两 change 的 `40-acceptance.md`（.temp 过程档案，清理后以本节为准）。
