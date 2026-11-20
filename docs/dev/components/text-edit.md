# text_edit / text_edit_with_hint / multiline_text_edit

## 用途

文本框（WinUI 3 TextBox 直译——官方 TextBox 是单行/多行一体的控件，
单模板视觉链零差异）。三函数：

- `text_edit` / `text_edit_with_hint`——**单行**：表单字段、行内
  编辑。占位文本在缓冲空时显示；聚焦出现底边 accent 下划线；输入
  非空且聚焦时右缘出现清除按钮。Enter 丢焦点（egui 内建，提交判定
  用 `lost_focus()`）
- `multiline_text_edit`——**多行**：段落/正文/备注编辑（hosts 条目
  正文编辑器等常驻编辑区场景）。Enter 换行不丢焦、高度随内容自适应
  + `max_height` 封顶滚动、无清除钮（官方多行恒无）、高度变化
  100ms 插值动画（官方多行专有直译）

家族成员同住 src/widgets/text_edit.rs、另立组件页：`password_edit`
（密码——圆点掩码 + 显隐钮，[password-edit.md](password-edit.md)）与
`search_line_edit`（搜索——右缘双钮并列 + 搜索提交信号面，
[search-line-edit.md](search-line-edit.md)）；两者框体系全复用本页单行
现役档。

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

### 多行（multiline_text_edit）

- 视觉链与单行逐项同（官方单模板实证）：`input_bg` 底 + 1px
  `border_default` + `CORNER_CONTROL` 圆角 + 聚焦 accent 2px 底边
  下划线 + hint + disabled `text_muted`
- **结构：框 = 视口外沿**——Frame 包外层纵向滚动区 + 内层 TextEdit
  无框（内层带框会在封顶态把边框画进内容自然高底、随内容滚走被
  裁）；margin
  10,5 归属随之转移为内层文本 inset；聚焦下划线画在外层框上，
  **分形态目标**——未封顶画内容自然高底边（与视口底重合）、封顶态
  画视口底缘内缩 1px（官方聚焦线恒在视口底，画内容底会随内容滚走
  不可见）
- 高度 = 内容自然高，两态都套外层滚动区：`max_height = Some(h)`
  封顶 + 内建纵向滚动（光标跟随滚动内建）、`None` 显示高逐帧逼近
  内容自然高（稳定态等同不封顶）；空框地板 = `desired_rows(2)`，
  Fluent 框高实测 34.25（内容自然高 32.25 + 上下边框 2；裸 egui
  默认 desired_rows(4) 当量 63.9 明显高于官方 MinHeight 32——显式
  调档收敛）
- 高度变化 100ms（`MULTILINE_HEIGHT_ANIM_SECS`）Linear 插值动画，
  载体 = 滚动区 max_height 侧显示高（egui min_size 是下限语义不可
  作载体）；四道门槛不动画：首帧 / 变化 <1px / 无焦点（布局性高度
  变化即变——窗宽折行重排等）/ 封顶态
- Enter 插入换行不丢焦（单行版 Enter 丢焦的差异点）；Tab 切焦点；
  粘贴保留换行；折行 Wrap 单档（按可用宽折行）
- disabled 文本呈 `text_muted` 经框架 alpha 的混合档（(muted+底)/2
  当量——单行版「框架 alpha 弱化」家族条同口径）
- a11y：accesskit role = `MultilineTextInput`（与单行 TextInput
  不同）

## 使用的 token 与常量

token：`input_bg`、`border_default`、`accent`、`accent_fg`、
`text_primary`、`text_secondary`、`text_muted`、`hover_bg`、
`CORNER_CONTROL`、`FONT_SIZE_BODY`。（无 `pressed_bg`——本控件无 pressed 档。）

组件专有常量（住 src/widgets/text_edit.rs 旁）：`TEXT_BOX_HEIGHT = 32.0`、
`TEXT_BOX_MARGIN_X = 10.0`、`TEXT_BOX_MARGIN_Y = 5.0`、
`CLEAR_BUTTON_WIDTH = 30.0`、`CLEAR_BUTTON_INSET_Y = 4.0`（官方
`TextBoxInnerButtonMargin` 0,4,4,4 口径）、`CLEAR_BUTTON_GLYPH_SIZE = 12.0`、
`FOCUS_UNDERLINE_HEIGHT = 2.0`；多行私有：`MULTILINE_HEIGHT_ANIM_SECS = 0.100`
（官方 OnSizeChanged Height DoubleAnimation 直译）。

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
- **多行无清除钮**（官方多行恒无）；单行清除钮案 B 手法不迁移
- **NoWrap 换行档后置**：egui `clip_text()` 对 multiline 静默无效、
  `desired_width(INFINITY)` 被可用宽截断——NoWrap 无免费路径，本库
  现役 Wrap 单档；官方 TextWrapping 三成员（NoWrap/Wrap/
  WrapWholeWords；第三档对 TextBox 抛异常）留档
- **多行 id 预查走真实 Id 捕获**：Frame + ScrollArea 双层子 ui 下
  `next_auto_id` ≠ 真实 id（peek 恒 false）——帧首预查/帧末回写走
  真实 Id 捕获表（content_dialog 迭代同款手法）
- **动画帧序**：动画锚（上一稳定高 + 起点高 + 起始时间）帧末回写，
  次帧逼近——插值视觉连续；动画期光标跟随滚动 egui 内建白得（官方
  动画期禁 bring-into-view，本库无禁用面——白得偏离留档）
- **滚动区双前提**：`min_scrolled_height(0)` 压平 egui 64px 默认地板
  + `auto_shrink([true, false])`（横向收缩纵向撑满）——高度动画两向
  有效的前提
- 官方 ScrollBar 链（thumb=ControlStrongFillColorDefault 叠算 dark
  #949495/light #8D8D8D）留档后置——egui 内建滚动条维持家族样式；
  官方 MaxLength 只限键入、egui char_limit 连粘贴截——语义不一致，
  本库不暴露 char_limit 留档
- **家族 API 风格并存**：单行 hint 可选（text_edit / with_hint 两
  函数）、多行 hint 必填（单函数全参——max_height 参数面使两函数
  变体组合爆炸）——同家族两风格并存留档

## 验收标准

单行（text-box 迭代）：

- **断言**：框高 32.0；键入改状态；清除钮生命周期（聚焦+非空在档、点击清空且
  钮消失、失焦/空态查不到）；disabled 不可编辑；install_styles 全局槽位回归
  零漂移（check_box/radio/smoke 既有基准零 diff）；全套绿门槛
- **快照**：12 张（dark×8 = rest-空/rest-有字/hover/focus-空/focus-有字/focus-
  选中/disabled-空/disabled-有字 + light×4）裸跑绿
- **agent 读图**：12 张逐张——下划线只聚焦态有且醒目、hint 可辨不抢戏、清除钮
  让位不压字（长文本核）、disabled 弱化、深浅对比；清除钮字形与 CJK hint 同为
  替换形属预期，判位置不判字形
- **人验收**：实机键入、聚焦下划线、清除按钮行为

多行（multiline-text-edit 迭代）：

- **断言**：Enter 换行不丢焦；高度自适应（None 态随内容长高）；`Some(h)` 封顶
  恒高 + 内层高于视口（滚动能力载体）；高度动画 100ms（增高向插值 + <1px 与
  无焦点两门槛不动画）；disabled 键入不响应 + 文本弱化；hint 走 placeholder
  通道（label 通道不存在）；role = MultilineTextInput；折行差分（窄容器高 >
  宽容器）；多行任何态无清除钮节点；封顶态聚焦下划线钉视口底内侧；全套绿门槛
- **快照**：11 张（dark×7 + light×4，含 focused-scrolled/scrolled/long-line/
  typed 等态）裸跑 byte 级稳定
- **agent 读图**：11 张逐张——视觉链与单行同语言、折行观感、封顶滚动位、
  focused-scrolled 下划线视口底形态、双主题对比度、hint 显示
- **人验收**：hosts 编辑器场景实机——键入流（高度跟随 + 100ms 动画节奏）、
  封顶滚动体验、与单行并排观感一致性拍板

权威全文：两 change 的 `40-acceptance.md`（.temp 过程档案，清理后以本节为准）。
