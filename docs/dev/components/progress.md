# progress_bar / progress_ring

## 用途

只读进度指示。条：任务进度可视化（Loading / Retrieving / Working 语义），
不确定态不阻塞交互；环：阻塞等待（Refreshing / Signing in / Connecting
语义）。`Some(f)` 确定性、`None` 不确定。error/paused 状态暂未封装。

## 规格

- 条：填充 3px 圆角 1.5、背轨 1px 圆角 0.5 垂直居中（超细不对称结构）、
  无边框、宽度随可用宽（下限 96）；填充 `accent`、背轨 `border_strong`
- 环：直径 size（调用方传参；官方默认 32、下限 16）、描边 3px@32（`size ×
  3/32` 比例随动）、无背环、单色 `accent`
- 确定性：条=左起 f×全宽填充（f=0 无填充）；环=弧 12 点钟起顺时针
  f×360°（Lottie 实锤：椭圆路径起点顶点 + Trim 直映零补偿，见坑注）
- 不确定：条=两胶囊（40%/60% 宽）2s 循环横移（起止容器外、容器内裁剪、
  KeySpline 0.4,0,0.6,1，背轨隐去）；环=两弧 TrimStart/TrimEnd 0→0.5 伸缩
  + 整体旋转 0→450→900°（2s 关键帧）+ 两弧 Opacity 交叉淡化
- 只读（Sense::hover，不进 Tab 序）；disabled 全库口径（框架 alpha）
- 动画时间驱动（ctx.time + request_repaint），位置为时间纯函数

## 使用的 token 与常量

token：`accent`、`border_strong`。

组件专有常量（住 src/widgets/progress.rs 旁）：`PROGRESS_BAR_HEIGHT = 3.0`、
`PROGRESS_TRACK_HEIGHT = 1.0`、`PROGRESS_BAR_CORNER = 1.5`、
`PROGRESS_TRACK_CORNER = 0.5`、`PROGRESS_RING_STROKE_RATIO`（3/32）、
`PROGRESS_RING_MIN_SIZE = 16.0`、`PROGRESS_CAPSULE_LONG = 0.6`、
`PROGRESS_CAPSULE_SHORT = 0.4`、`PROGRESS_CYCLE_SECS = 2.0`（缓动 KeySpline
参数亦为具名常量住同处）。

## 坑注

- 条背轨 1px 与填充 3px 不对称是 WinUI 3 辨识特征（背轨垂直居中、填充
  全高）——勿按「轨道同高」直觉改
- 官方不确定条动画期背轨 Opacity=0（两胶囊独占画面）——实现若保留背轨
  即偏离官方
- 环描边官方无独立主题资源（`ProgressRingStrokeThickness=4` 是无引用遗留
  值），实际粗细来自 Lottie 内部 7.5/80 画布比例——本库按 3/32 比例随
  size 缩放
- 环最小尺寸官方文档（20×20epx）与模板 MinWidth/MinHeight（16）不一致——
  本库取模板值 16（双出处留档）
- f=0 的条不画最小圆头（官方 Maximum==Minimum→宽 0 口径）；egui 内建
  ProgressBar 有最小圆头，勿混淆
- 动画快照：indeterminate 位置为时间纯函数，快照经 kittest 钉定
  `RawInput.time` + 单帧 `step()`（**含 indeterminate 的 harness 禁用
  `run()`**——request_repaint 使 settle 永不退出）；公开 API 面零污染
- 环弧方向实锤链：Lottie 椭圆路径起点为顶点（上端）默认顺时针（lottie-web
  `convertEllToPath` 一手）+ LottieToWinComp 对椭圆 Trim 直映零补偿（矩形
  才有起点差补偿）——12 点起顺时针为结构结论；末环依赖动画 json 椭圆未
  显式 d=3 的缺省推断（archive 不编码方向），官方环顺时针普遍观察与实现
  一致（2026-11-17 记录）
- 环弧端帽：epaint 0.37 无线帽 API——弧两端自补 `circle_filled` 圆盘
  （半径=线宽/2）端帽；disabled `multiply_opacity` 下圆盘与弧身重叠区有
  轻微双重混色（≤1.5px 半盘，可接受）
- 环中线半径 r=(size−stroke)/2（描边外缘贴齐分配矩形）——官方 Lottie
  14.0@32 留 0.5px 边距，本库 14.5 为有意偏离（2026-11-17 记录）
- 交叉淡化实为单帧硬切换（官方两刷子 Opacity 用 StepEasingFunction
  IsFinalStepSingleFrame）：u=0.5 中点跳变非渐变，任意相位恰一弧可见且
  切换瞬间两弧形态相同（无缝）——实现按「两弧各带 alpha、0 透明跳过绘制」
  忠实结构
- 圆角 u8 槽位：名义 1.5/0.5 经 `round()` 放大后由 epaint 半尺寸钳制回落
  ＝净值即名义值（直接 `as u8` 截断会丢圆头）
- AccessKit：Role::ProgressIndicator + 确定性 value=floor(f×100)、不确定
  无 value（egui 内建 ProgressBar 同口径）

## 验收标准

- **断言**：条行高 3.0 / 环 rect = size×size（传 32 即 32×32）；Role::
  ProgressIndicator 在档 + 确定性 value = floor(f×100)；只读（点击无状态变化、
  无焦点环）；indeterminate 钉 time 管线（`RawInput.time` → 单帧 `step()`，含
  indeterminate 的 harness 禁 `run()`）裸跑两次 byte 级一致；全套绿门槛
- **快照**：17 张（条 9：dark det-0/50/100/indeterminate/disabled + light 同四态；
  环 8：dark det-0/25/100/indeterminate/disabled + light det-25/indeterminate/
  disabled）裸跑绿
- **agent 读图**：17 张逐张——3px 填充与 1px 背轨不对称可辨、f=0 无填充、环弧
  起止方向、indeterminate 钉相位形态合理、disabled 弱化、深浅对比
- **人验收**：demo 实机确定性条/环随值正确、indeterminate 动感节奏（胶囊/弧
  形态）——动画手感归人眼
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
