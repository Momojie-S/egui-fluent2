# command_bar / command_bar_view（含 command_button / CommandButton builder）

## 用途

命令条：四区命令条 = Content 左（自由闭包槽）+ 主命令右对齐横排 +
MoreButton（三点 E712）+ 溢出菜单装次命令（官方 WinUI 3 CommandBar 直译；
组成件 = AppBarButton（图标+标签命令钮）/ AppBarSeparator（1px 竖线））。
本库双形态一批：

- **`command_bar` 内嵌布局件**：直接铺进页面的 in-flow 命令条，`open`
  消费方持态（官方 IsOpen 直译——menu_flyout open 先例）
- **`command_bar_view` 浮层件**：入口钮锚定的弹层装恒紧凑 bar（官方无
  对应控件——qfw（Qt Fluent Widgets）CommandBarView 形态直译，是该形态
  唯一锚）；返回 `Option<CommandBarResponse>`（弹层关着无 Response 实体
  ——flyout/menu_flyout 家族同构）
- **组成件**：`CommandButton` 描述符（图标+标签+disabled 的 builder，
  bar 内收集载体）+ `command_button` 独立件（官方 AppBarButton 独立控件
  级，返回裸 Response——button 五钮家族对齐）

溢出菜单 = menu_flyout 直出（MenuItem 同构视觉，弹层基建见
[popup.md](popup.md)）；浮层件自构造 Popup 复用 popup_frame 弹层预设。
命令动作经收集序令牌 `CommandButtonId` 回查（主区态与溢出态同轨）——
溢出项的 Response 由 bar 内部构造、消费方天然不可达，令牌通道是承接
它的最小面。官方 CommandBarFlyout（富文本选区迷你工具条）是另一控件，
不在本页范围。

## 规格

### 组成件（command_button / CommandButton）

- `CommandButton::new(icon: char, label)` + `.disabled(bool)`：icon 传
  码位常量（如 `icon::ADD`），内部经 `icon_text` 构造
- **几何**（官方主题资源直译，值即断言值）：标准宽 **68**（默认 Setter
  状态无关——闭合展开同宽，勿按展开态收窄）；内边距 **(2,6,2,6)**；
  Compact 态内边距 **(2,6,2,22)**（底距 22 为展开标签预留位）；图标槽
  **16×16**；标签字阶 **12**（Small 档同值）；独立使用 = Bottom 档
  常显（68×64）。Right 档自然宽（无 68 定宽——官方该档不定宽直译）
- **四态色档**：rest 全透明 / hover `hover_bg` / pressed `pressed_bg` +
  前景降档 `text_secondary` / disabled 无底色 + `text_muted`；hover 淡入
  0.083s（button 家族同款）；圆角 `CORNER_CONTROL`
- **标签档视觉**（官方三态直译）：`LabelPosition::Bottom` 闭合藏标签、
  展开显（图标上文字下）；`Right` 横排恒显（闭合展开同态——官方卖点
  「右侧标签闭合也可见」）；`Collapsed` 恒无标签。溢出菜单内恒整行
  铺开、图标 16、标签右置（标签档在溢出里被忽略——官方语义）
- **a11y 与 tooltip**：标签不可见态（Compact 闭合 / Collapsed）label
  兼 a11y 名 + hover 自动挂 tooltip；标签可见态（展开 Bottom / Right
  恒）不挂 tooltip（官方 tooltip 是独立控件非自动）

### bar 本体（command_bar）——四区布局与几何

- 收集-布局两段式：contents 闭包经 `CommandBarUi` 收集
  （`bar.button` / `bar.secondary` / `bar.separator` /
  `bar.secondary_separator` / `bar.content`），后按预算布局；
  `button` / `secondary` 返回收集序令牌 `CommandButtonId`（同帧闭包内
  调用序即 id；集合恒定时跨帧稳定、条件收集会漂移——消费方自管）
- 四区横排：content 左对齐 + 主命令右对齐横排 + MoreButton 最右 +
  溢出菜单（锚 MoreButton 下方）；bar 左内距 4
- **bar 高**：闭合 **48** 恒定（content 超高部分裁剪不显示——官方
  闭合模板 clip 直译）；展开下限 **64**，content 自然高超过 64 时条高
  随 content 生长（64 是下限非恒定值——官方 MinHeight 直译）
- 分隔符两档：主区竖线 1px、margin 2,8；溢出档横线 1px
  （menu_separator 复用渲染）；分隔符不可点、无令牌

### MoreButton：可见性与点击

- 三点字形 `icon::MORE`（E712）、字号 **20**、列最小宽 **6**
- **可见性 = 计算值非恒显**（官方恒 Auto 档），四条件任一成立即显：
  ① 次命令集合非空（含动态收进项）；② ClosedDisplayMode 非 Compact；
  ③ content 自然高超过 48（闭合会被裁）；④ 有 Bottom 档带标签的主
  命令（Right 档标签恒显故不触发）
- **点击 = open 翻转**：闭合 → 展开（显标签，48→64）；**溢出弹层仅
  溢出项集合非空时开**（无溢出项只展开标签、无弹层——官方直译）

### ClosedDisplayMode 三档

- **Compact**（默认）：content + 主命令图标（无标签）+ MoreButton 按
  计算链显隐
- **Minimal**：闭合只显细条——content/主命令不渲染不命中、MoreButton
  铺满整条可点（整条 rect 任意点点击翻转 open）；闭合条高 48
- **Hidden**：闭合整条裁出可视区——含 MoreButton（零绘制 + 零命中 +
  无 a11y 节点），布局槽保留 48（官方 clip 不改测量直译）；重开 =
  消费方置 `open = true`

### 开合与关闭通道

- **light dismiss 三通道**（官方默认档直译）：
  ① 点 bar 外 → open 写回 false（溢出菜单开着时点 bar 外 = 菜单与 bar
  两层全关；溢出菜单矩形不参与「外」的判定——菜单面点击只关菜单，
  粒度见坑注）；② 选溢出项 → 菜单关 + bar 收；③ 主区命令点击不关
- **Escape 逐层**：溢出菜单开 → 只关菜单（consume_key 消费仲裁——
  Menu kind 不消费该事件，不仲裁则一次 Escape 两层全关）；菜单关 +
  展开 → 收 bar

### 动态溢出与溢出菜单

- **动态溢出恒开**（不暴露开关参数）：宽度不足时主命令从尾部依次收进
  溢出（前缀装到放不下）；宽度恢复按记录的最小宽判还原
- **溢出项序**：收进项按原序前插于显式次命令之前；两类并存时中间自动
  插一枚分隔符隔开（仅首移时插入）
- **分隔符修剪**：收进块内分隔符剔除不进溢出；库自动插入的界分隔符
  永居收进块与显式次命令之间、不作溢出菜单首/末项；主区收进后主区
  末项永非分隔符；`secondary_separator` 显式分组线按收集序原样呈现
  （首/尾悬空不修剪——消费方自管）
- 溢出菜单 = menu_flyout 直出、菜单自宽（容器宽公式自锁——官方溢出
  presenter 的 160/480 尺寸边界留档坑注）

### Content 区

- 官方列宽直译：**content 先按自然宽预算**（测量序：content 自然宽高
  → MoreButton 列宽预留 → 主命令逐项拿剩余宽）；content 超宽截到
  「可用 − MoreButton 列宽」且宽维恒裁剪（不绑开合态），此时主命令区
  0 宽全收溢出；正常态 content 全保留
- **高度不设预算上限**：content 自然高超过 48 时闭合态裁剪（条高恒
  48）、展开态条高生长至 content 自然高（≥64）——见「bar 高」
- content 槽内 Response 在消费方闭包作用域，不经令牌通道

### 浮层件（command_bar_view）

- 签名：`command_bar_view(ui, anchor: &Response, open: &mut bool,
  contents) -> Option<CommandBarResponse>`。入口钮由消费方自绘、持其
  Response 传 `anchor`（点击检测在消费方作用域翻转 open——本件不代绘
  入口钮）；open 消费方持态（flyout/menu_flyout 家族同构：light
  dismiss 关闭写回就是写在这个布尔上）
- **恒紧凑档**：不暴露 LabelPosition / ClosedDisplayMode（qfw view 无
  开合态与标签档语义——icon-only 恒定）；钮 **36×34** / MoreButton
  **40×34** / 图标槽 **14×14** / 浮层内边距 **6**（四向）
- **MoreButton 语义分档**：view 档无「显标签」语义，点击 = 纯开溢出
  菜单（与内嵌档 open 翻转的分档差异）；可见性条件收敛为一条 = 溢出
  项集合非空（恒紧凑档下官方四条件中其余三条均无触发场景）
- **content 高度**：34 为条高下限、content 超高时浮层随 content 自然
  高生长（无裁剪档——裁剪语义绑闭合态，view 无闭合态；内嵌档 64
  下限 ↔ view 34 下限）
- **双层弹层关闭编排**（qfw 档）：溢出菜单开期外层 close_behavior 切
  IgnoreClicks（次帧生效）——菜单内点项 → 菜单关、**外层浮层留**；
  菜单开期点弹层外 → 只关菜单；Escape 逐层（菜单 → 外层）。菜单开期
  点浮层内其他钮动作照常（多命令连发是浮层工具条语义）
- **弹层容器**：自构造 Popup + popup_frame（flyout 预设容器 padding
  钉死无参数、不适用）；圆角 8 / 描边 `border_default` / 底色
  `layer_bg` 现役弹层档原样白得
- 返回 `Option`：弹层关着返回 None（内容闭包不跑）；关闭判定当帧仍
  Some、None 次帧起（flyout 家族边角语义继承）；Some 档
  `clicked(id)` / `inner()` 语义同内嵌档
- contents 收集接口与内嵌档全同（同一 `CommandBarUi` 类型）

## 使用的 token 与常量

token：`hover_bg`、`pressed_bg`、`text_primary`、`text_secondary`、
`text_muted`、`layer_bg`、`border_default`（palette 现役槽 + popup.md
弹层档——零新 palette 槽）。

常量（住 command_bar.rs 旁，控件专有不进 tokens.md）：
`COMPACT_HEIGHT`(48)、`EXPANDED_MIN_HEIGHT`(64)、
`MORE_BUTTON_GLYPH_SIZE`(20)、`MORE_BUTTON_COLUMN_MIN_WIDTH`(6)、
`LABEL_FONT_SIZE`(12)、`ICON_SIZE`(16)、`INNER_BORDER_MARGIN`(2,6,2,6)、
`INNER_BORDER_COMPACT_MARGIN`(2,6,2,22)、`SEPARATOR_WIDTH`(1)、
`SEPARATOR_MAIN_MARGIN`(2,8)、`VIEW_BUTTON_WIDTH`(36)、
`VIEW_BUTTON_HEIGHT`(34)、`VIEW_MORE_BUTTON_WIDTH`(40)、
`VIEW_ICON_SIZE`(14)、`VIEW_MARGIN`(6)；`CORNER_CONTROL`(4)
（spec.rs 共享）；图标 `icon::MORE`（E712，icons.rs）。零新共享常量。

## 坑注

- **开合直切**：egui 无宽度动画基建——开合翻转直切，官方过渡动画放弃
  （载体裁剪申报）
- **展开推挤**：官方声明开合不影响外部布局；本库 bar 为 in-flow 布局
  件，48→64 展开推挤下方内容——载体差异
- **Hidden 占位**：闭合零绘制零命中但布局槽保留 48（官方 clip 直译
  ——渲染隐藏、槽位不变）；「视觉消失 = 空间释放」的直觉差，勿当
  缺陷修
- **Minimal 条高无正源锚**：官方绑 AppBarThemeMinimalHeight（OS 内部
  资源、无源仓定义）——本库取 48 与 Compact 同高，实测对照归
  WinUI Gallery
- **图标 16 口径**：库内图标体系统一（与 MenuItem 图标槽 / 图标钮
  一致）；官方文档 primary 命令 20×20 无源仓正源锚（OS 内部资源）
  留档不追
- **溢出菜单自宽**：官方溢出 presenter 宽度对齐 bar 且有 160 最小 /
  480 最大 / 198 最大高三界；本库 menu_flyout 容器宽公式自锁（无宽度
  通道）——差异申报；view 档 qfw「菜单宽对齐浮层」同不追
- **溢出开方向不暴露**：官方「默认向上、下方空间不足向下」由 egui
  Popup 翻面机制内建承接——无显式方向参数
- **展开态底色/描边不追**：官方展开态有亚克力底 + 展开描边显现；本库
  展开态维持 rest 全透明底——观感差异申报
- **动态溢出恒开**：官方 IsDynamicOverflowEnabled 可关；本库不暴露
  参数（官方默认 + qfw 同构）
- **OverflowButtonVisibility 不暴露**：官方可显式 Visible/Collapsed
  覆写 MoreButton 显隐；本库恒 Auto 走计算链
- **IsSticky 不做**：官方默认档即 light dismiss（三关闭通道全承接）；
  sticky 档「选溢出项后 bar 留」行为不做
- **CommandBarFlyout 非目标**：富文本选区迷你工具条是另一控件
- **AppBarToggleButton 非目标**：官方 ICommandBarElement 第三件
  （checkable 命令钮）后置批承接，留档非静默缺席
- **Escape 逐层与点外粒度差**：官方文档未定义 CommandBar 的 Escape
  行为——本库裁定取逐层（与浮层件逐层语义同构）；粒度差：点外 =
  菜单与 bar 两层全关（官方 light dismiss 直译）、Escape = 只关最深
  层（Windows「Escape 只关最深层临时 UI」通用惯例）。**菜单面点击
  粒度**：「点 bar 外」的判定排除溢出菜单矩形——菜单开着时点菜单
  空白区只关菜单、bar 留（菜单是最深临时 UI、吸收其面上的交互，比
  「菜单面 = 两层全关」的字面更贴官方原意）；点菜单面外其余区域才
  两层齐关——防后续按字面误改
- **溢出菜单内部态清档**：溢出菜单开合是 bar 的跨帧内部态——消费方
  经三关闭通道之外的外部写入关 bar、或窗宽变化使 MoreButton 可见性
  翻假时，内部态清档（内嵌闭合/翻假与浮层未开/翻假四路对称承接），
  防「重开自开 / 复现自开」残留
- **view 恒紧凑档**：不暴露两枚举非裁剪（qfw view 无对应语义）；与
  内嵌档的 MoreButton 语义分档见浮层件节
- **view 开关载体差异**：qfw 浮层开关由容器内部自管；本库弹层家族均
  `open: &mut bool` 消费方持态（无内部态弹层先例）——view 件随家族，
  入口钮开 + light dismiss 写回的语义面同档，持态位置是载体差
- **view 双层关闭编排分歧留档**：溢出菜单点项后外层浮层去留——官方
  内嵌档选溢出项关 bar、qfw 浮层选完留，双锚不一致；view 档取 qfw
  （浮层形态唯一锚 + 无 bar 开合态可关）——选完即消失不符合浮层
  工具条多命令连发语义
- **view 弹层宽预算 = 屏幕宽**：弹层内预算不可用 `ui.available_width()`
  ——弹层自适尺寸使该值首帧近零、次帧起被上帧内容宽自我锁死（动态
  溢出永不回还）；预算基面取 viewport（屏幕）宽，同帧稳定、浮层超屏
  时尾项自然收进溢出

## 验收标准

- **断言**（tests/command_bar.rs）：
  - 常量：`icon::MORE == '\u{E712}'`；`COMPACT_HEIGHT` 48 /
    `EXPANDED_MIN_HEIGHT` 64 / `MORE_BUTTON_GLYPH_SIZE` 20 /
    `MORE_BUTTON_COLUMN_MIN_WIDTH` 6 / `LABEL_FONT_SIZE` 12 /
    `ICON_SIZE` 16 / `INNER_BORDER_MARGIN` (2,6,2,6) /
    `INNER_BORDER_COMPACT_MARGIN` (2,6,2,22) / `SEPARATOR_WIDTH` 1；
    view 档 `VIEW_BUTTON_WIDTH` 36 / `VIEW_BUTTON_HEIGHT` 34 /
    `VIEW_MORE_BUTTON_WIDTH` 40 / `VIEW_ICON_SIZE` 14 / `VIEW_MARGIN` 6
  - 组成件：独立件 rect 宽 68；Compact 闭合态宽同为 68（状态无关）；
    Right 档经 `command_bar(LabelPosition::Right, …)` 驱动（组成件无
    档位参数）label rect 在 icon rect 右侧；disabled 点击恒 false
  - MoreButton 可见性链六例：Compact + 无次命令 + 无 Bottom 标签命令 +
    content ≤48 → 无 MoreButton 节点（负例）；次命令非空 → 有；
    Bottom 标签主命令 → 有；Right 标签命令不触发 → 无；content 高
    >48 → 有；窄容器动态收进 → 有
  - 点击语义：MoreButton 点击 open 翻转（标签节点出现 + bar 高 64）；
    有溢出项弹层开（菜单内次命令节点可查）；无溢出项不开弹层
  - light dismiss 五断言：展开态点 bar 外 → open 写回 false + 次帧
    闭合；菜单开态点溢出项 → 菜单与 bar 两层节点均消失 + open false；
    主区命令点击 → clicked(id)==true 且 open 仍 true；菜单开态按
    Escape → 菜单节点消失 + bar 仍展开；菜单关 + 展开态按 Escape →
    open 写回 false + 次帧闭合
  - 三档：Hidden 闭合 → 无交互命中节点 + 分配槽高 48 + open=true 注入
    恢复可见可交互；Minimal 闭合 → content/主命令无命中节点 + 整条
    任意点点击展开 + 展开恢复命中
  - LabelPosition 三档 × 开合：Bottom 闭合无标签节点/展开有；Right
    两态恒有（label rect 在 icon rect 右侧）；Collapsed 两态均无
  - 动态溢出七断言：窄容器尾位收进（主区该项 rect 消失 + 溢出菜单含
    该项）+ 宽度恢复回主区；溢出菜单首/末项非分隔符；收进与显式次
    命令并存 → 自动界分隔符节点存在（居中）；收进后主区末项非分隔符；
    全放得下不插自动分隔符（守卫）；`secondary_separator` → 溢出内
    分隔符节点存在；显式尾分隔符原样呈现不修剪
  - 动作通道：主区态/溢出态点击 clicked(id) 均 true；disabled 两态
    均无信号
  - content 槽五断言：content 项入布局且左对齐 bar 内容区左缘；窄容器
    content 保留、主命令全收溢出；content 高 >48 闭合态条高恒 48 +
    MoreButton 在场；展开态 48<高<64 → 条高 64（下限兜底）、高 ≥64 →
    条高随 content 生长；view 档 content 高 <34 → 条高 34（钮撑底）、
    ≥34 → 随 content 生长
  - view 开合四断言：open=false → 返回 None 无 bar 节点；open=true →
    返回 Some + 弹层开 + bar 高 34；入口钮惯用法驱动（点 anchor →
    消费方翻转 → 次帧弹层开）；点弹层外 light dismiss 写回
    open==false + 次帧节点消失
  - view 动作通道：Some 档项点击 clicked(id)==true；None 档无通道可查
  - view 双层编排五断言：浮层内 MoreButton 点击 → 溢出菜单开且不触
    open（纯开菜单）；点菜单内一项 → 菜单项节点消失 + 外层 bar 节点
    在 + open 仍 true；菜单开期点弹层外 → 菜单关 + 外层仍开；菜单开
    按 Escape → 只关菜单；再按 Escape → 外层关（open 写回 false）
  - a11y/tooltip：Compact 闭合 hover → tooltip 节点含 label 文本 +
    a11y label 联合锁；展开 hover → 无 tooltip 节点
- **快照**：23 张裸跑绿——内嵌 18（compact 闭合 dark/light、expanded、
  overflow-open dark/light、minimal 两态、hidden-open、right-open、
  collapsed-closed、more-hidden 负例、content-slot、content-tall 闭合
  裁剪/展开全显两态、overflow-mixed 混合排序、组成件 hover/pressed/
  disabled 三态）+ view 5（dark-closed / dark-open / light-open /
  dark-overflow-open 双层 / dark-content-tall 生长）；smoke 基线随
  gallery 两节重生成（窗高 4600）
- **agent 读图**：四区布局像官方（content 左/命令右/三点最右）；Minimal
  细条形态；MoreButton 隐藏负例无空钮位（列宽让还）；间距观感；溢出
  菜单与 MenuItem 一致性；深浅对比度；展开标签排布（Bottom 上下 /
  Right 横排）；content 超高闭合裁剪不露底/展开全显；view 浮层紧凑档
  观感（36×34、图标 14 比例协调）、与入口钮锚定位置正常、与内嵌
  compact 态形态差异可辨、双层两独立容器（无连体补矩形）、超高 content
  生长不裁剪。三点字形正常非豆腐归实机（快照内置字体链为替换形预期）
- **人验收**（demo 实机 `cargo run --example demo`）：开合直切手感
  （无过渡动画是既定裁剪，观感应干脆不突兀）；溢出菜单 light dismiss
  （含点菜单空白区只关菜单的粒度观感）；动态溢出拖窗宽收放手感；Escape
  逐层手感；主区点击不关 + 令牌通道回显；view 入口钮开合/双层编排
  （菜单选完浮层留）/多命令连发；深浅快切；MoreButton 三点与命令图标
  在系统 Segoe 下为真字形。**Minimal 整条可点 / Hidden 占位观感无 demo
  现成档位载体**——断言 + 快照已覆盖形态与行为，实机手感抽查以 gallery
  源码临时改档跑一次代替，不强制加节
