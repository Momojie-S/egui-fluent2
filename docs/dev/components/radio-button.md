# radio_selected / radio_value

## 用途

互斥单选钮：多选一组只取一。整行命中；键盘聚焦后 Space/Enter 选中
（radio 只选不取消，动词非「切换」）。bool 场景用 `radio_selected`，枚举
场景用 `radio_value`（同值点击无变化）。

## 规格

- 圆 20×20（半径 10）、边框 1px；选中内点直径 12px 实心 `accent_fg`（对齐
  官方 `RadioButtonCheckGlyphSize`）；圆-label 间距 `ITEM_SPACING_X`；行高
  `INTERACT_HEIGHT`；文字 Body 字阶
- 状态档与 check_box 同源同表（`widgets/indicator.rs` 共享层保证；判定顺序
  disabled → pressed → hovered；hover/pressed 边框 accent；选中 hover/pressed
  走官方 opacity 阶梯同源）；档位差异：选中态边框恒 1px 与填充同色（WinUI
  Selected 态同笔画 `RadioButtonOuterEllipseStrokeSelected`，视觉无描边）
- 焦点：`has_focus()` 时对圆外接正方形画 `paint_focus_ring`（Outside，
  corner = `CORNER_CONTROL`）
- disabled：同 check_box 坑注（egui 框架层 disabled_alpha 叠加）
- 点击语义：radio 家族只选不取消（`radio_selected` 置 true；`radio_value` 置
  alternative，同值点击无变化）；互斥由同一 `&mut T` 天然保证，取消由调用方
  组逻辑承担

## 使用的 token 与常量

token：同 check_box（`border_focus` 不消费）。

组件专有常量（住 src/widgets/radio_button.rs 旁）：`RADIO_SIZE = 20.0`、
`RADIO_DOT_DIAMETER = 12.0`。

指示器共享层常量（住 src/widgets/indicator.rs，值见 tokens.md「指示器共享层
常量与 accent 交互档」节）：`INDICATOR_BORDER_WIDTH`、`DISABLED_ALPHA`、
`ACCENT_HOVER_OPACITY`、`ACCENT_PRESSED_OPACITY`（+ palette 字段
`accent_disabled_bg`——disabled 选中底直填）。

## 坑注

- 状态档配色由 `widgets/indicator.rs` 共享层单源——改状态阶梯两组件同步生效，
  勿在组件旁另写推导
- 选中态的 1px 同色描边在组件层自绘、不进共享层：共享层选中档
  `border = None`（check_box 选中态官方无描边）。同色描边若由共享层统一
  承载，check_box 圆角方在 disabled fade 叠加下会发生 AA 合成漂移
  （2026-11-17 实测，radio-dark-disabled-selected 基准因此重生成）——形状与
  描边是个性，判定与配色才是共享面
- AccessKit 断言陷阱：egui 对 RadioButton 只写 `set_toggled` 从不写 Selected
  旗标——断言选中态用 `toggled() == Some(Toggled::True)`（同 check_box 口径），
  勿断言 Selected 旗标
- disabled 弱化两层口径（底=框架单重弱化、选中标记=gamma×框架双重）：正文
  见 indicator.rs `DISABLED_ALPHA` 常量旁（本页坑注同 check_box）

## 验收标准

- **断言**：`radio_value` 互斥（点击换选 + AccessKit `toggled()` 通道——勿断言
  Selected 旗标）；`radio_selected` 只选不取消（已选态点击不变）；键盘 Tab + Space；
  行高 28.0；全套绿门槛
- **快照**：14 张（dark×10 + light×4，状态集同 check_box 矩阵）裸跑绿；共享层
  提炼后 check_box 既有 14 张零漂移（byte 级——重构安全网）
- **agent 读图**：14 张逐张——内点居中、状态可辨、无错位
- **人验收**：demo 实机单选互斥正常
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
