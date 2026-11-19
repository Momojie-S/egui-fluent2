# flyout / menu_flyout（含 menu_item / menu_item_accelerator / menu_separator）

## 用途

flyout：任意内容弹层（轻量非模态，light dismiss——点外部/Escape 关）；
menu_flyout：菜单弹层（点任意处关，项点执行即关）。ComboBox 等下游组件
踩 flyout 容器。ContentDialog 已独立封装（egui modal 层直建、不走本容器，
见 content-dialog.md）；子菜单暂未封装。

## 规格

- 容器（两容器同构）：底 `layer_bg`、边框 1px `border_default`、圆角
  `CORNER_WINDOW`(8)、无阴影；flyout 内容 padding 15/16/17/16（上右下左，
  官方栅格）、内容最小宽 96（官方 96 为 presenter 总宽含 padding，封装施加
  在内容层，实际总宽 ≥130）；menu presenter padding 上 2 下 2、内容**固定宽
  96**（`set_width`，总宽 98 ≈ 官方 MinWidth 96；布局非 justified）、
  项距 4px（item margin 上下 2+2 承担，内容 `item_spacing.y = 0`）
- 定位：锚件下方始端（BOTTOM_START）+ 自动翻屏，gap 0
- 关闭：flyout=点外/Escape（层内不关）；menu=点任意处（项点执行即关）；
  层外控件点击=关层且该控件照常触发（egui 无层外点击吸收，坑注）；
  弹层覆盖区点击被弹层吞掉（不关层不落下层）
- menu_item：padding 11,8,11,9 + margin 4,2,4,2、圆角 `CORNER_CONTROL`、
  自然高 ≈33；文本 `text_primary`；hover 底 `hover_bg`、pressed 底
  `pressed_bg`；focused 焦点环（`has_focus()` → `paint_focus_ring`
  Outside，style.md 总则——键盘导航必然运行态）；disabled 文字 `text_muted`；
  **沟宽 inset**：item 块 88 宽（96 − 横向 margin 4×2）浮于容器内、命中区
  不含沟与项间空档（点沟/空档=点容器=关层）；`Sense::click()`（可点 +
  可被方向键聚焦）；Response rect = item 本体
- menu_item_accelerator：no-wrap 手绘两列（文本列左 + margin 24 + 加速键列
  右对齐）`text_secondary`、margin 24,4,0,0；**溢出裁剪**——横向预算
  （本体 88 − padding 22 = 66）超支时文本列裁剪、加速键列恒完整（官方
  TextTrimming=Clip 对齐）
- menu_separator：1px `border_strong`、**全宽通边**（egui 直接 allocate
  容器宽——官方 −4 负 padding 在本布局下无操作，坑注）；纵向前后各
  `add_space(1.0)`——项↔分隔线间隙 3px

## 使用的 token 与常量

token：`layer_bg`、`border_default`、`border_strong`、`text_primary`、
`text_secondary`、`text_muted`、`hover_bg`、`pressed_bg`、`CORNER_WINDOW`、
`CORNER_CONTROL`。

组件专有常量（住 src/widgets/popup.rs 旁，八个）：`FLYOUT_PADDING`、
`FLYOUT_MIN_WIDTH`、`MENU_PRESENTER_PADDING`、`MENU_ITEM_PADDING`、
`MENU_ITEM_MARGIN`、`MENU_ACCELERATOR_MARGIN`、`MENU_SEPARATOR_HEIGHT`、
`POPUP_GAP`（=0）。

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
  #0F000000）——两者同性质，本库分别以 `border_default` / `border_strong`
  实色承担，弹层轮廓与分隔线比官方略重
- 弹层阴影已清零（`popup_shadow = NONE`，install_styles）——本库层级=
  色块差+描边，勿给弹层加回阴影
- gap=0：官方弹层与锚件间距无数值出处，取 egui menu 先例 0 紧贴
- `FLYOUT_MIN_WIDTH`（96）两容器共用同一官方数值（FlyoutThemeMinWidth）、
  方向随容器：flyout 作内容下限（`set_min_width`）、menu 作固定宽
  （`set_width` = min = max）——常量名作双向值源，勿按名字误会方向
- 弹层至少两帧可见（首帧 sizing pass 不可见，egui 框架事实）；关闭当帧弹层
  仍渲染（show 先渲染后判关，a11y 树仍含层内容）——测试统一「开 → run()
  收敛 → 断言/快照」时序，关闭类断言统一双帧推进 `run(); run()`
- 弹层内容含 TextEdit 时按 Escape 关层（TextEdit 不消费 Escape）——与 WinUI
  light dismiss 行为一致
- accelerator 文本色 enabled 档恒 `text_secondary`：官方
  MenuFlyoutItemKeyboardAcceleratorTextForeground* 含 Pressed→Tertiary 变体，
  本库 pressed 档不随动；disabled 档随主文本 `text_muted`（官方 Disabled
  色直译）
- accelerator 行溢出裁剪：官方 presenter MinWidth 96 是**下限**、遇长加速键
  串自动加宽；本库 menu 内容固定宽 96（窄条稳定性）——现实加速键串在该宽度
  下横向预算必超支（内置字体快照环境实测：文本 ≈21 + 列距 24 + 加速键 ≈38 =
  82.7 > 行内预算 66，文本列裁至残迹 ≈4px、基准图为替换字形左缘一条竖痕），
  钉死文本列裁剪、加速键列恒完整（官方 TextTrimming=Clip 对齐）——长串文本
  被截是本库与官方的可见行为差异
- accelerator 文本列裁剪需显式零宽守卫：egui Painter 的 clip rect 零宽时仍判
  相交，直接画会渗出字形边缘细缝——文本列宽算出 0 时须整列不画
  （`with_clip_rect` 语义不可依赖，实现期实测）
- 分隔线全宽通边：官方 `Margin::symmetric(-4,1)` 负横向 padding 是 XAML
  「抵消 item margin」手段，egui 等价实现为直接 allocate 容器全宽（96）——
  −4 在本布局下无操作，常量不设；纵向前后各 1px = 官方
  MenuFlyoutSeparatorThemePadding 纵向半边的直译（项↔分隔线 3px = item
  margin 2 + sep padding 1）
- 菜单图标列与无图标占位 28px 未实现——全无图标菜单不受影响；混排图标
  场景落地时需补占位栅格（官方 "28,0,0,0"）
- egui Menu kind 层内方向键导航/Escape 为 egui 内建，本封装不重复实现

## 验收标准

- **断言**：flyout 开关（`*open=true` 层渲染可查、Escape 后关且层消失）；menu
  项点动作（点击 `clicked()` 真 + 层自动关）；层外/覆盖区点击语义（flyout 开时
  点层外按钮 → 关层**且该按钮照常触发**；点弹层覆盖区按钮位 → 不关层不触发，
  Escape 关层后同位点击触发）；`layer_bg` 断言表（tests/palette.rs 全绿）；
  Escape 关 menu 层 + 点层内非项区域关层（CloseOnClick 口径）；全套绿门槛
- **快照**：12 张（flyout dark/light closed+open；menu dark open/item-hover/
  pressed/focused/disabled/rich + light open/rich——menu 不设 closed 张目，
  两容器 closed 基准恒等由 flyout-dark-closed 承载）裸跑绿
- **agent 读图**：12 张逐张——layer_bg 与窗底层级差可辨、容器 8 圆角、item
  hover/pressed 档且 **dark 侧相对 layer_bg 为提亮方向**（官方 Subtle 白叠加
  语义，不得呈反向暗块）、disabled 文字 `text_muted`、item 高亮块与容器边
  4px 沟宽、accelerator 列右对齐且不换行无叠印（溢出侧文本列裁剪、加速键列
  完整——rich 快照中长标签被预算全裁为预期形态勿报假阳性）、分隔线全宽通边、
  无阴影、弹层窄条不横贯窗口不翻屏、键盘聚焦 item 有焦点环
- **人验收**：demo 实机 flyout 开关/层内交互、层外点击关层且控件触发、覆盖区
  吞击、菜单项 hover/pressed 手感/键盘导航焦点环/disabled 呈现/点击关层
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
