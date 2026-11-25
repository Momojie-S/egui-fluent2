# segmented

## 用途

分段控件（Windows Community Toolkit `Segmented` 直译）：2-5 个互斥
选项的全可见单选钮组——纯视图切换选择器，无内容面板、无弹层、无溢出
（官方建议 2-5 项）。用于紧凑的视图/过滤切换（页签式过滤条、视图
模式切换）；带内容面板的页签用 `tab_view`，表单互斥选择用
`radio_selected`，收纳型单选用 `combo_box`。选中态 `Option<usize>`
由调用方持：`None` = 无选中（官方初始态直译）、`Some(i)` = 选中项。

键盘方向键语义家族口径（勿互推）：本件 ←/→ 移焦不换选；pivot 为换选
+ 焦点随迁——四件各随正源（pips_pager 双键双轴、无 Home/End 不回绕；
navigation_bar 带 Home/End 与回绕（egui 化裁定）——见各组件页）。

## 规格

### 容器

- 底 `segmented_bg`、描边 1px `border_default`、圆角 `CORNER_CONTROL`
  （4）；项间间隙 1（`SEGMENTED_ITEM_SPACING`；Button 档 2
  `SEGMENTED_BUTTON_ITEM_SPACING`）
- 容器高 = 项自然高（无定值——官方无 min height，内容边距驱动；
  内置字体行高 16 下纯文字项高 ≈27 为预期形态，坑注）
- **Default 档项宽恒等宽两模式**（官方 EqualPanel 直译）：默认 =
  项宽统一为最宽项内容宽（容器宽 = max×n + 间隙和——不等长标签下
  官方即等宽块列）；`.equal_width(true)` = 占满可用宽均分（可用宽
  不足照分压缩无溢出）。**Button 档恒各自然宽**（官方 StackPanel
  直译——参数不生效）
- 两档样式：`SegmentedStyle::Default`（容器底块+描边，选中 = 底块
  +描边+accent pill 三层）/ `SegmentedStyle::Button`（容器全透明
  无边框，选中 = filled accent 底块即指示，无 pill 无描边——
  filled_button 家族同构）
- 空项集不渲染不动 `*selected`

### 项

- 内容水平 padding 11（`SEGMENTED_ITEM_PADDING` 水平分量）、整体水平居中；
  图标+文字横排间距 8（`ITEM_SPACING_X`）；图标字形 16
  （`SEGMENTED_ITEM_ICON_SIZE`）、图标档上下边距 7
  （`SEGMENTED_ITEM_ICON_MARGIN`）、文字档上 5 下 6
  （`SEGMENTED_ITEM_CONTENT_MARGIN`）；项圆角 4
- hover 块三档 margin（首/中/末按位次——官方 MarginConverter 直译）：
  首 (3,3,1,3) / 中 (1,3,1,3) / 末 (1,3,3,3)（左,上,右,下）→
  `SEGMENTED_HOVER_MARGIN_EDGE` 3 / `SEGMENTED_HOVER_MARGIN_INNER` 1
  / `SEGMENTED_HOVER_MARGIN_V` 3；hover 块圆角 4
- 选中指示（Default 档三层）：项底 `segmented_item_selected_bg`
  （83ms 交叉淡变）+ 1px `border_default` 描边（官方 elevation 渐变
  →单色收敛省略）+ 底部 accent pill（rest 4×3 → 选中 16×3，圆角
  `SEGMENTED_PILL_CORNER` 1.5、贴项底缘水平居中；选中按下压缩 16→8
  `SEGMENTED_PILL_WIDTH_PRESSED` + accent pressed 档）
- pill 动效：选中迁移时宽 4→16 + opacity 0→1（167ms
  `SEGMENTED_PILL_SCALE_ANIM_SECS`、KeySpline(0,0,0,1)）；取消选中
  瞬隐（官方无反向）；首帧初始选中直落终态（边沿触发——无旧态可迁移）
- 按下缩放：未选中 pressed 时 hover 块 0.96（`SEGMENTED_PRESSED_SCALE`，
  167ms 同 spline，锚=块中心；释放瞬回）；选中按下 = pill 16→8
  （锚=底边中心）+ accent pressed 档
- slide 档（`.slide_indicator(true)`——**非官方形态 qfw 直译，
  opt-in 默认不启用**）：换选 = 选中底块（圆角
  `SEGMENTED_SLIDE_BLOCK_CORNER` 5 + 1px pen 描边（qfw 底块带 pen 直译
  ——pen 色沿 qfw 双值 白 a14/黑 a19 收敛现役 `border_default` 申报））
  与 accent pill 跨项平移
  （`SEGMENTED_SLIDE_ANIM_SECS` 187ms、Bezier(0.55,0.55,0,1)）；色钉
  官方派生槽（qfw 指示色可配置不取）；首次选中直落；换选中途再点 =
  从当前插值位续滑（读现锚插值位作平移起点、不丢帧间位）
- disabled：整项弱化（`SEGMENTED_DISABLED_OPACITY` 0.55 官方值在档；
  实际弱化=框架 disabled_alpha 0.5 单重承载，差 0.05 申报——坑注），
  前景 `text_muted`；disabled 淡变瞬时（官方 83ms 不复刻，申报）

### 色面表（Default 档）

| 态 | 底 | 描边 | 前景 | pill |
|---|---|---|---|---|
| rest | 透明 | 无 | `text_primary` | 不可见 |
| hover | `segmented_item_hover_bg` | 无 | `text_primary` | — |
| pressed | `segmented_item_pressed_bg`（块缩 0.96） | 无 | `text_secondary` | — |
| selected | `segmented_item_selected_bg` | 1px `border_default` | `text_primary` | `accent` 16×3 |
| selected+hover | selected 底不变 | 1px 同上 | `text_primary` | accent hover 档（ACCENT_HOVER_OPACITY 公式） |
| selected+pressed | selected 底不变 | 1px 同上 | `text_primary` | 宽 8 + accent pressed 档（ACCENT_PRESSED_OPACITY 公式） |
| disabled | 整项弱化 | — | `text_muted` | 同整项弱化 |

Button 档：rest 透明/`text_primary`；hover `hover_bg`/`text_primary`；
pressed `pressed_bg`/`text_secondary`；selected `accent`/
`on_accent_fg`；selected+hover accent hover 档/`on_accent_fg`；
selected+pressed accent pressed 档/`accent_fg`（filled_button 现役
口径——官方 TextOnAccentSecondary 家族偏离申报随 filled_button 坑注）。
几何：uniform Padding 11 四边直译（`SEGMENTED_ITEM_PADDING` 四边分量
——项高 ≈38：11+内容+11，不复用 Default 档 5/6 或 7 档竖向边距）；
内容间距 8；项恒各自然宽（官方 StackPanel 直译）；`equal_width` 与
`slide_indicator` 两参数在本档不生效（doc 申报）。

**dark 档 hover 底与 selected 底同值**（`#27292C`——官方两刷 dark 底
值同为白 α15，收敛同值）：区分靠描边+pill，不靠底块色。
**light 档 pressed（`#F3F3F3`）比 hover（`#F0F0F0`）浅**为预期
（官方 SubtleTertiary α6 < Secondary α9，叠算方向即浅）。

### 键盘与焦点

- **无聚焦项时方向键 no-op**（官方 MoveFocus 无聚焦项返回 false 直译）
  ；←/→ 移焦相邻 enabled 项（**不改选中**——官方
  SingleSelectionFollowsFocus=False；**跳过 disabled = egui 化裁定
  申报**——官方只试相邻不跳越，本库沿 egui 焦点链跳过；**不回绕**
  ——官方 Math.Clamp 到端停；`set_focus_lock_filter(horizontal_arrows)`
  逐帧锁，filter 次帧生效）
- Space/Enter 确认选中焦点项（合成点击白得）；点击项写
  `*selected = Some(i)`，点已选写同值不取消（官方 Single 语义）
- Tab 逐项停靠（egui 焦点链——官方容器 TabNavigation=Once 只停一次，
  偏离申报坑注）；↑/↓ 不处理（官方 Up/Down 亦移焦的差异申报）；
  Home/End 官方就没有
- 选中态：`None` = 无选中（**官方初始态直译**——全项 rest 渲染，
  直到点击或调用方写回）；`Some` 越界每帧 clamp len-1（egui 化裁定
  申报——保「Some⇒有效」，沿 TabView 家族先例）；空集不动
- 焦点环：家族焦点环（Outside + 圆角 4）贴项 rect（官方
  FocusVisualMargin=-3 外扩不复刻，申报坑注）

### a11y

容器 `Role::List`；项 `WidgetInfo::selected(Role::ListItem, enabled,
is_selected, label)`（egui selected 落 Toggled 非 Selected——框架 gap
坑注）；disabled 项 enabled=false 透传。

## 使用的 token 与常量

token：`segmented_bg`、`segmented_item_hover_bg`、
`segmented_item_pressed_bg`、`segmented_item_selected_bg`（以上
palette 新增四槽）、`border_default`、`hover_bg`、`pressed_bg`、
`accent`、`on_accent_fg`、`accent_fg`、`text_primary`、
`text_secondary`、`text_muted`、`CORNER_CONTROL`、`ANIM_FADE_SECS`、
`ITEM_SPACING_X`、`ACCENT_HOVER_OPACITY`、`ACCENT_PRESSED_OPACITY`。

组件专有常量（住 src/widgets/segmented.rs 旁，十九枚 pub）：
`SEGMENTED_ITEM_SPACING`、`SEGMENTED_BUTTON_ITEM_SPACING`、
`SEGMENTED_ITEM_PADDING`、`SEGMENTED_ITEM_CONTENT_MARGIN`、
`SEGMENTED_ITEM_ICON_MARGIN`、`SEGMENTED_ITEM_ICON_SIZE`、
`SEGMENTED_HOVER_MARGIN_EDGE`、`SEGMENTED_HOVER_MARGIN_INNER`、
`SEGMENTED_HOVER_MARGIN_V`、`SEGMENTED_PILL_WIDTH_REST`、
`SEGMENTED_PILL_WIDTH_SELECTED`、`SEGMENTED_PILL_WIDTH_PRESSED`、
`SEGMENTED_PILL_HEIGHT`、`SEGMENTED_PILL_CORNER`、
`SEGMENTED_PRESSED_SCALE`、`SEGMENTED_PILL_SCALE_ANIM_SECS`、
`SEGMENTED_DISABLED_OPACITY`、`SEGMENTED_SLIDE_ANIM_SECS`、
`SEGMENTED_SLIDE_BLOCK_CORNER`。
另有私有常量（不入公开面，combo 先例口径）：缓动曲线
`KEY_SPLINE_PILL`(0,0,0,1) / `SLIDE_KEY_SPLINE`(0.55,0.55,0,1)、
时长归一别名 `FADE_SECS`(83ms) / `PILL_SECS`(167ms)、动画时间锚
temp salt 六枚。
icons：零新增（图标调用方经 `icons::icon::*` 码位传入）。

## 坑注

- **dark 档 hover 底与 selected 底同值 `#27292C`**（官方
  ControlFillDefault 与 SubtleSecondary dark 底值同为 `#0FFFFFFF`
  白 α15）——dark 区分 hover/selected 靠 elevation 描边+accent pill，
  不靠底块色；验收/读图勿以底块深浅作 dark 判据
- **selected+hover/pressed 无底块变化**（官方 PointerOverSelected /
  PressedSelected storyboard 只换 pill Fill/ScaleX 与前景，不设
  hover 块底——官方模板直证）：唯一变化走 pill 色
  （ACCENT 公式——over 选中底重算 dark `#0370C3`/`#0768B2`、light
  `#196EBE`/`#327EC5`，与公式值差 dark +1/+2、light −1（每通道），
  申报）；
  勿判「hover 缺底块」
- **官方无跨项滑动动画**（pill/底块全逐项伸缩淡变）；qfw「滑动指示
  器」系 qfw 自有实现——本库以 `.slide_indicator(true)` opt-in 承载
  （187ms/Bezier(0.55,0.55,0,1)/底块圆角 5 + 1px pen 描边——qfw pen
  收敛 border_default 申报），
  默认形态勿按滑动报 bug
- **pill 圆角收敛 1.5**：官方 RadiusX 0.5/RadiusY 1 椭圆角 egui
  CornerRadius 全角统一不可表达——qfw 对照值收敛（16×3 全圆端），
  半像素级差申报
- **`SEGMENTED_DISABLED_OPACITY` 0.55 与现役 `DISABLED_ALPHA` 0.5
  不同源不同值**（官方 DisabledOpacity 直译 vs egui 框架通道）——
  实际弱化由框架 disabled_alpha 单重承载（disabled Ui 手绘色已被
  框架单重弱化，手绘再叠 0.55 = 双重弱化返祖——indicator 两层口径
  教训）；**该常量不参与绘制，为存档断言值——使用方勿拿 0.55 自行
  叠色**；0.55 vs 0.5 差 0.05 申报；disabled 死资源（官方
  BackgroundDisabled 系定义齐全无视觉态消费）不搬
- **light 档 pressed 比 hover 浅**（`#F3F3F3` > `#F0F0F0`——官方
  SubtleTertiary α6 < Secondary α9，叠算方向即浅），非误值
- **项高无官方定值**（内容边距驱动）——内置字体行高 16 下纯文字项高
  ≈27 为预期形态，勿按 bug 修（combo 直译 padding 坑注同款）
- **选中底块淡变以 alpha 淡入近似**（实现级申报）：官方 BrushTransition
  83ms 交叉淡变，`mix_colors` 不支持透明系（旧底 rest 多为透明）——
  收敛为选中底色 83ms alpha 淡入（Brush 过渡无 KeySpline——线性推进）
- **选中描边单色收敛**：官方 ControlElevationBorderBrush 3px 渐变
  （dark 不翻转/light 翻转）不可表达——`border_default` 单色省略
  （button 家族渐变省略先例）
- **Tab 逐项停靠**（egui 焦点链白得）vs 官方容器 TabNavigation=Once
  只停一次——申报偏离；↑/↓ 不处理（官方 Up/Down 亦移焦）；方向键
  不回绕（官方 Math.Clamp 直译）——**与 navigation_view 回绕相反，
  两控件官方行为相反各随正源勿互推**；跳过 disabled 项 = egui 化
  裁定申报（官方只试相邻 index 的 Focus、失败即 false 不跳越——
  本库沿 egui 焦点链跳过，避「相邻 disabled 永久卡死」陷阱）
- **hover/pressed 块色切换瞬时**（官方 PART_Hover BackgroundTransition
  83ms 不复刻——申报；hover/pressed 快照单 run 直拍的确定性前提
  随此成文）
- **无聚焦项时方向键 no-op**（官方 MoveFocus 无聚焦项返回 false
  直译——本库同口径）
- **焦点环贴 rect**（家族口径）vs 官方 FocusVisualMargin=-3 外扩
  3px——不复刻申报
- **官方初始 = 无选中（`SelectedIndex=-1`），不存在「默认补选第一项」
  **（源码直证 Seg.cs L14/§35-48——OnApplyTemplate 两次赋值只是外部
  设定索引的 MUX bug 8257 重放；TK-Doc「默认选第一项 + AutoSelection
  开关」整段为未实现的残留文档、四个官方样例 XAML 均显式
  SelectedIndex——本库 `None` 直译该初始态；官方 AutoSelection 属性
  不存在）
- **越界 `Some` 每帧 clamp len-1**（egui 化裁定申报——官方越界行为
  未深挖，clamp 保「Some⇒有效」不变量，TabView 家族先例，非官方
  直译）；空集不动
- **官方 2-5 项不支持溢出**（无滚动无省略）——egui 自然布局照录
- **首帧边沿触发**：pill 伸缩/底块淡变仅帧间选中迁移起动画，首帧
  初始选中直落终态（XAML 视觉态只在状态迁移时跑 storyboard 同构）
- **IconOnly/IconTop 视觉态不做**（builder 必带文本；IconTop 随竖排
  缓做）；竖排（官方 Orientation=Vertical——pill 转 90° 贴左）与
  Pivot 样式档（`SegmentedStyle` 加成员回补）均缓做非死档
- 快照字体：内置字体链——图标字形/CJK 落替换形（allow_missing_glyphs），
  读图层知晓
- **正源层级**：Toolkit Segmented（微软发布）非 WinUI 3 核心——
  WinUI 3 核心语义最近的是 SelectorBar（纯文本条、另一控件不挂正源）；
  实机对照入口 = Windows Community Toolkit Gallery 应用

## 验收标准

- **断言**：
  - 规格值（常量值前置逐字）：十九常量——项间距 `1.0`（Button 档
    `2.0`）、padding `11.0`（Default 档水平分量/Button 档四边分量）、
    pill rest `4.0` × 高 `3.0`、选中宽 `16.0`、按下宽 `8.0`、pill
    圆角 `1.5`、hover 三常量 EDGE `3.0` / INNER `1.0` / V `3.0`、
    按下缩放 `0.96`、pill 动画时长 `0.167`、disabled 弱化 `0.55`、
    图标字形 `16.0`、slide 时长 `0.187` / slide 底块圆角 `5.0`、
    两 Margin 常量 `(0,5,0,6)` / `(0,7,0,7)`
  - 色值：palette 四槽双值——`segmented_bg` `#1A1C1F`/`#F9F9F9`、
    `segmented_item_hover_bg` `#27292C`/`#F0F0F0`、
    `segmented_item_pressed_bg` `#222427`/`#F3F3F3`、
    `segmented_item_selected_bg` `#27292C`（dark 与 hover 同值恰合）/
    `#FDFDFD`；pill 交互档消费面值锁——hover 档
    `mix_colors(panel_bg, accent, ACCENT_HOVER_OPACITY)` ==
    `#026FC2`（dark）/`#196FBF`（light）、pressed 档
    `ACCENT_PRESSED_OPACITY` == `#0566B0`/`#337FC6`
  - 选择行为：点击第二项 → `*selected == Some(1)`；点已选项 → 不变
    （Single 不取消）；初始 `None` → run → 全项 rest 渲染、仍
    `None`；`Some(99)` 越界 → run → 读回 `Some(len-1)`（clamp）；
    空集 → run → 不 panic、`*selected` 不动、无渲染
  - 键盘：第二项 `.focus()` → run 一帧（filter 次帧生效）→
    ArrowRight → 第三项 focused 且 `*selected` 不变（移焦非选中）；
    Space → `*selected == Some(2)`；无聚焦项 ArrowRight → 焦点与
    选中均不动（no-op）；末项 ArrowRight → 焦点不动（不回绕）；
    ArrowLeft 同构反向；焦点相邻 disabled 场景 → 方向键跳过 disabled
    找下一 enabled 项（双向）
  - hover 三档 margin：首项 hover 块左缘 == 项 rect 左缘 + `3.0`、
    末项右缘 == 项 rect 右缘 − `3.0`、中项两侧 == ±`1.0`
  - 项宽两模式：Default 档不等长标签下各项 rect 宽相等 == 最宽项宽、
    容器宽 == max×n + 间隙×(n−1)；`.equal_width(true)` 容器宽 ==
    可用宽、各项等宽；Button 档各项各自然宽（ragged）
  - pill 几何与 Button 档项高：选中项 pill 贴项 rect 底缘、水平中心
    对齐、settled `16.0`×`3.0`；选中按下（press 不释放 → run 至收敛）
    pill 宽 `8.0`；Button 档项高 `38.0`（uniform 11——行高 16 环境
    钉算式）
  - 动效通道：选中迁移帧 pill 宽插值起点 `4.0` → settled `16.0`；
    首帧初始选中直落 `16.0` 无动画（边沿触发）；调用方写回 `None` →
    下帧选中项 pill 消失（瞬隐）
  - a11y：容器 `Role::List`、项 `Role::ListItem` + label、选中项
    selected 通道（Toggled——框架 gap 口径）、disabled 项
    enabled=false
  - slide 档（opt-in）：构造 `Some(0)` 直拍 → pill 中心 == 首项中心
    （首滑直落）；点击第二项 → run 至收敛 → pill 中心 == 第二项中心、
    底块框第二项（平移中间帧不断言）；Button 档 +
    `.slide_indicator(true)` 行为与 Button 档缺省完全一致（参数忽略）；
    缺省 `slide_indicator(false)` 与上述断言面零回归
  - 命令门槛：smoke.png 重生成（gallery Segmented 演示组）裸跑绿；
    `cargo test` / `cargo clippy --all-targets` /
    `cargo build --example demo` 全绿零警告
- **快照**：16 张（dark 13 + light 3）入库且裸跑绿——dark
  `seg-dark-rest-selected` / `-none-selected` / `-hover-first` /
  `-hover-middle` / `-hover-last` / `-pressed` / `-selected-second` /
  `-selected-hover` / `-pressed-selected` / `-disabled` / `-focus` /
  `-button-selected` / `-slide` + light `seg-light-rest-selected` /
  `-hover-middle` / `-pressed`。构造时序：rest-selected =
  `Some(0)` 直拍（首帧直落）；none-selected = `None` 直拍；
  hover-first/middle/last 与 pressed = `None` 显式钉定 + 逐项
  `hover_at` 文本中心（hover 块色瞬时保证单 run 直拍确定性）；
  pressed 与 selected-hover / pressed-selected = 动作后 run 至动画
  收敛拍 settled 终态（动画态不拍中间帧）；disabled / focus /
  button-selected / slide = 直拍或收敛拍；light 三张主题参数化直拍。
  夹具共用一套：三项不等长标签 + 至少一项带图标；多快照 RENDER_LOCK
  串行
- **agent 读图**：16 张逐张（判据）——dark rest-selected vs
  hover-first：选中判据 = 描边+pill 在场（底块与 hover 同值
  `#27292C`，禁止以底块深浅判选中）；selected-hover = pill 色相变浅、
  底块不变（勿判「缺 hover 底块」）；none-selected = 全项 rest 无底块
  无 pill；light pressed 比 hover 浅为预期（官方 α 阶梯）；hover 三档
  margin 形态逐档有图（first 左 3 / middle 两侧 1 / last 右 3）；
  Default 档不等长标签恒等宽块；pill 圆端非豆腐块（圆角 1.5 可辨）；
  pressed 块 0.96 收缩可辨；Button 档选中 filled accent 与
  filled_button 观感对齐、无 pill 无描边、项高 ≈38；slide 档底块
  圆角 5 + 1px 描边、pill 与底块同位；深浅对比成立；替换形口径——
  判占位形在场/位置/着色，不判字形形状
- **人验收**：demo 实机（`cargo run --example demo`）——分段切换
  pill 伸缩随选、Button 档切换、等宽档拉伸、none-selected 初始态、
  深浅主题切换、键盘方向键+Space；**pill 伸缩节奏（167ms）与 slide
  档平移（187ms）手感拍板**
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节
  为准）
