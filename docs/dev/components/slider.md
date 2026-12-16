# slider / slider_stepped

## 用途

连续/步进数值滑块（水平）：设置区间内的一个值。点击轨道跳转、拖动 scrub、
键盘 ←→/Home/End。当前值反馈由调用方布局（官方建议值标签放滑块下方含单位）。
垂直滑块、刻度、数值气泡暂未封装。

## 规格

- 命中行高 32px、轨道高 4px 圆角 2px、thumb 外圈 22×22、内点 rest 12 /
  hover 14 / pressed 9（静态三档，官方 scale 净尺寸）；宽度随可用宽；
  thumb 中心行程 = 行宽 − 外圈（两端内缩 11px，端点不出界）
- 状态档（判定顺序 disabled → pressed → hovered）：**色档触发域=整行**——
  背轨 `border_strong` 恒定（官方 hover 不变色）、活动轨 `accent` 三档与
  内点色三档（hover/pressed 走官方 opacity 阶梯
  `mix_colors(panel_bg, accent, 0.9/0.8)`，rest = accent 本值）；**内点
  尺寸三档触发域=thumb 域**（rest 12 / hover 14 / pressed 9：指针在
  thumb 上放大、拖动 thumb 缩小，官方 scale 动画净尺寸；scrub 按轨道时
  尺寸保持 rest）；thumb 外圈 `panel_bg` + 1px `border_strong`
- 交互：点击行授焦（request_focus 惯例）+ 真主键指针点击/拖动按指针 x 跳转
  （stepped 落步点网格并 clamp；`step <= 0` panic）；键盘 ←→ 步进（stepped=
  step、连续=范围/50，写入落步点网格）、Home=min、End=max
- 焦点：整行 `paint_focus_ring`（Outside，corner=`CORNER_CONTROL`，对齐
  官方 FocusBorder 覆盖整行）
- disabled：全库口径（框架 alpha）

## 使用的 token 与常量

token：`accent`、`panel_bg`、`border_strong`、`CORNER_CONTROL`。
（indicator 共享层复用：官方 opacity 阶梯常量 `ACCENT_HOVER_OPACITY` /
`ACCENT_PRESSED_OPACITY`，thumb 外圈描边宽 `INDICATOR_BORDER_WIDTH`
——均不另立数值。）

组件专有常量（住 src/widgets/slider.rs 旁）：`SLIDER_ROW_HEIGHT = 32.0`、
`SLIDER_TRACK_HEIGHT = 4.0`、`SLIDER_TRACK_CORNER = 2.0`（u8）、
`SLIDER_THUMB_OUTER = 22.0`、`SLIDER_THUMB_DOT = 12.0`、
`SLIDER_THUMB_DOT_HOVER = 14.0`、`SLIDER_THUMB_DOT_PRESSED = 9.0`、
`SLIDER_KEYBOARD_STEP_RATIO`（连续键盘步进 = 范围 × 1/50）。

## 坑注

- 内点三档为静态净尺寸（12/14/9，官方 scale 1.167/0.71 换算），动画未引入
  （egui 无动画基建、快照帧敏感）——官方为 fast-out-slow-in 插值
  （2026-11-17 记录）
- thumb 外圈官方是 ControlSolidFillColorDefault（暗 #454545 / 亮 #FFF）+
  Elevation 渐变描边；本库映射为 panel_bg + border_strong（亮主题外圈=白
  同官方，暗主题取深底角色近似）——官方变体画刷引入 palette 前以此为准
- 连续滑块键盘步进量官方 SmallChange 默认值未查到（MS Learn 属性页不标），
  本库取范围/50——如后续对齐官方再翻
- 背轨官方是 ControlStrongFillColorDefault 半透明白系；本库以 border_strong
  结构灰承担（同未选中 check_box 边框口径）
- **合成点击拒绝（与 check_box 有意反例对）**：egui 给聚焦可点击控件合成
  FAKE_PRIMARY_CLICKED（键盘 Space/Enter、AccessKit Click）——本组件点击
  判定用 `clicked_by(Primary)` 拒掉合成点击（合成点击无指针位置语义，放行
  会把悬停位置当点击位静默写值）；check_box 恰恰相反依赖合成点击承接键盘
  切换（`clicked()` 是它的正确选择）。两处勿互抄（2026-11-17 实测打回记录）
- 行程零卫语句：行宽 ≤ 外圈（极端布局）时行程 ≤ 0，值映射除零会产 NaN
  永久污染 `*value`——`value_at` 对 travel ≤ 0 返回范围中点（2026-11-17
  实现期留档）
- AccessKit：节点 role=Slider + 当前值（egui `WidgetInfo::slider(enabled,
  value: f64, label)`——0.38 实际签名（output.rs:731），无范围参数，范围
  不入 AccessKit），键盘 Increment/Decrement 语义与 egui 原生一致
- 内点色三档与活动轨三档官方为 AccentFill Secondary/Tertiary 变体画刷
  （opacity 阶梯）——本库 hover/pressed 已随官方 opacity 阶梯换轨
  （`ACCENT_*_OPACITY` 单源，迭代㉑），rest = accent 本值；内点 rest
  官方 scale 0.86 的净视觉 ≈10.3px，本库取标称 12px（有意取整档）
  （2026-11-17 记录，2026-11-19 色档面换轨）

## 验收标准

- **断言**：行高 32.0；点轨跳转（25% 处点击 → 值 ≈25 容差 2.0；stepped(10) 点
  23% → 落 20 精确）；拖动 scrub（25%→75%）；键盘（连续 = 范围/50 精确、stepped
  = 一个 step、Home/End 端点；Space/Enter 合成点击**不写值**守卫）；disabled
  点击不写值；全套绿门槛
- **快照**：12 张（dark×8 = rest/行-hover/thumb-hover/pressed-75%/focus/min/max/
  disabled + light×4 = rest/pressed/focus/disabled）裸跑绿
- **agent 读图**：12 张逐张——双层 thumb 居中、内点三档尺寸可辨、行-hover 与
  thumb-hover 两态内点尺寸差可辨、活动轨/背轨分界清晰、min/max 端点 thumb 不
  出界、焦点环整行醒目、disabled 弱化、深浅对比度
- **人验收**：demo 实机拖动/点轨/键盘行为正常
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
