# check_box

## 用途

两态复选框：表单勾选项、列表多选。整行命中（点文字也切换）；键盘聚焦后
Space/Enter 切换（egui 内建）。

## 规格

- box 20×20、圆角 `CORNER_CONTROL`、边框 1px；box-label 间距 `ITEM_SPACING_X`；
  行高 `INTERACT_HEIGHT`；文字 Body 字阶（= `FONT_SIZE_BODY`，经
  `install_styles` 的 `TextStyle::Body` 绑定）；对勾为矢量路径（内缩 4px 的
  正方形内三点折线：左中 → 下中 → 右上，2px）——非图标字形（规避快照图标
  字体缺字形）
- 状态档（判定顺序 disabled → pressed → hovered）：
  - 未选中 rest：透明底 + 1px `border_strong`；hover：`hover_bg` + 1px `accent`
    边框；pressed：`pressed_bg` + 1px `accent` 边框（`border_focus` 深色与
    `border_strong` 同值不可辨，故 hover/pressed 边框用 accent）
  - 选中 rest：`accent` 底 + `accent_fg` 对勾；hover：`mix(accent, accent_fg, 0.10)`；
    pressed：`mix(accent, BLACK, 0.12)`
  - disabled 未选中：边框 50% alpha + 文字 `text_muted`；disabled 选中：底
    `mix(accent, window_bg, 0.45)` + 对勾 50% alpha + 文字 `text_muted`
  - pressed 判定 `is_pointer_button_down_on()` 优先；焦点时对 box 画
    `paint_focus_ring`（Outside 描边）
- 文字不随 hover/pressed 变色；`border_focus` 本组件不消费（深色与
  `border_strong` 同值不可辨——hover/pressed 边框用 accent，见上）

## 使用的 token 与常量

token：`accent`、`accent_fg`、`border_strong`、`hover_bg`、
`pressed_bg`、`text_primary`、`text_muted`、`window_bg`、`CORNER_CONTROL`、
`ITEM_SPACING_X`、`INTERACT_HEIGHT`、`FOCUS_RING_WIDTH`。

组件专有常量（值随 §5.2 第三层记于本页，代码住 src/widgets/check_box.rs 旁）：
`CHECK_BOX_SIZE = 20.0`、`CHECK_MARK_STROKE = 2.0`、`CHECK_MARK_INSET = 4.0`。

状态档配色与判定由 `widgets/indicator.rs` 共享层单源（radio-button 迭代提炼）；
`DISABLED_ALPHA` 随迁共享层（值与坑注正文住处见 tokens.md「指示器共享层
常量」节）。

## 坑注

- **disabled 双重弱化**：egui 框架对 disabled `Ui` 会再乘
  `visuals.disabled_alpha()`（默认 0.5）——共享层 `DISABLED_ALPHA` 叠加框架
  层后，实测有效 alpha ≈ 25% 而非纸面 50%；且 `gamma_multiply` 连
  RGB 一起压暗。视觉方向无害，但按状态表推色对不上快照时先查这里
  （2026-11-17 实测记录；正文随常量住 indicator.rs）
- 状态色阶梯（hover 提亮 10% / pressed 压暗 12%）与 WinUI 官方 token 系
  （AccentFillColorSecondary/Tertiary 画刷）是同效不同源的推导——官方变体
  画刷引入 palette 前以此为准（2026-11-17 记录）
- disabled 弱化（边框/对勾 50% alpha + text_muted）为自定推导，官方用
  Disabled 系主题画刷——同效不同源，随上条一并重审
- 键盘切换勿改用 `clicked_by(Primary)`——会拒掉 AccessKit/键盘的合成点击

## 验收标准

- **断言**：点击切换 + AccessKit checked 同步翻转 + 键盘 Space 切换；行高 28.0；
  全套绿门槛（`cargo test` / `cargo clippy --all-targets` / demo build 零警告）
- **快照**：14 张（dark×10 态含 checked-focus/-hover/-pressed、disabled 双态 +
  light×4）裸跑绿；焦点环 Outside 载体 = focus 与 checked-focus 两张
- **agent 读图**：14 张逐张——对勾清晰、状态档可辨（含 pressed/disabled 差异）、
  焦点环醒目、无错位
- **人验收**：demo 实机勾选交互 + 深浅快切正常
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
