# pips_pager

## 用途

分页圆点指示器（WinUI PipsPager 直译）：线性分页内容的页位伴生
指示与导航——pips 由页数数值合成（无项集概念），选中页以更大圆点
（径 6 vs 常态 4）标示；页数超出一次可见上限时视口滚动使选中 pip
居中；前后导航钮三档显隐。典型场景照片查看器 / 应用列表 / carousel，
常与 FlipView 类内容控件的选中索引双向配对（「页码无需视觉呈现」的
线性分页导航——官方 Remarks 口径）。

选型指引：固定分区顶层切换用 `pivot`（带内容面板）或 `segmented`
（纯视图切换）；本件是「选中态即页位指示」的轻量伴生件，不承载
内容区。

键盘方向键语义家族口径（勿互推）：`pivot` 的 ←/→ = 直接换选 + 焦点
随迁；`segmented` / `navigation_bar` / 本件 = ←/→ 移焦不换选——四件
各随正源（本件官方 TryMoveFocus、无 Home/End、双键双轴：←/↑ 同收
previous、→/↓ 同收 next，方向轴随排布方向）。

值模型：`selected: usize` 调用方持（恒有选中——官方 "A pip is
always selected"，初始第 0 项）；有限页每帧 clamp 到 pages−1、无限
页无上界；`number_of_pages: Option<usize>`，`None` = 无限模式
（pips 随选中前进按需增长、永不收缩），`Some(0)` = 空态（不渲染
不动）。

## 规格

几何（官方资源直译）：

| 面 | 值 |
|---|---|
| pip 命中区（水平 / 竖直） | 12×24 / 24×12（长轴 12、交叉轴 24） |
| pip 圆点径 | 常态 4 / 选中·悬停 6（命中区中心实心圆） |
| 导航钮 | 24×24，字形字号 8 |
| pip 间距 | 0（命中区贴邻） |
| 命中区圆角 / 焦点环 | `CORNER_CONTROL` 4 / 家族 Outside 环 |

pip 双轴状态矩阵（色轴 × 尺寸轴独立）：

| 态 | 圆点色 | 圆点径 |
|---|---|---|
| rest（未选中 / 选中同色） | `pips_pager_fg` | 4 / **6**（选中） |
| hover | `pips_pager_fg_active` | 6 |
| pressed | `pips_pager_fg_active` | 4（缩回） |
| disabled | `pips_pager_fg_disabled` | 不变 |

即色只区分 hover/pressed/disabled，尺寸只区分选中/悬停；选中态与
常态的差异是纯尺寸无色差（官方直译）。

导航钮：

- 色档与 pip 同族三键（rest `pips_pager_fg` / hover·pressed
  `pips_pager_fg_active` / disabled `pips_pager_fg_disabled`）；底
  与描边全态透明（零绘制）。
- 字形：竖直布局 prev=`PIPS_CHEVRON_UP`（EDDB）/ next=
  `PIPS_CHEVRON_DOWN`（EDDC）——官方模板码位基准朝向上下；水平布局
  prev=`PIPS_CHEVRON_LEFT`（E96F）/ next=`PIPS_CHEVRON_RIGHT`（E970）
  ——官方 RotateTransform −90° 换向的码位映射对位（egui painter 无
  旋转通道，视觉终点 = 左右小 chevron 同形）。
- 按压缩放 0.875（锚 = 钮中心，瞬切——按住保持、释放瞬回）。
- tooltip "Previous Page" / "Next Page"（兼 a11y label）。

可见性三档（`PipsPagerButtonVisibility`，默认 Collapsed）与到端状态机：

- `Visible`：恒占布局；到端 Hidden（占位不绘），非 wrap 时连 disabled。
- `VisibleOnPointerOver`：指针悬停容器或键盘焦点在容器内才显
  （占布局、显隐不抖）。
- `Collapsed`：不占布局（到端隐藏即布局收拢——官方语义，抖动如实
  保留）。
- 判定式：`is_generally_visible = (¬hidden_on_edge ∨ (wrap ∧ 有限页
  ∧ pages>1)) ∧ ¬空态`；hidden_on_edge(prev) = selected==0、
  hidden_on_edge(next) = selected==pages−1（无限模式 next 恒无端隐）。

滚动（溢出时）：

- 显示数 = 无限 `max_visible_pips` / 有限 `min(pages, max_visible_pips)`
  ；视口长轴 = 12 × 显示数、交叉轴 24；`max_visible_pips ≤ 0` 或
  `Some(0)` → 空态。
- 选中变化 → 偏移动画使选中 pip 居中（对齐比 0.5），端部自然 clamp；
  偏移唯一写入口（无直动滚动——官方滚动模式 Disabled 直译）。
- 裁外 pip 不可点不可 hover（视口裁剪直译）。

无限模式（`number_of_pages: None`）：pips 尺寸为**路径依赖态**——
变化沿触发镜像官方 UpdatePipsItems 分支（无可观察闭式公式）：
`Some(0)` 或可见上限 0 → 清空；无限帧 `min = max(selected+1,
max_visible_pips)` 不足则补齐、**选中恰落向量末位则追加一项**
（逐次推进序列 maxVis 5、selected 0→6：size 5→…→6→7→8，即
Page 1..8；一次跳置走 min 补齐 = 7——补齐后本帧不求值追加分支，
此后无事件沿稳定 7）；其余沿持存——翻回低位不收缩、可见上限降档
不回落、清空后重新生长（旧峰遗忘）。next 无上界、previous 饱和到
0、wrap 不适用（无末页）、next 钮无端隐。

动效（官方全瞬切直译）：

| 面 | 形态 |
|---|---|
| pip 径 4↔6 | 瞬切 |
| pip / 钮色档 | 瞬切 |
| 钮按压缩放 | 瞬切 0.875（按住保持、释放瞬回） |
| 滚动偏移 | 0.25s 动画（`PIPS_PAGER_SCROLL_ANIM_SECS`——官方 BringIntoView 数值未公开，自定值留档；`animate_value_with_time` 内建缓动、中途换选自动续走） |

键盘（双键双轴，无 Home/End——官方 OnKeyDown 仅四方向键）：

| 键 | 语义 |
|---|---|
| ← / ↑ | 焦点移 previous 方向（不换选、到端停、不回绕） |
| → / ↓ | 焦点移 next 方向（同上） |
| Enter / Space | 激活聚焦 pip = 换选 |
| Tab | 逐项停靠（pips → prev 钮 → next 钮——egui 焦点链注册自然序；官方模板序 prev/pips/next 的 Tab 面差异申报） |

焦点锁：聚焦项双轴恒锁（horizontal + vertical 方向键全走本件逻辑
——官方四方向键全拦截直译）。

a11y：容器 `Role::List`；pip `Role::Button` + selected 标注 + 文案
"Page N"（1 基）；导航钮 `Role::Button` + tooltip 同串文案。
Selection pattern（容器级）/ PositionInSet·SizeOfSet / 事件面缺位
（egui 无对应通道——见坑注）。

## 使用的 token 与常量

颜色（`palette` 三槽，官方三 token 截断收敛、pip 与导航钮共用）：
`pips_pager_fg` / `pips_pager_fg_active` / `pips_pager_fg_disabled`。

共享常量（spec.rs）：`CORNER_CONTROL`（命中区圆角与焦点环角）、
`FOCUS_RING_WIDTH`（视口 painter 直绘镜像 focus_ring.rs——相交短路
+ 硬裁剪双承载）。

组件常量（pips_pager.rs 旁，全 pub）：`PIPS_PAGER_PIP_HIT_SIZE`（12）、
`PIPS_PAGER_PIP_CROSS_SIZE`（24）、`PIPS_PAGER_PIP_DIAMETER`（4）、
`PIPS_PAGER_PIP_DIAMETER_SELECTED`（6）、`PIPS_PAGER_NAV_BUTTON_SIZE`
（24）、`PIPS_PAGER_NAV_GLYPH_SIZE`（8）、`PIPS_PAGER_NAV_PRESSED_SCALE`
（0.875）、`PIPS_PAGER_SCROLL_ANIM_SECS`（0.25）。

图标码位（icons::icon）：`PIPS_CHEVRON_UP`（EDDB）、
`PIPS_CHEVRON_DOWN`（EDDC）、`PIPS_CHEVRON_LEFT`（E96F）、
`PIPS_CHEVRON_RIGHT`（E970）。

## 坑注

- **选中态与常态同色**：选中差异是纯尺寸（4→6）无色差——dark 档
  勿以「选中更亮」判读；hover 才有色变（active 槽）且径同步放大。
- **官方状态切换全瞬切**（pip 径变、色档、钮按压缩放——Discrete
  KeyFrame 直译）：与本库 button 族 0.083s hover 淡入观感不同是官方
  形态非 bug；本件无 hover 淡入通道（无插值锚）。
- **水平档 chevron 是码位映射**（E96F/E970）非旋转：官方模板竖直
  基准码位（EDDB/EDDC）+ RotateTransform −90° 换向；egui painter 无
  旋转 galley 通道，水平档以语义朝向码位直绘——视觉与官方旋转终点
  同形，两档跨字形代际（EDDB/EDDC 8px 优选族 advance 2048 vs E96 族）
  微差申报。
- **Tab 落首个 pip 非选中 pip**：官方 GettingFocus 钩子把焦点定向到
  选中 pip，egui 无该钩子（可行性缺失）——egui 焦点链自然序申报；
  Tab 逐项停靠同 segmented 坑注口径。
- **双键双轴**：←/↑ 同收 previous、→/↓ 同收 next（官方 OnKeyDown
  不随排布方向分键）——水平 pager 按 ↑ 也走 previous 是官方
  形态；双轴焦点锁恒双锁，排布方向切换无 filter 残留。
- **到端 Hidden 与 Collapsed 语义不同**：Hidden = 占布局空间不绘制
  （`Visible`/`VisibleOnPointerOver` 档的到端子态）；Collapsed =
  不占布局。Collapsed 档到端隐藏的布局收拢抖动是官方语义非 bug。
- **无限模式 pips 尺寸路径依赖**：尺寸沿触发镜像官方 UpdatePipsItems
  分支（清空 / min 补齐 / 落末位追加——与官方调用沿精确等价）——
  「逐次推进」与「一次跳置」到同页尺寸不同（8 vs 7）是官方语义非
  bug；翻到高位再回低位、或可见上限降档，pips 数不回落；可见上限
  清零后恢复则重新生长（旧峰遗忘）。勿按「多余的 pips」报 bug。
  有限模式可见上限经 0 往返时，官方向量可能滞留空集（其重建沿缺
  失、pager 恒空白到下次页数变化）——本件每变化沿重推分支、恢复
  显示，取本件行为并申报（官方滞留空白为缺陷形态不复制）。
- **无限模式 selected 饱和边界**：`selected+1` 在 usize::MAX 处以
  饱和步进（`saturating_add`）承载——官方 Int32 同界；饱和算术位
  不 panic，但 usize::MAX 级 total 先行于 `Vec::with_capacity` 预
  分配 capacity overflow / 分配失败 panic（公开 API 可达）——端到
  端 panic 面如实申报，实操不可达定性不变。
- **`PIPS_PAGER_SCROLL_ANIM_SECS` 0.25 是自定值**：官方 BringIntoView
  动画数值未公开（XAML 系统默认）；0.25s 对位系统滚动观感量级
  （qfw 500ms 不取）。其余 7 枚常量均官方资源逐字直译。
- **disabled 弱化单重承载**：手绘 disabled 档直填
  `pips_pager_fg_disabled`，弱化由框架 disabled_alpha 0.5 单重承载，
  不另乘系数（双重弱化返祖——indicator 两层口径；segmented
  `SEGMENTED_DISABLED_OPACITY` 坑注同源）。
- **指针容差不复刻**：官方 1px 容差出界判定（防按钮自隐伪 exit），
  egui contains_pointer 实时判定无容差概念——申报。
- **色槽在异色底上观感偏移随库纪律**：官方半透明刷（白/黑 α 阶）在
  本库收敛为 over panel_bg 截断实色（全库既有限度）——pip 悬浮于
  图片等异色底上时与 WinUI 原生叠色有偏差，申报。
- **a11y 缺位组**：容器 Menu 角色 / Selection pattern /
  PositionInSet·SizeOfSet / SelectionPatternOnInvalidated 事件无
  egui 对应通道；pip selected 落 Toggled 非 Selected（框架 gap——
  tab_view/segmented 同口径）。
- **tooltip placement 分向不复刻**：官方水平档 Left/Right、竖直档
  Top/Bottom——本库 tooltip 家族无 left/right 通道，恒默认档申报；
  回补口 = tooltip 家族加 placement 变体。
- **正源层级**：WinUI 3 框架核心件（非 Toolkit）——实机对照入口 =
  WinUI Gallery 应用 PipsPager 页。
- **溢出态 Tab 焦点行为真空**：溢出态 Tab 焦点链可落裁外 pip（全
  注册裁定保持）——聚焦不可见（环被视口裁剪）、Enter 写回被相交
  判定拦截；官方 GettingFocus 定向 + BringIntoView 滚入两面缺位申
  报的连带面，非 bug。
- **裁外条带命中捕获**：全注册使裁外 pip rect 条带参与 hit-test——
  先于 pager 渲染的邻接控件在该条带的点击被不可见 pip 消费（写回
  已短路、事件已被吃）；动画瞬间 sliver ≤11px 瞬态，settled 态无。
- **键盘锁一帧真空窗**：双轴锁在焦点迁移次帧生效——迁移后紧邻帧
  到达的方向键事件不受锁过滤（egui had_focus_last_frame 守卫固有，
  segmented 家族共有）；实测路径（单按/驻留/按住重复）不受涉。

## 验收标准

- **断言**（摘要）：几何（pip 命中区 12×24 / 竖直 24×12 / 导航钮
  24×24 / 视口长 12×显示数 / 空间偏移三锚——首端 0 / 中位居中 /
  尾端 max）；常量与三槽值逐字；空态（零尺寸不动 selected）；clamp
  （有限页越界收敛 pages−1）；无限模式尺寸镜像（逐次推进落末位追加
  / 不收缩 / maxVis=0 清空重生长——路径依赖语义，程序化逐帧写驱动）；
  wrap 回绕值（0→pages−1 / pages−1→0 / 键盘不回绕）；导航钮
  点击步进（端停 / 无限无上界 / 页数 0/1 no-op）；is_generally_visible
  判定式（到端 Hidden 占位 / 非 wrap 连 disabled / wrap 恒显恒启 /
  无限 next 无端隐）；双键移焦不换选（←/↑ 同向、→/↓ 同向）；a11y
  节点（pip Button+selected+"Page N" / 钮 Button+文案）；Enter/Space
  激活聚焦 pip 换选
- **快照**（摘要）：10 张（dark 8 + light 2）+ smoke 重生成 + 窗高
  核对
- **读图**（摘要）：选中径差可辨 / hover 径色双变 / 焦点环醒目于
  12×24 命中区 / chevron 朝向正确（水平左右·竖直上下）/ 溢出居中
  形态 / 按压缩放可辨 / 色面恒中性灰族（无 accent）/ 空态无幽灵
  占位 / 钮色档与 pip 同族三档可辨
- **人验收**（摘要）：demo 实机滚动动画节奏（0.25s 手感）/ 钮 hover
  显隐节奏 / 深浅快切 / 竖直档排布
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节
  为准）
