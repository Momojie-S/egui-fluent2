# PasswordLineEdit（password_edit）

## 用途

密码输入框（WinUI 3 `PasswordBox` 直译）：密码/敏感文本输入——圆点掩码 +
显隐钮（按住临时显明文；聚焦后键入内容才出现）。text_edit 家族成员（与
text_edit / text_edit_with_hint / multiline_text_edit 同住
src/widgets/text_edit.rs；官方 PasswordBox 与 TextBox 同源同刷——框体系
全复用单行现役档）。

## 规格

- 框体系全复用单行现役档（PW-5 零新增）：高 32px、圆角 `CORNER_CONTROL`、
  1px `border_default`、`input_bg` 底、聚焦底边 accent 2px 下划线、disabled
  `text_muted`；宽度默认 egui `text_edit_width`(280)
- 掩码（PW-4）：egui `TextEdit::password()` 原生圆点（掩码通道零成本）
- 显隐钮（PW-2）：右缘 34px 区（`REVEAL_BUTTON_WIDTH` 34——官方 RevealButton
  MinWidth，≠ clear 的 30）、字形 `REVEAL`(E052 RedEye) 12px
  （`REVEAL_BUTTON_GLYPH_SIZE`）、inset 右 0 / 上下 4
  （`REVEAL_BUTTON_INSET_Y`——官方 HelperButtonThemePadding 右负 margin 无
  egui 载体收敛）；可见时文本区右让位 10+34=44
- **显隐钮可见性**（官方 `CanInvokeRevealButton` 直译）：可编辑 + 聚焦 +
  **本次聚焦期间发生过由输入造成的「从空变为非空」且当前非空** + **框宽
  大于 5 倍字号**（宽度位同单行清除钮）。空框聚焦不出钮；预填密码后聚焦
  不出钮；聚焦后在非空内容上继续键入不出钮；聚焦期间由调用方填入内容
  （包括调用方先填入、同一帧内用户又接着键入）也不出钮；失焦后重新聚焦
  不再出钮，除非清空重输。官方内容位在获得焦点时清零、内容从空变为非空
  时置位、内容变空时清零——本库同序（先处理获得焦点，再处理内容变化），
  置位只认输入事件，与官方一致
- **交互契约（PW-1 🔁 释放写回）**：按住显隐钮（无论持久态如何）临时显
  明文，释放 → 复掩码 + **强制写回 `*reveal_visible = false`**（官方正源
  释放复位 unchecked 直译）。状态矩阵：

  | 态 | `reveal_visible`（调用方持） | 显示 |
  |---|---|---|
  | rest | true（调用方显式置） | 明文持续（持久档） |
  | rest | false | 掩码 |
  | 按住 | 不读不写（临时覆盖） | 明文 |
  | 释放瞬间 | **强制写回 false** | 复掩码 |

  持久明文只能由调用方显式置 true；按住释放即被复位（预置 true 一并复位），
  复开须调用方重新置 true。非按钮区点击（落光标等）不动该值
- 显隐钮色档（PW-3）：rest 字形 `text_secondary` 底透明 / hover 字形
  `accent` **无底** / pressed 底 `accent` + 字形 `accent_fg` / disabled 整钮
  不画（官方 Opacity→0 直译——`enabled` 谓词已含）
- 点击分流：清除钮「案 B」手法整套迁移（点击命中区是 TextEdit 自身，不建
  独立可点 widget；gate 锁存防未聚焦首点误触发——按住本身是被检测手势，
  锁存必需）
- a11y：本体 = egui TextEdit 自身节点（掩码档 role `PasswordInput`——官方
  Edit+IsPassword 直译）；显隐钮子节点 labeled「显示密码」（官方自动化名
  默认本地化 "Show Password" 语义直译；不进 tab 序）
- `Response` 信号全透传 text_edit 面（`changed()` / `lost_focus()` 等）

## 使用的 token 与常量

token：`input_bg`、`border_default`、`accent`、`accent_fg`、
`text_secondary`、`text_muted`、`CORNER_CONTROL`。

组件专有常量（住 src/widgets/text_edit.rs 旁，与单行版共享
`TEXT_BOX_HEIGHT`/`TEXT_BOX_MARGIN_X`/`TEXT_BOX_MARGIN_Y`/
`FOCUS_UNDERLINE_HEIGHT`）：`REVEAL_BUTTON_WIDTH = 34.0`、
`REVEAL_BUTTON_INSET_Y = 4.0`、`REVEAL_BUTTON_GLYPH_SIZE = 12.0`。

## 坑注

- **写回载体是 press-release 手势边沿，不是 `clicked()`**（2026-11-20 实测
  踩坑）：egui click 有 `max_click_duration`(0.8s) 时长窗，长按——显隐手势
  的常态——释放超窗不判 click（kittest 默认 dt=1/4s 逐帧实测实锤：长按两帧
  后释放 `clicked()==false`）。契约按「上帧按住（gate 过滤）+ 本帧
  `any_released()` + 释放点在钮区」实现（官方 IsPressed 监听对位）
- **亚帧点击边沿（r1-M2 申报）**：按下与释放落在同帧输入包内时（亚帧间隔
  的机速点击），帧末按住旗标已清 → 按住临档全程 false → **不临时显明文、
  也不写回**；官方该情形释放复位 unchecked（映射本库即应写回 false）——
  边沿分叉申报。人手速度下 press 与 release 几乎必隔帧（60fps 下 <16ms
  点击罕见），实际影响趋零，不改行为。同族边沿：释放帧若尾随移动事件，
  `latest_pos()` 取末事件位，理论上可偏出钮区漏写回
- **掩码态 1 帧延迟**：掩码 flag 须在 TextEdit 构造前定，按住临档读上帧
  锁存（家族 hover 预读同构）——按住显明文晚一帧、释放复掩码晚一帧；
  视觉（钮底/字形色）用本帧判定零延迟
- **按钮 rest 字形避 OS 黑字形怪癖**（research 勘误注 10）：OS themeres 的
  `TextControlButtonForeground` 恒 ChromeBlackMedium（#CC000000 黑）——dark
  主题按 OS 资源直译会得黑字形叠深底（代际差异），取 `text_secondary`
  （clear 钮先例）
- **hover 无底与 clear 钮分叉**：官方密码钮 hover 只有字形变 accent；clear
  钮 hover 有 `hover_bg` 底——同家族两语义，勿互抄
- **pressed accent 底档只进密码框**：text_edit 家族首个 accent 底档（官方
  pressed bg=accent + fg=ChromeWhite 直译）——清除钮不得扩散此档（PW-3
  防扩散注记）
- **a11y 角色随掩码态翻转**：egui 的 role 绑定 `password()` 旗标——掩码档
  `PasswordInput`、明文档 `TextInput`（官方 peer 恒 Edit+IsPassword 的偏离，
  egui 通道所限）；kittest 查询按档位选角色
- **指针滑出即复掩码**：按住期间指针滑出钮区，`pressed_in_zone` 失真 →
  次帧复掩码且释放不写回（官方 capture 到 release 才复位的偏离——本库
  从严：滑出手势不 clobber 持久档）
- **官方 ● 掩码字符**：默认 ● 的正源在官方控件类源码
  （`PasswordBox.cpp` 初始化处的 `AppendChar(0x25CF); // BlackCircle`）；
  本库用 egui 原生圆点直用（不自绘）
- **RevealButton 字形确认 E052**（research 勘误注 2）：passwordbox
  generic.xaml `Text="&#xE052;"`（Segoe Fluent Icons 名 RedEye）；qfw 的
  FIF.VIEW 是 SVG 资源非码位，勿对照错源
- **不设防项**（差异申报）：IME 禁用 / InputScope（Password/NumericPin 限）
  / 右键菜单剪贴板语义均无 per-widget 通道（官方有）；**Alt+F8 无障碍显隐**
  不做（库无全局快捷键基建，调用方自接——官方 KeyDown Menu+F8 语义留档）
- **文本垂直居中**（迭代㉙）：与 text_edit 单行底座同款
  `.align(LEFT_CENTER)`——载体差异坑注同源见
  [text-edit.md](text-edit.md)（官方无居中档、本库直取观感；非标准高下
  分叉——官方加高仍贴顶、本库居中）
- **宽度变体 `password_edit_with_width`**（迭代㉙）：主函数全参 +
  width 尾追，语义 = 主函数 + `desired_width(width)` 单点覆盖；width
  = egui 直传无下限钳制（家族口径同源见 text-edit.md 宽度通道坑注；
  min_size (0,32) 不顶开直传值，reveal 44 让位下窄框文本区收缩）
- **内容位为什么这样读**：官方源码置位那一段字面写的是「为空就置位」，
  与同一处的注释「从空变为非空」相反。在用户输入这条路径上，那段读到
  的「为空」是内容变更**前**的状态——`IsEmpty()` 读的是上一次内容同步时
  记下的长度，长度要到变更之后才更新；同一函数尾部再读一次，读到的才
  是变更后的状态。本库照注释与官方文档的语义实现：先记下本帧调用开始
  时文本是否为空（对照官方变更前的状态），画完文本框后再看调用结束时
  文本是否为空与变更是否来自输入事件——调用开始时空、结束时非空且变更
  来自输入事件就置位，结束时空就清零
- **内容变化只认输入事件**：调用开始时先读空判，天然把「调用方在两帧
  之间改写文本」与「用户输入造成的变更」分开——调用方在两帧之间填入
  内容时，本帧调用开始时文本已经非空，不论本帧有没有用户输入都不置位；
  调用方清空文本时，调用开始时文本已空，用户后续键入（无论隔帧还是同
  帧）都能置位。本库再叠一层 `Response::changed()` 门控，与官方只认用户
  输入对齐，也为将来 egui 内部变更留一层防御（官方程序设置 `Password`
  属性时内容回调到达之前长度已经更新，不置位，属读档推断）。可观察的
  结果：聚焦期间由调用方把空密码填成非空（例如自动填充到一个已聚焦的
  空密码框），钮不出现；即使同一帧内用户接着键入，钮也不出现；控件首
  次出现的那一帧就带着焦点、文本已非空，钮也不出现。调用方清空文本之
  后用户再键入，钮照常出现。`changed()` 在 egui 文本框里只在处理输入事
  件时置位，点击框内移动光标不置位；没改动文本的退格或 Delete 也会置
  位，本库的判定同时要求「调用开始时为空、结束时非空」，不受影响
- **一帧里两个输入事件先删空再键入时与官方不同**（载体差异，如实申报）：
  状态机每帧末转移一次，官方每次内容变化回调一次。如果同一帧内先后有
  两个输入事件（先删空、再键入），调用开始时与结束时文本都非空，本库
  不置位、钮不出现——官方会在「再键入」那次回调里置位。这属极罕见的
  边界情形
- **窗口切到后台再切回，钮不消失**（载体差异，如实申报）：egui 的控件焦点
  不随窗口焦点走，窗口往返期间本库的钮保持不动。官方失焦即清位，切回后
  钮不再出现。这是 egui 的有意设计（用户离开窗口再回来，控件状态不被
  打断），本库不另加处理
- **辅助技术直接设值被当成用户输入**（读档推断，如实申报）：egui 把辅助
  技术发来的文本设值归进 `changed()` 路径，本库会按用户输入对待、可能
  出钮。官方按读档推断只认用户输入，若系统屏幕阅读器或自动化工具通过
  无障碍接口把空密码框填成非空，本库可能比官方多出一个显隐钮

## 验收标准

- **断言**：`REVEAL` == '\u{E052}'；显隐钮几何（宽 34 / 右缘贴框 / 上下
  inset 4——经节点 rect 对框 rect）；label「显示密码」（get_by_label）；
  可见性谓词（未聚焦无钮 / 空框聚焦无钮 / 聚焦后键入出钮 / 删空无钮 / 再键入
  出钮 / 预填后聚焦无钮、续键仍无钮、删空重键出钮 / 聚焦期间调用方改写不出
  钮、改写后续键仍不出钮、调用方填入与键入同帧不出钮、调用方清空后隔帧或
  同帧重键出钮 / 未聚焦空框中键粘贴出钮（先清零后置位）/ 键入出钮后失焦
  再聚焦无钮；框宽 70 键入后无钮、71 有钮）；
  按住期间不写回、**释放写回 false（预置 true 契约）**；gate 未聚焦首点
  不写回不改文本；非按钮区点击不写回；按住帧与掩码帧文本区像素差分 >0
  （明文 vs 圆点层1锚）；REVEAL_BUTTON_WIDTH/INSET 逐值钉定在
  tests/text_edit.rs（显隐钮几何断言，经节点 rect——r1-M3 正名；palette.rs
  48 行表只收颜色 token）；按住、滑出两组的摆拍是空框聚焦后键入（预填后
  聚焦拍不到钮）；全套绿门槛
- **快照**：dark 五档——掩码 / 明文 / 按住（空框聚焦后键入「密码123」
  摆拍）/ 预填后聚焦（无钮）/ 窄框 64 键入后（无钮）；图标为替换形，
  判位置与命中区不判字形
- **agent 读图**：掩码圆点形态、显隐钮辨识（替换形同口径）、明文档与
  掩码档可辨、深浅对比
- **人验收**：按住显隐手感（截图截不出的部分）

迭代㉙增补（tests/text_edit_width.rs——①③ 归本页测试面）：

- **断言**：`password_edit_with_width(ui, text, hint, &mut
  reveal_visible, 150.0)` 返回 rect 宽 == 150.0（单行族同口径——单行
  返回 rect = 框外沿 == 直传值，无 +2）；③ 垂直居中无独立断言（调参/
  观感类——password 快照 5 张重生成随单行族核对）
- **agent 读图**：掩码 / 明文 / 按住 / 预填后聚焦 / 窄框 64 键入后五档
  文字居中观感（随 text-edit 族读图把关）

权威全文：badge-hyperlink-password change `20-hyperlink-password.md`
（.temp 过程档案，清理后以本节为准）。
