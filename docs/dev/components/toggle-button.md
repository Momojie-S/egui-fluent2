# toggle_button / pill_button

## 用途

双态开关钮：形态是按钮、语义是开关——在两个互斥状态间即时切换。
官方判据：需要用户在两个互斥状态间即时切换、且按钮最贴合 UI 时用
ToggleButton；若按钮不是最优形态，改用 CheckBox / RadioButton /
ToggleSwitch。六个入口按控件形与内容形态分：

- `toggle_button`：方角 4 圆角（官方 ToggleButton 直译，未选中域 =
  standard_button 色面、选中域 = filled_button 色面），纯文字
- `toggle_button_icon`：方角件 + 图标文字混排（16 号图标 + 8 间距 +
  文字横排）
- `toggle_button_icon_only`：方角件 + 纯图标（38×32；tip 必填——兼
  无障碍名与 tooltip）
- `pill_button` / `pill_button_icon` / `pill_button_icon_only`：胶囊
  变体（圆角 = 高/2 半高满圆；qfw PillButtonBase 对位——**非官方形态
  件：官方无 pill 钮**），色面与键盘/无障碍与方角件完全同表，唯形与
  焦点环角随形；图标 pill 为非官方形态上的扩展（官方无图标胶囊钮）

纯图标档与 `icon_button` 辨析：`icon_button`（Subtle 系 26×26 方形）
是行内动作；本族纯图标档（38×32）是双态切换——不同形不同档。accent
实底的一次性图标动作（`primary_icon_button`，规格见 button.md）
与本族纯图标档的选中态画面相近（同为 accent 实底 + 白图标——官方色语言
同源），差别在点了是否保持：点了动一下用主色图标钮，点了保持用本族。
混排档与纯文字档并立时文字字号一致（缺省路径都走 Body 字阶）；
图标恒 16 号、不随文字字号。

消费指引：主操作用 `filled_button`（一次性动作）；2-5 个互斥选项
组用 `segmented`；开关语义但需轨道形态用 `toggle_switch`；双态
按钮语义用本件——紧凑胶囊场景用 `pill_button` 系，带图标内容用
`_icon` 入口、无文字位用 `_icon_only` 入口（tip 必填）。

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
- 图标档（`toggle_button_icon` / `toggle_button_icon_only` /
  `pill_button_icon` / `pill_button_icon_only`）：
  - 内容：16 号图标（`ICON_SIZE`）与文字横排、间距 `ICON_TEXT_GAP`(8)
    （官方 AppBarToggleButton 横排图标-文字间距直译）；文字字号随
    调用方（缺省 Body 字阶），图标恒 16 号
  - 图标与文字逐状态同色：图标元件与文字元件同吃状态前景一条链——
    未选域随文字档（pressed 收敛 `text_secondary` 等）、选中域
    `accent_fg` 恒白；无独立图标前景槽（官方机制等价，见坑注）
  - 纯图标档几何：38×32（16 + 2×11 水平内距合成 × 高 32；宽度按派生
    值 min_size 钉定兜非图标字形环境）；非 `icon_button` 26×26 方形
  - 横排纵轴：图标与文字各自 galley 垂直居中（中心对齐——横排多元件
    家族语义，与 command_bar 横排同构；16 号与 14 号行框高差带来
    ≈1.4 基线差属该语义既有面）
  - 无障碍：混排档名 = 纯文字（不含图标码位）；纯图标档名 = tip
    （必填、兼 tooltip）；`Role::Button` + Toggled 通道与现役同表
  - 窄容器：收缩量落在文字元件上。截断模式下文字换成省略号；换行模式
    （纵向布局缺省）下文字换行、钮高随行数增长，与纯文字钮同表现；图标
    不截、不换行
  - 混排入口传空文本：退化为纯图标渲染、几何与纯图标档等同（同款
    派生钉值）、读屏无名字（egui 对空 label 不写无障碍节点）——纯图标
    用法走 `_icon_only` 入口给 tip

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
- 组件专有常量（图标档，代码住 src/widgets/toggle_button.rs 旁）：
  `ICON_SIZE = 16.0`（图标档字形字号：官方 AppBar 系图标容器高 16 +
  qfw 图标尺寸 16×16 双源锚）、`ICON_TEXT_GAP = 8.0`（图标-文字间距：
  官方 AppBarToggleButton 横排图标-文字间距直译）。纯图标档宽 38 =
  `ICON_SIZE` 16 + 2×`BUTTON_PADDING`.x 11（派生值——min_size 按此
  合成钉定，非独立常量）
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
  帧须 add 前构造、rect 未定（家族七钮同序）——pill 帧圆角取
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
- **图标档的官方锚是内容用法不是专用槽**（现象：在官方 ToggleButton
  文档与模板里找不到图标属性或图标槽。根因：本库对位的 Primitives
  ToggleButton 模板只有通用 Content 位；官方唯一带专用图标位的
  AppBarToggleButton 是命令栏组成件（定宽 68、Subtle 底、可纵排），
  与本件形态分叉、不是本件的图标档。解法：图标档实现为内容用法升格的
  API 变体——色面与几何随本件家族两表，不引 AppBarToggleButton 形态；
  16 号与 8 间距取官方 AppBar 系图标通道的数值锚）
- **图标与文字逐状态同色、无独立前景槽**（现象：没有单独调图标颜色的
  通道（如 hover 只淡图标）。根因：官方 AppBarToggleButton 模板对图标
  容器与文字标签在同一状态设同一颜色键（PointerOver 两处同设
  AppBarToggleButtonForegroundPointerOver），FontIcon 前景随钮状态链
  走——官方语义即图标与文字逐状态同色。解法：图标元件与文字元件同吃
  状态前景链；checked 档一起翻白（TextOnAccentFillColorPrimary 同向）；
  独立调色需求官方无锚，不预设）
- **无障碍名不含图标码位；纯图标档 tip 必填**（现象：混排档读屏名是
  纯文字、不带图标读法；纯图标档不给 tip 编译不过。根因：图标码位住
  Unicode 私有区，读屏不可读；官方 AppBarToggleButton 的 Icon（图形）
  与 Label（文字描述）是独立属性，读屏名由文字承担。解法：混排档名 =
  纯文字；纯图标档 tip 兼无障碍名与 tooltip（icon_button 先例），签名
  必填）
- **纯图标档是非官方形态**（现象：官方控件清单里没有「图标
  ToggleButton」专属件。根因：官方 ToggleButton 页零图标示例；最接近的
  官方示范是 ToggleSplitButton 的纯图标 Content 用法加 Tooltip（内容
  自由用法，非专属件）；qfw 有 ToggleToolButton。解法：按 opt-in 收录
  （独立变体入口、默认不启用）；读图与验收判官方色语言与家族几何，
  不判 qfw 还原）
- **图标胶囊是双重非官方扩展**（现象：找不到「图标胶囊钮」的官方或
  qfw 对位。根因：胶囊 pill 本身即非官方形态件（qfw PillButtonBase
  对位）；qfw PillButtonBase 无图标面。解法：作为 pill 上的 opt-in
  扩展收录（与方角件成对、共享内核零额外面）；判官方色语言与胶囊形）
- **内置快照中图标为替换形**（现象：兜底模式快照里图标不是真字形。
  根因：内置字体链无 MDL2 字形，图标码位渲染为替换形（kittest
  allow_missing_glyphs 现役开启）。解法：替换形快照只判几何与配色；
  字形观感判读走系统模式本地基线真字形（`FLUENT2_SNAPSHOT_FONTS=
  system`——双轨纪律，机制真源 fonts.md 快照系统字体通道节））
- **纯图标档宽度是钉值**（现象：不同字体环境下纯图标档宽恒 38。根因：
  图标字形 advance 随字体源变——segmdl2.ttf 全字形 advance = 1 em
  （16 号下恰 16.00px），内置字体链的替换形 advance 无契约。解法：
  min_size 按派生值 38 钉宽（38 = 图标字号 + 2×11 内距派生，非独立
  常量）——系统模式内容恰满、替换形环境兜住，双轨同几何；混排入口
  空文本退化面同享该钉值（几何等同纯图标档）；勿改回自然宽）
- **图标字号不随文字字号**（现象：调用方传大字号文本时图标仍 16。根因：
  16 是官方图标通道锚定的容器规格，字号是文字属性——两者语义独立。
  解法：图标恒 `ICON_SIZE`；更大图标属新规格决策，勿在调用侧绕过）
- **gallery 同文标签两处**（现象：「下载」「刷新」在 gallery 各出现两处
  （ToggleButton 节与 PillButton 节交互行），按标签寻址的 `get_by_label`
  多于一个匹配即 panic。根因：两节交互行按 tb/pb「唯形异」读图判据设计
  为同一内容对——同一图标与文字在两节各渲染一枚钮。解法：gallery 级测试
  对这两枚钮取全部匹配（`get_all_by_label`）后按纵向位置区分，勿用单匹配
  查询）

## 验收标准

- **断言**（摘要，共 33 条 = 现役 19 + 图标档 12 + 补充回归锚 2）：
  几何（高 32、宽=文本+2×11、两件同构同值）；图标档几何（混排高 32、
  宽 = 图标宽 + 文本宽 + 8 + 22 双 galley 实量、pill 与方角同宽同高、
  纯图标 38×32、gallery 内联后原钮同位、空文本退化面几何等同纯图标档 +
  无障碍节点不写 label）；常量两值（`ICON_SIZE` 16 / `ICON_TEXT_GAP`
  8）；点击翻转 + `changed()`、disabled 不翻转；Tab/Space/Enter；
  `Role::Button` + Toggled 通道 + label（混排 = 纯文字不含码位、
  纯图标 = tip）+ 纯图标 hover tooltip 节点在；纯图标钮 / 空文本退化钮
  的 role 与 Toggled 通道（补充回归锚 2 条，单列）；两域八态
  dark/light 逐态底色像素采样（值逐字 tokens.md）；描边判别式
  （未选中边缘=border_default、选中边缘==中心填充=无描边）；胶囊圆角
  函数 u8 地板语义
- **快照**（摘要，共 37 张 = 现役 24 + 图标档 13）：toggle_button 13 张
  （dark 9 + light 4）+ 图标档 tb 9 张（混排 dark rest/checked/disabled +
  light rest、纯图标 dark rest/checked + light rest、空文本退化 dark
  rest、窄容器截断 dark）+ pill_button 11 张（dark 9 + light 2）+ 图标档
  pb 4 张（混排 dark rest/checked、纯图标 dark rest/checked）+ smoke
  重生成（图标档快照在内置字体链下图标为替换形——见坑注）
- **读图**（摘要）：选中无描边落差判「不突兀」；pill 圆端可辨、两件
  同框唯形异；选中 pressed 两型递进（dark 深/light 浅）；disabled
  两域弱化（含图标档图标随文字弱化）；焦点环随形可见；深浅对比；图标
  档——字形与间距观感（系统模式真字形轨）、纯图标 38×32 比例与居中、
  checked 白图标反白、pill 图标唯形异、smoke 行带原钮像素不动、空文本
  退化态图标居中、与纯图标档同几何，窄容器截断态图标完好、文字位换成
  省略号
- **人验收**（摘要）：demo 实机切换手感（含图标档四入口）、hover 淡入、
  纯图标 tooltip 弹出与语义、深浅快切、16 号图标与 14 号文字同框观感
  （100% 与 125% 以上缩放各看一眼）
- 权威全文：change `40-acceptance.md`
