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
  - 选中 rest：`accent` 底 + `accent_fg` 对勾；hover：
    `mix_colors(panel_bg, accent, 0.9)`（官方 AccentFillColorSecondary
    @0.9，dark `#026FC2` 比 rest 深/light `#196FBF` 零漂）；pressed：
    `mix_colors(panel_bg, accent, 0.8)`（官方 Tertiary @0.8，dark
    `#0566B0` / light `#337FC6`）
  - disabled 未选中：边框 50% alpha + 文字 `text_muted`；disabled 选中：底
    `accent_disabled_bg` 官方静态灰直填 + 对勾 50% alpha + 文字 `text_muted`
  - pressed 判定 `is_pointer_button_down_on()` 优先；焦点时对 box 画
    `paint_focus_ring`（Outside 描边）
- 文字不随 hover/pressed 变色；`border_focus` 本组件不消费（深色与
  `border_strong` 同值不可辨——hover/pressed 边框用 accent，见上）

## 使用的 token 与常量

token：`accent`、`accent_fg`、`accent_disabled_bg`、`panel_bg`（mix
起点）、`border_strong`、`hover_bg`、`pressed_bg`、`text_primary`、
`text_muted`、`CORNER_CONTROL`、`ITEM_SPACING_X`、`INTERACT_HEIGHT`、
`FOCUS_RING_WIDTH`。

组件专有常量（值随 §5.2 第三层记于本页，代码住 src/widgets/check_box.rs 旁）：
`CHECK_BOX_SIZE = 20.0`、`CHECK_MARK_STROKE = 2.0`、`CHECK_MARK_INSET = 4.0`。

状态档配色与判定由 `widgets/indicator.rs` 共享层单源（radio-button 迭代提炼）；
`ACCENT_HOVER_OPACITY` / `ACCENT_PRESSED_OPACITY` / `DISABLED_ALPHA` 住
共享层（值与坑注正文住处见 tokens.md「指示器共享层常量与 accent 交互档」节）。

## 坑注

- **disabled 弱化两层口径**（迭代㉑按 I4 结论落地改写）：disabled 选中底
  直填 `accent_disabled_bg` 常量后，底色 = egui 框架
  `visuals.disabled_alpha()`（默认 0.5）对 disabled `Ui` 的**单重**弱化
  （非无弱化）；选中标记（对勾）= 共享层 `gamma_multiply(0.5)` × 框架 0.5
  **双重**弱化（gamma_multiply 连 RGB 一起压暗）。按状态表推色对不上
  快照时先查这里（2026-11-17 实测记录；正文随常量住 indicator.rs）
- 选中 hover/pressed 底走官方 opacity 阶梯（AccentFillColor Secondary/
  Tertiary 画刷 Opacity 0.9/0.8 直译——`ACCENT_HOVER_OPACITY`/
  `ACCENT_PRESSED_OPACITY` 单源，迭代㉑换轨；dark hover #026FC2 比 rest
  深——方向随官方，收敛值随 tokens.md「accent 交互档」表）
- disabled 选中底 = `accent_disabled_bg` 官方静态灰直填——换系申报：
  官方灰丢 accent 色相，现役褪色蓝观感身份变化（迭代㉑）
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
