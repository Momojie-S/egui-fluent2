# switch_setting_card / range_setting_card / push_setting_card / primary_push_setting_card / hyperlink_setting_card / combo_box_setting_card

## 用途

预装档设置卡六组装函数（qfluentwidgets 五类便捷封装层对位——Push 含主色
变体故六函数）：官方 SettingsCard 静态形态 + Content 槽装对应控件的组装糖
——官方无独立「预装卡」控件，五件的组装语义与官方样例 Content 用法一
一对应（开关/滑杆/按钮/超链接/下拉）。用于设置页逐条设置项的快速排布
（无需手写 Content 闭包）；卡本体恒静态、交互全在内件。手动组装（任意
内件组合、自定义格式通道等）走 [`settings_card`](setting-card.md) 本体。

## 规格

- **共通卡面**：五件全同 = `settings_card(clickable=false, header,
  description, header_icon, content=闭包)`——恒高 68 / 圆角 4 / 内距 16 /
  边框 1px / 换向 476/286 双阈值 / wrap 预算 / 焦点环归内件，全部现役
  面继承（见 [setting-card.md](setting-card.md)）；卡本体静态 `Role::Group`
  （无 Button 节点不进 Tab 序），交互全在内件（qfw 卡本体恒静态直译）
- **switch_setting_card**：右槽 `toggle_switch` 纯件（40×30 命中，垂直
  居中右对齐）——**无伴随文本**（官方卡内紧凑形态锚）；`checked` 调用方
  持 `&mut bool` 立即式写回；返回内件 Response（`changed()`/`clicked()`
  双通道）
- **range_setting_card**：右槽值标签 + `slider_stepped` 双内件——**排布
  钉死**：值标签（固有宽、垂直居中）→ 间距 `RANGE_VALUE_LABEL_SPACING`
  (6) → 滑块吃满剩余宽（标签在滑块左侧——qfw 直译）；值标签 egui Label
  载体（Body 14、默认 text_primary），显示 `{}`（f32 Display 最短表示
  ——整数步进自动无小数点、小数步进不失真），随拖动实时刷新；`value/
  range/step` 逐参镜像 slider_stepped（`step <= 0` panic 随现役）；
  滑块宽浮动吃满右槽剩余宽；返回内件 Response（`changed()`）
- **push_setting_card**：右槽 `standard_button`（官方标准钮档
  DefaultButtonStyle——规格见 [button.md](button.md) 标准钮节）；返回内件
  Response（`clicked()`——唯一信号通道）
- **primary_push_setting_card**：右槽 `filled_button(ui, text, accent,
  true)`（实底主色档）；返回内件 Response（`clicked()`）
- **hyperlink_setting_card**：右槽 `hyperlink_button`（accent 恒下划线 +
  两级灰化）；返回内件 Response（`clicked()`）
- **combo_box_setting_card**：右槽 `combo_box`（关闭态按钮 + 弹层，行为
  全随现役零改动——两段式撑宽、键盘导航、多 combo 互斥）；`selected`
  调用方持 `&mut Option<T>`（立即式每帧读）；`placeholder` 显式参；
  `alternatives` 值-文本对 `(T, 显示文本)`；**返回本体 Response**（G8：
  combo_box 返回 `()` 无内件 Response 可浮——静态卡恒无交互语义
  `clicked()` 恒 false；选中变更经调用方每帧读 `*selected`）
- **嵌套**：组装函数产出完整 settings_card，可在 `settings_expander`
  items 闭包内自然组合（官方 ItemsRepeater 子项 = SettingsCard 档形态
  对位）——不加专用通道

## 使用的 token 与常量

token（经内件消费，见各内件组件页）：`control_fill_default/hover/pressed/
disabled`、`text_primary/secondary/muted`、`accent`、`accent_fg`、
`border_default`、`FONT_SIZE_BODY`。常量：`RANGE_VALUE_LABEL_SPACING`
(6.0，setting_card.rs 旁——值标签与滑块间隙，qfw 直译；本家族唯一新增
常量)、`BUTTON_HEIGHT` / `BUTTON_PADDING` / `CORNER_CONTROL`（经
standard_button 内件）。

## 坑注

- **开关无文本**（PC-3）：官方卡内 ToggleSwitch 是紧凑无文本形态（模板
  MinWidth 0），qfw SwitchButton 的 On/Off 随态文本不采——「WinUI 3
  官方 > qfw 实现」既定口径；读屏语义靠卡 header 段 label + 开关自身
  role（egui 无 SetAccessibleContentName 挂点，代挂不做——PC-9）
- **值标签无格式通道**（PC-4a 扩展位）：`{}` Display 直出免去格式参数，
  需单位/百分比后缀时暂用 settings_card 手工组装；**滑块宽两套数值勿
  混**（PC-4c）：qfw setMinimumWidth 268 与官方 SettingsCardContentMinWidth
  120 均下限语义非定值——本库滑块宽浮动吃满右槽剩余宽（右槽随文本列
  实宽浮动是现役布局，无宽度参数）
- **push 件与 filled 分野 + light 三态限度**（PC-5）：push 内件是
  standard_button（control_fill 系底 + 描边、hover/pressed 走
  control_fill 专槽）非 filled_button（accent 底、hover/pressed 走
  accent opacity 阶梯）——两档不可互替，主色档归 primary_push；light
  主题下 standard 钮 rest/hover/pressed 三态差异 ≤2 阶是官方半透明刷
  在白底的固有限度（形态由 1px 描边承担）——**勿按 bug 修**；同档同源
  先例 drop_down_button（㉓ DD-1）——色档表共用防漂移；qfw qss 具体
  形态未捕获，以本库标准钮档为准申报
- **超链接不收 url**（PC-6）：库无 URI 宿主语义（HL-2），`clicked()`
  归调用方自接打开动作；qfw「点击自开 QUrl」差异坑注；命名统一
  `*_setting_card` 后缀（qfw 类名 HyperlinkCard 对照）
- **combo 本体 Response 无交互语义**（G8）：返回的是卡本体 Response
  （静态卡恒 `clicked()` 恒 false）非内件信号——选中变更只走
  `*selected` 每帧读；alternatives 传可重迭代源（按值迭代器首帧耗尽）、
  泛型推断受限时 turbofish `combo_box_setting_card::<T>`（镜像现役
  combo_box 两限制）
- **弹层宽 ≠ 卡宽 ≠ 本体宽**：combo 弹层两段式撑宽（下限 80 + 最长项
  +34）对位右槽 combo 本体——弹层可越出卡右缘（与独立 combo 无差，
  防误判 bug）
- **a11y 不代挂**（PC-9）：内件保持各组件现役 a11y 面；官方
  SetAccessibleContentName（Content 槽控件自动挂 Header 名）egui 无
  挂点——内件同名有 kittest 撞名双命中风险，不代挂

## 验收标准

- **断言**（tests/preset_setting_cards.rs + tests/button.rs）：六函数
  存在、返回 Response（六件同窗共存）；switch 点击 → `*checked` 翻转 +
  `changed()`；range 拖动 → `changed()` + `*value` 更新 + 值标签文本
  可读且随动（整数步进「50」无小数点 / step=0.5 值「0.5」含小数——
  Display 两档）；`RANGE_VALUE_LABEL_SPACING == 6.0`；push/primary
  clicked() + 内件底色引用名（push rest 底 = `control_fill_default`
  #2A2C2F / primary rest 底 = `accent` #0078D4，像素采样）；hyperlink
  clicked()；combo 选中 → `*selected` 写回 + 值-文本对映射 + 本体
  Response 无 clicked 语义 + placeholder 未选态显示；standard_button
  四态色档表逐态断言（rest 底 control_fill_default+字 text_primary /
  hover control_fill_hover+text_primary / pressed control_fill_pressed+
  字收敛 text_secondary / disabled 直填 control_fill_disabled+text_muted
  ——槽值本体）+ 描边 border_default + clicked() + 高 32 + 宽 =
  文本+2×11 + disabled 点击不触发；六件卡本体静态（Role::Group 单命中、
  不进 Tab 序、push 内件 Button 节点属内件——主语限定）；卡面继承抽项
  （420 换向 / 右槽右对齐 −16）
- **快照**：standard_button dark 四张（button-standard-dark-rest/hover/
  pressed/disabled——家族惯例含 disabled 张）；组装件八张（preset-card-
  switch-dark on 态 / range-dark 中值带值标签 / push-dark / primary-dark /
  hyperlink-dark rest / combo-dark 关闭态 / combo-dark-open 弹层展开 /
  expander-dark items 内嵌例）
- **agent 读图**：standard_button 与 filled_button 同框可辨（两档色系
  分野）；五件卡面与官方 SettingsCard 对照（高/圆角/图标位继承现役）；
  右槽内件辨识（开关无文本紧凑形态 / range 值标签+滑块排布、标签在
  滑块左侧 / 两档按钮色可辨 / hyperlink 下划线 / combo 关闭态）；combo
  弹层行为与独立 combo 无差；range 值标签位置与实时值刷新
- **人验收**：五件交互手感（拖滑块实时值 / combo 弹层手感 / 两档按钮
  观感拍板）——demo 预装档五件区块 + expander 内嵌例深浅快切过目
