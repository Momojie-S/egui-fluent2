# auto_suggest_box（AutoSuggestBox 自动建议框）

## 用途

文本框 + 建议列表弹层（键入过滤、键盘导航、查询提交）。调用方持权威文本
（`&mut String`），**建议每帧供给**（按值迭代器即可——库内逐帧收集；
**150ms 防抖归调用方**，官方值见坑注）：

```text
let r = auto_suggest_box(ui, &mut text, suggestions.into_iter());
if let Some(reason) = r.text_changed {
    if reason == TextChangeReason::UserInput { /* 重过滤建议（配 150ms 防抖） */ }
}
if let Some(submit) = r.submitted { /* 以 submitted 为动作信号（r2-M7 指引） */ }
```

同帧双 Some 指引（r2-M7）：点击建议项 / Enter-有选中帧，`chosen` 与
`submitted.chosen_suggestion` 同帧各持一份独立 Clone（官方
SuggestionChosen + QuerySubmitted 双事件直译，语义忠实非互斥）——以
`submitted` 为动作信号、`chosen` 为选择信号，勿当互斥信号双执行。
官方对位 = dxaml AutoSuggestBox（内嵌 TextBox + SuggestionsPopup(ListView)
+ m_userTypedText 缓冲）；弹层 = 自构造 Popup（ASB-10，combo_box 决策 16
同构——popup.rs 零改动），**不走 flyout()**（gap/padding/min_width 三处
不适配）。

角色边界：本件是「文本查询为主体的搜索输入 + 键入过滤建议」；「选中
语义为主体的选择器 + 前缀补全 + 自定义值」是另一官方控件家族（ComboBox
编辑档）——用 `editable_combo_box`（其键入不过滤、弹层恒全量项，与本件
过滤建议互为不同职责）。

## 规格

- **本体**：text_edit 单行复用（官方 TextBox 模板收敛档——32 高、1px
  `border_default`、聚焦 accent 2px 下划线、案 B 手势锁存清除钮白得；
  含显示门槛——框宽大于 5 倍字号才出清除钮，官方 AutoSuggestBox 内嵌
  TextBox 同一判定；公开 API 无 hint 参数——官方 AutomationProperties.Name
  默认空直译）
- **弹层参数**（ASB-6）：自构造 Popup（`PopupKind::Popup` 非 Menu——层内
  方向键接管与库内选中索引冲突，ASB-11）；gap **2**（`SUGGEST_LIST_GAP`
  ——官方 Margin "0,2,0,2"，与 combo 的 gap 0 不同的独立常量）；宽 =
  本体宽（无最小宽概念——combo 撑宽链不搬）；max_height **374**
  （`SUGGEST_LIST_MAX_HEIGHT`，ScrollArea 上限）；内距 0（官方 "-1,0,-1,0"
  抵消手法 egui 无负 margin 不搬运，勘误 9）；底/边框 = `layer_bg` +
  1px `border_default` + `CORNER_WINDOW`（SystemControlTransient 系收敛
  先例）；light dismiss（CloseOnClickOutside 同语义）
- **建议项视觉**（ASB-3）：combo_item 绘制子集复用——hover `hover_bg`
  淡底、选中态同刷、无 pill、padding 11,5,11,7 / 沟 5 / 圆角 3 / 项距 4
  （combo 常量直引）；项命中区 `Sense::CLICK` **常量**（纯 click 非
  focusable——`Sense::click()` 方法自带 FOCUSABLE，Tab 焦点链会进弹层，
  ASB-11）；无「打开首焦点进首项」——焦点恒在文本框（官方 §573-575 直译），
  键盘选中态只走库内索引 + 视觉档表达
- **行为**（官方 §992-1170 等直译）：

  | 交互 | 行为 |
  |---|---|
  | 键入 | 缓冲更新 + 清除键盘选中（官方 §484-496）+ `text_changed = Some(UserInput)` + 层开合照建议非空判定 |
  | Down（未选中） | 选中进 0 |
  | Up（未选中） | 选中进尾（不循环） |
  | 边界再往外 | 还原缓冲（`ProgrammaticChange`，官方 §1101/1109）+ 取消选中，**层不关** |
  | 中间态 Down/Up | ±1 + 导航写文本（label 直写 + 光标移末尾 §2689；Reason = `SuggestionChosen`） |
  | Escape（层开） | 还原缓冲（`ProgrammaticChange`，§1137）+ 关层 + 焦点回文本框（Focus(Keyboard)） |
  | Tab（层开） | 还原 + 关层，**不拦**（焦点转移照走） |
  | Enter | 提交信号（有选中 → chosen；无选中 → chosen=None、query=当前文本）+ 关层 |
  | 点击建议项 | chosen 与 submitted 同帧双 Some + 文本写回 + 关层 + 焦点回文本框 |
  | 清除钮清空 | `UserInput` 档（官方 DeleteButton 在 TextBox 模板内——ASB-12）+ 缓冲同步空串 |
  | LostFocus | 关层（点击自家弹层项的失焦豁免——见坑注） |
  | GotFocus（有文本） | 开层命令（统一走可见性门：建议非空才实际呈现——r2-M6，有文本但建议空 → 层不开） |

- **Reason 三值**（last-seen 值模型库内判，number_box 同型）：
  `UserInput`（键入 + 清除钮）/ `ProgrammaticChange`（调用方帧间改 text +
  库内还原写回——**帧首值 ≠ last-seen → ProgrammaticChange 优先**，r1-M6）/
  `SuggestionChosen`（导航/点击写回）；一切写回后 last-seen 同步防下帧
  重复上报

## 使用的 token 与常量

token：`layer_bg`、`border_default`、`hover_bg`、`pressed_bg`、
`text_primary`、`text_secondary`、`text_muted`、`accent`（text_edit 聚焦
下划线档）。常量：`SUGGEST_LIST_MAX_HEIGHT`(374)、`SUGGEST_LIST_GAP`(2)
（auto_suggest_box.rs 旁，控件专有不进 tokens.md）；`CORNER_WINDOW`(8)
（spec.rs）；combo_item 系常量（`COMBO_ITEM_PADDING` / `COMBO_ITEM_MARGIN`
/ `COMBO_ITEM_CORNER`——绘制子集复用直引，单一真源）。

## 坑注

- **150ms 防抖归调用方**（ASB-Q1/Q2）：官方 s_textChangedEventTimerDuration
  = 1500000L（ASB.cpp §47，「快打只报最后一次」）——Learn 指导页全文未提
  该值（勘误 12）。建议手法：调用方比对文本变化时间戳，150ms 内重键入只刷
  定时器、到期才重过滤建议
- **gap 只承载上间隙**（r2-M5 取舍）：官方 Margin "0,2,0,2" 是列表上下各
  2px（都在弹层内缘内）；本库 gap 2 只承载弹层与文本框之间的上间隙，
  **下间隙不搬运**（列表贴弹层底边）——视觉差异趋零，防未来「对齐官方」
  时误当回归
- **翻屏偏差**（r1-M7）：egui Popup 默认 align_alternatives 在下方无空间时
  翻屏向上；官方 y 基准与 Below/Above 模式是控件自算、「不可覆盖」语义
  ——本库跟 egui 实效（自动翻转）
- **长文本裁剪**（r1-M4）：弹层宽钉死本体宽、无 combo 撑宽预算通路——
  item label 超宽即裁剪（弹层层级 clip）；官方 XAML 同为裁剪对齐
- **点击建议项的失焦帧序**（实现期实测）：按下帧 egui SurrenderFocusOn::
  Clicks 会使文本框失焦（number_box 双钮同源机制）——若按 LostFocus 关层
  则关早了，release 帧的 item `clicked()` 永远落空。库内处置 = 「按在自家
  弹层上」的失焦豁免（press_origin 落弹层矩形内不触发关层）+ 关层应用点
  后移到弹层渲染之后；点击项后焦点回文本框（官方 §573-575 焦点恒在
  TextBox）+ gained_focus 抑制位防 GotFocus 重开刚关的层
- **Escape 焦点语义**：官方 Escape 还原 + 关层 + Focus(Keyboard) 回
  TextBox（§1134-1147）；egui 全局 Esc 交焦点清在 begin_pass（number_box
  坑注同源）——控件内显式 refocus + 抑制位（官方
  m_suppressSuggestionListVisibility 机制对位）
- **官方防回环对位**（r1-I7②）：官方 m_ignoreTextChanges 只拦内层 TextBox
  回环、app 面 TextChanged 照发——本库对位 = 库内写回不走「键入」路径
  （缓冲/选中/开合联动不触发）+ last-seen 同步，Reason 如实上报（调用方可
  据 ProgrammaticChange 跳过重过滤）
- **同帧双源的键入联动取舍**（impl-r1 C6 留档）：调用方帧间写 text 与用户
  同帧键入撞车时，ProgrammaticChange 优先、该帧 `UserInput` 的联动副作用
  （缓冲更新 / 清选中 / 开层联动）整体跳过——缓冲滞后一帧、下帧键入自愈；
  影响面 = 该帧后立即 Escape 的还原值差最后一次键入。设计 Reason 节只定
  优先序未定该帧联动语义，按 number_box last-seen 同型问题的既有取舍口径
  留档（合成输入才可触达的边界，正常指针/键盘时序不会撞帧）
- **UpdateTextOnSelect 恒 true**（ASB-4）：选中写回 = label 串直写 +
  光标移末尾；关档语义 = 调用方忽略 chosen 自行处置——不做参数（扩展位
  留档）；**TextMemberPath 消失**（label 即退化形态）——回调扩展位留档
- **查询钮（QueryIcon）砍**（ASB-Q5）：官方默认 null 不显示；本库新增
  视觉面砍入坑注，搜索框场景点名再立项（已立项：
  [search-line-edit.md](search-line-edit.md)——纯提交框与本件的分工见其
  组件页坑注②）
- **「No results」单行项不做特判**：官方指导页建议归数据层（调用方语义）
- **item 视觉正源未核**（ASB-3 坑注）：官方 ASB 模板零覆写 item 容器（走
  ListViewBase 默认模板）——本库以 combo_item 惯例对位
- **a11y**（ASB-8）：文本框保留 TextInput role（egui 载体直译）；官方
  Group + Invoke pattern + 受控 peer 机制（读屏焦点跟随选择不跟真焦点）
  egui 无惯例通道——坑注留档；弹层项 role 跟 combo_box 先例
  （MenuItem + selected）
- **SIP / 横竖屏 / Gamepad / IME 遗产面砍留**：InputPane 挂接、
  Landscape/Portrait 视觉态、GamepadOrRemote 分支、IME 候选窗避让均为
  官方桌面无关面（research A.2.3），不搬运；LightDismissOverlayMode 属性
  官方默认模板零绑定不可达（勘误 5）——跟实效（Popup light dismiss）不跟
  属性面
- **nav 边界回落与 `editable_combo_box` 的 clamp 是两正源**：本件官方
  语义 = 边界回落还原（边界再往外还原缓冲 + 取消选中，层不关——
  §1101/1109；未选中 Up 进尾）；`editable_combo_box` 官方语义 =
  clamp（0 处 ↑ 不动、尾处 ↓ 不动，不循环不回落）——两件各随各的
  正源，勿互推互改（两页坑注互引防误改）。空起点方向行为亦分叉：
  本件未选中 Down 进 0 / Up 进尾；`editable_combo_box` 无选中/custom
  起点两向均落首项——各随正源，勿互推。

## 验收标准

- **断言**（tests/auto_suggest_box.rs）：常量 374 / gap 2 逐字；键入开层
  （`UserInput` 档 + 弹层两帧可见）；导航链 Down×2（label 写回 + chosen
  owned 值 + `SuggestionChosen` 档）；边界回落（还原键入原文 + 取消选中 +
  层不关 + `ProgrammaticChange`）；Escape（还原 + 关层 + 焦点回框）；
  Tab（还原 + 关层 + 焦点照走后续钮）；Enter 提交（无选中 query=文本
  chosen=None / 有选中 chosen=项值；同帧双 Some；提交后关层）；点击提交
  （chosen 与 submitted 同帧 + 文本写回 + 关层）；Reason 三值（键入 /
  调用方写入 / 导航）+ 还原帧如实上报且下帧无重复（last-seen 同步）；
  清除钮（`UserInput` 档 + 缓冲归零 Escape 还原对空串）；键入清选中
  （官方 §484-496）；弹层项不进焦点链（Tab 越过弹层直落下一控件——
  `Sense::CLICK` 常量非 focusable）；GotFocus 可见性门（有文本 + 建议非空
  → 层开）；失焦通道（`r.edit.lost_focus()` 透传 + 层关——blur 提交
  惯用法载体）；`T: Clone` owned 信号面即编译面断言；全套绿门槛
- **快照**：3 张 dark——列表开态三档（未选中 / 选中 / hover）
- **agent 读图**：弹层与文本框间隙可辨、列表贴本体裁（宽 = 本体宽）、
  item 淡底不遮文本（选中 / hover 档各一）
- **人验收**：弹出手感、导航写文本节奏（150ms 防抖配调用方实测）
