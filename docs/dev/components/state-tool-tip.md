# state_tool_tip（+ `StateTipState`）

## 用途

「状态进行中」浮层（qfw StateToolTip 直译——**非官方形态**，opt-in）：
加载（spinner 步进旋转）→ 完成（对勾驻留）→ 淡出自毁全周期的状态小气泡，
调用方持状态机、屏幕坐标定位直给。任务进行中/完成回执场景；与 teaching_tip
同属浮层家族的语义对位件（半持久气泡、非悬停提示），载体独立——官方明文
状态提示不归 TeachingTip（关系见下「与 teaching_tip / progress 的关系」）。

## 规格

### 本体

- 尺寸公式：宽 = max(标题宽, max(内容宽, 200)) + 56（
  `STATE_TIP_WIDTH_EXTRA`——左列 32 让位 + 右缘 24 的 qfw 固定留白直译；
  内容宽地板 200（`STATE_TIP_CONTENT_MIN_WIDTH`，qfw contentLabel
  setMinimumWidth 直译）——短文案下气泡宽 256 起）× 高 51（
  `STATE_TIP_HEIGHT`）
- 布局（qfw 直译）：标题行 @ (32, 9)（`TITLE_POS`——x = 32 为左列
  spinner 槽让位）+ 内容行 @ (12, 27)（`CONTENT_POS`——spinner 下方）；
  关闭钮 12×12（`CLOSE_SIZE`）右缘距 12（`CLOSE_RIGHT_MARGIN`，落点
  (width − 24, 19)）
- 圆角 `CORNER_WINDOW`(8)（qfw 7 收敛家族档）；底色 `layer_bg`（qfw
  ThemeColorDark1 收敛）；文字 `text_primary`（qfw 白/黑字收敛）；字号
  标题 14（`FONT_SIZE_BODY`）、内容 12（`FONT_SIZE_SMALL`）——qfw 的 13
  无官方 ramp 档收敛申报（坑注）
- 文本单行不折行（Extend 自然宽进尺寸公式）
- 出场无动画（qfw 构造即常驻直译，非降级）

### spinner 与完成对勾

- spinner 16×16（`SPINNER_SIZE`）圆心 (19, 18)（`SPINNER_CENTER`）；形态
  收敛 progress 环族弧线（270° 缺口弧、描边 1.5px——progress 环描边比例
  3/32 随 16px 缩放；色 `accent`）——qfw 原件为 SYNC 字形整枚旋转，形态
  收敛申报；步进 50ms/拍（`SPINNER_STEP_SECS`）+20°（`SPINNER_STEP_DEG`）、
  一圈 900ms（`SPINNER_CYCLE_SECS`）；**角度纯函数钉死**：
  `angle(t) = (20 × floor((t − t₀) / 0.05)) mod 360`（t₀ = 加载态进入
  时刻——t=0 角 0°、首拍 50ms 后 20°、0.9s 整圈回 0°；`ctx.time` 驱动，
  kittest 钉 time 可测）
- 完成对勾 16×16（`CHECKMARK_SIZE`）@ 左上 (11, 10)（`CHECKMARK_POS`）、
  字形 `CHECKMARK`(E73E)、色 `text_primary`

### 状态机（四相位单向）

```text
加载（构造即入）──spinner 步进旋转
   │ set_done(now)
完成 ──对勾驻留 1 秒（DONE_DWELL_SECS）
   │ 1s 到
淡出 ──200ms alpha 1→0（FADE_OUT_SECS）→ 自毁
   ↺ ✕ 手动关：无淡出直隐 → 移除
```

- `StateTipState` 调用方持（立即式惯例）：相位 + 加载进入时刻 t₀ + **内
  建唯一 Id**（构造时生成一次、状态生命周期内恒定；源 = 进程级 AtomicU64
  计数器派生——egui `Id::unique` 是固定种子哈希、字面量源多实例必撞，
  坑注）；`new(now)` 构造即入加载态、`set_done(now)` 切完成（qfw
  setState(True) 直译——加载态外调用忽略，单向状态机）、`finished()`
  终态判定（淡出完成**或手动关**均 true——调用方可据此停挂）、
  `closed()` 手动关信号（✕ 点击直隐后 true）
- 终态判别矩阵：`finished()==true && closed()==false` ⇒ 淡出自毁路径；
  `finished()==true && closed()==true` ⇒ 手动关路径（无淡出直隐）
- 相位迁移 = `ctx.time` 纯函数（kittest 钉 `RawInput.time` 可测——
  progress 钉 time 管线先例）；完成驻留期定时唤醒（`request_repaint_after`
  生产帧持续驱动）

### 载体与定位

- 载体 = egui `Area`（`Order::Foreground` 浮窗语义——info_bar_toast Area
  先例；直接画进当前 Ui 会受父布局裁切/层序拖累，不符浮窗语义）
- `pos` = 屏幕坐标（egui 全局系，气泡左上角，`Area::fixed_pos` 直挂）——
  直给不代定位不避让（qfw demo 手动 move 同构）；Ui 内任意 widget rect
  即屏幕坐标直传即可
- 多实例 = 每实例一份 state ⇒ Id 零撞车，允许同屏各自独立定位
- API：`state_tool_tip(ui, pos, state, title, content) -> egui::Response`
  ——返回气泡体命中（**不含 ✕**——✕ 点击走 `state.closed()`）；终态后
  调用是 no-op（零尺寸命中、不建 Area 节点）

### 与 teaching_tip / progress 的关系

- **与 teaching_tip**：同属浮层家族（半持久气泡、非悬停提示）的语义对位
  件，载体独立（`Area` 直挂 vs `Popup`）；官方明文状态提示不归
  TeachingTip——非官方来源按方法论 opt-in 提供（独立函数，不涉默认行为
  路径）；teaching_tip 非目标层 Id 按 Ui 持久派生会撞层（其模块 doc 坑注
  申报），多实例浮层场景归本件（内建唯一 Id）
- **与 progress**：spinner 弧线绘制复用 progress.rs 提权的 `stroke_arc`
  （pub(crate) 弧线 painter——Round 端帽折线近似，270° 缺口弧形态与
  progress 环规格同构）；同批提权的 `cycle_phase`（pub(crate) 归一化
  相位）为 progress 环不确定动画单源，本件步进角度走自己的钉死纯函数

## 使用的 token 与常量

token：`layer_bg`、`text_primary`、`accent`（spinner 弧）、`hover_bg`
（✕ hover 淡底）、`CORNER_WINDOW`、`FONT_SIZE_BODY`、`FONT_SIZE_SMALL`。

组件专有常量（住 src/widgets/state_tool_tip.rs 旁，十六枚 pub）：
`STATE_TIP_WIDTH_EXTRA`、`STATE_TIP_HEIGHT`、`STATE_TIP_CONTENT_MIN_WIDTH`、
`SPINNER_STEP_SECS`、`SPINNER_STEP_DEG`、`SPINNER_CYCLE_SECS`、
`DONE_DWELL_SECS`、`FADE_OUT_SECS`、`SPINNER_SIZE`、`SPINNER_CENTER`、
`CHECKMARK_SIZE`、`CHECKMARK_POS`、`CLOSE_SIZE`、`CLOSE_RIGHT_MARGIN`、
`TITLE_POS`、`CONTENT_POS`。另有私有量 `SPINNER_STROKE`(1.5)、
`SPINNER_SWEEP`(270°)——弧形态收敛派生值，不入公开 API 面。

icons：`CLOSE`(E711)、`CHECKMARK`(E73E) 现役复用（零新增）。

## 坑注

- **非官方形态**：qfw 纯自研无官方背书（官方明文状态提示不归
  TeachingTip）——方法论 opt-in 申报（独立函数不涉默认行为路径）；视觉
  收敛家族档（圆角 8/`layer_bg` 底/`text_primary` 字）与 qfw 自家值
  （圆角 7/ThemeColorDark1/白黑字）差异逐项申报
- **字号收敛**：标题 14 = Body 档、内容 13→12 = Small 档——qfw 的 13 无
  官方 ramp 档（12 Caption / 14 Body）且本库 13 是 `FONT_SIZE_MONO` 等
  宽档不得占用
- **坐标口径**：`pos` 为屏幕坐标（egui 全局系，`Area::fixed_pos` 直挂）
  ——qfw move() 为父窗坐标（qfw demo parent 即主窗，语义等价），差异
  申报
- **多实例避让不做**：qfw getSuitablePos 是辅助函数非强制——定位直给
  同构；内建唯一 Id（进程级计数器派生——egui `Id::unique` 固定种子哈希、
  同 source 同 Id，字面量源多实例必撞）保证多实例 Id 不相撞
- **Qt update() 重绘打断 spinner 是 Qt 特性**——egui 纯函数旋转
  （`ctx.time` 驱动）无此问题（直译注）
- **spinner 通道**：progress.rs 弧线 painter（`stroke_arc` pub(crate)
  提权）+ `ctx.time` 纯函数（钉 time 可测）；角度函数钉死
  `angle(t) = (20 × floor((t − t₀) / 0.05)) mod 360`；f64 残差注——断
  言钉 t₀=0，规避任意 t₀ 减法残差落在整数拍边界之下的假红族
- **出场无动画**：qfw 构造即常驻无淡入——直译口径，非降级

## 验收标准

- **断言**：尺寸公式两档（短文案宽 = 256——200 地板生效；长文案宽 = 内
  容宽 + 56；高 51）；状态机四相位钉 time 逐值断言（t=0 角 0°、t₀+0.05
  角 20° 首拍、t₀+0.45 角 180°、t₀+0.9 角 0° 整圈——按钉死函数断言，钉
  t₀=0）；set_done 后对勾态驻留 1s → 200ms 淡出 → `finished()==true` 且
  `closed()==false`；手动关：✕ 点击 → 移除（无淡出直隐）→
  `closed()==true` 且 `finished()==true`；set_done 前无对勾（像素面
  accent 清零）；多实例两份 state 同屏 Id 不相撞（各自可独立交互）；全
  套绿门槛
- **快照**：5 张（dark loading/done/fading + light loading/done，加载态
  钉 time）+ smoke 重生成必带；快照字体 = 内置字体链——✕ E711/对勾
  E73E/CJK 落替换形（`allow_missing_glyphs`），读图层知晓
- **agent 读图**：5 张逐张——spinner 居中与形态（钉 time 中帧——节奏归
  人验收，读图层不判）/ 对勾态色彩 / 尺寸紧凑观感（200 地板下不空旷）/
  深浅对比；字形判占位/位置/着色不判形状
- **人验收**：状态切换节奏手感（1s 驻留 / 200ms 淡出——qfw 直译口径
  拍板）
- 权威全文：change `20-state-tool-tip.md`「测试面」表（.temp 过程档案，
  清理后以本节为准）
