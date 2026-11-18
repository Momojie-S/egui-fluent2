# toggle_switch

## 用途

开关（WinUI 3 ToggleSwitch 标准版直译）：40×20 胶囊轨道 + 圆 knob，
点击在 On/Off 双态间切换。用于**立即生效**的二元设置（官方设计指南
口径：需提交步骤才生效的用 check_box）；整行命中，text 参数即标签与
a11y label。

## 规格

- 轨道：40×20（`TOGGLE_SWITCH_WIDTH/HEIGHT`）、胶囊圆角 10、描边 1px
  （On 态厚 0 不画）；knob 12×12 圆角 7（pressed 恒 7——官方 Pressed
  帧只动画宽高）——hover 14、pressed 17×14（**锚定直译：Off pressed
  向右伸**（右缘贴容器右）、**On pressed 向左伸**（左缘贴容器左）
  ——官方 Pressed 态锚定 SwitchKnobOff→Left + margin 3 /
  SwitchKnobOn→Right + margin 0,0,3,0）；On 态 knob
  位移 20（`TOGGLE_SWITCH_TRAVEL`）
- 命中：整行 × 高 30（`TOGGLE_SWITCH_HIT_HEIGHT`——官方命中区上下扩 5
  直译）；轨道贴左、text 跟随右 12（`TOGGLE_SWITCH_TEXT_GAP`）、垂直
  居中
- 双态色面：Off 底 `toggle_off_bg`（hover/pressed 档
  `toggle_off_hover_bg`/`toggle_off_pressed_bg`）+ 描边 `border_strong`；
  On 底 `accent`（hover/pressed 走 `SELECTED_HOVER_MIX`/
  `SELECTED_PRESSED_MIX` mix 档，描边不画）；knob Off
  `text_secondary` / On `on_accent_fg`；文本 `text_primary`
- disabled：Off 底不画（官方全透明直译）+ 描边
  `with_alpha(border_strong, 0.5)`；On 底 `mix_colors(accent,
  window_bg, DISABLED_SELECTED_MIX)`；disabled·On knob `accent_fg` 原值（官方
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
  焦点目标钉整命中区含文本列 + 外扩，收敛差异坑注）
- a11y：整行单节点 `Role::Switch` + selected(bool)——set_toggled 直达
  （accesskit `Toggled::True/False`；断言走 `accesskit_node().toggled()`）

## 使用的 token 与常量

token：`accent`、`accent_fg`、`on_accent_fg`、`toggle_off_bg`、
`toggle_off_hover_bg`、`toggle_off_pressed_bg`、`border_strong`、
`text_primary`、`text_secondary`、`text_muted`、`window_bg`（mix 消费）、
`DISABLED_SELECTED_MIX`、`SELECTED_HOVER_MIX`、`SELECTED_PRESSED_MIX`、
`INDICATOR_BORDER_WIDTH`（描边 1px 口径）、`FOCUS_RING_WIDTH`。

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
- 官方 On 底是 SystemAccentColor Light2/Dark1 **变体**——本库直用
  `accent` 本值（check_box/slider「同效不同源」既有口径）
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
- OnContent/OffContent 文本槽（官方默认 "On"/"Off" 自动本地化标签）
  本库未做——text 参数即标签（家族口径），整行命中语义不受影响
- 官方 MinWidth 154 本库未消费——整行命中下无意义（家族 check_box
  同口径）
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
  环角 10 随胶囊形态（家族环画本体视觉件口径）
- `OFF 底三档收敛语境是 panel_bg`：开关落在 window_bg 直上时实算底
  语境与官方容器透明叠加语义存在层差——家族全实色制下的既有取舍
  （info_bg 同判）
- 官方 Enter 不切 / 拖拽 / 文本槽 / MinWidth 四项未做均有官方出处
  （research A 节），后续需要时按官方值补

## 验收标准

见 change `40-acceptance.md`（快照矩阵：dark 10 张 + light 3 张 =
13 张）。
