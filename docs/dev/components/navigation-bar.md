# navigation_bar

## 用途

静态图标导航栏（qfw NavigationBar 直译；**qfw 自有形态——WinUI 3
官方不存在名为 NavigationBar 的控件**，非官方形态件收录，身份申报
见坑注首条）：竖排堆叠项侧边栏——图标上、文字下（64×58 项格），
点击项选中（左缘 4×24 accent 竖胶囊指示器 + 弹性滑动动画），供
应用级页面切换的单层平项导航。与 `navigation_view` 的分工判据：
需要树形层级 / 汉堡开合 pane（320↔48）/ 内容区一体容器用
`navigation_view`；只需要一层平项的窄栏单选用本件——两者项形态
不同物（navigation_view 项横排 36 高 vs 本件堆叠 58 高），折叠档
48 图标列与本件 72 堆叠栏形似不同件。选中索引 `Option<usize>`
由调用方持：初始无选中是合法态；内容切换归调用方（本件无内容区）。

键盘方向键语义家族口径（勿互推）：本件 ↑/↓ 移焦不换选（Home/End 与
回绕系 egui 化裁定）；pivot 为换选 + 焦点随迁——四件各随正源
（pips_pager 双键双轴、无 Home/End 不回绕；segmented 仅横轴单键——
见各组件页）。

## 规格

### 容器

- 栏宽 72 = 左右边距 4×2 + 项宽 64（推导值——
  `NAV_BAR_MARGIN_HORIZONTAL`×2 + `NAV_BAR_ITEM_WIDTH`）；栏高占满
  可用高；底透明不画（透窗底）
- 两区：主区（items）+ 底区（footer_items，锚底）；**区间距 4 =
  两区并存时的最小间距**（`NAV_BAR_SECTION_SPACING`——栏高占满可用
  高 + footer 锚底形态下两区实距随栏高伸缩，常量保证下限、恰值仅
  贴底临界出现）、项间距 4（`NAV_BAR_ITEM_SPACING`）、栏垂直
  padding 5（`NAV_BAR_PADDING_VERTICAL`）
- 项超可用高 = 纵向裁剪（无滚动基建——qfw SCROLL 滚动区不做，
  坑注）
- 空两区不渲染不动 `*selected`（零尺寸占位）

### 项格

- 固定 64×58（`NAV_BAR_ITEM_WIDTH`/`NAV_BAR_ITEM_HEIGHT`）、圆角 5
  （`NAV_BAR_ITEM_CORNER_RADIUS`）、宽不随文字伸缩（长文字单行
  省略居中）
- 图标 20×20 @ y13 顶锚（`NAV_BAR_ICON_SIZE`/`NAV_BAR_ICON_TOP`，
  x 水平居中）；文字区 y32 高 26 居中（`NAV_BAR_TEXT_TOP`/
  `NAV_BAR_TEXT_HEIGHT`）、字号 11px（`NAV_BAR_ITEM_FONT_SIZE`——
  官方字阶 ramp 无 11、qfw 自有值，坑注）
- 图标透明度档：未选中 rest/pressed 0.6
  （`NAV_BAR_ICON_REST_OPACITY`）、hover 全强度、选中恒全强度
  （qfw 条件分支直译——nb.py L121 排除 isSelected/isAboutSelected）；
  disabled 档弱化由框架 disabled_alpha 单重承载
- 点击命中区 = 项格全 64×58

### 选中指示器

- 左缘竖胶囊条 4×24 圆角 2（`NAV_BAR_INDICATOR_WIDTH`/`HEIGHT`/
  `RADIUS`）、贴项格左缘、垂直锚 y16（`NAV_BAR_INDICATOR_TOP`——
  非居中位，qfw 上偏 1px 设计值）、色 `accent`、仅选中项显示
- 按下收缩形变：y 16→19、高 24→18
  （`NAV_BAR_INDICATOR_PRESSED_TOP`/
  `NAV_BAR_INDICATOR_PRESSED_HEIGHT`）、瞬切释放瞬回
- 换选滑动动画（默认开，`.indicator_animation(false)` 瞬切档）：
  弹性滑动两段式——出段 200ms（`NAV_BAR_SLIDE_OUT_SECS`）+ 入段
  400ms（`NAV_BAR_SLIDE_IN_SECS`），中段高度伸长覆盖两目标间距、
  落位前收缩（squash-stretch 手法——先压缩蓄力再伸展掠过再收缩
  落位）；滑动锚 = 栏级 Memory 三元组（旧目标项索引、新目标项
  索引、起点时刻）——存索引不存几何，插值几何在消费点按当帧布局
  重取（抗帧间布局漂移）；首次选中直落（无旧位可滑）；点已选同值
  无动画；动画中断 = 重设锚；动画期目标项立即显选中底但自身指示器
  不画（栏级指示器在飞接管——过渡态直译）
- 选中落 disabled 项时指示器隐（视觉 disabled 档——选中事实由
  索引与 a11y selected 通道保持）

### 色面（官方 NavigationView 语言——qfw 自有色面已换系，坑注）

| 态 | 项底 | 文字 | 指示器 |
|---|---|---|---|
| rest | 透明 | `text_primary` | 隐 |
| hover | `hover_bg` | `text_primary` | 隐 |
| pressed | `pressed_bg` | `text_secondary` | 隐 |
| selected | `hover_bg` | `text_primary` | `accent` |
| selected+hover | `pressed_bg` | `text_primary` | `accent` |
| selected+pressed | `hover_bg` | `text_secondary` | `accent` 收缩 |
| disabled | 透明 | `text_muted`（框架弱化单重承载） | 隐 |

- dark 选中底与 hover 底同值（同 `hover_bg`）——选中辨识主锚是
  指示器非底色，勿以底块深浅判选中
- 选中底与 hover 同源是官方形态（Subtle Secondary——官方选中底
  本就与 hover 同级）；selected+hover 升深 / selected+pressed 回
  退同为官方直译

### 选中模型与回调

- `selected: Option<usize>` 跨两区连续索引（items=[0,n)、
  footer=[n,n+m)）：初始 `None` 无选中（qfw 直译）；`Some` 越界
  每帧 clamp 到 n+m−1；footer 项参与选中（与 navigation_view
  footer 不参与选中口径分歧，坑注互引）
- 点击 selectable 项：写回 + `on_invoke(k)` 恒发；点已选：索引不
  变无动画、回调照发（官方 ItemInvoked「even if it's already
  selected」亲缘）；点击 selectable=false 项：只发回调不换选、
  无指示器；点击 disabled 项：不响应不回调

### 键盘与焦点

- ↑/↓ 移焦相邻 enabled 项（跨两区连续序列、回绕、移焦**不换选**
  ——官方 SelectionFollowsFocus 默认 Disabled 亲缘）；Home/End 移焦
  首/末 enabled 项（navigation_view 口径）；无聚焦项方向键 no-op
- Space/Enter 聚焦项合成点击（写回 + 回调恒发）；Tab 项间停靠
  （egui 焦点链白得）；焦点环：家族环（Outside + 圆角 4）
- 焦点锁：聚焦项逐帧 `set_focus_lock_filter(vertical_arrows)`
  （filter 次帧生效——focus 后先 run 一帧再按键）

### a11y

容器 `Role::Navigation` + 主区/footer 区两个 `Role::List` +
可选项 `Role::ListItem`（selected 挂点——egui 落 Toggled，框架
gap）+ selectable=false 项 `Role::Button`（本库语义化偏离申报
——官方 UIA 项恒 ListItem）；disabled enabled=false 透传。

## 使用的 token 与常量

token：`hover_bg`、`pressed_bg`、`accent`、`text_primary`、
`text_secondary`、`text_muted`、`CORNER_CONTROL`、
`FOCUS_RING_WIDTH`（全现役复用，零新槽）。

组件专有常量（住 src/widgets/navigation_bar.rs 旁，二十二枚 pub）：
`NAV_BAR_ITEM_WIDTH`、`NAV_BAR_ITEM_HEIGHT`、`NAV_BAR_ICON_SIZE`、
`NAV_BAR_ICON_TOP`、`NAV_BAR_TEXT_TOP`、`NAV_BAR_TEXT_HEIGHT`、
`NAV_BAR_ITEM_FONT_SIZE`、`NAV_BAR_ITEM_CORNER_RADIUS`、
`NAV_BAR_INDICATOR_WIDTH`、`NAV_BAR_INDICATOR_HEIGHT`、
`NAV_BAR_INDICATOR_TOP`、`NAV_BAR_INDICATOR_RADIUS`、
`NAV_BAR_INDICATOR_PRESSED_TOP`、`NAV_BAR_INDICATOR_PRESSED_HEIGHT`、
`NAV_BAR_MARGIN_HORIZONTAL`、`NAV_BAR_PADDING_VERTICAL`、
`NAV_BAR_SECTION_SPACING`、`NAV_BAR_ITEM_SPACING`、
`NAV_BAR_ICON_REST_OPACITY`、`NAV_BAR_ICON_DISABLED_OPACITY`、
`NAV_BAR_SLIDE_OUT_SECS`、`NAV_BAR_SLIDE_IN_SECS`。
icons：零新增（项图标码位调用方自传）。

## 坑注

- **qfw 自有形态、官方无对位控件**：WinUI 3 / UWP 官方控件清单、
  microsoft-ui-xaml 全仓库、官方控件文章索引、WinUI Gallery、
  Windows Community Toolkit 六面检索全部零命中——本件是 qfw 自有
  简化形态（官方 NavigationView 左 pane 的非官方紧凑变体），**非
  官方形态件收录（独立控件、零默认路径侵入——不装不用对既有消费
  者行为面零影响）**；选型时官方导航形态优先 `navigation_view`；
  实机对照入口 = qfw 文档站「Left Navigation Bar」页与 qfw demo
  形态（WinUI Gallery 无此控件页）
- **摆放方位**：本件是竖排侧边图标栏（qfw 文档页标题「Left
  Navigation Bar」）；控件本体无边缘约束（无窗级吸附），摆放位
  置归调用方布局——「底部导航条」是旧档误记，勿按底部条消费
- **fill-height 件勿放 `ui.horizontal`**（egui 0.38 布局坑）：
  `ui.horizontal` 高度预设 `interact_size.y`（≈18px）——依赖「占
  满可用高」的控件放进去塌进 18px 高的行里（首版实测栏不可见）；
  本件栏高占满可用高，同容器横排用 `ui.horizontal_centered`
  （分配剩余全高）规避；消费方在 horizontal 布局里放本件会踩同坑
- **色面是官方语言、非 qfw 色还原**（换系申报）：qfw 原貌 = 选中
  文字/图标/指示器三处同染主题色（默认 #009faa 青）+ 强选中块
  （dark 白 42α / light 纯白）；本件 = 官方 NavigationView 语言
  （指示器 accent、选中底 Subtle 系弱化、前景恒主色）——与 qfw
  视觉呈现存在预期差，判官方语言正确性勿判 qfw 色偏差
- **selected 复合态底块与 segmented 裁定相反（各随正源互引）**：本
  件 selected+hover 升深 `pressed_bg`、selected+pressed 回退
  `hover_bg`（NavigationView 左 pane 语言直译）；`segmented` 的
  selected+hover/pressed **无底块变化**（Toolkit Segmented 语言——
  官方 storyboard 只换 pill 色与宽）——族内同位裁定相反系两件官方
  正源不同（NavigationView 系 vs SelectorBar 系），非互抄，两件组
  件页坑注互引在档
- **选中落 disabled 项的视觉是 qfw 行为偏离校正**：qfw 的
  选中视觉三处绘制（选中底 / 指示器 / 选中文字色）均不判
  enabled——qfw 的 disabled 选中项有完整选中视觉（选中底 + 指示器
  + 彩色文字 + 图标 0.4）；本件裁定全灰化档（无选中底 + 指示器隐
  + 前景 disabled），官方 Disabled 态弱化亲缘校正——选中事实由
  索引与 a11y selected 通道保持；勿按 qfw 形态报「disabled 选中项
  缺选中视觉」
- **qfw light 纯白选中块在本库不可见**（换系动机）：qfw light 选中
  底是不透明白色，依赖窗底非白才有对比；本库 light panel_bg =
  #FFFFFF 纯白，直译必不可见——α 色面消解此陷阱；qfw 原貌留档
- **qfw pressed 底比 hover 弱一档是反直觉档**（换系动机二）：qfw
  hover α9 / pressed α6——pressed 块恒比 hover 块弱（更贴底色），
  叠加色随主题换白/黑（dark 字面更深 / light 字面更浅）；本件按
  官方 Subtle 递进校正（pressed 强一档——**随主题两型：dark 下更
  亮 / light 下更深**，style.md 总则两型口径）——qfw 原貌留档勿按
  「pressed 写反」报
- **指示器圆角 qfw 内部分裂**：静态绘制 r2（本件正源）vs 栏级动
  画指示器绘制 r1.5（qfw 共享件遗留）——本件收敛 r2 全态恒定
- **`.indicator_animation(false)` 飞行中翻转 = 同帧瞬切中止**：
  滑动动画进行中把开关翻 false（触发前提 = 逐帧重建 builder 且
  运行中翻转），当帧摘锚直落新项——qfw 开关不停在飞动画（跑完
  当次再生效），偏离方向 = 提前落位、无视觉破损；builder 通常
  常量构造不逐帧重建，消费方罕踩
- **栏宽三数并存收敛**：qfw 源码 48（ctor 初值）/ 64（项格定宽）/
  72（布局实宽）三数并存不收敛——本件栏宽为推导值（2×4+64=72），
  不立栏宽常量
- **11px 字号落官方字阶 ramp 外**：官方 ramp 九档（12/14/16/18/
  20/28/40/68）无 11，qfw 自有值直译住控件旁不进共享字阶；图标
  透明度 0.6/存档 0.4 同为 qfw 形态行为（0.4 不参与绘制——disabled
  弱化由框架 disabled_alpha 单重承载，qfw 仅图标弱化 vs 本库全项
  弱化的形态差申报）
- **键盘集取自官方亲缘**（qfw Bar 无自定义键盘处理）：↑/↓ 移焦不
  换选 + Home/End 移焦首尾 + Space/Enter 合成点击 = 官方
  NavigationView 键盘口径直引；回绕是 egui 化裁定（官方不回绕）
  ——与 pivot（←/→ 换选、Home/End 换选首尾）语义相反，三件键盘
  互不套用——注意 `breadcrumb_bar`（WinUI 3 BreadcrumbBar 直译件）
  入库后键盘对照扩为四方：其 ←/→ = 水平移焦**跳隐藏段**（可见项
  序列 + ellipsis 是焦点序列一等成员）+ 到端停，且 Home/End 无动
  作（官方无此处理）——各随正源勿互推（详见 breadcrumb-bar.md
  坑注）
- **selectable=false 与 navigation_view 的 SelectsOnInvoked 砍档口
  径分歧**（坑注互引）：navigation_view 轮裁不做（其 footer 机制
  已覆盖「不选中项」消费面）；本件做（qfw demo 直译消费面在档
  ——Help 项用法；项级语义位、主区内不可选项无替代载体）。两件
  各随正源勿互推
- **footer 项参与选中**（与 navigation_view footer 不参与选中口径
  分歧，坑注互引）：qfw 选中语义不分区（BOTTOM 区项可选中——demo
  直译）；navigation_view 是树路径空间撞车问题砍 footer 选中，本
  件平列表连续索引无此问题
- **压缩档缓做留档**：qfw `setSelectedTextVisible(False)` 档（选中
  文字隐藏、图标 6px/100ms 下滑至垂直居中）不实现——数值链留档
  （qfw IconSlideAnimation maxOffset 6 / 100ms），回补口 builder
  `.selected_text_visible(bool)`
- **selectedIcon 变体不做留档**：qfw `selectedIcon` 参数（选中换
  填充变体图标 + 按选中色重着色）不做——官方亲缘无此概念、本库
  icons.rs 无 FILL 变体系；回补口 `NavBarItem::selected_icon(char)`
- **themeColor 可配置不做**：qfw `setSelectedColor(light, dark)` 与
  全局 themeColor（默认 #009faa）不收——指示器钉 `accent`（家族
  口径）
- **返回栈缺失申报**：qfw Bar 的 `history = qrouter` 字段本身无
  push/pop 行为（仅 removeWidget 时清路由）——egui 无窗口导航栈
  基建，缺失申报
- **SCROLL 滚动区不做**：qfw 三区（TOP/SCROLL/BOTTOM）收敛两区
  （items + footer_items）——家族无滚动基建口径，项超可用高纵向
  裁剪；回补口 = 引入滚动基建时三区恢复
- **越界 clamp 换算申报**：qfw 字典键空间缺键 no-op（setCurrentItem
  对不合法键直接返回）；本库索引空间 `Some` 越界每帧 clamp——
  两语义换算申报（clamp 保「Some⇒有效」不变量）
- **a11y**：selected 落 Toggled 非 Selected（egui 0.38 框架 gap——
  tab_view/segmented/navigation_view 同口径；kittest 断言走
  `accesskit_node().toggled()` 通道）；selectable=false 项落
  `Role::Button`（官方 UIA 项恒 ListItem——本库语义化偏离申报）
- 快照字体：内置字体链（夹具英文词）——生产 CJK 消费场景字形随
  字体栈，快照判占位形/位置/着色不判字形形状
- **正源层级**：qfw 形态件（非官方）——本件布局/几何/动效正源 =
  qfw navigation_bar.py；色面/键盘/a11y 亲缘锚 = 官方
  NavigationView 左 pane 语言

## 验收标准

- **断言**：规格值（二十二常量值前置逐字：项格 64×58、图标 20×20
  顶距 13、文字区 32/26、字号 11、项圆角 5、指示器 4×24 顶距 16 圆
  角 2、按下 19/18、边距 4/padding 5/区间距 4/项间距 4、图标透明度
  0.6/存档 0.4、滑动时长 0.2/0.4）；栏宽恒等式（== 2×边距 + 项宽
  ——推导值锁）；布局锚（项格 rect 64×58、footer 区锚底、项间距 4、
  区间距下限、长词省略不撑宽）；指示器几何探针（rest 贴左缘 4×24@16
  / 按下 19/18 / 未选中无产出 / disabled 选中项无产出）；项格内部
  几何探针（图标 20×20 水平居中顶 13 / 文字区全宽 32/26）；选中语
  义（初始无选中、点击换选写回 + 回调恒发、点已选不变回调照发、
  selectable=false 只回调不换选、footer 项点击写 Some(n)、Some 越
  界 clamp、空两区不动、disabled 不响应不回调、选中落 disabled 项
  保持 + 指示器隐）；键盘（↑/↓ 移焦不换选 + 回绕 + Home/End 移焦
  首尾 + 无聚焦 no-op + 跳 disabled + Space 合成点击）；动画锚（首
  帧直落 / 首滑直落 / 点击第 2 项同帧锚在场、指示器插值位在旧新项
  之间 / 程序写回起锚 / settled 归位 / 中断重设 / 瞬切档 / 同值无
  迁移）；a11y（Navigation 容器 + 双 List + ListItem/Toggled +
  selectable=false 项 Button + disabled enabled=false）；**命令门
  槛**（smoke 重生成裸跑绿 + `cargo test` / `cargo clippy
  --all-targets` / `cargo build --example demo` 全绿零警告）
- **快照**：13 张（dark 10 + light 3）裸跑绿——settled 构造直拍，
  动画中态不拍，多快照 RENDER_LOCK 串行
- **agent 读图**：13 张逐张——判据基准 = qfw 形态文字转述（非「像
  WinUI 原生」——官方无对位控件），色面判官方语言非 qfw 色还原；
  逐条：堆叠形态可辨（图标上文字下 + 左缘竖胶囊 + 圆角 5）；hover
  底块 + 图标透明度变化（0.6 → 全强度）；hover/pressed 两态底块可
  辨、进一档方向随主题（dark 下 pressed 更亮 / light 下更深——
  Subtle 系两型口径，唯一 pressed 快照为 dark 张）；选中辨识主锚 =
  指示器在场（dark 选中底与 hover 同值，禁以底块深浅判选中）；
  selected-hover 底升深 + selected-pressed 底回退且指示器收缩、图
  标恒全强度；disabled 与 disabled-selected 双载体灰化无指示器；焦
  点环可见；换选 settled 指示器落新项（y16 位）；footer-selected
  指示器在 footer 项 + 底区锚底空档可辨；深浅对比；替换形口径
  （判占位形在场/位置/着色不判字形形状）
- **人验收**：demo 实机换选（弹性滑动动画 200+400ms 手感拍板 + 指
  示器按下收缩手感拍板）、首次选中直落、selectable=false 项点击只
  回调、footer 项选中、键盘 ↑/↓ 移焦 + Space 选择、深浅主题切换
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本
  节为准）
