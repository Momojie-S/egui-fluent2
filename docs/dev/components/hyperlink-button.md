# HyperlinkButton（hyperlink_button）

## 用途

超链接钮（WinUI 3 平台控件 `HyperlinkButton` 直译）：文本内的网页/文档
跳转入口——accent 文字恒下划线，点击信号归调用方（打开 url 的执行权在
调用方，本库无 URI 宿主语义）。

## 规格

- 四态只换前景（官方模板直译——底/描边四态全透明，换档空操作）：rest
  `accent` / hover `hyperlink_hover` / pressed `hyperlink_pressed` /
  disabled `text_muted`（判定序 disabled → pressed → hover → rest）
- **hover 语义 = 两级灰化去强调**（accent → BaseMedium → BaseMediumLow
  收敛截断）：非加深 accent、非「下划线 hover」——灰化不误判为禁用是
  读图核对点
- 下划线**恒显**（官方 `HyperlinkUnderlineVisible` 默认 True 直译，hover
  不动下划线）；载体 = egui `WidgetText::underline()`（epaint 文本布局位
  ——不受钮载体更换影响，HL-1 实测定案——见坑注）
- 内距 (0,6)（`HYPERLINK_PADDING` 直填自拼帧 inner_margin——官方
  `HyperlinkButtonPadding` 0,6,0,7 上下差取小收敛；无描边件零补偿）；
  字号 Body 14；高度吃家族自拼 min_size 的主题 28 下限（同通道取
  interact_size.y——家族交互节奏对齐，flat_text_button 同口径）
- 键盘：Tab 聚焦 + Enter/Space 激活（`.sense(Sense::click())` 含
  FOCUSABLE 显式保活——键盘激活 egui 集中处理）；聚焦画家族
  focus ring（官方系统焦点矩形对位）
- a11y：`Role::Link` + label=文本（官方 AutomationControlType_Hyperlink
  直译）

## 使用的 token 与常量

token：`accent`、`hyperlink_hover`、`hyperlink_pressed`、`text_muted`、
`CORNER_CONTROL`（焦点环圆角随载体）。

组件专有常量（住 src/widgets/hyperlink_button.rs 旁）：`HYPERLINK_PADDING
= (0,6)`。

## 坑注

- **光标手型无通道**：egui 无 per-widget cursor API——官方构造期
  SetCursor(MouseCursorHand) 无法对位，hover 无手型是与官方的可见差异项
- **url 不进 API**：官方 OnClick → `Launcher::TryInvokeLauncher` 外部打开
  ——本库返回 `Response`，`clicked()` 消费归调用方（HL-2）
- **下划线载体 = epaint 文本布局位**（HL-1 实测定案，2026-11-20）：
  `WidgetText::underline()` 走 LayoutJob 的 underline stroke（epaint
  TextFormat::underline），由文本布局器绘制、非字体位——内置字体链渲染
  实测在档（kittest 断言 underline_renders_built_in_fonts 守回归：行内
  最大连续 accent 像素 run ≥15 判别——下划线行实测 28 连续，替换字形
  描边行总像素恰 20 但逐字断续、最大连续 ~5，总像素阈值与噪声持平不可
  判别 r1-I1；删线即红已自证），**无需**手绘 1px 底线兜底；线色随文字色
  同源
- **disabled 弱化是 painter 级整体 0.5×**：`add_enabled(false)` →
  `Ui::disable()` → `painter.multiply_opacity(0.5)`（egui ui.rs）作用于
  painter 整体——显式着色文本（text_muted 段色）**同样吃** 0.5 弱化，
  disabled 合成实测 ≈0.5×text_muted 叠底（dark ≈#3E4145 系）——与设计
  色档表「text_muted + 框架弱化」一致（r2-N2 机制表述更正——原「段色
  烘焙进 galley 不吃 alpha」与 egui 0.37 实况相反；flat_text_button 家族
  同况）
- **描边天然不产生**（原「载体描边压制」条随载体更换退役改写）：自拼帧
  无 egui 主题 frame 通道——底全透明 + 无描边即官方模板
  Background/BorderThickness 0 直译，零偏离（button.rs 家族
  「自拼帧描边直填」坑注同源）
- **前景切换无淡入**：hover/pressed 前景 1 帧延迟直接换色（真实 id 预读
  家族手法）——底色淡入动画不适用（无底可淡）

## 验收标准

- **断言**：`HYPERLINK_PADDING` == (0,6)；`Role::Link` + label=文本
  （get_by_role_and_label）；`clicked()` 信号（点击置位）；键盘 Enter 激活；
  disabled 断交互；下划线恒显（按钮下半区 accent 像素行扫描 ≥ 阈值——
  HL-1 实测守回归断言）；hyperlink_hover/pressed 槽值逐字归
  tests/palette.rs（48 行表）；全套绿门槛
- **快照**：dark 四态 rest/hover/pressed/disabled（disabled 独立色档——
  补回归面）
- **agent 读图**：链接 vs 普通文字辨识（accent+下划线）、灰化两级可辨且
  **不误判为禁用**（官方反直觉语义核对点）、下划线渲染形态
- **人验收**：hover 灰化观感拍板

权威全文：badge-hyperlink-password change `20-hyperlink-password.md`
（.temp 过程档案，清理后以本节为准）。
