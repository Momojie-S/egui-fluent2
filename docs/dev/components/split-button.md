# split_button（SplitButton 拆分按钮）

## 用途

主半执行 + 次半开层的双命中区按钮（button 家族 DefaultButtonStyle 档第二
消费位）。**本体单函数、弹层编排调用方拼**（SB-1——drop_down_button /
combo_box 家族同构；`flyout()` 锚必须是返回的 **primary Response**——
SB-10 契约）：

```text
let r = split_button(ui, text);
if r.primary.clicked() { /* 主操作 */ }
if r.secondary.clicked() || r.open_requested { *open = true; }
if *open {
    flyout(ui, &r.primary, open, |ui| { … });   // 锚 primary——左缘=整钮左缘、底缘共享
}
```

无 Flyout 时次半点击 = 调用方侧无事发生（官方静默语义——库不拦截）。
官方对位 = mux SplitButton（ContentControl 本体 + 模板内两个真实 Button +
Flyout 属性外挂）；本期不含 ToggleSplitButton（checked 系随 Toggle 另立，
SB-Q4）。

## 规格

- **三段几何**：主半最小宽 35（`SPLIT_BUTTON_PRIMARY_MIN_WIDTH`，自然宽 =
  padding 11×2 + 文本宽，取大者）、分隔线 1px（`SPLIT_BUTTON_DIVIDER_WIDTH`
  ——主半底色绘制含分隔列，官方 PrimaryBackgroundGrid ColumnSpan=2）、
  次半宽 35 固定（`SPLIT_BUTTON_SECONDARY_WIDTH`）；总高随内容不钉死
  （= `SPLIT_BUTTON_PADDING.y` 6×2 + 文本行高）；padding (11,6)（官方
  SplitButtonPadding "11,6,11,7" 上下差收敛——BUTTON_PADDING 先例同法）
- **圆角两半拆分**：`SPLIT_BUTTON_CORNER_PRIMARY` (4,0,0,4) /
  `SPLIT_BUTTON_CORNER_SECONDARY` (0,4,4,0)（官方字面量硬编码=实效值，
  勘误 6）；边框 1px `border_default`（rest/hover elevation 3px 渐变收敛 +
  pressed 单色档收敛——SB-8）
- **视觉态 7 态 + chevron 前景 2 档**（SB-3），判定序照抄官方（disabled →
  flyoutOpen → pressed → over → rest）；**状态切换瞬时零过渡动画**（官方
  全模板零 Storyboard——与 button 家族 0.083s hover 淡入不同源）。
  色档表（SB-12——底色统一 Default 档四槽；非活动半恒回落 rest 档）：

  | 态 | 活动半底 | 非活动半底 | 主文 | chevron |
  |---|---|---|---|---|
  | rest | `control_fill_default` | 同左（整钮一档） | `text_primary` | `text_secondary` |
  | primary hover | `control_fill_hover` | `control_fill_default` | `text_primary` | `text_secondary` |
  | primary pressed | `control_fill_pressed` | `control_fill_default` | `text_secondary` | `text_secondary` |
  | secondary hover | `control_fill_hover` | `control_fill_default` | `text_primary` | `text_secondary` |
  | secondary pressed | `control_fill_pressed` | `control_fill_default` | `text_secondary` | `text_muted` |
  | flyoutOpen | `control_fill_pressed` | 同左（两半同档，官方全 Pressed 系直译） | `text_secondary` | `text_muted`（官方 FlyoutOpen Setter SecondaryButton.Foreground = ForegroundSecondaryPressed——与次半 pressed 同资源直译） |
  | disabled | `control_fill_disabled` + 框架 disabled 弱化 | 同左 | `text_muted` | `text_muted` |

  （深浅八值见 tokens.md `control_fill` 系四槽；值断言归 ㉓
  tests/drop_down_button.rs / tests/palette.rs 逐字，本件第二消费方。）
- chevron：`icon::CHEVRON_DOWN_SMALL`（E96E，勿混 E70D）12px
  （`SPLIT_BUTTON_CHEVRON_SIZE`）、右缘 = 次半右缘 − 12
  （`SECONDARY_CHEVRON_RIGHT_MARGIN`——官方 SecondaryButton Padding
  "0,0,12,0" + HorizontalAlignment=Right 直译）、垂直居中；分隔线恒绘
  （官方 DividerBackgroundGrid 无态档，disabled 同）
- **命中区**（SB-2）：两次 allocate 出双 Response——主半
  `Sense::click()`（focus 承载：单一 Tab 停靠点，官方本体 IsTabStop=True
  直译；Space/Enter = 主半激活信号，egui 聚焦合成点击白得）；次半
  `Sense::CLICK` 常量（纯 click 非 focusable 不入 Tab 序——官方内层钮
  AccessibilityView=Raw 直译）
- **键盘**：Space/Enter 主半激活；Alt+Down（本体有焦点）→
  `SplitButtonResponse.open_requested = true`（SB-11 独立字段——键盘来源
  与 `secondary.clicked()` 指针源并行独立、互不混流；F4 不做——非官方
  独占键位消费习惯）
- **弹层位置**：BOTTOM_START 贴底 gap 0（对齐方式同官方硬编码的
  BottomEdgeAlignedLeft——锚 primary 时恰对齐）；下方无空间时按 egui
  缺省备选链换档——官方同样会回退（首选、对侧、剩下两侧），差别在回退
  顺序、沿缘滑动与间距（数值见 popup.md 常量名单）；要按官方规则落位用
  `flyout_with_placement`（仍锚 primary）

## 使用的 token 与常量

token：`control_fill_default` / `control_fill_hover` / `control_fill_pressed`
/ `control_fill_disabled`（palette 四槽——SB-12 Default 档）、
`text_primary`、`text_secondary`、`text_muted`、`border_default`。
常量：`SPLIT_BUTTON_PRIMARY_MIN_WIDTH`(35)、`SPLIT_BUTTON_SECONDARY_WIDTH`(35)、
`SPLIT_BUTTON_DIVIDER_WIDTH`(1)、`SPLIT_BUTTON_PADDING` (11,6)、
`SPLIT_BUTTON_CHEVRON_SIZE`(12)、`SECONDARY_CHEVRON_RIGHT_MARGIN`(12)、
`SPLIT_BUTTON_CORNER_PRIMARY` / `SPLIT_BUTTON_CORNER_SECONDARY`
（split_button.rs 旁，控件专有不进 tokens.md）；`CORNER_CONTROL`(4)
（spec.rs）；图标 `icon::CHEVRON_DOWN_SMALL`（icons.rs）。

## 坑注

- **elevation 3px 渐变不可表达**（button 家族省略先例）：官方 rest/hover
  边框是 ControlElevationBorderBrush 纵向渐变，egui 单色 Stroke 收敛
  `border_default`（官方实算 #2D2F32 近现役值）
- **pressed 边框与分隔线官方同资源**（勘误 7）：都是
  ControlStrokeColorDefaultBrush——资源复用非语义同源，两语义位各自命名
  （边框 stroke / 分隔线直绘），防未来对齐时误并
- **次半 pressed chevron = text_muted**（r1-I2 裁定）：官方
  ForegroundSecondaryPressed = TextFillColorTertiary——主半 pressed 官方
  Secondary、次半官方 Tertiary 两档不同源，各自直译；research B.1 预判表
  「Tertiary→text_secondary」行与此不符，以裁定为准（勘误注）
- **disabled 脱离 combo input_bg 口径**（SB-12 跨迭代裁定）：官方
  ControlFillColorDisabled 与 DropDownButton 同资源同落位——combo 与兄弟
  下拉件的同屏底色差异为 combo 既有偏差的延续（如需对齐另立 change）；
  「权威表值直填 + 渲染经框架 disabled 弱化」两层口径
- **弹层锚定契约偏离静默失效**（SB-10）：锚 secondary → 弹层偏右半；
  自定义 id / 不经 flyout() 的弹层 → flyoutOpen 视觉与 `open` 字段失效
  （不报错——契约偏离无运行时防护）；开合判定滞后一帧（弹层 show 发生在
  本体之后的同帧——快照与断言按「开层后推进一帧再取态」）。检测通道
  实现期修正（评审追认）：不用 `Popup::is_id_open`——它读 Memory 的弹层
  开合登记表，而该表只有 open_memory 路线写入，`flyout()` 走 open_bool
  路线从不登记（恒 false 实测）；改 `read_response(primary 默认 id)` 判
  上帧弹层在场——egui `Popup::show` 自身同通道，语义不变。带方位的
  `flyout_with_placement` 弹层 id 同样从 primary 派生——锚 primary 时开合
  检测同样成立；选右侧档的弹层从主半右缘起算、会盖住次半边（调用方选档
  责任）
- **回退与官方的差别**：现役 `flyout` 下方无空间时按 egui 缺省备选链
  换档——官方 placement（拆分按钮硬编码 BottomEdgeAlignedLeft）同样会
  回退，差别在回退顺序、沿缘滑动与间距；视觉差异小、留档
- **SecondaryButtonSpan 不做**（SB-4）：官方键盘 Space/Enter 按住期间次钮
  跨三列全钮化（m_isKeyDown + ColumnSpan=3）——egui 逐帧键盘查询成本 >
  视觉收益；**Command 双路径砍**（SB-6）：官方鼠标通道 Command 内层 Button
  自执行、键盘通道手动补执行——Rust 无 ICommand，`primary.clicked()` 单路径
- **a11y role 收敛 Button**（r2-M1）：accesskit 0.25.2 Role 枚举无
  SplitButton 变体；官方 SplitButton + Invoke+ExpandCollapse 双 pattern
  尽力面，ExpandCollapse 语义 egui 无通道——坑注留升级位；次半 a11y
  label 定案「更多」（官方本地化 SR_SplitButtonSecondaryButtonName 的中文
  同法承载）
- **light 档三态差异 ≤2 阶**（官方半透明刷白底固有限度，drop_down_button
  同源申报）：light rest #FFFFFF=白上白，形态由 1px 描边承担

## 验收标准

- **断言**（tests/split_button.rs + src #[cfg(test)]）：控件专有八常量
  逐字（35/35/1、padding (11,6)、chevron 12、chevron 右距 12、圆角两半
  拆分）；Default 档
  八值逐字（palette pub 直取——SB-12 第二消费方钉同值防漂）；几何 =
  主半宽 max(35, 11×2+文本宽) / 次半 35 / 高 6×2+行高 / 分隔列 1px；
  命中区独立（主半 clicked ≠ 次半 clicked，反之亦然）；键盘 Space 主半
  激活、Alt+Down → `open_requested=true` 且次半无信号（信号面分离）；
  `open` 滞后一帧跟踪 flyout（开层推进一帧 true、关层推进一帧 false）；
  disabled 两半信号均无；a11y 主半文本 label + 次半「更多」role Button；
  视觉档映射七态断言（状态→槽位，src 旁 #[cfg(test)]）；全套绿门槛
- **快照**：6 张 dark——rest / primary hover / secondary hover / primary
  pressed / flyoutOpen / disabled（SB-12 后全部新基线；light rest 恰零漂
  ——`control_fill_default` light = #FFFFFF = 原 input_bg）
- **agent 读图**：主次两半分离可辨（hover/pressed 独立换档）、分隔线可见、
  chevron 右缘位置与 12px 槽、两半圆角方向正确（左半左圆右直、右半右圆
  左直）
- **人验收**：flyout 弹出方向与开合手感、深浅快切过目（light 白上白形态
  由描边承担）
