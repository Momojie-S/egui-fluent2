# drop_down_button（DropDownButton 下拉按钮）

## 用途

文本 + 右侧 chevron 的下拉按钮：点击弹出菜单（button 家族第四档
DefaultButtonStyle 档首个消费位）。**本体单函数、菜单编排调用方拼**
（clicked() 语义照传 + `menu_flyout` 现役 `open: &mut bool` 契约——
combo_box / split_button 家族口径）：

```text
let resp = drop_down_button(ui, text);
if resp.clicked() { *open = !*open; }   // 或 = true（跟 combo 口径）
if *open {
    menu_flyout(ui, &resp, open, |ui| { … });
}
```

无 Flyout 时点击 = 调用方侧无事发生（官方静默语义——库不拦截）。
官方对位 = mux DropDownButton（button 家族最薄件：idl 零新增成员，
行为 = Button 平台点击开 flyout，Learn 定性「same behavior as a
standard Button with a flyout (only the appearance is different)」）。

## 规格

- **总高 32**（`BUTTON_HEIGHT` 复用，min_size (0, 32)——官方自然高 ≈32
  靠 XAML 行框度量，本库度量下真随内容 = interact_size.y 28 下限兜底，
  钉 32 = 官方自然高的度量修正、实体档家族同解）；宽度自适应（左对齐
  自适应宽，官方 HorizontalAlignment=Left）= 文本 + BUTTON_PADDING
  2×11 + chevron 槽（`CHEVRON_SIZE` 12 + `CHEVRON_GAP` 8）+ 描边内沿
  （不扩外沿）；圆角 `CORNER_CONTROL`(4)；padding `BUTTON_PADDING`(11,5)
- **色档（DefaultButtonStyle 档——Palette 四槽）**：

  | 态 | 底（dark / light） | 前景 | chevron | 边框 |
  |---|---|---|---|---|
  | rest | `control_fill_default` #2A2C2F / #FFFFFF | `text_primary` | `text_secondary` | `border_default` |
  | hover | `control_fill_hover` #303134 / #FCFCFC | `text_primary` | `text_muted` | `border_default` |
  | pressed | `control_fill_pressed` #242629 / #FDFDFD | `text_secondary` | `text_muted` | `border_default` |
  | disabled | `control_fill_disabled` #27292C / #FDFDFD | `text_muted` | `text_muted` | `border_default` + 框架 disabled 弱化 |

  官方资源映射：ControlFillColor Default/Secondary/Tertiary/Disabled
  四刷 over panel_bg 线性实算收敛实色（深浅八值见 tokens.md）；
  前景 pressed = 官方 TextFillSecondary、disabled = Disabled；chevron
  hover/pressed 收敛 `text_muted`（官方 Tertiary——12px 小字形档差感知
  弱 + 家族文字三态收敛先例）
- **hover 淡入 0.083s**（`BUTTON_HOVER_ANIM_SECS` 复用 = 官方
  BackgroundTransition 同值）；底色 rest → 目标档插值（家族 filled 手法）
- **1px 描边三态一色直填**（家族首个带描边成员）：自拼帧 stroke
  `Stroke::new(1.0, border_default)` 直填（三态统一——官方 rest/hover
  elevation 渐变收敛 + pressed 单色档收敛，三态同值钉一色；disabled
  同值直填 + 框架 disabled_alpha 弱化）；inner_margin 按描边补偿公式
  减描边宽——内容嵌入深恒 `BUTTON_PADDING`、描边画内沿不扩几何
  （button.rs 家族「自拼帧描边直填」坑注同源）
- chevron：`CHEVRON_DOWN_SMALL`（E96E）12px 槽内居中、文本左隙
  `CHEVRON_GAP` 8（官方 ChevronIcon 12×12 + Margin 8,0,0,0 直译）；
  无 flyoutOpen 态——弹层开时按钮外观不变、chevron 不转（官方模板
  CommonStates 只有四态）
- 键盘：无专有键处理（DD-5——官方无 Alt+Down/Space 分流）；Space/Enter
  走 `.sense(Sense::click())`（含 FOCUSABLE）保活的 egui 聚焦合成点击
  → clicked() 同路径（调用方分支不区分输入源）
- 弹层位置：BOTTOM_START 贴底 gap 0；下方无空间时按 egui 缺省备选链
  换档。官方 `BottomEdgeAlignedLeft` 同样会回退（首选、对侧、剩下两侧），
  差别在回退顺序与沿缘滑动；要按官方规则落位用
  `menu_flyout_with_placement(ui, &resp, open, FlyoutPlacement::BottomEdgeAlignedLeft, …)`
  （间距取 `FLYOUT_MARGIN`，规则见 popup.md「方位」节）

## 使用的 token 与常量

token：`control_fill_default` / `control_fill_hover` /
`control_fill_pressed` / `control_fill_disabled`（palette 四槽，值见
tokens.md）、`text_primary`、`text_secondary`、`text_muted`、
`border_default`。常量：`BUTTON_HEIGHT`、`BUTTON_HOVER_ANIM_SECS`
（button.rs）、`BUTTON_PADDING`、`CORNER_CONTROL`（spec.rs）、
`CHEVRON_SIZE`(12)、`CHEVRON_GAP`(8)（drop_down_button.rs 旁，控件
专有不进 tokens.md）；图标 `icon::CHEVRON_DOWN_SMALL`（icons.rs）。

## 坑注

- **本件是家族首个带描边成员**：Default 档定义特征就是半透明底 +
  1px 描边——自拼帧 stroke 1px `border_default` 直填（三态一色）；
  家族 fill-only 件（filled/icon/primary icon/flat）无主题 frame 通道、描边天然
  不产生，两形态同走自拼帧直填通道（差异仅在填不填描边——button.rs
  家族「自拼帧描边直填」坑注同源）
- **描边画在内沿、不扩外沿**（实测）：inner_margin 按描边补偿公式
  减描边宽（总内距 = inner_margin + 描边宽恒 `BUTTON_PADDING`）——
  描边画进 padding 区、外沿尺寸不变，宽度公式无描边项（与 filled
  A12「文本+22」同口径）
- **无 flyoutOpen 视觉态**（勘误 4 勿误复刻）：官方模板只有四态，开层
  外观不变、chevron 不转——「下拉钮 chevron 开层时朝上」是别的体系
  （WebView2/Office 档）的联想
- **elevation 3px 渐变不可表达**（button 家族省略先例）：官方
  rest/hover 边框是 ControlElevationBorderBrush 纵向渐变，egui 单色
  Stroke 收敛 `border_default`（官方实算 #2D2F32 与现役 #2C2F33 差 1
  ——同 SplitButton 口径「实算近现役值即复用不新增」）
- **light 档三态差异 ≤2 阶**：hover #FCFCFC / pressed 与 disabled
  #FDFDFD 同值收敛——官方半透明刷在白底上的固有限度；light rest
  #FFFFFF=白上白，形态由 1px 描边承担（官方原样）
- **a11y role Button + 纯文本 label**：官方 ControlType 随 Button 非
  SplitButton 专型；widget_info 自设纯文本 label（label 取原始文本
  ——chevron E96E 码位不进读屏，icon_button tip 兼 label 先例
  同构）；ExpandCollapse 语义 egui/accesskit 通道无字段承载（combo_box
  ComboBox role 同源核销），开层状态不进读屏
- **chevron 码位防混**：`CHEVRON_DOWN_SMALL`（E96E）≠ `CHEVRON_DOWN`
  （E70D，ComboBox 箭头另一字形）；SplitButton 同码位（双迭代共用常量）
- **DropDownToolButton 变体不立项**：本库 icon_button 26×26 方形加箭头
  必挤图标位，官方亦无对应件；消费场景出现再立项

## 验收标准

- **断言**（tests/drop_down_button.rs）：`CHEVRON_DOWN_SMALL` =
  '\u{E96E}'（icons pub const 直取）；Default 档八值逐字（palette pub
  直取——深浅 control_fill 系四槽）；总高 32（min_size 钉值）；宽 =
  文本 + BUTTON_PADDING 2×11 + CHEVRON_GAP 8.0 + chevron 12.0 字号
  galley 宽（字面量直写 + 常量名进断言消息；描边内沿画不扩外沿）；
  clicked() → 调用方 open 置位 → menu_flyout 开（双帧推进）、点菜单项
  层关；disabled 态 clicked() 无信号；a11y label = 纯文本（E96E 码位
  不进读屏）；全套绿门槛
- **快照**：5 张 dark——rest / hover / pressed / open（菜单开态）/
  disabled 裸跑绿
- **agent 读图**：Default 档与 flat 档底色差异可辨（dark——rest 有
  #2A2C2F 底块 + 描边 vs flat 全透明）；chevron 与文本间隙 8px 可辨；
  chevron 比文字弱一档可辨；rest/hover 1px 描边可见；菜单贴底弹层；
  hover 淡入中帧不闪烁（终态快照静态不可检——归 4 人验收手感）
- **人验收**：demo 实机开层手感（菜单贴底）、hover 淡入 0.083s 手感、
  深浅快切过目（light 档白上白形态由描边承担）
