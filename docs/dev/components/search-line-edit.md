# search_line_edit（+ SearchLineEditResponse）

## 用途

搜索框（TextBox + QueryIcon 查询钮直译——qfw SearchLineEdit 组装语义；
WinUI 3 无对应独立官方控件，官方语义最近锚 = TextBox 右缘查询钮）。纯提交
框：键入关键词、点搜索钮提交。右缘双钮并列——清除钮居左（现役全套）、
搜索钮最右恒显。需要建议弹层（键入过滤 / 键盘导航 / 还原缓冲）的场景用
[auto_suggest_box](auto-suggest-box.md) 一体件——两件互不依赖（坑注②）。

```text
let r = search_line_edit(ui, &mut text, "搜索…");
if r.search { /* 以 text.trim() 提交（信号无载荷，文本自读） */ }
if r.cleared { /* 清空请求：清除钮点击 或 空文本搜索点击 */ }
```

## 规格

- **底座**：text_edit 单行框体系全复用——32 高、1px `border_default`、
  聚焦 accent 2px 下划线、hint 占位、disabled 框架 alpha；框体系零改动
- **右缘双钮并列**（本件建立的手法）：
  - 搜索钮最右**恒显**：视觉 rect = `[right−4−34, right−4]`（右缘缩 4、
    宽 34——恰 = 官方 QueryButton MinWidth 34 钮宽锚对齐）；y 区间 =
    框顶/底各缩 4（靠 `CLEAR_BUTTON_INSET_Y` 隐含）；字形 SEARCH
    （U+E721）字号随清除钮口径（12）
  - 清除钮居左：谓词（可编辑 + 非空 + 聚焦 + 框宽大于 5 倍字号——同单行
    文本框的宽度位，官方 AutoSuggestBox 内嵌的 TextBox 走同一判定）/ 手势
    锁存 / 字形全套不动；**search 变体锚点**：视觉 rect =
    `[right−4−34−30, right−4−34]`（右缘 = 搜索钮视觉左缘，零中缝并列）
  - 让位分档：搜索钮恒让位 right = 10+34 = **44**；清除钮可见再叠 30 →
    **74**（`search_inner_margin`；视觉宽即让位量、inset 不进公式）
- **双 zone 点击分流**（视觉 rect 外扩带 + 半开区间）：搜索带
  `[right−38, right]`（视觉 rect + 右 4px 条带——右缘到框缘贴齐）、清除带
  `[right−72, right−38)`——边界 right−38 归搜索带，零重叠互斥；**x 判定
  全高生效**（框顶/底 4px 条带按 x 归属同一钮——口径变更申报：现役清除钮
  判定 y 有界 inset 4）
- **信号面**（qfw searchSignal / clearSignal 双通道直译）：
  - `search` = 搜索钮点击且 `text.trim()` 非空（strip 仅用于空判定）
  - `cleared` = 清除钮点击 或 搜索钮点击且 strip 后空；**空文本搜索不
    清文本**（qfw search() 只发信号——文本清空仅清除钮通道）
  - search / cleared 同帧互斥（一次点击只落一边）；`response` = 本体
    TextEdit Response 逐字透传（清除分流 `mark_changed()` 兑现
    `changed()`）
- **搜索钮视觉档**（镜像清除钮现役档）：

  | 态 | 底 | 字形 |
  |---|---|---|
  | rest | 透明 | `text_secondary` |
  | hover | `hover_bg` | `text_secondary` |
  | pressed | 无独立档（清除钮同款） | — |
  | disabled | 透明（hover 底不激活） | `text_muted` 换色、不响应点击（search/cleared 不发） |

- a11y：搜索钮节点 = 同矩形 `Sense::hover` 子节点（不进 tab 序）、
  label「搜索」（官方无自动化名补 "Search" 直译中文）；清除钮「清除」
  现役不变
- **非聚焦首点搜索带点击 = 提交且照常授焦**（v3 翻案——见坑注⑥载体偏差）
- **回车不触发搜索**（qfw 源码实效——坑注①）
- **宽度变体 `search_line_edit_with_width`**（迭代㉙）：主函数全参 +
  `width` 尾追，语义 = 主函数 + `desired_width(width)` 单点覆盖；
  `width` = **框总宽**（egui `desired_width` 直传，无下限钳制）——双钮
  让位 / zone 公式全部从右缘推导、与框宽零耦合（窄框下文本区相应收窄，
  160 框双钮占 72 内缩文本区仍足、无 zone 反转——实现期复核结论）
- **文本垂直居中**（迭代㉙）：单行底座同款 `.align(LEFT_CENTER)`——
  载体差异坑注同源见 [text-edit.md](text-edit.md)

## 使用的 token 与常量

token：`input_bg`、`border_default`、`accent`（聚焦下划线）、`text_primary`、
`text_secondary`、`text_muted`、`hover_bg`、`CORNER_CONTROL`。（零新增
palette 槽、零新增 icons 码位——SEARCH E721 / CLEAR E894 在役复用。）

组件专有常量（住 src/widgets/text_edit.rs 旁）：`SEARCH_BUTTON_WIDTH =
34.0`（官方 QueryButton MinWidth 直译；pub(crate)，REVEAL_BUTTON_WIDTH
同款住处）；搜索钮字形字号沿用 `CLEAR_BUTTON_GLYPH_SIZE`(12.0)；
变体几何 helper `search_inner_margin` / `search_button_rect` /
`search_clear_button_rect`（原 `inner_margin` / `clear_button_rect`
零改动——number_box 直接消费）。

## 坑注

1. **回车不触发搜索**（SL-3）：qfw 文档站「回车也发 searchSignal」声明
   与源码不符（v1.7.0 + master 双实证无 returnPressed 接线——勘误注 1
   留档），官方 QueryIcon 通道亦无回车语义（AutoSuggestBox 的回车提交走
   QuerySubmitted 通道，非查询钮）。调用方自接指引一行：
   `r.response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))`
2. **产品分工**（SL-1）：本件 = 纯提交框（qfw 直译）；auto_suggest_box =
   带建议框一体件（缓冲还原 / Reason 三值 / 键盘导航官方全链）。qfw
   SearchLineEdit + setCompleter 另拼链是结构性降级（无键盘 Down/Up 导航
   选中、无缓冲还原、无 Reason 上报、无防抖）——需要建议的场景用
   auto_suggest_box
3. **qfw 私值不搬运**（勘误注 2）：框高 33 / 钮 31×23 / 右让位 59/58 两
   路径毛刺——官方锚 34 与本库现役常量族为准
4. **qfw 私有扩展不做**（SL-7）：错误态 isError / 自定义焦点色 / addAction
   动作钮列三项无官方正源，留档不搬运；AcrylicSearchLineEdit 不做（材质
   体系不在役）
5. **信号无载荷**：qfw searchSignal.emit(strip 后文本) vs 本库立即式——
   文本调用方持 `&mut String` 原文不动，信号只补「无状态变化的请求」，
   strip 仅用于空判定
6. **双 zone 并列与载体偏差**：右缘双钮并列为本件建立的手法（password
   显隐钮是同席位替换非并列——无先例申报）。清除钮 gate 锁存现役不动
   （未聚焦首点清除带只落光标）；搜索钮恒显故**无锁存**——非聚焦首点
   搜索带点击提交且照常授焦：egui builder press 帧必然授焦是机制实况，
   显式夺焦会产生 gained/lost_focus 假信号对污染透传；qfw「独立控件点击
   不夺焦」的载体（LineEditButton 是 TextEdit 外的独立控件）在本库案 B
   （点击分流于同一 TextEdit 命中区）下不存在——载体差异留档
7. **恒显偏离**：官方 QueryIcon 默认 null 不显示（R-1119），qfw 便捷件
   立场恒显——本件跟 qfw（便捷件定位），坑注申报
8. **zone 外扩条带的副作用**：双 zone 各带 4px 外扩条带（搜索右 / 清除
   左）与全高判定——条带内点击可触发分流但 hover 淡底只亮视觉 rect
   （视觉档镜像清除钮、不亮外扩带），边界手感以点击分流为准
9. **几何断言通道**：搜索/清除钮让位与锚点断言走**按钮 a11y 节点 rect**
   （Sense::hover 子节点）；TextInput a11y 节点 rect = 框外沿全宽，不可
   用于让位断言（tests/text_edit.rs 实锤）。让位直断（44/74）归
   text_edit.rs 内部 `#[cfg(test)]` 单元测试（helper 不出 crate）

## 验收标准

（四层归属：断言 / 快照 / 读图 / 人验收；权威转写源 = change 测试面）

- **断言**（tests/text_edit.rs + text_edit.rs 内部单元测试）：
  `SEARCH_BUTTON_WIDTH` == 34.0；搜索钮节点 rect：宽 34 / 高 24 /
  右缘 == 框右缘 − 4；label「搜索」恒显三态（空+未聚焦 / 非空+未聚焦 /
  聚焦）；清除钮节点 rect（聚焦+非空）：宽 30、右缘 == 搜索钮视觉左缘
  （right−38）；搜索钮点击+非空 → search=true、cleared=false、文本不动；
  搜索钮点击+空文本（含纯空白 strip 判定）→ cleared=true、search=false、
  文本不清；清除钮点击 → 文本清空、cleared=true、`response.changed()`
  透传；search/cleared 同帧互斥（双向）；zone 边界 x=right−38 归搜索带；
  zone y 全高判定（框顶条带点击仍归搜索）；非聚焦首点搜索带点击 →
  search 发且框授焦；非聚焦首点清除带点击 → 不清不发（gate）；disabled
  点击 → search/cleared 均不发、文本不动；hint 走 placeholder 通道（键入
  后消失）；清除钮宽度门槛（`search_line_edit_with_width(ui, text, hint,
  70.0)` 聚焦且非空时查不到「清除」节点、「搜索」节点仍在；传 `71.0` 时查
  得到——搜索钮恒显不受门槛影响）；让位直断 right==44/74（内部单元测试）
  + 原函数 10/40 零改动对照；SEARCH 码位 == U+E721；全套绿门槛

  迭代㉙增补（tests/text_edit_width.rs）：`search_line_edit_with_width(ui,
  text, hint, 160.0)` 框外沿 == 160.0（单行族同口径）+ 搜索钮节点 rect
  右缘 == 框右缘 − 4（zone 公式从右缘推导、与框宽零耦合——随宽 160 框
  重算的同构式断言，搜索钮宽 34 规格不随框宽变）；③ 垂直居中无独立断言
  （调参/观感类——search 快照 3 张重生成随单行族核对）
- **快照**：3 张 dark——rest-空（hint 占位 + 仅搜索钮）/ 聚焦+文本（双钮
  并列 + accent 下划线）/ 搜索钮 hover（hover_bg 淡底）；smoke 重生成 +
  窗高核对（gallery 增演示行——尾部 NavigationView 完整到窗底，3800 够用
  未上调）。**余量注记（迭代㉙）**：3800 窗对 gallery 增量零容忍——nav
  末项行矩形已贴窗底（越界 1.25px、静止态无可见影响）；后续加行前必先
  上调 tests/snapshot.rs 两处窗高
- **agent 读图**：双钮并列形态（清除左搜索右、零中缝间距观感）；搜索钮
  hover 档（hover_bg 底可辨）；hint 占位与文本态排布；与 auto_suggest_box
  同框形态可辨（gallery 分行演示）
- **人验收**：双钮点击手感（zone 判定准确性——清除/搜索点击不串档）、
  回车不触发确认、深浅对比、空文本搜索只发信号不清文本（回显行演示）
