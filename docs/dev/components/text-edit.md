# text_edit / text_edit_with_hint

## 用途

单行文本输入：表单字段、行内编辑。占位文本在缓冲空时显示；聚焦出现底边
accent 下划线；输入非空且聚焦时右缘出现清除按钮。Enter 丢焦点（egui 内建，
提交判定用 `lost_focus()`）；多行/密码本库暂未封装（egui 原生可用）。

## 规格

- 高 32px、圆角 `CORNER_CONTROL`、内边距 x=10/y=5（清除按钮可见时右缘让位
  10+30=40，文本区收缩）、边框全态 1px `border_default`；宽度默认 egui
  `text_edit_width`(280)
- 状态档（判定顺序 disabled → 聚焦 → rest/hover）：rest/hover 同形（底
  `input_bg` 恒定、hover 无视觉变化）；聚焦
  底边 accent `FOCUS_UNDERLINE_HEIGHT`(2px) 自绘下划线（官方聚焦厚度
  1,1,1,2 的落法，边框刷 `TextControlElevationBorderFocusedBrush` 底边
  accent）；disabled 走框架 alpha + 键入文字 `text_muted`
- 文字/hint：键入 `text_primary`（theme 槽位）、hint `text_secondary`
  （真源 = install_styles `weak_text_color`；官方 placeholder 三态同
  TextFillColorSecondary）；hint 无 per-instance 通道（见坑注）
- 选区底 `accent`、选中文字 `accent_fg`、光标 1px `accent`（全局槽位，
  style.md 槽位映射）
- 清除按钮：出现条件=可编辑+聚焦+非空，可见时文本区右缘让位 40px；按钮区
  30px、字形 U+E894（Clear）字号 `CLEAR_BUTTON_GLYPH_SIZE`(12)、hover 底
  `hover_bg`、字形色 `text_secondary`；点击分流于 TextEdit 自身命中区
  （不建可点 widget，egui SurrenderFocusOn::Clicks 约束——见坑注）清空且
  焦点留在框内；无障碍经同矩形 `Sense::hover` 子节点 labeled「清除」
  （不进 tab 序）。让位几何自证不压字：文本区右界（框右 −40px）恒比按钮
  左界（框右 −34px）靠左 6px，文本任意长不进按钮区

## 使用的 token 与常量

token：`input_bg`、`border_default`、`accent`、`accent_fg`、
`text_primary`、`text_secondary`、`text_muted`、`hover_bg`、
`CORNER_CONTROL`、`FONT_SIZE_BODY`。（无 `pressed_bg`——本控件无 pressed 档。）

组件专有常量（住 src/widgets/text_edit.rs 旁）：`TEXT_BOX_HEIGHT = 32.0`、
`TEXT_BOX_MARGIN_X = 10.0`、`TEXT_BOX_MARGIN_Y = 5.0`、
`CLEAR_BUTTON_WIDTH = 30.0`、`CLEAR_BUTTON_INSET_Y = 4.0`（官方
`TextBoxInnerButtonMargin` 0,4,4,4 口径）、`CLEAR_BUTTON_GLYPH_SIZE = 12.0`、
`FOCUS_UNDERLINE_HEIGHT = 2.0`。

## 坑注

- hint 色真源 = install_styles 的 `weak_text_color`（`text_secondary`）——
  egui 对 hint 文本色无 per-instance 通道（atom 无 fallback 色，主题层在
  atom 构造期写死，`text_color()` 不影响 hint）；键入文本色走 theme 的
  inactive fg_stroke（`text_primary`），disabled 时组件显式
  `.text_color(text_muted)`
- disabled+空态的 hint 呈 `text_secondary` × 框架淡化（≈50% alpha），非
  `text_muted`、非官方 TextFillColorDisabled 档——egui 通道所限，读图偏差
  可接受（2026-11-17 记录）
- 清除按钮点击分流于 TextEdit 自身命中区（不建独立可点 widget）：egui 默认
  `SurrenderFocusOn::Clicks` 下，独立按钮点击会让 TextEdit 被框架主动交出
  焦点（下划线闪灭 + `lost_focus()` 假触发）。分流 gate 为**手势锁存**：
  锁存值=指针按住本框前按钮已可见（按住期间冻结写入，防 settle 中途按钮
  出现污染）——未聚焦框首点按钮区只落光标（官方语义），已聚焦框按钮区点击
  当帧清空。帧首聚焦预查版挡不住隔帧真实点击（按下帧授焦、释放帧预查已见
  聚焦 → 误清，2026-11-17 实测打回修订）
- 聚焦底边下划线是自绘覆盖层，不是 Frame stroke（egui Frame 无底边独立
  描边）；官方底边为 accent→ControlStroke 渐变（2px 内不可辨），本库收敛
  为纯 accent。官方聚焦底色档 `ControlFillColorInputActive`（深色微亮于
  rest）收敛为恒 `input_bg`
- egui theme 的 Active 态边框槽位是 `visuals.selection.stroke`（一槽两用：
  Active 边框 + 选中文本色）——本组件经 builder.frame 整只换框绕开该槽，
  selection.stroke 只承担选中文本色职责
- 字号：官方控件字号 ControlContentThemeFontSize=15，本库沿字阶 ramp
  Body=14——ramp 层决策不因单控件翻（2026-11-17 记录）
- disabled 双重弱化：正文见 indicator.rs `DISABLED_ALPHA` 常量旁（本页坑注
  同 check_box；TextBox 自身不设 DISABLED_ALPHA，仅吃框架层）

## 验收标准

见 change `40-acceptance.md`（快照矩阵：dark×8 态 + light×4 态 = 12 张）。
