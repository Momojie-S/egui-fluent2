# content_dialog

## 用途

内容对话框（WinUI ContentDialog 直译）：模态浮层——烟层（30% 黑
全屏拦截）+ 居中对话框（标题 + 内容闭包 + 命令钮行）。用于阻断性
确认与处置——用户必须先处置对话框才能继续（与 info_bar 非模态
inline 通知对面：页内上下文提示归 info_bar，阻断确认归对话框）。
点钮或 Esc 关闭，结果（ContentDialogResult）回调调用方。

## 规格

### 浮层结构

- 烟层：全屏 30% 黑（`CONTENT_DIALOG_SMOKE`，两主题同值）；**点
  烟层不关**（官方纯模态无 light dismiss）；层下交互屏蔽（egui
  modal 层内建）
- 对话框：窗口居中；宽度 = 内容需宽 clamp(320, 548)
  （`CONTENT_DIALOG_MIN_WIDTH`/`MAX_WIDTH`）；高度 = 内容需高
  clamp(184, 756)（`MIN_HEIGHT`/`MAX_HEIGHT`）；底 `dialog_bg`
  + 边框 1px `dialog_border` + 圆角 8 四角（`CORNER_WINDOW`）
- `full_size_desired` 档：高度拉满窗口（仍受 MaxHeight 756 夹、
  宽度不受影响——官方仅纵向拉伸一处改动直译）；命令区钉底、内容
  区吃剩余高

### 对话框四区

- **内容区**（`dialog_content_bg` 提亮底整行铺满 + padding 24
  `CONTENT_DIALOG_PADDING`）：标题（20 SemiBold `FONT_SIZE_SUBTITLE`
  + MaxLines 2 截断、下距 12 `CONTENT_DIALOG_TITLE_SPACE_BELOW`；
  空 title = 标题行收起不画不占）
  + `content(ui)` 闭包（正文 14 `FONT_SIZE_BODY`；内容超高时纵向
  滚动）
- **分隔线**：1px `border_default`（内容区↔命令区之间；命令区
  不可见时不画）
- **命令钮行**（padding 24 + 对话框底色）：三钮 Primary/Secondary/
  Close 按 `Option` 可见性布局——三钮等分列（间距 8
  `CONTENT_DIALOG_BUTTON_SPACING`）、两钮对半、**单钮占右半列**
  （官方单钮态仅隐藏其余钮不动列宽直译）、无钮整区不画；钮宽列
  Stretch 拉满、高随现役按钮样式自然高
- 普通钮 = 现役标准钮全链；默认钮 = 现役实底钮（accent）全链 +
  **accent 让位焦点**（焦点进命令区后 accent 只落焦点所在钮——
  焦点回 content 时 accent 回默认钮）；默认钮 hover/pressed 走官方
  opacity 阶梯（`mix_colors(panel_bg, accent, ACCENT_HOVER_OPACITY 0.9 /
  ACCENT_PRESSED_OPACITY 0.8)`——底统一传 panel_bg）；disabled default
  钮走 `accent_disabled_bg` 官方静态灰直填（官方 AccentFillColorDisabled
  直译——迭代㉑换轨）

### 动效

入场：缩放 1.05→1.0 @250ms（`CONTENT_DIALOG_OPEN_SCALE_SECS`）+
淡入 @83ms（`CONTENT_DIALOG_FADE_SECS`）；退场：缩放 1.0→1.05
@167ms（`CONTENT_DIALOG_CLOSE_SCALE_SECS`）+ 淡出 @83ms；缩放缓动
KeySpline 实值 "0,0,0,1" 走通用解算器 `progress::key_spline`（combo/
toggle/expander 同源手法；原解析闭式与该曲线数学恒等，消重归一）。
Result 在退场完成后发出；退场期不可命中。状态切换（钮 hover/pressed、
accent 换位、全尺寸档）全瞬时；默认钮底色 0.083s 过渡——与出入场
淡入淡出共用 `CONTENT_DIALOG_FADE_SECS` 一值两语义（官方 Trans.h
fade 与 BackgroundTransition 同锚 83ms，不拆分命名）。

### 键盘与焦点

- **Esc**：关钮链——有关钮文本 → 合成关钮点击（同点击链，结果
  None）；无关钮 → 直关结果 None
- **Enter**：默认钮已设且对应钮可用 → 合成默认钮点击；未设 →
  无操作（不关不选）
- **Tab**：modal 层内循环不逃逸（官方 TabFocusNavigation=Cycle 直
  译——egui modal 层原生围栏承担：Tab/Shift+Tab 只走对话框内控件
  且自动环绕）
- **初始焦点三段链**：content 首个可聚焦元素 → DefaultButton 对应
  钮 → 命令区第一个可见钮；关闭后焦点恢复打开前原位
- disabled 钮不响应；Enter 的默认钮判定跳过不可用钮

### 单实例

打开请求时已有对话框在 modal 层 → 忽略新开（open 写回 false）+
debug_assert（官方多开为错误——本库无异常通道以 debug 断言承担；
测试面以 should_panic 验证）。

## 使用的 token 与常量

token：`dialog_bg`、`dialog_content_bg`、`dialog_border`、
`border_default`、`text_primary`、`accent`、`accent_fg`（accent 档反白
文字）、`accent_disabled_bg`（disabled 默认钮直填）、`panel_bg`（mix
起点）、`ACCENT_HOVER_OPACITY` / `ACCENT_PRESSED_OPACITY`（默认钮
hover/pressed opacity 阶梯，indicator.rs 单源）、`CORNER_WINDOW`、
`FONT_SIZE_BODY`、`FONT_SIZE_SUBTITLE`、`FOCUS_RING_WIDTH`。

组件专有常量（住 src/widgets/content_dialog.rs 旁，十一枚 pub）：
`CONTENT_DIALOG_MIN_WIDTH`、`CONTENT_DIALOG_MAX_WIDTH`、
`CONTENT_DIALOG_MIN_HEIGHT`、`CONTENT_DIALOG_MAX_HEIGHT`、
`CONTENT_DIALOG_PADDING`、`CONTENT_DIALOG_TITLE_SPACE_BELOW`、
`CONTENT_DIALOG_BUTTON_SPACING`、`CONTENT_DIALOG_SMOKE`、
`CONTENT_DIALOG_OPEN_SCALE_SECS`、`CONTENT_DIALOG_CLOSE_SCALE_SECS`、
`CONTENT_DIALOG_FADE_SECS`。icons：无消费（对话框无官方图标位）。

## 坑注

- **ContentDialogResult 三成员无 Close**（勿自造四值）：关钮点击/
  Esc 归 `None`——官方语义「非命令关闭」同值，调用方无法区分
  「点了取消钮」vs「按了 Esc」（官方模型如此）；官方另有系统返回/
  GamepadB 两路同归 None（本库无对应基建）；**程序关闭不产生
  Result**（每帧立即式口径）；四成员的是 `ContentDialogButton`
  （DefaultButton 专用），两枚举易混
- 官方 ContentDialog 类两代模板并存：dxaml generic.xaml 是
  SystemControl 老链（烟层 60%、标题 Normal、500ms 动画、无圆角）
  ——**本库锚 WinUI 2 v2 链**（烟层 30%、SemiBold、250/167/83ms、
  圆角 8）；引官方数值勿从 dxaml generic.xaml 取
- **点烟层不关**是官方语义（纯模态无 light dismiss）——egui Modal
  默认「背景点击关闭」被屏蔽，偏离 egui 默认行为处
- Esc 走**关钮链**而非 egui Modal should_close 的直关——语义等价
  性：有关钮时 Esc 与点关钮走同一条回调链（官方 ExecuteCloseAction
  直译）
- 官方 `ControlFastOutSlowInKeySpline` 实值是 "0,0,0,1"（贝塞尔
  (0,0)(0,1)）——名字叫 fast-out-slow-in、值不是常规认知的
  (0.8,0)(0.2,1)，照抄数值勿按名字脑补。本库出入场缩放统一走
  `progress::key_spline` 通用牛顿解算器 + "0,0,0,1" 元组（combo/
  toggle/expander 同源手法）；原解析闭式 y(x) = 3x^(2/3) − 2x
  （贝塞尔 x(u)=u³ 反解代入 y(u)=3u²−2u³ 的恒等式）与解算器在该
  曲线上最大偏差 Δy ≈ 8e-4 亚像素零漂——消重归一后不再保留两实现
- **默认钮底色过渡是色追赶非时间因子插值**（`animate_bg` 手法，
  不提炼共享件）：temp 存显示色、每帧向目标色按步长
  `stable_dt/CONTENT_DIALOG_FADE_SECS` 混合追赶、步长过小无进展时
  直接落目标防振荡——与 `animate_value_with_time`（时间因子插值）
  机制不同源；button `hover_fade_factor` 亦不同源（二档因子 + 混色
  公式异源），三处 animate 各自独立是现状口径
- **关闭钮无 enabled 面**（官方 API 不存在 IsCloseButtonEnabled）：
  关闭钮恒可用——「保证永远有出路」安全语义，本库 builder 也不给
  close 禁用槽
- 标题 20 SemiBold 超基础字阶 ramp（14/16）——`FONT_SIZE_SUBTITLE`
  是共享 ramp 新档（非对话框私藏；官方 20 档用于对话框标题类大
  标题）；SemiBold 字重走现役 bold 槽（字体链无独立 SemiBold）
- `dialog_bg` 与 `layer_bg` **不同源不同值**（官方
  SolidBackgroundFillColorBase vs LayerFill 两资源——dark #202020
  vs #212223、light #F3F3F3 vs #FAFBFC），勿复用替代；light 档
  「内容区白、命令区灰」的上亮下暗是 Win11 对话框辨识特征
  （light `dialog_content_bg` = 纯白不透明）
- 官方 `ShowAsync` 是异步方法、`Hide()` 可程序化关闭——本库
  `open: &mut bool` 调用方持为每帧立即式化；**程序关闭（调用方写回
  false）= 立即消失、无退场动画、不发 Result**（每帧立即式口径）
  ——官方 Hide() 走退场转场 + Closed(None)，显式偏离坑注；官方
  多开抛 ERROR_CONTENTDIALOG_MULTIPLE_OPEN——本库无异常
  通道，debug_assert + 忽略承担
- **Result 在退场动画完成后发**（官方 Closed 事件时序直译）——
  调用方在 on_result 触发时对话框已不可见；需要「点击即知」的
  场景用返回值（点击帧返回）
- 官方 Closing 可取消事件 + 双 Deferral（异步延长关闭）不做——
  egui 无 async/取消通道；点钮后先发 *ButtonClick 再可取消的
  官方时序收敛为单 on_result
- 官方 ContentDialogPlacement 三档（Popup/InPlace/实验
  UnconstrainedPopup）——单 Popup 档；InPlace「按父容器隔离可
  多开」的官方细节不适用本库单实例口径
- 阴影为视觉近似：官方 ApplyElevationEffect（drop-shadow 模式
  baseElevation=128）——egui Frame 阴影参数近似，非精确 elevation
  复刻
- a11y：默认钮 IsDefault 语义 accesskit 无槽——丢失（读屏用户
  无法感知默认钮）；无 Title 时官方取 content 纯文本截断作
  AutomationName 的退化行为不做（label 置空）
- 官方 GamepadB 关闭 / 系统返回钮关闭 / SIP 软键盘避让——egui 无
  对应基建，不做
- 官方 TitleTemplate / 按钮 Command / 按钮 Style 槽——XAML 机制
  无对位，不做
- 官方遗留按钮尺寸资源（MinWidth 130 / MaxWidth 202 / Height 32）
  未被现行模板引用——勿当现役数值引用
- **egui 预派 Id 与 Button 自分配 Id 永不相同**：对控件钮做
  interact/hover/pressed 判定不可预派 `id.with(salt)`——egui
  Button 用 `ui.next_auto_id()` 自分配，两者永不相等（判定全部
  静默失效且测试全绿不暴露）；须用真实 Id 上一帧捕获表
  （渲染后读 `read_response` 持久化，三消费点 hover/pressed/
  焦点判定同表）
- **焦点链帧一陷阱**：`move_focus` 在 modal gate 未生效帧不消费
  ——初始焦点判定用 `top_modal_layer` 生效判定而非帧计数；方向键
  空间焦点导航不分层（可移出对话框到层下控件——egui 框架行为，
  Tab 围栏规格外，偏离申报）
- 内容超高（需高 > 756 夹值）时 ScrollArea 纵向滚动——官方为
  MaxHeight 内截断，egui 化为滚动（显式偏离留档）
- disabled default 钮灰档即正典公式：fill = `accent_disabled_bg` 官方
  静态灰直填（与 filled_button/toggle_switch/indicator 同源——官方
  AccentFillColorDisabled 收敛实色，迭代㉑换轨；dialog 底收敛理想
  #434343/#BFBFBF vs 直填常量偏差 dark 2/light 10 LSB——单常量裁定，
  偏差对照对象从不渲染、无同屏对照面）；egui `add_enabled` 淡化在
  像素面抹平值面差异（实测：直填灰渲染像素与旧 45% mix 档相同，≈
  对话框底）——像素断言对灰档公式无验证力（形态回归钉保留），公式
  以本条为正典

## 验收标准

- **断言**：十一常量值逐字（320/548/184/756/24/12/8/SMOKE 0x4D 黑/0.250/0.167/
  0.083）+ `FONT_SIZE_SUBTITLE==20.0` 红先；palette 三新槽深浅实值；打开态（标题
  在档 + 对话框居中 ±1px）；Primary 点击退场完成收 `Primary`、Close 收 `None`；
  Esc 关钮链全覆盖（有关钮同点关结果 / 双钮无 close 直关 / 无钮直关——均
  None）；Enter 默认钮（未设则无操作）；三钮等分 ±1px、单钮右半列右对齐
  （右缘钉 −PADDING + 左缘钉中线+间距/2 双钉防假绿）；无钮对话框零 Button
  节点且更矮（命令区+分隔线整体不画）；disabled secondary 点击无响应 + Enter
  跳过；尺寸夹制（窄内容宽 320 下限 / 超高 ≤756 上限）；full_size_desired 两
  子句（窗 800 → 高 756 / 窗 600 → 高 600 + 命令区钉底断言）；单实例二开
  debug_assert panic（should_panic）；焦点链（content 首可聚焦 → 默认钮）；退场
  时序（点钮帧 open 仍真 → 推帧过 167+83ms 后关且 Result 已发）；程序关闭
  （直接写 false 下帧不可见、无 Result、状态机清）；accent 让位色面 + disabled
  默认钮灰档像素取样（焦点换位 accent 随迁 / 淡化灰档）；全套绿门槛
- **快照**：12 张（dark rest/default-hover/primary-hover/disabled-button/
  no-title/two-button/single-close/full-size + light rest/default-hover/
  two-button/full-size）裸跑 byte 级稳定
- **agent 读图**：12 张逐张——烟层存在且深于对话框、light 档「上白下灰」
  特征、默认钮 accent 档辨识、单钮右半列右对齐、圆角 8、标题 20 字阶、深浅
  文字对比度、无渲染异常（「30% 黑深度」快照黑清屏环境不可判——移归人验收）
- **人验收**：出入场动画手感（250/167/83 节奏、缩放 1.05 观感）、模态烟层深度
  实机判、Esc/Enter 实机链路、demo 全参数演示过目
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
