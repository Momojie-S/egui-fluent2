# info_bar

## 用途

四档严重级别信息条（Informational/Success/Warning/Error）：inline 常驻
横幅——彩色图标盘 + Title/Message 文本、可选动作钮、右上关闭钮。占布局
空间、非浮层，点关后布局塌回。用于 app 级状态消息（断网、自动保存失败、
后台任务完成等）；不用作用户动作的即时确认、时效性警报（官方口径，替代
控件：瞬态→Flyout、阻断→ContentDialog、教学→TeachingTip）。浮层宿主
形态（屏幕方位 toast、自动消失、多例堆叠）在本库拆为独立件——见
[info-bar-toast.md](info-bar-toast.md)。

## 规格

- 本体：最小高 48（`INFOBAR_MIN_HEIGHT`）、**宽度整行撑满**（官方
  HorizontalAlignment Stretch 直译）、圆角 `CORNER_CONTROL`(4)、
  边框 1px `border_default`、内容左距 16（`INFOBAR_CONTENT_LEFT_PADDING`）、
  内容区右距 16（`INFOBAR_PANEL_RIGHT_MARGIN`）；多行文本自然撑高无上限
- 四档色面（Severity → 底/盘/字形）：Informational→`info_bg`/`accent`/
  `INFO`(E946)、Success→`success_bg`/`success`/`CHECKMARK`(E73E)、
  Warning→`warning_bg`/`warning`/`WARNING`(E7BA)、Error→`error_bg`/
  `danger`/`ERROR`(E783)；字形色恒 `text_inverse`、Title/Message 前景
  恒 `text_primary`
- 图标：手绘实心盘（径 16）+ 反色字形 16（`INFOBAR_ICON_SIZE`）同位
  叠绘，外边距 0,16,14,16（`INFOBAR_ICON_MARGIN`）
- 文本：Title 与 Message 均 14px（`FONT_SIZE_BODY`）；官方 Title
  SemiBold 本库单重量恒 Regular（字阶坑注）；横排 Title–Message 间 12
  （`INFOBAR_TITLE_MESSAGE_GAP`）；横排文本垂直居中（官方顶距 14 系
  行高 20 的居中位，本库行高 16 居中位 16——视觉等效，坑注）；文本
  自动换行；Title/Message 各有段级 a11y 节点（hover 级 interact +
  labeled 三参——双段渲染与换向 rect 对比的查询通道）
- 动作钮（可选）：闭包槽，accent 文字形态槽位；横排间距 left 16 +
  top 8（`INFOBAR_MESSAGE_ACTION_MARGIN`——**横排下 top 8 不消费**，
  action 随文本行垂直居中）；闭包样式作用域隔离（`ui.scope` 内设 accent
  前景——落外层 ui 即样式泄漏）；动作钮 accent 前景官方为
  AccentTextFillColorPrimary 系统色变体（dark Light3/light Dark2，无静
  态值）——本库收敛固定 `accent`（Informational 盘色收敛同性质坑注）
- 关闭钮：38×38（`INFOBAR_CLOSE_BUTTON_SIZE`）、margin 5、右上角贴边；
  glyph `CLOSE`(E711) 16（`INFOBAR_CLOSE_GLYPH_SIZE`）色 `text_primary`；
  底色档 Rest 透明 / hover `hover_bg` / pressed `pressed_bg` + 前景退
  `text_secondary`；无红色 hover 档（官方即无）；聚焦
  `paint_focus_ring`；a11y label「关闭」（`INFOBAR_CLOSE_BUTTON_LABEL`）
- 换向：横排（图标+Title+Message+Action 单行流）宽度不足时转纵向
  （纵排结构：panel padding top 14 → Title 行（行上 margin 14，叠加
  顶位 28）→ Message 行（段距 4；无 Title 时 Message 直落 padding 无
  段距）→ Action 行（段距 12）→ panel padding bottom 18——纵向组
  两资源叠加直译）；预算判定见坑注（action 预留上限估值 120）
- 本体 a11y：`Role::Dialog`（官方 IsDialog=True 直译；accesskit 0.25.2
  实存——实现期核实销项）；**label = `INFOBAR_LABEL`「信息条」组件级
  固定名**（取 Title/Message 文本则与段节点同名双匹配 panic）；本体为
  hover 级节点不拦命中——关闭钮/动作钮点击不受影响
- 开合：`open = false` 时不渲染（布局塌回）；点关闭钮置 false；动作钮
  点击不自动关层（官方语义）；无出入场动画（官方模板即无）；键盘
  Enter/Space 提交白得（聚焦 Sense::click 控件合成点击，combo 同机制）

## 使用的 token 与常量

token：`info_bg`、`success_bg`、`warning_bg`、`error_bg`、`text_inverse`、
`accent`、`success`、`warning`、`danger`、`text_primary`、
`text_secondary`、`border_default`、`hover_bg`、`pressed_bg`、
`CORNER_CONTROL`、`FONT_SIZE_BODY`。

组件专有常量（住 src/widgets/info_bar.rs 旁，十八个）：`INFOBAR_MIN_HEIGHT`、
`INFOBAR_CONTENT_LEFT_PADDING`、`INFOBAR_ICON_SIZE`、`INFOBAR_ICON_MARGIN`、
`INFOBAR_CLOSE_BUTTON_SIZE`、`INFOBAR_CLOSE_GLYPH_SIZE`、
`INFOBAR_CLOSE_BUTTON_MARGIN`、`INFOBAR_PANEL_RIGHT_MARGIN`、
`INFOBAR_TITLE_MESSAGE_GAP`、`INFOBAR_MESSAGE_ACTION_MARGIN`、
`INFOBAR_VERTICAL_PADDING_TOP`、`INFOBAR_VERTICAL_TITLE_GAP`、
`INFOBAR_VERTICAL_MESSAGE_GAP`、`INFOBAR_VERTICAL_ACTION_GAP`、
`INFOBAR_VERTICAL_MARGIN_BOTTOM`、`INFOBAR_ACTION_WIDTH_BUDGET`、
`INFOBAR_CLOSE_BUTTON_LABEL`（「关闭」）、`INFOBAR_LABEL`（「信息条」，
本体 a11y 固定名）。
icons：`ERROR`(E783) 真新增；`INFO`/`CHECKMARK`/`WARNING`
（E946/E73E/E7BA）现役复用。

## 坑注

- 官方资源名错位：Informational 档官方走 Attention 系资源、Warning 档
  走 Caution 系资源（Severity 枚举名与资源名不对位）——色值按枚举名
  映射，勿按官方资源名对号
- `info_bg` 官方半透明叠加系实算：dark `#08FFFFFF`（3% 白）over
  panel_bg `#1D1F22` → `#242629`；light `#80F6F6F6`（50% 灰白）over
  `#FFFFFF` → `#FAFAFA`（layer_bg 线性实算先例同法）
- 盘色 = 语义色升级官方值：success/warning/danger 原为 GitHub 系值，
  本迭代升级官方 SystemFillColorSuccess/Caution/Critical 值（dark 三档
  与旧值均不同；light danger 与 `danger_press` 同值 `#C42B1C` 恰合
  ——标题栏 ✕ 与 Error 盘官方同源）；Informational 盘官方为
  SystemAccentColorLight2 系统色变体（无静态值），本库收敛固定 `accent`
- 图标构造官方为双层字形（F136 实心盘底字形 + F13C-F13F 实心变体
  severity 字形，同位叠绘）——本库手绘圆盘 + 字形表组 E9xx 线性字形
  等效：F136/F13x 超 icons.rs 声明区间且官方字形表无名称收录；E9xx
  名称齐备（Info/CheckMark/Warning/Error），盘+任意图标为设计页支持的
  自定义图标形态
- **E784 不是 Warning**（是 GripperBarVertical）——官方 Warning =
  E7BA，常量注释已标，勿按记忆误引
- Title 官方 SemiBold、Message Regular 同 14px——本库内置字体单重量
  （egui FontId 无权重字段），两段视觉区分靠间距与内容
- 横排文本垂直居中（本库行高 16 居中位 ≈16）与官方顶距 14（行高 20 的
  居中位）在各自行高下等效——不直译官方 margin top 14（XAML 顶部对齐
  定位制直译无意义）
- 纵排顶位是两资源叠加：panel padding top 14 + Title 行上 margin 14 =
  28（官方 `InfoBarPanelVerticalOrientationPadding` 与 Title margin 两
  资源各 14）；无 Title 时 Message 直落 panel padding（段距 4 属
  Title→Message 段间，Title 缺席不消费）
- `Option<impl Trait>` 实参 `None` 需 turbofish 类型标注
  （`None::<&str>` / `None::<fn(&mut Ui)>`）——`Option<impl Trait>` 推
  断限制（E0283），doc 注释已注明
- 关闭钮 hover 官方 Subtle 半透明系（`#0FFFFFFF`/`#09000000`）→ 家族
  实色收敛 `hover_bg`/`pressed_bg`（combo 本体 ControlFill 系收敛同
  性质）；官方无红色 hover 档（不随 severity 变色，勿套标题栏 ✕ 的
  danger_press）
- `text_inverse` dark 官方 89% 黑（`#E4000000`）半透明系，盘上低感知
  ——收敛纯黑 `#000000`
- 换向预算：横排总宽（图标区 + 各段 galley 宽 + 间距组 + 关闭钮区 +
  action 预留 `INFOBAR_ACTION_WIDTH_BUDGET`=120 上限估值——闭包宽不可
  预知，预留取大更易转纵向、横排不溢出；代价是偶发不必要纵排，可接
  受）对 `available_width`，超限转纵向；换向粒度整组三段同进退——
  galley 预算手法（combo 撑宽先例）；egui 无自动换向容器内建，预算
  自测；action 实宽超预留 120 且余量吃尽的极端面横排溢出行为未定义
  （预留系上限估值、正常面不触发——极端长动作钮归调用方自管）
- 动作钮官方为 ButtonBase 控件属性（HyperlinkButton 形态重刷 accent
  文字）——本库闭包槽自由面：调用方可 `ui.button`/自绘/accent 文字
  钮，点击不自动关层（官方语义）
- 官方 Closing 事件可取消关闭（args.Cancel）——本库不暴露取消语义
  （egui 无事件系统），点关即关
- 官方 IsOpen 默认 false（控件默认隐藏）——本库 `open` 由调用方持，
  语义等价；`IsClosable=false` 形态未做（恒带关闭钮）
- 官方出入场动画无（模板零动效、VSM useTransitions=false；设计页只
  要求不闪现防光敏）——本库不做；Motion 页 Direct Entrance 167ms
  档位留档备将来
- 同层 painter 按插入序叠绘：同一 Ui 上先渲染的子内容会被后画的底色
  覆盖——横排手绘底色的控件若含子 Ui 槽位（如动作钮），子 Ui 须置于
  本体绘制块之后；纵向自然高用 `Shape::Noop` 占位回填手法（Frame::show
  同源）——底色先占插入序、内容流后渲染、高度由内容自然决定

## 验收标准

- **断言**：开合（`open=false` 本体不渲染——固定名「信息条」查询通道 + 布局
  塌回；点关闭钮置 false）；关闭钮交互（label「关闭」命中、Role::Button、聚焦
  直连 + Enter 键盘提交白得）；动作钮闭包渲染/点击生效/None 无动作区；Title
  可选（段级 a11y 节点通道——Title/Message 各一 hover 级节点）；规格值（本体
  高 48 恒等、关闭钮 38×38、图标盘径 16 具名常量兜底）；四档底色 + 语义色 +
  `text_inverse` 断言表逐字（tests/palette.rs）；icons 码位（`ERROR=E783` 红先
  真新增 + 三枚现役复用核对）；换向（宽窗横排段 rect.top 相等 / 窄窗纵排各占
  一行——段节点 rect 对比）；全套绿门槛
- **快照**：11 张（dark informational/success/warning/error/closed-hover/
  closed-pressed/closed-focused/with-title-action/narrow-vertical + light
  informational/error）裸跑绿
- **agent 读图**：11 张逐张（载体逐判据点名）——四档底色带色相差 + 盘色区分 +
  反色字形可辨（替换形判可辨/位置/颜色不判字形形状；Informational 盘 dark 收敛
  accent 对比弱于官方亮变体系勿误报）、关闭钮 hover/pressed 档底色差、关闭钮
  焦点环醒目、双段+动作钮 accent 形态、纵向三行布局、圆角 4 与边框、深浅对比
- **人验收**：demo 实机四档切换、关闭塌回、动作钮反馈、窄窗缩放换向、深浅切换
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
