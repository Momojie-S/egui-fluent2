# pivot

## 用途

页顶分区切换容器（WinUI `Pivot` 直译）：标题头（大字标题项横排）+
内容面板一体的顶层分区轻导航——固定分区（不可关闭不可重排、标题即
分区名）、内容区可换页。与 `tab_view` 的分工判据 = 官方
static/document 二分：文档型页签（可关闭/重排）用 `tab_view`；纯
视图切换选择器（无内容面板）用 `segmented`；表单互斥用
`radio_selected`。**官方 Win11 指南层不推荐本控件**（建议
SelectorBar / NavigationView / TabView 三替代——本库「官方全集驱动」
定位收录，选型时优先考虑三替代，坑注详见下）。选中索引
`usize` 由调用方持：恒有选中（控件内每帧 clamp）。

键盘方向键语义家族口径（勿互推）：pivot 的 ←/→ = 直接换选 + 焦点随迁
（官方 OnHeaderKeyDown MoveTo* 直译）；segmented / navigation_bar /
pips_pager = ←/→ 移焦不换选——四件各随正源（差异面：navigation_bar
带 Home/End 与回绕（egui 化裁定）、pips_pager 双键双轴无 Home/End
不回绕（官方无该面）、segmented 仅横轴单键——见各组件页）。

## 规格

### 容器

- 标题头：横排标题项、高恒 48（`PIVOT_HEADER_HEIGHT`）、项宽 =
  12 + 文字宽 + 12 各自然宽（无官方 min/max）、项间紧贴（视觉间隔
  = 相邻内距 12+12）；无容器底、无底线（官方背景资源全透明直译）
- 标题总宽超可用宽 = 横向裁切（官方 Carousel 轮转/静态滚动/导航钮
  不做——坑注；官方建议 carousel 模式 ≤5 标题）
- 内容面板：标题条下方贴接、占满剩余高、水平侧距 12
  （`PIVOT_ITEM_PADDING_HORIZONTAL`——官方 PivotItemMargin 水平分量，
  上下 0）；内容底色/装饰归调用方自绘（官方 PivotItemBackground
  透明直译）
- 恒有选中：`*selected` 每帧 clamp len-1（官方初始第 0 项直译）；
  空项集不渲染不动（content 不执行）

### 标题项

- 文字 24px（`PIVOT_HEADER_FONT_SIZE`——**Win10 残留字阶档**，现役
  Win11 ramp 无 24，官方模板逐字值直译——坑注）；水平内距 12
  （`PIVOT_HEADER_PADDING_HORIZONTAL`——官方 PivotHeaderItemMargin
  12,0,12,0 水平分量）；垂直居中；点击命中区 = 项全宽 × 48。
  官方模板字重 SemiLight(300)、CharacterSpacing −25（1/1000 em）
  无承载——标题以 regular(400) 渲染、字距不模拟（缺失申报，坑注）
- 前景灰化四阶（官方 Base 阶梯 60/80/100/40% α 阶）：未选中 rest
  `pivot_header_fg`（60%）→ hover/pressed `pivot_header_fg_hover`
  （80%，**变亮**）；选中 `text_primary`（100%）→ hover/pressed
  同 `pivot_header_fg_hover`（**反而变暗**——官方形态非 bug，坑注）；
  disabled `text_muted` + 框架 disabled_alpha 单重承载（官方 40%
  直译值不作绘制色，坑注申报）
- 选中下划线：高 2（`PIVOT_PIPE_HEIGHT`）× 横贯项全宽、贴项底缘、
  距底 2（`PIVOT_PIPE_BOTTOM_MARGIN`）、方角、色 `accent`；
  **瞬切无动画**（官方模板无 pipe storyboard——选中切换直接显隐，
  官方形态勿按「缺动画」报 bug）；未选中态隐、选中态显；
  **选中落 disabled 项时下划线隐、前景落 disabled 档**（Disabled 态
  Collapsed 直译——选中事实由 a11y selected 通道保持，Home/End 直切
  可产出该态）
- 背景全透明：标题项无底块无描边（hover/pressed 只变前景——官方 7
  槽 Background* 全 Transparent 直译）

### 动效（内容切换——单页 FlyIn）

- 换选（点击/键盘/调用方写回）= 新页 **±20px 滑入（767ms
  `PIVOT_FLY_IN_SECS`，Spline(0.1,0.9)(0.2,1.0)——方向随换选：前进
  从右 +20 / 后退从左 −20）+ 淡入 333ms `PIVOT_FADE_IN_SECS`（同
  Spline(0.1,0.9)(0.2,1.0)——官方 flyIn opacity useSpline=TRUE、与
  滑入同曲线各自时长归一；flyOut 淡出 67ms 才是 linear）**；边沿
  触发：仅帧间选中迁移起动画、首帧初始选中直落终态、点已选同值无
  动画；动画中途再换选 = 重设锚从新方向重新滑入（官方链式完成——
  简化申报）；动画期内容**命中随视觉偏移**（官方 RenderTransform
  平移活元素、命中随动——官方同构直译）；内容溢出面板不裁（官方
  XAML ClipToBounds=false 同构申报）
- **官方两段式的出画相省略申报**：官方旧页 ±7px/83ms 淡出 67ms
  （单页方案不实现——数值记档，回补口两页并绘）；总时长
  850ms→767ms
- 下划线瞬切与 hover 前景瞬时变档（官方无 transition——直译）

### 键盘与焦点

- **标题区 ←/→ 直接换选**（官方 OnHeaderKeyDown 直译）；
  换选 + 焦点随迁新选中项；相邻 disabled 跳过（**←/→ 步进限定**——
  本库 enabled 扩展字段自定语义，官方标题项无 enabled 交互面，申报）；
  **不回绕**（静态标题口径）；到端停（官方「到端走系统移焦」分支
  不复刻——焦点锁吞方向键，申报）
- **Home / End 换选首/末项**（官方 MoveToFirst/LastItem 直译；直切
  首/末不跳 disabled——跳过语义仅约束 ←/→ 步进，申报）；**无标题项
  聚焦时方向键 no-op**（官方「焦点在标题区时」前提直译）
- **Ctrl+PageDown / Ctrl+PageUp 换下/上一项**（官方 OnKeyDownImpl
  直译；触发条件 = 指针悬停容器内或焦点在标题项——egui 化裁定
  申报；钳位不回绕）；**Ctrl+Tab(±Shift) 不做**（tab_view 同款
  显式偏离——egui 事件广播双响应风险，官方行为在档回补口）
- Space/Enter 合成点击换选（egui 白得）；Tab 出入标题条 + 项间停靠
  （egui 焦点链白得——官方标题项 IsTabStop=False 容器持焦模型
  不同物，egui 键盘入口需要项可聚焦——egui 化裁定申报）
- 焦点环：家族焦点环（Outside + 圆角 4）贴标题项 rect（官方
  FocusFollower composition 跟随特化不复刻，坑注）

### a11y

容器 `Role::List`；标题项 `WidgetInfo::selected(Role::ListItem,
enabled, is_selected, label)`（官方 UIA = Selection 模式非 Tab 语义
——与 tab_view 的 TabList/Tab 不同物；egui selected 落 Toggled 非
Selected——框架 gap 坑注）；内容面板无独立 role 挂点。

## 使用的 token 与常量

token：`pivot_header_fg`、`pivot_header_fg_hover`（以上 palette 新增
两槽）、`text_primary`、`text_muted`、`accent`、`CORNER_CONTROL`。

组件专有常量（住 src/widgets/pivot.rs 旁，九枚 pub）：
`PIVOT_HEADER_HEIGHT`、`PIVOT_HEADER_FONT_SIZE`、
`PIVOT_HEADER_PADDING_HORIZONTAL`、`PIVOT_PIPE_HEIGHT`、
`PIVOT_PIPE_BOTTOM_MARGIN`、`PIVOT_ITEM_PADDING_HORIZONTAL`、
`PIVOT_FLY_IN_SECS`、`PIVOT_FADE_IN_SECS`、`PIVOT_FLY_IN_DISTANCE`。
另有私有常量（不入公开面，segmented 先例口径）：缓动曲线
`KEY_SPLINE_FLY_IN`(0.1,0.9)(0.2,1.0)、节点/动画锚 temp salt 三枚
（`ITEM_ID_SALT` / `PREV_SEL_SALT` / `SEL_ANIM_SALT`）。
icons：零新增（官方 PivotItem 无 icon 概念）。

## 坑注

- **官方 Win11 指南层不推荐**：learn 两处原文全录——设计指引页
  Warning：「The Pivot control is not recommended for Windows 11
  design patterns. We strongly recommend using one of these
  alternatives instead: SelectorBar control. / NavigationView (Use
  NavigationView instead of Pivot section for an example) /
  TabView.」；API 页 Remarks：「The Pivot control is not recommended
  for Windows 11 design patterns. When designing for Windows 11,
  consider using a NavigationView or TabView control instead of a
  Pivot control.」——控件未弃用（合约首版即有、模板/行为完整维护、
  Gallery 在册），本库「官方全集驱动」定位收录；选型指引：轻量视图
  切换优先 SelectorBar、顶层自适应导航优先 NavigationView、文档型
  页签优先 TabView
- **选中标题 hover/pressed 前景反而变暗**（100%→80%）是官方形态
  非 bug（官方 SelectionStates 逐态 setter 直译）；hover 后选中/
  未选中两档前景同值（80% 槽）——hover 态区分选中与否只靠下划线
  显隐，勿以前景深浅判选中
- **24px 是 Win10 残留字阶档**（现役 Win11 ramp 九档无 24）——官方
  模板 `PivotHeaderItemFontSize` setter 逐字值直译，非本库自选；
  `PIVOT_HEADER_FONT_SIZE` 住控件旁不进共享字阶
- **SemiLight(300) 无承载**：字体栈唯 regular+bold 两面（egui 无字重
  选择通道）——标题以 regular(400) 渲染，缺失申报（回补口 =
  FontFallback 加 light 字段 + 字体栈第三面）
- **CharacterSpacing −25 缺失**：egui 无字距原语（−25/1000 em 在
  24px 下 ≈−0.6px/字轻微收紧），观感靠 24px 字号近似，不模拟
- **官方两段式出画相省略**：单页 FlyIn 方案（本件裁定）不实现旧页
  ±7px/83ms 淡出 67ms 段（数值记档、回补口两页并绘）；勿按「缺
  出画动画」报 bug；「点击标题整页滚动过去」是 UWP 时代印象残留 =
  现源死分支不可达（官方状态机源 PivotStateMachine 对
  SetViewportOffset 三处调用全传 animate=FALSE）——非现行官方形态
- **内容淡入透明度须乘法**（egui API 语义陷阱）：
  `set_opacity` 是赋值——覆盖继承的 opacity_factor，会破容器
  disabled 父链弱化（容器弱化后内容不弱化，同屏不一致）；
  `multiply_opacity` 是乘法（继承 × 自身）——FlyIn 淡入走
  `child.multiply_opacity(fly_alpha)`（继承的容器 disabled 因子 ×
  淡入因子）；动画淡入/叠加弱化一律乘法（info_bar_toast/tooltip
  坑注同域）
- **官方死件不搬运**：`PivotHeaderItemFocusPipeFill` 死资源（三主题
  档定义齐全无消费点）、`c_easingExponent` 4.0 /
  `c_pivotFlickAnimationDuration` 0.4 声明未消费死常量、animate=TRUE
  死分支（前条）——四件只记档不进实现
- **手势不做**：官方三条 swipe guidance 逐字——「Tapping on a pivot
  item header navigates to that header's section content.」/「Swiping
  left or right on a pivot item header navigates to the adjacent
  section.」/「Swiping left or right on section content navigates to
  the adjacent section.」——egui 无 DManip 等价物（无跟手拖动/惯性/
  snap 回弹，降级形态观感损失 + 与 slider/横滚手势仲裁复杂）；
  UnselectedLocked 标题态（40px 右移淡出 330ms——手势拖动锁定期专属）
  连带不做
- **Carousel/溢出三件套不做**：恒静态标题形态、超宽裁切；**后果
  申报**：自然宽标题溢出时被裁的是右侧项，选中项本身可能在裁外且
  无任何滚动/轮转手段可寻回（本库恒静态形态）——消费方按官方
  「carousel 模式 ≤5 标题」建议控制项数自担；`IsHeaderItemsCarouselEnabled`
  无对应物申报；键盘不回绕是静态形态口径（官方动态回绕/静态不回绕
  二分）
- **Ctrl+Tab 不做**（tab_view 同款显式偏离——egui 事件广播模型控件
  与应用双响应风险；官方 OnKeyDownImpl 对应行为留作回补口）；
  Ctrl+PageUp/Down 触发条件是 egui 化裁定（指针悬停容器内或焦点在
  标题项——官方「焦点在内容区」不可检测 + 防多实例双响应）；**换页
  焦点暂收/归还语义无 egui 对位**（官方换页时内容区焦点暂收 Pivot、
  新页就位后归还——单页直绘下旧页聚焦控件随页销毁焦点必丢、新页
  控件属调用方树无从归还——缺失申报）
- **enabled 是本库家族扩展**：官方 PivotHeaderItem 无 enabled 交互
  面（Disabled 是纯视觉档）——点击不响应/键盘步进跳过/Home·End 直切
  不跳的三分语义系本库裁定；**直切落 disabled 项时焦点不随迁**
  （disabled 项不可聚焦）——焦点留原项的聚焦/选中分离态，官方无此
  概念（IsTabStop=False 容器持焦、FocusFollower 跟随选中），申报
- **selected 前景复用 `text_primary`**：官方 AltBaseHigh 纯白/纯黑
  （`#FFFFFFFF`/`#FF000000`）vs 本库 dark `#E8EAED`——同位偏离申报
  （segmented TextFill 先例）；disabled 前景家族口径
  `text_muted` + 框架弱化单重承载（官方 40% 直译值不作绘制色）
- **`pivot_header_fg_hover` dark round 参考 `#D2D2D3` 不取**（库内
  `mix_colors` 截断语义收敛 `#D1D2D2`——截断 209/210/210、round
  210/210/211）
- **标题项可聚焦**（egui 键盘入口需要）vs 官方 IsTabStop=False 容器
  持焦——egui 化裁定申报；Tab 逐项停靠偏离同 segmented 坑注口径；
  焦点环贴 rect（家族口径）vs 官方 FocusFollower 特化不复刻
- **缓做/不做留档**：IsLocked（回补口 `.locked(bool)`）、
  LeftHeader/RightHeader/Title、HeaderTemplate/TitleTemplate（XAML
  模板机制无 egui 通道）、SlideInAnimationGroup（附加属性无编排
  通道）、PivotItemLoading 系事件（immediate mode 无加载生命周期）、
  ElementSound/Gamepad（无对应通道）——各条回补口非死档
- **qfw 对照警示**：qfw Pivot 是纯标题条阉割版（无内容面板/无手势/
  无翻页动画，指示条 16×3 定值 18px 字非官方形态）——消费方拿 qfw
  当预期时勿对照本件报「缺 XX」；qfw squash-stretch 指示动画不取
  （几何不同构直译断裂）
- **换选通知**：官方 SelectionChanged 语义 = `*selected` 写回本身
  （不另发回调）——变化边沿调用方 diff
- **a11y selected 落 Toggled 非 Selected**（egui 0.37 框架 gap——
  tab_view/segmented 同口径；kittest 断言走 `accesskit_node()
  .toggled()` 通道）
- 快照字体：内置字体链——CJK 字符落替换形（allow_missing_glyphs；
  24px 大字随字体链渲染）——读图层知晓
- **正源层级**：WinUI 3 框架核心件（非 Toolkit）——实机对照入口 =
  WinUI Gallery 应用 Pivot 页

## 验收标准

- **断言**：
  - 规格值（常量值前置逐字）：九常量——标题行高 `48.0`、标题字号
    `24.0`、标题内距 `12.0`、下划线高 `2.0` / 距底 `2.0`、内容侧距
    `12.0`、滑入时长 `0.767` / 淡入时长 `0.333`、滑入距离 `20.0`
  - 色值：palette 两槽双值——`pivot_header_fg` `#A4A5A6`（dark）/
    `#666666`（light）、`pivot_header_fg_hover` `#D1D2D2`/`#333333`；
    同源独立槽交叉锁 `pivot_header_fg == hyperlink_hover`（dark/
    light 各一——同值恰合，语义位独立）
  - 选择行为：构造 `selected=0` → run → 第 0 项 selected 通道在档；
    点击第二项标题 → `*selected == 1`；点已选项 → `*selected` 不变
    且动画锚不设（同值无迁移）；disabled 项点击 → 不换；选中落
    disabled 项 → `*selected` 保持、selected 通道仍在档（选中事实
    保持）且渲染落 disabled 档（无下划线 + `text_muted`——Home/End
    直切可产出的事实态）；`selected=99` 越界 → run → 读回 `len-1`
    （clamp——恒有选中不变量）；空集（items=[]）→ run → 不 panic、
    `*selected` 不动、content 不执行、零尺寸占位取 Response
  - 键盘·标题区（**Pivot 官方语义——与 segmented 移焦不换选相反，
    勿互推**）：第一项 `.focus()` → run 一帧（filter 次帧生效）→
    ArrowRight → `*selected == 1` 且焦点随迁第二项（直接换选）；末项
    ArrowRight → `*selected` 不变（不回绕）；ArrowLeft 同构反向；
    key Home → `*selected == 0`、key End → `*selected == len-1`；
    无聚焦项 ArrowRight → `*selected` 不变（no-op）；焦点在 enabled
    项、相邻 disabled → ←/→ 步进跳过 disabled 找下一 enabled 项
    （Home/End 直切不跳——两分语义）
  - 键盘·内容区：指针悬停内容面板区（驱动点钉内容面板，非标题条）+
    Ctrl+PageDown → `*selected+1`（钳位）/ Ctrl+PageUp → `−1`（钳位）；
    指针不在容器内且焦点不在标题项 → Ctrl+PageDown 不响应；
    Ctrl+Tab 无绑定（不做——行为缺席不断言，以无按键响应路径覆盖）
  - 动画锚（边沿触发）：构造 `selected=0` 直拍 → settled（偏移 0、
    alpha 1.0——首帧直落）；点击第二项 → 同帧偏移 ∈ (0, 20] 且方向
    +1（前进从右）；写回 2→0 → 方向 −1（后退从左）；run 至收敛 →
    偏移 0、alpha 1.0 归位；动画中途再换选 → 锚重设（新方向起点）；
    双档时长各自归一（333ms 淡入先完不清锚——共用迁移锚）；插值
    端点与单调性走探针纯函数
  - 下划线几何与可见性：选中且 enabled 项下划线底缘 == 项 rect 底缘
    − `2.0`、高 `== 2.0`、宽 == 项 rect 宽（横贯全宽含内距区）；
    可见性三分支——选中且 enabled 显 / 未选中隐 / disabled 任意选中
    态隐；accent 色相归读图（像素色无独立断言通道）
  - 布局锚：标题条 rect 高 `== 48.0`（与内容字高无关的定值行高）；
    标题项宽 == `24.0 + 文字宽`（自然宽）；内容面板左缘 == 标题条
    左缘 + `12.0`、右缘 == 可用右缘 − `12.0`、顶 == 标题条底（贴接
    无缝）
  - a11y：容器 `Role::List`、标题项 `Role::ListItem` + label、选中项
    selected 通道（Toggled——框架 gap 口径）、disabled 项
    enabled=false；内容面板无独立 role 挂点（不挂 TabPanel——官方
    UIA 非 Tab 语义）
  - 命令门槛：smoke.png 重生成（gallery Pivot 演示组）裸跑绿；
    `cargo test` / `cargo clippy --all-targets` /
    `cargo build --example demo` 全绿零警告
- **快照**：13 张（dark 10 + light 3）入库且裸跑绿——dark
  `pivot-dark-rest-selected` / `-hover-unselected` / `-pressed-unselected` /
  `-selected-hover` / `-selected-pressed` / `-disabled` /
  `-disabled-selected` / `-focus` / `-second-selected` / `-content-pipe`
  + light `pivot-light-rest-selected` / `-hover-unselected` /
  `-selected-hover`。构造时序：rest-selected / second-selected =
  构造参数直拍（首帧直落——settled 确定性）；hover/pressed 四张 =
  `hover_at` / 按下不释放对应标题中心 → run → 快照（前景档瞬时变，
  单 run 直拍确定性）；disabled / disabled-selected = 构造参数直拍；
  focus = `.focus()` 直连 → run 一帧 → 快照；content-pipe = 与
  rest-selected 同构造、裁切特写窗口。动画态拍 settled 终态、动画
  中态不拍；夹具共用一套：三项不等长标题 + 每段内容页短文本；多
  快照 RENDER_LOCK 串行
- **agent 读图**：13 张逐张（判据）——选中/未选中区分判据 = 下划线
  在场（hover 后两档前景同值 80% 槽，**禁止以前景深浅判选中**）；
  selected-hover 前景变暗是官方形态非 bug（变暗档锚）；hover-
  unselected 前景变亮无底块（勿判缺 hover 块——背景全透明直译）；
  未选中灰化（60%）与选中高亮（100%）对比可辨；24px 大字观感成立；
  下划线全宽贴底距底 2；内容面板 12px 侧距在场（content-pipe 特写）；
  换选 settled 下划线落新项；disabled 与 disabled-selected 双载体
  均灰化无下划线（后者选中事实由 a11y 通道保持）；焦点环可见；
  深浅对比（light 灰化方向随主题翻转）；替换形口径——判占位形
  在场/位置/着色，不判字形形状
- **人验收**：demo 实机（`cargo run --example demo`）——点击标题换选
  FlyIn（±20px 滑入 + 淡入、方向随换选、动画期命中随视觉移动）、
  键盘 ←/→ 换选 + 焦点随迁、Home/End、Ctrl+PageUp/Down 换页、深浅
  主题切换、下划线瞬切（无伸缩无位移无淡变——官方形态勿按缺动画报）；
  **FlyIn 滑入节奏（767ms——超现役动效区间一倍+）手感拍板**
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节
  为准）
