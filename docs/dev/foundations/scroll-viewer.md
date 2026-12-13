# scroll_viewer（滚动样式基建）

## 用途

Fluent 滚动视图容器（官方 ScrollViewer 滚动条形态直译）：封装 egui
ScrollArea（内建滚动条关闭）+ 自绘 Fluent 滚动条三段（轨道 / thumb /
双箭头钮），滚动手感（滚轮 / 拖内容 / 惯性 / 程序滚动）全链 egui 原生。
滚动条 shy 双形态：细条（收起 8px）常备 ↔ 展开（12px + 轨道 + 箭头，
指针入带停留 0.4s），滚动停止 2s 全隐。布局全浮零占位（条浮于内容右/
下缘内侧）。

选型指引：一切需要滚动容器的场景（弹层列表 / 对话框内容区 / 长文本 /
横向宽内容）用它替换裸 `egui::ScrollArea`——滚动面视觉即官方档；需要
只关条不关滚动的场景用 `Hidden` 档。

本页是全库滚动面唯一规格真源——下游控件（下拉弹层 / 内容对话框 /
多行文本框等）换装本件时按本页规格验收，不另立规格。

## 规格

几何（官方资源直译）：

| 面 | 值 |
|---|---|
| 滚动条总宽 / 视口边距 | 12 / 1（视觉条带 = 12px + 1px margin） |
| 覆盖命中带 | 16（官方「overlaid as 16px」布局建议——hover/点击判定面） |
| thumb 收起宽 / 偏移 | 8 / 2（条带内左隙 2 右隙 2） |
| thumb 展开 | 12（满条带宽） |
| thumb / 轨道圆角 | 3 / 6（轨道 = thumb 同角 ×2 官方 converter 口径） |
| thumb 最小长 | 30 |
| 箭头钮 | 12×12 双钮（条带两端），字形 8px 朝 thumb 侧偏 4px（官方钮内 margin 直译——非几何居中），按压缩放 0.875（瞬切） |
| thumb 长度 | max(30, 旅行区 × 视口/内容)；无溢出 = 旅行区满长 |

thumb 旅行区 = 条带长 − 2×箭头（双箭头之间；单条载体的条带长 = 视口长，
双向载体的条带在角部截短 13）；位置 = 旅行区 ×
(offset / 最大偏移)。

三态显隐（三计时器编排）：

| 态 | 视觉 | 进入 |
|---|---|---|
| hidden | 全隐 | 距最近一次全隐计时重锚（滚动活动 / 条交互 / 指针离带）满 2s 且指针不在带内且无拖动（0.083s 淡出） |
| thin | 仅 thumb 8px（瞬现无淡入） | 初始态（溢出即现）；hidden 态遇滚动活动或指针入带复活 |
| expanded | thumb 12px + 轨道 + 双箭头 | thin 态指针入带停留 0.4s（宽度 0.167s + 透明度 0.083s 同步）；离带 0.5s 内回带保持 |

- 指针驻留带内（含拖动中）不进全隐。
- 指针离带会重锚 2s 全隐计时：全隐过又被指针复活的条，离带后先走 0.5s
  收回、离带满 2s 才全隐（官方离带即重起隐藏计时）。从未滚动的条没有
  计时可重锚，离带后保持细条。
- 展开唯一触发 = 指针入带停留；滚轮/拖动/惯性滚动只保持显示与重置
  2s 计时（滚动活动判定 = 偏移变化 ∨ 速度非零 ∨ 条交互）。
- 细条态箭头不可见但可点（官方条根可命中直译）。
- 禁用：视同指针离带——thumb 不画，条带走 0.5s 收回序列后全隐，禁用
  稳态整条不可见（官方 thumb 模板 Disabled 态直译）；收回过渡期内轨道
  与箭头半透明、箭头换禁用色；在飞的按压（拖 thumb / 按住箭头或轨道）
  即时取消。
- 双向载体：两条在角部各被另一条的占位带截短（让位 13 = 边距 1 + 条宽
  12），角格悬停两条都不展开、点击空操作（两条都在且未禁用时，角格注册
  不绘制的命中件——点击与拖动不落到下层内容，条全隐后同样注册）；任一
  条被按住期间另一条不算被悬停（拖 thumb 或按箭头滑过不会把它带开）。

交互通道（命中带内按落点分流；按住均 50ms 重复）：

| 落点 | 语义 |
|---|---|
| thumb | 拖动直动跟手（无动画——官方直译） |
| 箭头区（两端 12px） | ±viewport/8 步进 |
| thumb 外轨道 | ±viewport 翻页（端部钳制） |

可见性三档（`ScrollViewerScrollBarVisibility`，默认 `Auto`）：

| 档 | 语义 |
|---|---|
| `Auto` | 溢出才现（无溢出零条零交互面） |
| `Visible` | 恒现（无溢出 thumb 满长常显；shy 行为照走） |
| `Hidden` | 不现但可滚 |

官方 Disabled 第四档（连滚动全禁）不在本件面——需要时用 egui
`ScrollSource::NONE` 组合（官方语义 1:1 对照：Auto=VisibleWhenNeeded /
Visible=AlwaysVisible / Hidden=AlwaysHidden）。

动效：

| 面 | 形态 |
|---|---|
| thumb 宽 8↔12 | 0.167s（官方展开/收起双键同值） |
| 轨道/箭头透明度 0↔1 | 0.083s |
| 展开 / 收回起始延迟 | 0.4s / 0.5s |
| 全隐延迟 | 2s |
| 宽度/透明度缓动 | 官方 KeySpline "0,0,0,1" 直译（`progress::key_spline` 求值——强 ease-out） |
| 点击/按住滚动 | egui 滑行动画（0.1–0.3s 距离自适应——官方惯性通道近似，坑注） |
| 拖动 | 直动无动画 |
| 帧驱动 | 动画在飞每帧请求立即重画；三个计时器只预约未来时刻；闲置稳态零请求（egui 默认有输入才重画——不逐帧请求时淡入淡出没有中间帧） |

a11y：条带单节点 `Role::ScrollBar`（官方 ScrollBarAutomationPeer 单
节点对位；节点由条带的 `widget_info` 调用注册，不靠可聚焦位）；
箭头/thumb 不注册子节点（官方 Raw 视图直译）；滚动条整体不进 Tab 焦点链
（官方 IsTabStop=False）——条带与双向载体的角格命中件感知都不带可聚焦
位（egui 0.37 的 `Sense::click_and_drag()` 自带可聚焦位，须减去
`Sense::focusable_noninteractive()`），角格命中件不注册节点；range value
语义无通道（坑注）。

用法要点：

- 程序滚动：内容闭包内直调 `ui.scroll_to_rect_animation`（或
  `Response::scroll_to_me` 同族）——条随偏移差分自动跟随；动画档自选。
- 输出面 `ScrollViewerOutput` 透出 egui 滚动状态（offset/velocity 读）
  与条级 response。
- 多实例同 ui 须显式 `.id_salt(...)`（缺省 salt 同源会撞号——egui
  ScrollArea 同坑）。
- 消费方建议自留 16px 边距防交互内容被条带遮挡（命中带覆盖内容右缘
  ——默认档横向载体的留边落在内容闭包尾：视口随内容高收缩，内容尾
  留 16px 命中带才不盖交互内容）。

## 使用的 token 与常量

颜色（`palette` 五槽，官方五 token 直译/收敛——前三槽与 `pips_pager_fg*`
三槽同源同值语义位独立）：
`scrollbar_fg`（thumb 全态 + 箭头 rest 前景 + 箭头 pressed 底）/
`scrollbar_fg_active`（箭头 hover·pressed 前景）/
`scrollbar_fg_disabled`（箭头 disabled 前景）/
`scrollbar_track_bg`（轨道底——官方 Acrylic 退化值逐字）/
`scrollbar_button_hover_bg`（箭头 hover 底——Subtle over track 收敛）。

共享常量（spec.rs）：`SCROLL_BAR_SIZE`（12）/ `SCROLL_BAR_THIN_WIDTH`
（8）/ `SCROLL_BAR_THUMB_OFFSET`（2）/ `SCROLL_BAR_THUMB_MIN_LENGTH`
（30）/ `SCROLL_BAR_CORNER_RADIUS`（3）/ `SCROLL_BAR_MARGIN`（1）/
`SCROLL_BAR_HIT_BAND`（16）/ `SCROLL_ARROW_SIZE`（12）/
`SCROLL_ARROW_GLYPH_SIZE`（8）/ `SCROLL_ARROW_PRESSED_SCALE`（0.875）/
`SCROLL_ARROW_GLYPH_MARGIN`（4）/
`SCROLL_EXPAND_DELAY_SECS`（0.40）/ `SCROLL_CONTRACT_DELAY_SECS`（0.50）/
`SCROLL_HIDE_DELAY_SECS`（2.0）/ `SCROLL_WIDTH_ANIM_SECS`（0.167）/
`SCROLL_REPEAT_SECS`（0.05）/ `SCROLL_SMALL_CHANGE_DIVISOR`（8.0）；
透明度时长复用 `ANIM_FADE_SECS`（0.083 同值）。

图标码位（icons::icon）：`SCROLL_ARROW_UP`（EDDB）/ `SCROLL_ARROW_DOWN`
（EDDC）/ `SCROLL_ARROW_LEFT`（EDD9）/ `SCROLL_ARROW_RIGHT`（EDDA）。

## 坑注

- **全浮零占位，条遮内容右/下缘**：官方 ScrollPresenter 占满 + 条浮层
  直译——内容不因条出现而收缩；交互内容距右/下缘 16px 内会被命中带
  盖住（官方同构 + learn 留边建议）。列表类消费方按需留边或接受遮挡。
- **视口 = 收缩后矩形（egui `inner_rect` 是收缩前申请矩形）**：egui
  `ScrollAreaOutput::inner_rect` 取自 `begin()`，实际排版矩形由 `end()`
  按 `auto_shrink` 四分支表重算（egui-0.37.0 `scroll_area.rs:1291-1297`）
  且不公开——本件按同表重算（`shrunk_viewport`），条带绘制 / 命中带 /
  溢出判定 / 输出面 `inner_rect` 统一以它为基准。默认 `auto_shrink`
  下：滚动轴内容不足即收到内容长、非滚动轴随内容——条贴载体边缘而非
  宿主可用区边缘；`auto_shrink(false)` 钉满轴：滚动轴视口 = 申请矩形，
  非滚动轴 = max(申请矩形, 内容)——内容更宽时扩到容下内容。
- **细条态箭头不可见但可点**：官方条根 IsHitTestVisible 直译——细条态
  点击条带两端 12px 区触发步进（不可见通道）；点击 thumb 外其余区翻页。
- **「指针驻留不进全隐」与官方一致，条交互结束路径除外**：官方
  IsConscious 是系统「动态滚动条」设置的静态判定（mux main
  ScrollBar_Partial.h L79-81 `ShouldUseDynamicScrollbars()`——与指针
  无关），全隐由容器计时驱动。指示条显示动画完成后，光标停在任一条上
  就不自动隐藏（新代 `ScrollView.cpp` L766-781、老代
  `ScrollViewer_Partial.cpp` L14722-14737——新代注释「If the cursor is
  currently directly over either scroll controller then do not
  automatically hide the indicators」；指针离开条带时重起全隐计时，
  新代 L2221-2238、老代 L5577-5590）——本件「指针驻留带内期间不进
  全隐」与此一致。真正的出入：拖 thumb 或用滚动条滚动结束这条路径，
  官方不看指针即起全隐过渡（老代 L5543-5562 → L14633-14635；新代
  `ScrollView.cpp` L897-902 → L1741-1758），本件指针仍在带内时不隐
  （悬停中条消失不可接受）——可用性偏离申报。
- **Traditional 恒显档不复刻**：系统关闭动态滚动条时官方走 Traditional
  形态（`!IsConscious` → 恒展开 + MouseIndicator 恒显——辅助功能档），
  系统设置面非本库语义面（egui 无此设置通道）；恒显需求用 `Visible`
  可见性档承载近似。
- **滚动不自动展开**：展开唯一触发是指针入带停留 0.4s——滚轮滚动期
  条保持细条（官方「shy: mouse over content」术语面直译）；官方模板
  `!IsConscious → Expanded` 分支属 Traditional 档（上条）非「滚动自动
  展开」，不复刻并申报。
- **点击滑行是 egui 动画近似**：官方箭头/轨道点击走惯性通道（速度 +
  指数衰减 0.9995/ms），egui 公开 API 无速度写入口——以 egui 滑行动画
  （0.1–0.3s）近似，缓动手感与官方有差；官方速度常数在像素量纲下不
  可复算（孤立常数），不复刻留档。
- **按住重复首发即时**：官方 RepeatButton Delay 属性在滚动条模板未载
  （只载 Interval=50）——不复刻 Delay，按下立即首跳。
- **拖动直动、一帧滞后**：条交互写回走次帧通道（immediate mode 帧序）
  ——连续拖动逐帧重发目标观感平滑；同帧内容侧 scroll_to 请求被条写
  覆盖（条意图优先）。拖动打断未收敛的点击滑行时有 ≤0.3s 旧动画 span
  收敛尾（egui update 分支保留旧 span——旧 span 到期精确落位，过渡态
  自收敛）。
- **写回落点受全局 `scroll.content_margin` 影响**（缺省配置下精确）：
  条交互写回以内容闭包 ui 的 `min_rect().min` 为起点，egui 换算落点
  以 egui 内容 ui 的 `min_rect().min` 为起点——两者仅在内容边距为 0
  时相等（egui 缺省即 0，本库 `install_styles` 不设该值）。现象：消费
  方在全局样式里设了非零边距时落点整体偏一个边距值——
  `content_margin = 6` 时点 Increase 箭头落点 64 ≠ 58（`max(1, 464/8)`）。
  根因：落点算式含视口矩形——非零边距使闭包 ui 相对 egui 内容 ui 内缩
  一个边距，两起点相差一个边距。处置：缺省行为精确；自定义边距属消费
  方自由度，本件不修算式（落点偏一个边距值，Center 对齐下目标仍可见
  ——库不承诺非缺省全局样式下的逐像素落点）。
- **hidden 态命中带与 a11y 偏离**：条全隐后 hover-only 命中带仍占内容
  右/下缘 16px（复活侦测通道——带内内容控件 hover 视觉可被盖，留边
  建议同源）；hidden 态仍注册 Role::ScrollBar 节点（官方 NoIndicator
  不进 a11y 树——偏离申报）。
- **条带不进 Tab 焦点链，节点经 widget_info 注册**：官方 ScrollBar 的
  `DefaultScrollBarStyle` 把 `IsTabStop` 设为 False
  （ScrollBar_themeresources.xaml L206）。egui 0.37 的
  `Sense::click_and_drag()` 自带可聚焦位——可聚焦控件在
  `Context::create_widget` 里被登记进焦点链（Tab、Shift+Tab 都会把焦点
  落到条带上）并被建无障碍节点，所以条带命中带与角格命中件的感知都要
  减去 `Sense::focusable_noninteractive()`。减去之后条带的
  Role::ScrollBar 节点仍在、只是不再带 Focus 动作：节点是
  `Response::widget_info` 注册的（内部调
  `Context::accesskit_node_builder`，节点不存在就创建），与可聚焦位
  无关——hidden / 禁用态的 hover-only 条带本来就是这样带节点的。角格
  命中件不调 `widget_info`，所以不注册节点。
- **wheel 无平滑**：官方滚轮平滑曲线未公开（InteractionTracker 内部）
  ——egui 直跳保留申报；拖内容/触控板的惯性是 egui 内建物理（指数
  衰减 + 越界回弹），非官方 InteractionTracker 复刻——行为域一致、
  参数系不同，申报。键盘滚动同不在本件面（官方由 ScrollView 承担、
  egui 无键盘滚动通道——申报）。
- **`SCROLL_WIDTH_ANIM_SECS` 是双官方键收敛**：官方展开/收起时长分立
  两键（ScrollBarExpandDuration / ScrollBarContractDuration）现值同
  0.167——收敛单常量；官方分叉时拆双常量（回补口）。
- **命中带 16 非模板资源**：唯一非模板几何值（learn 布局建议直译——
  视觉 12 + 边距 1 + 命中余量 3）。
- **轨道底是 Acrylic 退化值**：`#2C2C2C`/`#F9F9F9` 为官方无实时模糊
  环境的 FallbackColor 逐字——分层观感弱于 WinUI 原生 Acrylic 属官方
  退化形态非 bug（与全库无背景模糊能力口径一致）。
- **弹层圆角处条端突出**：egui 无容器圆角裁剪通道——条端矩形在弹层
  圆角区（8px 内）视觉突出，申报；消费方可在弹层 padding 内留边缓解。
- **双向条角部让位**：两条同在时各被另一条的占位带截短（让位量 = 视口
  边距 1 + 条宽 12——官方 ScrollView 模板 2×2 网格：纵条只占第 0 行、
  横条只占第 0 列，角格属 separator、背景透明不可见）。角格 13×13 不属
  于任何一条的命中带——悬停两条都不展开、点击空操作；两条都在且未禁用
  时，角格另注册一个不绘制的命中件（官方角格 separator 可命中的直译
  ——ScrollView.xaml L169 透明画刷 Border，指针事件不传到下层内容），
  点击与拖动不落到下层内容，条全隐后同样注册：官方 ScrollBar 控件
  自身有最小宽高 12（ScrollBar_themeresources.xaml L200-202
  `MinWidth` / `MinHeight`），全隐态折叠的只是模板内部的根（同文件
  L495-508），控件占位不受影响，角格 separator 恒 14×14 可命中，
  可见性只随两条是否在场（ScrollView.cpp L1709-1713）——静态读档
  推断，未实机验证。禁用时不注册：官方禁用态整棵子树不响应输入，
  本件点击落到同样禁用的内容，标准控件下效果等价。命中件感知不带可聚焦
  位：egui 0.37 的 `Sense::click_and_drag()` 自带可聚焦位，可聚焦控件会
  被建无障碍节点并进 Tab 链——须减去 `Sense::focusable_noninteractive()`，
  才不注册 a11y 节点。两条命中带（各比视觉条带宽 3px）在角内缘交叠
  3×3，归纵条（后注册同口径）。任一条被按住期间另一条按「指针不在
  带内」处理（官方按下即 CapturePointer，捕获期其余对象收不到指针
  事件）——拖 thumb 或按箭头滑过另一条区域不会把它带开。
- **sticky 内容增长算滚动活动**：stick_to_bottom/right 粘底期内容增长
  引起的偏移变化计入 2s 计时重置（罕见无害申报）。另一罕见边界：内容
  缩到不溢出再溢出时（偏移为 0、全隐计时已过期），条按初始态现一帧，
  随即走 0.083s 淡出全隐——缺席期间条状态清零，重现的初始帧赶在计时
  判定之前。
- **禁用视同指针离带**：官方 thumb 模板的 Disabled 态把 thumb 淡到不可
  见（ScrollBar_themeresources.xaml L394-426；根级 Disabled L432-444 另把
  轨道与箭头整体降到透明度 0.5），且禁用时清指针悬停标记
  （ScrollBar_Partial.cpp L507-525）——禁用的条不保持展开。本件：禁用
  即不画 thumb，条带走 0.5s 收回序列后全隐，禁用稳态整条不可见；过渡
  期内轨道与箭头由框架 disabled_alpha 单重承载（不叠第二重），箭头前景
  换 `scrollbar_fg_disabled` 槽（官方箭头模板 Disabled 分支）。禁用即时
  取消在飞的按压——拖 thumb 与按住重复一并停，箭头按压标记同清（官方
  禁用时结束拖动，Thumb_Partial.cpp L106-130）；禁用后不松手直接重新
  启用，按新按下处理（已知形态）。运行期禁用时 thumb 是瞬切，官方是
  0.083s 淡出——差异留档。
- **`EDDA`/`EDD9` 为表外码位**：learn 字形表未载（声明段外同
  EDDB/EDDC）——cmap + 轮廓几何实测通道定名（EDDB/EDDC 先例）；与
  `PIPS_CHEVRON_UP/DOWN` 同码位双名是消费位命名消歧（官方两控件模板
  同源码位），勿互改互引。
- **range value 缺位**：滚动条位置比例语义 egui WidgetInfo 无通道——
  屏幕阅读器只读条存在性不读位置，申报。
- **动画在飞须逐帧请求重画**：egui 与 eframe 默认「有输入或被请求才
  重画」。只给动画预约结束帧（`request_repaint_after` 取各锚结束时刻）
  时，无输入的宿主里 0.083s 淡入淡出一个中间帧都没有、每次转换晚约
  83ms 才可见；帧步测试恒出一帧测不出，demo 里的常驻进度条也会把它盖
  住。解法：动画锚在飞时每帧 `request_repaint()`（toggle_switch /
  combo_box 同纪律），计时锚只预约未来时刻，闲置稳态零请求。
- **正源层级**：mux 源码 > learn 文档（矛盾以源码为准——learn 图示
  6px thumb 疑旧版，源码 ScrollBarSize=12 采信）；实机对照入口 =
  WinUI Gallery 应用滚动容器页。

## 验收标准

- **断言**（摘要）：几何（条带 12+1 / thumb 收起 8+偏移 2 / 展开 12 /
  圆角 3 / 最小长 30 / 箭头 12×12 / 命中带 16 / thumb 长度与位置公式
  三锚——无溢出满长 / 中点 / 端点）；常量 17 枚与五槽十值逐字；码位
  四件；三态机（初始 thin / 0.4s 展开帧界 / 0.5s 收回帧界 / 2s 全隐
  帧界 / 带内驻留不隐 / 隐后复活瞬现）；写回（拖动直动精确 / 轨道
  ±viewport 端部钳制 / 箭头 ±max(1, viewport/8) / 按住 50ms 累进 /
  settled 精确）；可见性三档；key_spline 四点锚（0.6906 / 0.8899）+
  小步进下限 + 箭头
  色档探针三分支；a11y 单节点 Role::ScrollBar + 子节点缺位 + 条带不进
  Tab 焦点链（节点保留）；视口 =
  收缩后矩形（四分支表锚 + 默认路径 3 条 + 与 egui 实际排版矩形的独立
  参照）；帧调度（动画在飞逐帧请求立即重画 / 收敛后与全隐稳态零请求）；
  禁用时间序列（禁用后 thumb 不画、先收回再全隐、取消在飞的按压）；指针
  离带重锚；双向角部（角格悬停不展开 / 让位几何与端部箭头 / 按住一条
  压制另一条 / 角格吸收指针输入（含条全隐后）/ 命中带交叠归纵条 / 角格
  命中件不注册无障碍节点）
- **快照**（摘要）：9 张（dark 7 + light 2；hidden 张与 disabled 张都是
  零条像素回归面）+ smoke 重生成 + 窗高核对
- **读图**（摘要）：shy 双形态可辨 / 轨道底分层观感 / 箭头四向朝向 /
  箭头三态档 / thumb 对比与拖动跟手 / 色面恒中性 / 双向角部 / 弹层
  端部突出程度
- **人验收**（摘要）：验收台实机三延迟手感（0.4/0.5/2.0；验收台 =
  没有常驻动画的宿主，demo 的常驻进度条会盖住帧驱动问题）/ 拖动跟手度 /
  深浅快切 / 横向与双向排布
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节
  为准）
