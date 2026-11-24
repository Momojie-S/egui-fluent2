# editable_combo_box

## 用途

可编辑下拉选择（官方 ComboBox 编辑档 `IsEditable=true` 直译）：关闭态
呈文本框形态，点击文本区进入编辑（全选 + 前缀搜索登记——未命中文本
原样保留，官方 focus 例程无文本覆盖），右缘箭头带展开**全量
项弹层**（键入不过滤），Enter / 失焦提交——命中项集则选中，未命中作为
自定义值提交（选中空出、文本保留）。适合「常用项选择 + 允许项集外自由
输入」场景。

消费指引：纯选择（无自由输入）用 `combo_box`；文本查询 + 键入过滤建议
用 `auto_suggest_box`。本件与 `auto_suggest_box` 是官方两个不同控件
家族：本件选中语义为主体、键入只做文本框内前缀补全、弹层恒全量项；
建议框是文本查询为主体、键入收缩建议子集——两职责不可互代。

值模型（双轨，官方 SelectedItem + Text 直译）：改 `selected` 联动写
`text` 为命中项 label；改 `text` 不联动 `selected`（不一致态由搜索
登记 / 提交收敛——焦点进入编辑不覆盖文本）；自定义值 = `selected`
为 None 且 `text` 非空且不
匹配任何项 label（无第三存储位）。

## 规格

- 几何：本体高 32（`COMBO_HEIGHT`）、最小宽 64（`COMBO_MIN_WIDTH`）、
  圆角 `CORNER_CONTROL`(4)（层开时底部两内角直角——连体前提）；文本
  区内距 `EDITABLE_COMBO_TEXT_MARGIN` = Margin { left: 11, right: 38,
  top: 5, bottom: 6 }（官方 `ComboBoxEditableTextPadding` 直译——左 11
  非 12、右 38 让位箭头带、下 6 非 7）；文本左对齐垂直居中；自然宽 =
  文本内容 + 内距水平和 49 + 描边 2，下限 64；**编辑会话期间宽度冻结**
  （会话起点宽，官方编辑期宽不变直译）
- overlay 带（右缘开层命中区）：视觉带 = 宽 30
  （`EDITABLE_COMBO_OVERLAY_WIDTH`）× 上下右各缩 4
  （`EDITABLE_COMBO_OVERLAY_MARGIN`）＝ [right−34, right−4]×[top+4,
  bottom−4]，圆角 `EDITABLE_COMBO_OVERLAY_CORNER`(4)；命中带 = 右缘起
  34px **全高**（视觉带外扩，与文本区单点分界零重叠）；箭头 glyph
  `CHEVRON_DOWN`（E70D）12px（`COMBO_ARROW_GLYPH_SIZE`）右距 14
  （`COMBO_ARROW_MARGIN_RIGHT`）垂直居中，色恒 `text_secondary`
  （disabled `text_muted`——官方聚焦档与 rest 收敛同值，零视觉开关）
- 三态（单相载体——单行 TextEdit 载体恒在，S0/S1 差异仅在焦点档）：

  | 态 | 构成 | 本体视觉 |
  |---|---|---|
  | S0 关闭未聚焦 | 层关 + 无焦点 | 底 `input_bg`、1px `border_default`；文本 = `text` 缓冲（空时 hint）；**本体无 hover/pressed 档** |
  | S1 关闭聚焦（编辑中） | 层关 + 有焦点 | S0 底面 + caret/选区可见 + accent 2px 底边下划线（`FOCUS_UNDERLINE_HEIGHT` 2、内缩 1px 对齐边框内侧）；**无外扩焦点环**（下划线即聚焦指示）；缓冲非空时 hint 不再显示 |
  | S2 开启 | 层开 + 焦点恒在编辑面 | S1 本体（底部两内角直角）+ 全量项弹层（选中 pill + 命中高亮） |

- overlay 带四档（判定序 = 带悬停/按下先行、按本体焦点二分；带外悬停
  /按下无任何档）：

  | 档 | 底色 |
  |---|---|
  | 带未聚焦 hover / 带聚焦 hover | `hover_bg`（两档同槽——官方两状态实吃同一键） |
  | 带未聚焦 pressed | `pressed_bg` |
  | 带聚焦 pressed | `combo_overlay_focused_pressed_bg`（dark `#2D2F32` / light `#E7E7E7`） |

  带淡入 0.083s（`hover_fade_factor` 单源）。
- 弹层：底 `layer_bg`、边框 1px `border_default`、圆角 `CORNER_WINDOW`
  (8)、内容 margin 上 4 下 4（`COMBO_CONTENT_MARGIN`）、gap 0 贴紧；
  宽 = max(本体宽, `COMBO_POPUP_MIN_WIDTH` 80) + 最长项撑宽链（上限窗
  宽）；高上限 `COMBO_MAX_DROPDOWN_HEIGHT` 504 滚动；弹层项
  `nav_item` = combo_item 绘制全档直引（padding 11,5,11,7 / 沟 5 /
  圆角 3 / 选中 pill 左缘 accent 竖条；项距 4 全由 item margin 承担），
  `Sense::CLICK` 非 focusable（Tab 焦点链不进弹层——焦点恒在编辑面）、
  无焦点环
- 键面与转移：

  | 交互 | 行为 |
  |---|---|
  | 点击文本区 / Tab 聚焦入 | 进编辑：全选 + 前缀搜索登记（命中 → 命中登记 + 补全写回后缀选区，`text` 已等于 label 时连选区设置一并跳过；未命中 → **文本原样保留**——官方 focus 例程无文本覆盖；空白不搜索）+ 会话起点文本登记（还原锚登记不在焦点——官方登记两处为开层帧/选中变化帧） |
  | 点击 overlay 带 | 开合切换（S0 开层 / S2 关层并提交）；开层焦点恒在编辑面；门关时登记还原锚（当前选中索引——门卫防覆盖） |
  | 点击文本区（层开） | 关层 + 提交（与弹层外点击 light dismiss 同规——焦点未移失，提交后留编辑态全选） |
  | 点弹层非项区（gap/沟） | 豁免帧显式重聚焦编辑面（层保持开、可继续导航、Escape 可关——贴官方层内不丢焦，egui 悬置态涌现被接管） |
  | ↓ / ↑（层关，含 Alt+↓ / Alt+↑） | 开层（键通道先聚焦后开层）+ 登记还原锚（同带点击，门卫同） |
  | ↓ / ↑（层开） | 高亮 ±1 **clamp**（0 处 ↑ 不动、尾处 ↓ 不动，不循环不回落）+ 高亮项 label 写回全选 + 滚入视野；**不提交**；起点 = 已有高亮 → 当前选中项索引（选中在项集内）→ 无选中/custom 时索引 -1 起算经钳制 **↓/↑ 均落首项 0** |
  | F4 | 开合切换（关向与 overlay 带同规——提交不还原） |
  | 字符键入 / 粘贴 | 前缀搜索（项文本去前导空格 + 大小写不敏感）+ 命中项整串写回 + **补全后缀成选区**（续键入整段替换）+ 命中登记；**不开层**；层开时命中项高亮（按选中视觉渲染）+ 滚入 |
  | Backspace | **精确匹配**搜索（needle 与 label 全等才登记，无补全写回——防补全「卡住」退格） |
  | Enter | 提交 + 保持编辑态（关层 + 重聚焦 + 全选——官方 commit 不收拢文本框） |
  | Tab（层开） | 关层 + 提交 + 焦点照走（不拦） |
  | Escape（层关） | 还原**门只盖选中轨回退**（门关跳过回退——选中保持）+ **尾段照跑**：文本回写呈现值（选中 label / custom 引用文本 / 无引用清空——键入值丢弃）+ 全选 + 退出编辑（落 S0） |
  | Escape（层开） | 关层 + 还原（门开——锚为无选中时回 custom 引用文本、无引用清空）+ 焦点回编辑面（抑制位防重开刚关的层） |
  | 失焦 | 提交（自家弹层按下帧豁免——点项的 release 帧需弹层在场） |
  | 程序改 `selected` | `text` 同步命中项 label；**nav 槽同步（有效索引登记 / None·无命中清——无条件，官方属性处理器首个动作）**；还原锚门关时登记旧值（官方选中变化帧登记——门开不覆盖）；**有效索引关态触发补 commit（全例程——nav 已登记走选中分支、同值无信号；尾段重置——锚终态关）**；None/无命中不触发（index -1），custom 置位**不登记引用**（退化输入不设防延伸——引用只随自定义值提交登记） |

- 提交例程：nav 已登记且在界 → 选中该项（值变化才置 `selected_changed`，
  并清除 custom 引用）；否则提交文本非空白且 ≠ 焦点期起点文本（防误报
  门——未编辑不误报）且 ≠ custom 引用（引用等值门——custom 提交后无
  编辑再失焦不重发）→ `submitted` 信号 + 兜底精确匹配（命中选中并清除
  custom 引用；未命中 = 自定义值，`selected` 置 None、`text` 保留并登记
  custom 引用）；空白 / 未编辑 / 与引用等值 → 无信号、选中保持。
  **收尾（全部提交路径统一）**：nav 清、层关、`text` 回填**尾段呈现值**
  （选中项 label；无选中 → custom 引用文本，无引用清空——官方
  get_SelectedItem → put_Text 直译，变化才写）、**全选写**（官方尾段恒
  全选——失焦提交态下 moot 不可观察，随例程统一）、**还原锚重置**
  （官方无条件重置）。
- 还原例程（官方登记门模型）：**门只盖选中轨回退**——门开时 `selected`
  回锚值（锚为无选中时保持 None、引用进尾段），门关时跳过回退（选中
  保持）；**尾段无条件照跑**（提交/还原共用）：`text` 回填尾段呈现值 +
  全选写 + nav 清 + 层关 + 锚重置，**不发任何信号**（门关路径
  `selected_changed` 恒 false）。
- 动效：带 hover 淡入 0.083s；pill 无按压动画（点击即关层，动画无可
  观察窗口）；弹层直开无过渡；caret 闪烁 egui 内建。
- disabled：不授焦、不交互、不开层；底/描边维持 rest 值；键入文本与
  glyph `text_muted`；hint 经框架 disabled_alpha 淡化。
- 无障碍：三节点三角色——本体呈现面 `Role::ComboBox`（label = 呈现值，
  hover-only 探针不夺点击）；编辑面 `TextInput`（TextEdit 载体自带，
  在场即官方「内嵌 TextBox 可见以标识 editable」的对位）；弹层项
  `Role::MenuItem` + selected（随命中高亮 / 真实选中）。

## 使用的 token 与常量

- token：`input_bg`、`border_default`、`text_primary`、`text_secondary`、
  `text_muted`、`hover_bg`、`pressed_bg`、`accent`、`layer_bg`、
  `combo_overlay_focused_pressed_bg`（本件新槽）；弹层项视觉全档随
  combo_item（combo-box.md 权威表）
- 共享常量（spec.rs）：`CORNER_CONTROL`、`CORNER_WINDOW`；text_edit
  家族档 `FOCUS_UNDERLINE_HEIGHT`
- 组件专有常量（住 src/widgets/editable_combo_box.rs 旁，四个）：
  `EDITABLE_COMBO_OVERLAY_WIDTH`、`EDITABLE_COMBO_OVERLAY_MARGIN`、
  `EDITABLE_COMBO_OVERLAY_CORNER`、`EDITABLE_COMBO_TEXT_MARGIN`
- 现役直引（combo_box.rs / button.rs）：`COMBO_HEIGHT`、`COMBO_MIN_WIDTH`、
  `COMBO_ARROW_GLYPH_SIZE`、`COMBO_ARROW_MARGIN_RIGHT`、
  `COMBO_POPUP_MIN_WIDTH`、`COMBO_MAX_DROPDOWN_HEIGHT`、`COMBO_CONTENT_MARGIN`、
  `COMBO_ITEM_PADDING`、`COMBO_ITEM_MARGIN`、`COMBO_ITEM_CORNER`、
  `COMBO_PILL_HEIGHT`、`COMBO_PILL_WIDTH`、`COMBO_PILL_CORNER`、
  `hover_fade_factor`；icons `CHEVRON_DOWN`

## 坑注

- **清除钮天然缺席**：官方 ComboBox 模板无清除通道（编辑态模板件仅
  EditableText + DropDownOverlay + DropDownGlyph 三者）；本件载体自建
  （不消费 text_edit 公开函数——其 margin 体系绑死清除钮让位），非官方
  形态不引入有结构性保证，勿补。
- **键入不开层是编辑档正解**：官方弹层覆盖分支显式层开门（键入的选中
  视觉覆盖只在层开生效）——键入只做原位补全，恒全量弹层；键入过滤建议
  是 auto_suggest_box 的官方通道，勿混。层关时命中滚入动作悬空 = 官方
  同构非缺失。
- **匹配规范化收敛**：大小写不敏感（三处匹配路径同法 = 两侧
  to_lowercase——前缀搜索 / Backspace 精确匹配 / 提交兜底精确匹配，
  消除「前缀命中补全、同串精确不中」的非 ASCII
  自内不对称）+ 项文本去前导空格；官方语言学语义忽略（假名 / 全半角 /
  变音）维度不复制（egui 无对应通道，偏差申报）。
- **focus gain 前缀命中档选区延伸 = 统一规则裁定**：
  后缀选区起点统一取 prefix_len（focus gain 与键入两路径共用搜索例程）；
  官方该档 Select 起点 = 写前 SelectionStart（SelectAll 后 = 0 → 呈
  全选）——唯一可达源 = caller 程序置严格前缀缓冲后聚焦，官方呈全选、
  本件呈后缀选区，续键入整段替换面随之分叉（官方 "X" / 本件 "BlX" 形）。
  等值早退档两态一致；无断言钉该档选区态。
- **粘贴与键入统一触发搜索**：egui 无逐字符分档通道——官方「粘贴不
  触发搜索」分支不复刻，申报。
- **Enter 提交后保持编辑态**：官方 commit 不收拢文本框、焦点不变 +
  全选同步（实机「Enter 后全选高亮、仍在编辑态」互证）；Tab 提交后焦点
  照走；层关态 Escape 还原后落 S0（egui 全局 Esc 清焦不回置——载体
  差异；层开态官方焦点回置语义在 S2 分支保留）。
- **防误报门 = 双条件**：提交路径要求提交文本非空白且 ≠ 焦点期起点
  文本（「聚焦即失焦」不发 `submitted`）**且 ≠ custom 引用**（引用
  等值门直译——"Prevent sending the event if the custom value is the
  same"；custom 提交后无编辑再失焦不重发）。**四态 quirk 钉死勿当
  bug 修**：①nav 提交后无编辑再失焦——官方重发 TextSubmitted（导航
  索引未设 + 搜索串持存去重 + 引用空三条件叠加），设计同构重发，两态
  一致；②关态 Escape 后聚焦-失焦无编辑——官方发 TextSubmitted(呈现
  值)（同族 quirk），设计按「未编辑不误报」保守化不发——申报面内
  差异，对账勿判漏；③程序置乱值（不匹配项集）后聚焦-失焦无编辑——
  官方发 TextSubmitted 并经兜底 custom 化（选中空出），设计同按
  「未编辑不误报」保守化不发、选中保持——同申报族；④同值提交后抑制位
  重聚焦-失焦（E1 型后接失焦）——官方重发 TextSubmitted(呈现值)（flag
  未设 + m_searchString 持存去重 + 引用空三条件叠加），设计 session_
  text 门命中（提交文本 == 起点 text）保守化不发——quirk ② 同族申报
  （E1 断言不含接续失焦步、零波及）。官方提交例程
  「引用等值且选中有效」的 put_SelectedItem 防御分支在其引用生命周期
  下不可达——设计「选中保持」与其等价。官方门分支次序为先事件后精确
  匹配重试，设计门前置比对，结构差异申报。
- **Handled 通道不搬**：immediate-mode 无事件参数回传通道——控件恒完成
  兜底（精确匹配→选中 / 未命中→自定义值），拒绝语义 = 调用方同帧覆盖
  `selected` / `text`（终态与官方 handled「值不动」等价），焦点续编辑
  不复刻。
- **caller 程序自改不回声**：`selected_changed` 只报控件写入的值变化
  （immediate-mode 载体裁定）——官方属性路径程序置 SelectedItem 同样
  raise SelectionChanged，调用方自行改 `selected` 的帧不产生回声信号
  （差异申报，勿判漏）。
- **搜索开关 / 导航提交档未参数化**：恒启用搜索补全（官方
  IsTextSearchEnabled 默认 true 直译）、恒 Committed 语义（弹层内方向键
  高亮不提交，Enter/点项才提交）；两扩展位坑注留档（`search: bool` /
  trigger 参数按需增长）。
- **还原锚 = 官方登记门生命周期（m_restoreIndexSet 直译）**：登记仅
  两处且均带门卫（门开不覆盖）——开层帧登记当前选中索引、选中变化帧
  登记旧值；提交与还原尾段及弹层关闭**无条件重置**（门关 + 锚清）；
  焦点进入编辑不登记。**门只盖选中轨回退**：门关时 Escape 跳过回退
  （选中保持），但**尾段无条件照跑**——文本回写呈现值（选中 label /
  custom 引用文本 / 无引用清空）+ 全选（键入值丢弃为官方预期形态非
  缺陷）。与「Enter 提交后保持编辑态」相容：提交重置锚后，继续键入的
  新内容不再受选中轨回退保护（尾段仍把文本回写呈现值）。custom 引用
  随自定义值提交登记、锚重置不清，nav 命中提交与精确匹配重试命中两
  路径清除；门开且锚为无选中时回退引用文本、无引用清空。restore 的
  选中轨按当帧项集索引取值——调用方会话中换项集属退化输入不设防
  （索引越界按无选中退化）。
- **nav clamp 与建议框边界回落是两正源**：本件官方语义 = clamp（0 处
  ↑ / 尾处 ↓ 不动，不循环不回落）；auto_suggest_box 官方语义 = 边界
  回落还原——两件各随各的正源，勿互推（两页坑注互引防误改）。空起点
  方向行为亦分叉：本件无选中/custom 起点为索引 -1，↓/↑ 经钳制**均落
  首项**；ASB ↑ 进尾——各随正源，勿互推。
- **本体无 hover/pressed 档**：官方编辑态带外悬停无任何视觉档（空档
  直译）——S0 悬停本体不变色为预期，勿按缺失修。
- **带未聚焦 pressed 档主键交互不可达**：单相载体下按带即授焦（press
  帧授焦——text_edit 家族同源），恒呈聚焦 pressed 档；判定序分支按
  官方四档保留（采样构造申报归验收文档）。
- **孤儿键不立槽**：官方模板资源在册、状态块零消费的聚焦 hover 键
  （ControlFillColorTertiary 系）不立槽——零消费者不立值，官方将来
  启用时再立。
- **高亮 = 选中视觉全档单高亮**：命中/导航项按选中视觉渲染（淡底 +
  pill）、真实选中项让位（官方 OverrideSelectedIndexForVisualStates
  对位）；nav 清空时 pill 归位真实选中项。
- **层开 Alt+↓/↑ = 导航（官方直译）**：官方弹层键盘处理的导航分支
  先行且不查修饰键（editable + 编辑面聚焦态）——层开 Alt 方向键与无
  修饰同（高亮 ±1）；「Alt 关层并提交」的 Menu 修饰分支仅非 editable
  或编辑面无焦点可达。本件导航消费加 ALT 修饰档（ALT 档先行、NONE 档
  随后——先查的档先消费）同构官方不查修饰面；修饰档匹配语义按 egui
  `matches_logically`（NONE 档本就盖 Alt 系——modifiers.rs 只强制
  pattern 显式声明的位、`cmd_ctrl_matches` 对 NONE 匹配一切无
  ctrl/command 事件）——ALT 档冗余但无害（行为面不变），
  理由为同构官方而非修补。**Ctrl 系分叉申报**：官方两分支均不查修饰
  （Ctrl+↓/↑ 在 editable nav 与开层皆可达），本件 NONE/ALT 档经
  cmd_ctrl 门均不消费 → Ctrl 系落编辑面光标移动——申报面内差异。
- **层开点本体文本区 = 关层并提交（贴官方接管）**：官方弹层外点击
  light dismiss → 关层 → 提交（焦点在锚件未移失）；egui 弹层涌现语义
  为「关层不提交」（关闭判定含锚件自身区域、焦点不移失致失焦提交不
  触发）——本件显式接管贴官方（提交后留编辑态全选）。
- **提交/还原收尾恒全选**：官方尾段无条件全选（含失焦提交——失焦态
  下全选不可观察，随例程统一申报）；点项路径同（官方选中变化处理器
  全选）——继续键入为整段替换，非旧光标位插入。
- **hint 通道**：hint 色真源 = install_styles `weak_text_color`（与
  combo placeholder 的 `text_secondary` 同值不同通道——per-instance
  无通道，家族坑注同源并注）。
- **文本纵向居中**：官方无居中档（贴顶 + padding 补偿观感），本库单行
  家族口径显式 `LEFT_CENTER`；非标准高下行为分叉随 text_edit 家族
  坑注。
- **宽度冻结等价承载**：官方编辑期宽不变由 XAML 布局承担，本库以
  会话起点宽存档（width_basis）等价——未聚焦且层关帧重算，会话内
  用存值（键入抖宽为 bug 非形态）。
- **disabled 手绘位**：glyph 直换 `text_muted`（手绘位吃不到框架
  alpha——combo 箭头同法先例）；hint 淡化偏强为通道固有限度。
- **expand/collapse 状态语义**：egui 框架不承载；读屏实效差异随家族
  申报。
- **砍留申报**：触摸 / gamepad（双 tab-stop / B 键回本体）/ IME 候选窗
  避让 / Header / Validation / RTL / HighContrast / 多行编辑（官方
  编辑档内嵌 TextBox 为单行模板件）——官方桌面无关面或全库无通道面。

## 验收标准

- **断言**（摘要）：几何（高 32 / 宽 ≥64 / 带宽 30 全高 inset 4 /
  弹层宽下限 80 / 高上限 504）；常量与新槽值逐字；值模型（初始呈现 /
  程序改选中联动文本 / 改文本不联动 / 自定义值判定式）；编辑链（点击进编辑全选 + 搜索登记 /
  前缀补全写回与选区 / 续键入替换 / Backspace 精确匹配 /
  键入不开层）；提交链（命中选中、自定义值 `submitted`、失焦提交、
  未编辑不误报、空白提交无信号）；还原链（Escape 双档 / 锚不覆盖）；
  S2 域（四开层通道 / nav clamp / 项点击 / Tab 关层 / light dismiss）；
  a11y 三节点；色档像素采样（dark 七档 + light 三档）
- **快照**（摘要）：10 张（dark 8 + light 2）+ smoke 重生成 + 窗高
  核对
- **读图**（摘要）：本体无 hover 档对照 / 聚焦下划线无外扩环 / 弹层
  连体直角 / nav 高亮选中视觉与真实选中让位 / 带聚焦 pressed 档 /
  placeholder 弱化 / disabled 弱化 / 深浅对比 / 与现役 combo 关闭态
  同族观感
- **人验收**（摘要）：demo 实机键入补全手感（选区替换节奏）/ Escape
  还原双档 / 带开合与键盘开层 / 深浅快切
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节
  为准）
