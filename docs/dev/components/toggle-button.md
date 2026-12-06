# toggle_button / pill_button

## 用途

双态开关钮：形态是按钮、语义是开关——在两个互斥状态间即时切换。
官方判据：需要用户在两个互斥状态间即时切换、且按钮最贴合 UI 时用
ToggleButton；若按钮不是最优形态，改用 CheckBox / RadioButton /
ToggleSwitch。`toggle_button` 方角 4 圆角（官方 ToggleButton 直译，
未选中域 = standard_button 色面、选中域 = filled_button 色面）；
`pill_button` 胶囊变体（圆角 = 高/2 半高满圆；qfw PillButtonBase
对位——**非官方形态件：官方无 pill 钮**，色面与键盘/无障碍与
toggle_button 完全同表，唯形与焦点环角随形）。两入口逐参同构，
迁移只改函数名。

消费指引：主操作用 `filled_button`（一次性动作）；2-5 个互斥选项
组用 `segmented`；开关语义但需轨道形态用 `toggle_switch`；双态
按钮语义用本件（紧凑胶囊场景用 `pill_button`）。

## 规格

（两件同表——差异仅「形」一节；数值真源：tokens.md / 本页）

- 几何：高 `BUTTON_HEIGHT`(32)、内距 `BUTTON_PADDING`(11,5)
  （1px 描边件总内距补偿——inner_margin −1px）、宽 = 内容宽 +
  2×11、最小高随主题 interact_size.y(28) 逐向 max、内容显式居中、
  无 pressed 位移
- 形：`toggle_button` 圆角 `CORNER_CONTROL`(4)；`pill_button` 圆角 =
  半高满圆（`corner_half`，标准高 32 → 16；不立常量——函数语义随高）；
  焦点环角随形（toggle_button 4 / pill_button 取实装 rect 真高的一
  半——环绘制于布局后随实高；帧圆角构造于布局前、按 BUTTON_HEIGHT
  钉值，标准高域内两处同值 16，域外口径差见坑注）
- 未选中域四态（standard_button 同表）：

  | 态 | 底 | 前景 | 描边 |
  |---|---|---|---|
  | rest | `control_fill_default` | `text_primary` | `border_default` 1px |
  | hover | `control_fill_hover` | `text_primary` | `border_default` 1px |
  | pressed | `control_fill_pressed` | `text_secondary` | `border_default` 1px |
  | disabled | `control_fill_disabled` 直填不进插值链 | `text_muted` | `border_default` 同值 |

- 选中域四态（filled_button 同表）：

  | 态 | 底 | 前景 | 描边 |
  |---|---|---|---|
  | checked rest | `accent` | `accent_fg` | 无 |
  | checked hover | `mix_colors(panel_bg, accent, ACCENT_HOVER_OPACITY 0.9)` | `accent_fg` | 无 |
  | checked pressed | `mix_colors(panel_bg, accent, ACCENT_PRESSED_OPACITY 0.8)` | `accent_fg`（不变） | 无 |
  | checked disabled | `accent_disabled_bg` 直填不进插值链 | `text_muted` | 无 |

  pressed 两型：dark 下选中 pressed 比 hover 深、light 下比 hover
  浅——accent opacity 阶梯系（style.md 交互状态档总则第四型）随主题
  反向。
- 键盘：Tab 聚焦；Space / Enter 均切换（`Sense::click()` 白得——
  官方 ToggleButton 构造器 SetAcceptsReturn(true)，双键接受即官方
  语义，零偏离）
- 无障碍：`Role::Button` + Toggled 通道随 checked（官方 UIA
  ControlType=Button + Toggle pattern 双面直译）；label = 文本；
  翻转帧 `mark_changed()`
- 动效：hover/pressed 淡入 0.083s（`BUTTON_HOVER_ANIM_SECS`，
  disabled 不进插值链）；checked↔unchecked 底色直切
- 焦点环：Outside + `FOCUS_RING_WIDTH`(1.5)，环角随形

## 使用的 token 与常量

- token：`control_fill_default` / `control_fill_hover` /
  `control_fill_pressed` / `control_fill_disabled`、`text_primary` /
  `text_secondary` / `text_muted`、`border_default`、`accent` /
  `accent_fg` / `accent_disabled_bg`、`panel_bg`（mix 基）——全部
  现役，零新增
- 常量：`BUTTON_HEIGHT`、`BUTTON_PADDING`、`CORNER_CONTROL`、
  `FOCUS_RING_WIDTH`（spec.rs）；`ACCENT_HOVER_OPACITY` /
  `ACCENT_PRESSED_OPACITY`（indicator.rs）；`BUTTON_HOVER_ANIM_SECS`
  （button.rs）——零新增
- 组件内私有函数：`corner_half(height)`（胶囊圆角 = 高/2，
  u8 地板；高 >510px 触 u8 上限——button 尺寸语境不可达）

## 坑注

- **pill_button 是非官方形态件**：qfw 自有形态（PillButtonBase 派生
  PillPushButton/PillToolButton，全数可勾选——不存在不可勾选的纯
  胶囊钮），官方无对位控件（官方控件清单/仓库/设计站点全零命中）。
  本库按「官方语言合成」收录：形 = 半高满圆（官方全圆语义先例：
  ToggleSwitch 轨道半高满圆、InfoBadge 圆角=高/2、Fluent 2 Circle
  token 50%），色面 = 官方选中/accent 语言全现役槽。读图/验收判
  官方色语言与胶囊形，不判 qfw 色还原（qfw 白 α 淡底系与
  ThemeColor 变体系不取）。
- **pill 帧圆角是 BUTTON_HEIGHT 钉值（标准高域内恰半高、域外不随形）**：
  帧须 add 前构造、rect 未定（家族六钮同序）——pill 帧圆角取
  `corner_half(BUTTON_HEIGHT)` 钉值 16；实际高 = max(内容高+内距, 32)
  （下限是 max 的下项、非恒等保证），大字文本 / interact_size.y scope
  覆盖 >32 的域外场景帧圆角不随形（实得 16 ≠ 高/2，非现役语境申报）。
  焦点环角不受此限（绘制于布局后、取实装 rect 真高随形）；标准高 32
  域内两处同值 16 逐像素等价。
- **qfw 色值与几何全部不取**：qfw unchecked 白 α15/21/11 淡底系、
  checked ThemeColor DARK_1/DARK_2/LIGHT_1/LIGHT_3 变体系、disabled
  白 a40/黑 a55、qss radius 5 / padding 5,12,6,12 一律不取——两件
  色面/几何一律走上方两表（官方家族表）；qfw unchecked 底块内缩 1px
  双手法（描边外再缩一圈）亦不取——描边画内沿即视觉内缩，家族描边
  直填口径。
- **官方偏离：选中域前景槽**——官方 checked 域前景 TextOnAccentFill
  系（Primary：dark 黑/light 白；pressed Secondary：dark 黑 50% 半
  透明/light 白 70% 半透明；disabled 白系）；本库钮文字家族口径
  `accent_fg` 恒白 + disabled `text_muted`（filled_button 既有偏离
  随件引用：本库 accent 钉深、白字对比度优；家族分裂现状留档——
  toggle knob 用 on_accent_fg，按钮文字用 accent_fg，本件归钮侧）。
- **选中域无描边（形态落差申报）**：官方 checked rest/hover 描边 =
  AccentControlElevationBorderBrush 纵向渐变（egui 单色 stroke 不可
  表达）、pressed/disabled 官方本就全透明——本库 checked 全域无描边
  （filled_button fill-only 同构）。未选中带 1px 描边、选中无描边
  的落差是有意形态，勿按 bug 修。
- **选中底块不外扩**：官方 checked rest/hover/pressed 三态底画切
  OuterBorderEdge（外扩 1px；disabled 保持内缘），egui Frame 无该
  通道——本库选中全档同内缘，1px 级几何差申报（disabled 档与
  官方一致）。
- **未选中描边单色收敛**：官方 rest/hover ControlElevationBorderBrush
  纵向渐变（dark 不翻转/light 翻转）→ `border_default` 单色（button
  家族渐变省略先例，standard_button 同款）。
- **BUTTON_HEIGHT 32 无官方钉源**：官方钉 Padding 11,5,11,6 + 14px
  字阶自然高恰在 32 附近（button 家族既有坑注随件引用）。
- **BUTTON_PADDING 上下差收敛**：官方 11,5,11,6 的 Vec2 对称通道收敛
  (11,5)（button 家族既有坑注随件引用）。
- **checked↔unchecked 直切**：官方 BrushTransition 83ms 对全部底色
  变化生效；本库 checked 切换面直切（check_box/toggle_switch 家族
  口径），hover/pressed 淡入照常 0.083s。
- **light 未选中域三态差异 ≤2 阶**：hover `#FCFCFC` / pressed 与
  disabled `#FDFDFD` 同值收敛是官方半透明刷在白底的固有限度
  （standard_button 同款，勿按 bug 修）。
- **Enter 切换是官方语义不是白得偏离**：官方 ToggleButton
  SetAcceptsReturn(true)——与 toggle_switch 的「官方仅 Space」局限
  相反，两件各随正源勿互推。
- **三态不做**：官方 IsThreeState 存在，本库两态 `&mut bool`
  （toggle 家族口径；复选框另有可空布尔入口，见 check-box.md）；
  官方 Indeterminate 域视觉与未选中域全同（官方文档明文），
  两态版已覆盖其视觉面。
- **与 toggle_switch 的键盘语义相反**（上一条对照）：Switch 官方仅
  Space、ToggleButton 双键接受——两件坑注互引。

## 验收标准

- **断言**（摘要）：几何（高 32、宽=文本+2×11、两件同构同值）；点击
  翻转 + `changed()`、disabled 不翻转；Tab/Space/Enter；`Role::Button`
  + Toggled 通道 + label；两域八态 dark/light 逐态底色像素采样（值
  逐字 tokens.md）；描边判别式（未选中边缘=border_default、选中
  边缘==中心填充=无描边）；胶囊圆角函数 u8 地板语义
- **快照**（摘要）：toggle_button 13 张（dark 9 + light 4）+
  pill_button 11 张（dark 9 + light 2）+ smoke 重生成
- **读图**（摘要）：选中无描边落差判「不突兀」；pill 圆端可辨、两件
  同框唯形异；选中 pressed 两型递进（dark 深/light 浅）；disabled
  两域弱化；焦点环随形可见；深浅对比
- **人验收**（摘要）：demo 实机切换手感、hover 淡入、深浅快切
- 权威全文：change `40-acceptance.md`
