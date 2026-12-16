# text_edit / text_edit_with_hint / text_edit_with_width /
multiline_text_edit / multiline_text_edit_with_width

## 用途

文本框（WinUI 3 TextBox 直译——官方 TextBox 是单行/多行一体的控件，
单模板视觉链零差异）。五函数：

- `text_edit` / `text_edit_with_hint`——**单行**：表单字段、行内
  编辑。占位文本在缓冲空时显示（hint 变体同主函数垂直居中对齐）；
  聚焦出现底边 accent 下划线；输入非空、聚焦、且框宽大于 5 倍字号时
  右缘出现清除按钮。Enter 丢焦点（egui 内建，提交判定用 `lost_focus()`）
- `text_edit_with_width`——单行宽度变体：主函数全参 + `width` 尾追
  （家族变体函数直排惯例），语义 = 主函数 + `desired_width(width)`
  单点覆盖；`width` = egui `desired_width` 直传、无下限钳制
- `multiline_text_edit`——**多行**：段落/正文/备注编辑（hosts 条目
  正文编辑器等常驻编辑区场景）。默认撑满可用宽（迭代㉙——载体有意
  偏离，见规格与坑注）。Enter 换行不丢焦、高度随内容自适应 +
  `max_height` 封顶滚动、无清除钮（官方多行恒无）、高度变化
  100ms 插值动画（官方多行专有直译）
- `multiline_text_edit_with_width`——多行宽度变体（主函数全参 +
  `width` 尾追）：不撑满、按传入宽定宽

家族成员同住 src/widgets/text_edit.rs、另立组件页：`password_edit`
（密码——圆点掩码 + 显隐钮，[password-edit.md](password-edit.md)）与
`search_line_edit`（搜索——右缘双钮并列 + 搜索提交信号面，
[search-line-edit.md](search-line-edit.md)）；两者框体系全复用本页单行
现役档（宽度变体同口径）。

## 规格

- 高 32px、圆角 `CORNER_CONTROL`、内边距 x=10/y=5（清除按钮可见时右缘让位
  10+30=40，文本区收缩）、边框全态 1px `border_default`；文字**垂直居中**
  （`Align2::LEFT_CENTER`——官方无居中机制档，本库直取观感对齐官方 32 高
  的居中观感，载体差异见坑注）；宽度默认 egui `text_edit_width`(280)、
  `text_edit_with_width` 以 `desired_width(width)` 单点覆盖（直传无下限
  钳制——退化/零宽随 egui 载体语义）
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
- 清除按钮：出现条件=可编辑+聚焦+非空+**框宽大于 5 倍字号**（官方
  `CanInvokeDeleteButton` 与 `ArrangeOverride` 宽度位直译：框宽须**严格
  大于**正文字号 × `BUTTON_MIN_WIDTH_EM`，默认字号 14 下即大于 70、等于
  不算；宽度位读上一帧实测框宽，见坑注），可见时文本区右缘让位 40px；按钮区
  30px、字形 U+E894（Clear）字号 `CLEAR_BUTTON_GLYPH_SIZE`(12)、hover 底
  `hover_bg`、字形色 `text_secondary`；点击分流于 TextEdit 自身命中区
  （不建可点 widget，egui SurrenderFocusOn::Clicks 约束——见坑注）清空且
  焦点留在框内；无障碍经同矩形 `Sense::hover` 子节点 labeled「清除」
  （不进 tab 序）。让位几何自证不压字：文本区右界（框右 −40px）恒比按钮
  左界（框右 −34px）靠左 6px，文本任意长不进按钮区

### 多行（multiline_text_edit）

- 视觉链与单行逐项同（官方单模板实证）：`input_bg` 底 + 1px
  `border_default` + `CORNER_CONTROL` 圆角 + 聚焦 accent 2px 底边
  下划线 + hint + disabled `text_muted`；文字顶左对齐（多行无垂直
  居中档——官方多行同模板无档）
- **默认宽 = 撑满可用宽**（迭代㉙ 视觉破坏性变更——签名不变）：内部
  显式 `desired_width(ui.available_width())`。归因 = **载体有意偏离**：
  egui 0.38 builder 的 desired_width 缺省无多行分支（builder.rs:580-584），
  `TextEdit::multiline` 缺省同单行一样吃 `text_edit_width`(280)——「撑满」
  非 egui 缺省语义，是本库依据场景预期（多行编辑器撑满）+ XAML 布局缺省
  HorizontalAlignment.Stretch 同向作出的偏离；`multiline_text_edit_with_width`
  按传入宽定宽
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
`FOCUS_UNDERLINE_HEIGHT = 2.0`、`BUTTON_MIN_WIDTH_EM = 5.0`（按钮显示的最小
框宽 = 5 倍字号；字号基准是运行时读的正文字号 `TextStyle::Body`，默认 14；
私有常量）；多行私有：`MULTILINE_HEIGHT_ANIM_SECS = 0.100`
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
- 字号：官方控件字号 `ControlContentThemeFontSize`=14（通用模板三个主题
  字典同值），本库字阶 ramp Body=14 与之同值（ramp 层口径见 style.md）。
  按钮显示门槛的「5 倍字号」量的就是这一档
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
- **宽度通道（迭代㉙）**：`_with_width` 变体 = 主函数 + `desired_width`
  单点覆盖，`width` 直传 egui、**无下限钳制**（退化/零宽随载体语义，
  不做防御）；返回 rect 口径分叉——单行框画在 builder 内（无外挂
  Frame），desired_width 分配即框外沿 == 直传值（无 +2）；多行返回
  rect = Frame 外沿含 stroke 每侧 1px（desired_width 只定视口宽），
  变体传值 ≤ 内容可用宽（不出滚动条态 = available − 2）不触发
  at_most 钳制故 +2，默认撑满 desired(available) 触发钳制、外沿加回
  恰 == available（同一函数两分支两值——tests/text_edit_width.rs 口径）
- **多行默认撑满为载体有意偏离 + 破坏性申报**：egui 缺省同吃
  `text_edit_width`(280)（desired_width 缺省无多行分支），撑满是本库
  场景预期决策非缺省语义——默认宽 280 → 撑满为视觉破坏性变更，
  README 申报位（迭代㉙）
- **单行垂直居中载体差异（迭代㉙）**：官方无「单行 = 垂直居中」机制
  档（模板零 VerticalContentAlignment 绑定、官方文档明文缺省 Top——
  32 高标准框的居中观感来自 padding(10,5,6,6) + 行盒 leading 巧合），
  本库 `Align2::LEFT_CENTER` 直取观感、不追机制；**非标准高下行为
  分叉**：官方加高仍贴顶、本库加高文本居中——标准 32 高观感一致；
  hint / 光标 / 选区随 align 自动跟随（egui 官方路径零副作用）
- **按钮显示的宽度位晚一帧**：官方在排版阶段当帧量框宽；egui 的让位
  内边距要在构造文本框时给定，那时本帧框宽还不知道——宽度位读上一帧
  实测框宽（帧末写、帧首读），可见性、让位、绘制、点击分流用同一个值。
  两种情形晚一帧：框宽跨过阈值的那一帧（窗口拖宽拖窄）；控件首次出现
  之前就被请求聚焦（首帧还没有框宽可读）。点击与键盘授焦的常规路径
  不受影响——授焦本身晚一帧，与宽度位的滞后并行
- **框宽是整像素，边界无毛刺**：缩放为 1 时 egui 把文本框宽度取整到整
  像素，默认字号下框宽 70 无钮、71 有钮。官方默认最小宽 64
  （`TextControlThemeMinWidth`）小于阈值，即官方最小宽的框也不显示钮；
  本库宽度变体无下限钳制（见宽度通道坑注），窄框同样无钮——钮原本所在
  的位置归文本区，点击它等于点文本
- **框宽刚过阈值时文本区很窄**：门槛只判框宽够不够 5 倍字号，过了就给
  按钮留位置。框宽 71 时文本区宽是单行 19、密码框 15、搜索框为负
  （文字不可见）。官方同样如此——这是门槛语义的直译，不是本库额外的
  行为；需要给文字留空间的调用方把框放宽到明显大于阈值
- **多行框滚动区实例隔离**：内层纵向滚动区的持久 id 由外层自动 id 加
  私有盐 `fluent2_ml_scroll`（`ML_SCROLL_ID_SALT`）派生——同一 ui 里并排
  多个多行框各自持有滚动状态（滚轮只滚命中框），也不触发 egui 的
  ScrollArea ID 冲突警告（gallery 的未封顶 + 封顶 120 双多行框是常驻回归面）。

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
- 多行框实例隔离：同一 ui 两个多行框滚轮只滚命中框（tests/multiline_text_edit.rs
  `two_multiline_boxes_isolate_scroll_state`）；gallery 全图无 ScrollArea 警告
  形状（tests/snapshot.rs `gallery_emits_no_scroll_area_id_clash_warning`）。

宽度通道与居中（迭代㉙，tests/text_edit_width.rs——①④③ 归本页测试面）：

- **断言**：`text_edit_with_width(ui, text, 160.0)` 返回 rect 宽 == 160.0
  （单行返回 rect = 框外沿——框画在 builder 内、desired_width 分配即框
  外沿 == 直传值，无 +2）；`password_edit_with_width(..., 150.0)` 返回
  rect 宽 == 150.0（单行族同口径）；`multiline_text_edit_with_width(...,
  None, 200.0)` 返回 rect 宽 == **202.0**（+2：multiline 返回 rect =
  Frame 外沿含 stroke 每侧 1px，desired_width 只定视口宽）；multiline
  默认撑满（默认态返回 rect 宽 == 闭包内捕获的宿主 `ui.available_width()`
  原样、无 +2——钳制分叉：desired(available) 触发 at_most 钳制、Frame
  外沿恰抵；变体传 200 ≤ available − 2 不触发钳制故 +2——两分支两值勿
  统一）；search 变体双钮 zone 随宽 160 框重算（搜索钮节点 rect 右缘 ==
  框右缘 − 4 同构式——zone 公式从右缘推导、与框宽零耦合）；两常量值
  断言 `ACCENT_HOVER_OPACITY == 0.9` / `ACCENT_PRESSED_OPACITY == 0.8`
  （公开后 tests 直引 crate 根——re-export 可见性同证）；全套绿门槛
- **快照**：单行件族（text-edit 13 + password 5 + search 3 + number-box
  29 + auto-suggest 3）+ ml-edit 11 + smoke 重生成；逐张 diff 核对变化
  原因（单行 = 仅文字垂直位移动、ml = 仅宽度撑满、smoke = 变宽 + 新增
  tooltip 演示行）+ 裸跑两次 byte 级一致
- **agent 读图**：单行件文字垂直居中观感（上下余隙均衡）；单行长文本
  横向滚动形态（滚动中文字仍居中——视口高居中语义）；multiline 撑满
  形态；深浅主题下居中文本基线观感
- **人验收**：单行件居中观感拍板；multiline 撑满观感（demo 实机）

按钮显示门槛（迭代㊼，`src/widgets/text_edit.rs` 模块内单测与
`tests/text_edit.rs`「按钮显示门槛」节）：

- **断言**：宽度判定纯函数——系数 == 5.0，框宽 0 / 64 / 69.99 / 70 判为
  没有空间、70.01 / 280 判为有空间，阈值随字号变（字号 20 时框宽 100
  判为没有空间）；把 `text_edit_with_hint` 放进宽 64 / 70 的子界面内，
  聚焦且非空时查不到「清除」节点（前提：返回 rect 宽 == 子界面宽）；
  子界面宽 71 时查得到；把主题的正文字号改成 20 后，同样放进宽 100 的
  子界面查不到「清除」节点、宽 101 查得到（阈值跟着运行时读的正文字号
  变）；全套绿门槛
- **快照**：`text-edit-dark-narrow-focus-typed`（框宽 64、聚焦有字、右缘
  无钮）；单行既有 12 张不变
- **agent 读图**：窄框框体完整、文字不被钮挤压、右缘无钮
- **人验收**：窄框门槛无实机载体（演示页的文本框不随窗口收缩、保持默认
  宽度 280；系统最小窗宽也不允许把窗口压到能让文本框窄于 70px），由宽度
  断言（窄子界面夹具与宽度变体夹具）、快照
  `text-edit-dark-narrow-focus-typed` 与密码框窄框快照
  `password-dark-narrow-typed` 承担

权威全文：两 change 的 `40-acceptance.md`（.temp 过程档案，清理后以本节
为准）；迭代㉙验收源稿 = 该 change `10-feedback.md` 测试面表。
