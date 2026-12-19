# flow_layout / adaptive_flow_layout（流式布局）

## 用途

流式排列容器（qfw FlowLayout / AdaptiveFlowLayout 直译——**非官方形态**，opt-in：
WinUI 3 稳定 api 无同名对位控件；`LinedFlowLayout` 是等高变宽形态、`UniformGridLayout`
是等宽网格形态，均非本件语义；`Microsoft.UI.Xaml.Controls.FlowLayout` / `WrapPanel`
仅 Windows App SDK 2.0-experimental）。两个入口：

- **`flow_layout` / `FlowLayout`**：按顺序左到右排项、放不下换行；行高取行内最高项；
  行内项左上对齐、保持自身自然尺寸。适合标签组、按钮组、混合尺寸小件的自动换行。
- **`adaptive_flow_layout` / `AdaptiveFlowLayout`**：按最小项宽算每行可放列数、把可用宽
  等分成等宽卡片（可设最大卡宽封顶）；每项装进固定宽 cell（高随内容）。适合卡片墙 /
  设置卡列表 / 图片网格等希望每行填满、随可用宽自动增减列数的场景。

选型：等宽网格且行高也统一的需求，本件不强制行高（行高 = 行内最高 cell）；单行横排
用 `ui.horizontal*`；一列纵排用 `ui.vertical` / `Layout::top_down`。

## 规格

### FlowLayout

- 容器：宽 = 调用点 `available_width()` 撑满；高 = 内容总高；起点 = 调用点左上。
  空闭包高 0（仍占一个父级 item 间隔）。
- 排布：从左到右逐项自然尺寸；当前行剩余宽**小于**下一项宽时换行（恰好等于不换）；
  首项不因超宽预换行（溢出右缘占首行）。行高 = 行内最高项；行内其余项**顶对齐**
  （左上角贴齐），不垂直居中、不拉伸。
- 间距：默认水平 10.0 / 垂直 10.0（`FLOW_LAYOUT_DEFAULT_HORIZONTAL_SPACING` /
  `FLOW_LAYOUT_DEFAULT_VERTICAL_SPACING`），可经 builder 分别改设（负值钳 0）。
- 项类型：任意 `Ui` 自然分配件（`allocate_exact_size`、`allocate_ui_with_layout` 固定宽
  子 Ui、`label`、本库控件）。容器把 `wrap_mode` 设为 `Extend`，继承到全部子 Ui：
  直接 `ui.label` 为单行不换行原子项（**不要**在 Flow 容器内用
  `Label::wrap_mode(TextWrapMode::Wrap)` 作项——其多行分支以 `ui.max_rect()` 左缘定位，
  会与前项/tail 重叠）。文本要换行请放进固定宽 `allocate_ui_with_layout` 子 Ui，并在
  子 Ui 内显式重置 `wrap_mode`（子 Ui 用 `top_down` 时置 `None` 即可；横排子 Ui 须
  显式 `Some(TextWrapMode::Wrap)`）以覆盖继承的 `Extend`。
- 状态：无（零绘制、无颜色、无焦点、无交互角色、无动画）。

### AdaptiveFlowLayout

- 列数：`min_w > 0` 时 `cols = max(1, floor((avail + h_sp) / (min_w + h_sp)))`，否则 1
  （`min_w ≤ 0` 退化 1 列）。默认 `min_w = 200.0`（`ADAPTIVE_FLOW_LAYOUT_DEFAULT_WIDGET_MINIMUM_WIDTH`）。
- 卡宽：`cols > 1` 时 `w = floor((avail − (cols−1)·h_sp) / cols)`，否则 `w = avail`；
  若设了 `max_w` 且 `w > max_w` 则 `w = max_w`（**不重算 cols**）；最后钳 `w ≥ 0`。
- 列边界：每 `cols` 个项强制换行；`max_w` 封顶后右侧留白，不改变每行列数。
- cell：固定宽 `w`；内 `available_width() == w`；高 = 内容自然高；行高 = 行内最高 cell。
  容器显式设 `wrap_mode = Some(TextWrapMode::Wrap)`（不依赖竖排默认；嵌套在 Flow 等
  `Extend` 作用域内仍保持 cell 内文本换行）。
- 间距：默认水平 10.0 / 垂直 10.0（`ADAPTIVE_FLOW_LAYOUT_DEFAULT_HORIZONTAL_SPACING` /
  `ADAPTIVE_FLOW_LAYOUT_DEFAULT_VERTICAL_SPACING`），可经 builder 改设（负值钳 0）。
- 默认最大宽 `None`（builder `.widget_maximum_width(..)` 默认不封顶）。
- 状态：无（同 FlowLayout）。

## 使用的 token 与常量

无颜色 token、无图标码位、无共享常量（`spec.rs` / `tokens.md` 零改动）。

组件常量（`src/widgets/flow_layout.rs` 旁，全 `pub`）：
`FLOW_LAYOUT_DEFAULT_HORIZONTAL_SPACING`（10.0）、
`FLOW_LAYOUT_DEFAULT_VERTICAL_SPACING`（10.0）、
`ADAPTIVE_FLOW_LAYOUT_DEFAULT_WIDGET_MINIMUM_WIDTH`（200.0）、
`ADAPTIVE_FLOW_LAYOUT_DEFAULT_HORIZONTAL_SPACING`（10.0）、
`ADAPTIVE_FLOW_LAYOUT_DEFAULT_VERTICAL_SPACING`（10.0）。

## 坑注

- **非官方形态**：qfw 纯自研布局（无官方 WinUI 控件对位）；不套用 `LinedFlowLayout`
  的等高/对齐/拉伸语义。消费方按 qfw 语义预期使用。
- **无动画**：qfw `needAni` 默认关；immediate-mode 无 retained item 动画通道，本件不做
  逐项几何动画/防抖（qfw 默认值亦为关）。
- **超宽首项撑宽容器**：首项宽于可用宽时放在首行并溢出右缘，且容器 min_rect 被内容
  撑宽（egui 布局特性）——同一父级后续 sibling 的位置与父可用宽都会被撑大；需避免请
  自行给项限宽。
- **长文本换行**：FlowLayout 容器内 `ui.label` 为单行不换行原子项（容器 `wrap_mode =
  Extend` 继承到全部子 Ui 防错位）。要换行：把内容放进固定宽 `allocate_ui_with_layout`
  子 Ui，并在子 Ui 内显式重置 `wrap_mode`——子 Ui 用 `top_down` 时置 `None` 即可，横排
  子 Ui 须显式 `Some(TextWrapMode::Wrap)`（横排置 `None` 仍回落 `Extend` 不换行）。
  **不要**在 Flow 容器内用 `Label::wrap_mode(TextWrapMode::Wrap)`
  作项——其多行分支以 `ui.max_rect()` 左缘定位，会与前项/tail 重叠。
- **组合项需显式给宽**：`ui.horizontal(...)` / `ui.scope_builder(...)` 直接作为 flow 项
  不会换行（其可用宽语义是剩余宽而非自然宽）；组合项请用
  `ui.allocate_ui_with_layout(vec2(w, 0.0), …)` 固定宽包装。
- **Adaptive cell 不强拉子控件**：cell 用 `Layout::top_down(Align::Min)`，不拉伸直接
  子控件（按钮保持自然宽左对齐）；要铺满卡宽请用 `ui.set_min_width(cell_w)` 或
  `allocate_exact_size(vec2(available_width(), h))` 的卡片容器（如 `card`）。
- **封顶不重算列数**：`widget_maximum_width` 小于均分宽时，每行仍按最小项宽算出的列数
  换行，行尾留空白（qfw 原语义，非缺陷）。
- **空闭包占间隔**：空闭包容器高 0 但推进父级 cursor 一个 `item_spacing`（布局引擎
  行为）；连续空布局会留出纵向空隙。
- **极端参数**：`widget_minimum_width ≤ 0` → 列数 1、卡宽 = 可用宽；最大宽为负 → 卡宽
  钳 0（**零尺寸内容**才得零宽 cell；普通内容如 `ui.label` 会按自然宽溢出，不 panic）。
  负间距钳 0。

## 验收标准

- **断言**（摘要）：5 枚组件常量逐字；Flow 混合高度行分配 / 严格 `>` 换行边界（190 vs
  189）/ 首项超宽（容器撑宽 + 溢出后 sibling 位置）/ 自定义与负间距钳 0 / 空闭包 / 行内
  顶对齐 / 容器宽撑满 / Extend 原子性与固定宽子 Ui 重置 wrap_mode 换行；Adaptive 列数
  阈值（310 vs 309）与 floor 均分宽（155）、封顶（120/50）列数不变、负参数（min ≤ 0 →
  1 列；max -10 → 卡宽 0）、空闭包、嵌套 Flow 内仍换行；返回值 `InnerResponse` 的
  `response.rect.width` / 容器总高；容器零绘制（像素透明/仅背景）与零 `widget_info`
  （无交互节点）
- **快照**（摘要）：4 张（dark 3 + light 1）：Flow 混合高度（按钮/label/固定高子 Ui 复合
  `box`/`sub` 7 项两行）、Adaptive 等宽卡、Flow 文字项 Extend 不重叠、Adaptive max 封顶
  （2 列 120 宽卡墙，行尾留白 70）；smoke 重生成 + 窗高核对
- **读图**（摘要）：行内顶对齐可辨、行距与列距均匀、最大行不溢出右缘（正常宽度项）、
  Adaptive 列数/宽度均匀、长 label 在 card 内换行无重叠、封顶行尾留白可辨
- **人验收**（摘要）：demo 实机缩放窗口——Flow 换行节奏与间距观感、Adaptive 改宽后
  列数/卡宽重排、卡片内控件排列与左对齐、深浅主题下无额外绘制（纯布局）

权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）。
