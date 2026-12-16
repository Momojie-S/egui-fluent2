# info_bar_toast

## 用途

四档严重级别的屏幕方位浮层 toast（qfw 公开源 InfoBar 浮层宿主形态直译
——`position ≠ NONE` 进 InfoBarManager 的那半个形态）：命令式入队一枚
消息、自动消失、多例同角堆叠。用于操作结果回执（保存成功/失败）、后台
完成提醒等短生命周期瞬态消息；不必读、不阻断（官方 InfoBar 是 inline
常驻横幅且无浮层形态，官方无 toast 控件——本件语义源为 qfw 扩展，替代
控件口径同 [`info_bar`](info-bar.md)（inline 常驻横幅形态本体页）：
瞬态语境→Flyout、必须读→ContentDialog）。

## 规格

- **两段式 API**：`info_bar_toast(ctx, severity, title, message,
  duration, position)` 命令式入队（写 ctx Memory 队列，返回 `()`——基建
  函数非控件函数）+ `info_bar_toast_layer(ui)` 渲染入口（调用方在根 ui
  每帧挂一次，浮层不占布局）。**忘挂 layer = 永不显示**（v1 不做探测）
- **定位**：`Area` + `anchor(Align2, offset)` + `Order::Foreground`（与
  Modal 同层，同层叠放顺序由 Area 创建序定）；六方位（`ToastPosition`）：
  Top/Bottom 居中、TopLeft/TopRight/BottomLeft/BottomRight 四角；屏幕
  边距 `TOAST_MARGIN`(24)、同角堆叠间距 `TOAST_SPACING`(16)（qfw
  InfoBarManager :332-333 直译）；分桶 `(position, viewport_id)`——同角
  纵向堆叠、无上限（qfw 直译），TOP 系自上向下、BOTTOM 系自下向上，
  渲染序即堆叠序（先入先排靠边角）；摘除重排直跳（逐帧重算白得）
- **宽度**：`min(viewport 可用宽 − 2×24, TOAST_MAX_WIDTH)`；上限 320
  （无官方规范——对照 `TOOLTIP_MAX_WIDTH`=320 现役先例同值）；窗口
  resize 立即式逐帧重算白得
- **计时**：`duration` 秒制必填；`<= 0`（含 NaN/负零）常驻——唯一退出
  通道为关闭钮；常用档建议 3.0s（doc 建议非硬默认）；到期入退场
- **动效**（档位照官方 Motion 规范——qfw 自定的 slide 200ms 不直译）：
  入场 = Direct Entrance 167ms 滑移
  （cubic-bezier(0,0,0,1)，`key_spline` 单源；滑移 16px 自方位缘外，
  qfw :484-486 直译）+ Bare Minimum 83ms Linear 淡入；退场 = 83ms
  Linear 淡出（官方表格 Opacity 唯一指定档）走完移除；Closing 相期
  防御——退场中重复关/手动关忽略（状态机单向迁移）
- **显示时序**：入队后最迟下帧显示（同帧 layer 已跑过则次帧；入队先于
  layer 时当帧即见）
- **视觉**：info_bar 四档 severity 全套现役复用（底/盘/字形/关闭钮规格
  ——severity→色映射与 info_bar 同一表：Informational→`info_bg`/`accent`/
  `INFO`、Success→`success_bg`/`success`/`CHECKMARK`、Warning→
  `warning_bg`/`warning`/`WARNING`、Error→`error_bg`/`danger`/`ERROR`；
  字形恒 `text_inverse`、文本恒 `text_primary`）；本体最小高 48（
  `INFOBAR_MIN_HEIGHT`）、圆角 4、1px `border_default` 描边；固定横排
  三列（图标 | 文本列 | 关闭钮），文本列照 info_bar 纵排结构、复用其间
  距常量子集（pad top 14 → Title → 段距 4 → Message → pad bottom 18；
  无 Title 时 Message 直落 padding 无段距；顶位 14 为独立定值——
  未叠加 info_bar 的 `INFOBAR_VERTICAL_TITLE_GAP`，info_bar 有 Title
  行时顶位合计 28，本件差异申报；数值恰使单行 toast
  （14+16+18——16 = Body 行高、非 `TOAST_SPACING`，恰同值勿误读）满足
  最小高 48），Title/
  Message 各自 wrap（wrap 宽 = 本体宽 − 文本缩进 46 − 右收进 64——
  info_bar 纵排公式直引），多行高度由堆叠逐枚累加天然承接
- **本体 a11y**：`Role::Dialog`、Area 级单节点 label = title 文本
  （Title/Message 纯绘制不建段节点——无双匹配面）；关闭钮 `Role::Button`
  固定 label「关闭」（`INFOBAR_CLOSE_BUTTON_LABEL` 直引）

## 使用的 token 与常量

token：`info_bg`、`success_bg`、`warning_bg`、`error_bg`、`accent`、
`success`、`warning`、`danger`、`text_primary`、`text_secondary`、
`text_inverse`、`border_default`、`hover_bg`、`pressed_bg`、
`CORNER_CONTROL`（零新增——四档 severity 色全现役复用）。

组件专有常量（住 src/widgets/info_bar_toast.rs 旁，六个）：`TOAST_MARGIN`、
`TOAST_SPACING`、`TOAST_MAX_WIDTH`、`TOAST_ENTER_SECS`、`TOAST_FADE_SECS`、
`TOAST_SLIDE_DISTANCE`。类型：`ToastPosition`（六方位枚举）。

复用 info_bar 常量组（直引）：`INFOBAR_MIN_HEIGHT`、
`INFOBAR_CONTENT_LEFT_PADDING`、`INFOBAR_ICON_SIZE`、`INFOBAR_ICON_MARGIN`、
`INFOBAR_CLOSE_BUTTON_SIZE`、`INFOBAR_CLOSE_GLYPH_SIZE`、
`INFOBAR_CLOSE_BUTTON_MARGIN`、`INFOBAR_PANEL_RIGHT_MARGIN`、
`INFOBAR_VERTICAL_PADDING_TOP`、`INFOBAR_VERTICAL_MESSAGE_GAP`、
`INFOBAR_VERTICAL_MARGIN_BOTTOM`、`INFOBAR_CLOSE_BUTTON_LABEL`。

icons：`INFO`/`CHECKMARK`/`WARNING`/`ERROR`（四档 severity 图标）+
`CLOSE`（关闭钮字形），全部现役复用。

## 坑注

- **队列载体与 id 派生链**：IdTypeMap temp 存区（非
  persisted 不进序列化面）；序号自增器 u64 住 IdTypeMap；Area id =
  `("info_bar_toast", viewport, position, seq)`、动画状态键
  `("info_bar_toast_state", seq)` 同源派生——多例并存零撞号。实现期
  核实：egui 0.38 `Id::new` 已 deprecated，按同 salt 语义换
  `Id::unique(salt).with(...)` 等价派生（tooltip owner_key 先例同手法）
- **锁纪律**：渲染在 `data_mut` 闭包外——layer 开头一次只读
  克隆全部桶条目出锁、逐枚渲染（状态变化改本地副本）、渲染后一次
  `data_mut` 按 seq 批量写回。data 闭包内重入 `data_mut` 同线程死锁
  （tooltip 坑注先例同域）；viewport/time 求值同样在 data 闭包外
- **滑移手法钉死**：`Area::anchor` 的 offset 逐帧动画；
  `Area::current_pos` 是 setter 且与 anchor 互斥——不可用
- **Area 尺寸锚定本体**：`ui.interact` 不扩展 min_rect（hit-test 注册
  语义）——缺 `ui.expand_to_include_rect(bar_rect)` 时 Area 按文本列
  流宽锚定，本体宽出锚点（TopRight 档整条出窗、关闭钮落窗外点击失效
  ——首跑红灯实证），锚定前显式扩到本体 rect
- **淡入载体**：`ui.set_opacity(alpha)` 作用于该 ui 全部 painter 输出
  （底/盘/描边/文本/钮同 α 全覆盖）；首帧动画起点用出生时间戳手法
  （egui `animate_*` 新 id 首帧直达目标值不能驱动从 0 起的淡入——
  tooltip 坑注先例）；Area sizing pass 首帧以内容最小尺寸出图、次帧
  落定——首帧 α≈0 跳动不可见（content_dialog 坑注同域）；
  **set_opacity 是赋值非乘法**（`multiply_opacity` 才是继承 × 自身
  ）——本件作用域是弹层 Area 全新 ui、无继承弱化因子，赋值与乘法
  等价；子 ui 内淡入/弱化一律走乘法，赋值会覆盖继承的容器 disabled
  因子、破父链弱化（pivot 坑注先例同域）
- **duration 口径差异**：qfw `< 0` 常驻 / `== 0` 立即消失——本库秒制
  浮点统一 `<= 0` 常驻（`== 0` 立即消失语义不适用浮点秒制）；NaN 全
  比较 false 归常驻可手动关
- **关闭钮「关闭」多例双匹配**：多例并存时每枚均有关闭钮，kittest
  `get_by_label("关闭")` 多例下双匹配 panic 不可用（单例无碍）——多例
  测试定位关闭钮走 `root() + children_recursive()` 树遍历/序位通道；
  同理多例 title 需调用方保证区分度（本体 label = title）
- **换向布局不适用**：info_bar 宽度不足整组换向纵排——toast 浮层固定
  横排三列，长文本走文本列内 wrap（宽度上限不约束文本，折行高度由
  堆叠承接）
- **qfw drop 动画不做**：摘除后剩余条目重排直跳（逐帧重算白得）——
  qfw 200ms 重排下落动画不复刻（差异申报）
- **关闭来源不分辨**：qfw closedSignal 单信号直译——命令式
  API 无返回面载体
- **viewport 关闭残留**：队列桶按 viewport_id 分键，viewport 关闭后桶
  不再被遍历——残留至同 id viewport 重建（泄漏边界：单 viewport 应用
  无影响）
- **缺口申报**：Pro Toast 件族（Toast/ProgressToast/
  IndeterminateProgressToast/SimpleToastView/ProgressInfoBar）不立项
  （Pro 闭源不进基线既定原则）；桌面级宿主（qfw DesktopInfoBarView
  应用外屏幕通知）不做（egui 多 viewport 成本大、超应用内控件边界）；
  Pro Toast 左缘指示条不做（Pro 特有视觉）

## 验收标准

- **断言**：常量六枚（margin 24/spacing 16/max_width 320/enter 0.167/
  fade 0.083/slide 16）；ToastPosition 六值 + derive 面；两段式时序
  （入队后最迟下帧可见——kittest step 含 sizing 多 pass，契约取「下一
  step 周期必现」断言面，如实申报；当帧即见的非违约面独立覆盖）；
  duration 计时（0.5s 到期经退场移除）；`<= 0` 常驻（超长 time 仍在）；
  NaN/负零归常驻；手动关闭提前入退场（淡出期仍在→移除）；Closing 相期
  重复关不 panic 单向迁移；堆叠两枚同角纵排（间距 16、首枚贴边 24、
  同缘对齐；Top 系自上向下 + Bottom 系自下向上堆叠方向断言）；多例同
  title 双节点共存（树遍历计数）；六方位定位抽验
  （Top/Bottom/TopRight 边距 24）；宽度上限 320；Role 面（本体 Dialog/
  关闭钮 Button）；长 message wrap 高 > 单行高且折行高度进堆叠
- **快照**：9 张（dark informational/success/warning/error/bottom + light
  informational/error + dark stacked + dark persistent）稳态帧钉
  time=1.0 裸跑绿
- **agent 读图**：四档色可辨（底/盘/字形三面，与 info_bar 同判据）、
  方位定位正确（Top 贴顶 / Bottom 贴底 / TopRight 贴角）、堆叠纵排
  间距观感、常驻档带关闭钮、深浅对比
- **人验收**：toast 出现/消失节奏手感（167ms 入场档观感拍板）、入场
  滑移中帧不破碎（动效中帧截图截不出——快照矩阵全稳态帧，归实机
  动效走查）、堆叠拥挤场景观感、连点多枚实机堆叠
- 权威全文：change 测试面（.temp 过程档案，清理后以本节为准）
