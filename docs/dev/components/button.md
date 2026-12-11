# filled_button / standard_button / icon_button / primary_icon_button / flat_text_button / caption_button_at / drop_down_button

## 用途

按钮家族七件：`filled_button` 主操作（新建/保存/确认；fill 裸传
任意底色，danger 填充钮是本库语义扩展）；`standard_button` 标准钮
（官方默认钮形态——次级通用操作，push 设置卡内件首个消费方）；
`icon_button` 行内图标操作（工具条、行尾操作，tooltip 必填）；
`primary_icon_button` 主色图标钮（accent 实底的行内图标动作——一个
布局里最重要的那一个动作，点一下触发一次；与 `icon_button` 同壳同
签名、只换色档，tooltip 必填）；
`flat_text_button` 轻量次级操作（行内文字命令、对话框次按钮）；
`caption_button_at` eframe 自绘标题栏的最小化/最大化/关闭钮（绝对
坐标命中）；`drop_down_button` 下拉按钮（文本 + chevron + 点开菜单）。

官方对应面（档位表四档全齐）：filled = AccentButtonStyle；
**standard = DefaultButtonStyle**（半透明 control_fill 底 + 1px 描边
——官方标准钮即非 AccentButton 的默认钮，迭代㉖补齐；drop_down_button
是同档加 flyout 变体）；flat / icon = SubtleButtonStyle（官方无
IconButton 专属件——icon 是 Subtle + 图标内容的组合用法）；primary
icon = AccentButtonStyle × 图标内容（与 icon 同类的组合用法——官方同样
无专属件、官方示例对该组合零示范）；caption = WindowCaptionButton。双态开关钮 `toggle_button` 与其胶囊变体
`pill_button` 是 ToggleButton 同族钮，规格独立成页见
toggle-button.md（本页七件不收其规格）。

图标钮选型：行内有多个图标动作用 `icon_button`（rest 无底）；其中最重要
的那一个换成 `primary_icon_button`（accent 实底）——一个布局只放一枚主色
钮，并列多枚会失去主次（Fluent 2 布局指引）；需要「点了保持」的开关语义
用 `toggle_button_icon_only`（accent 实底是它的选中态，规格见
toggle-button.md）。

## 规格

- 色档公式（filled 底色，官方 opacity 阶梯泛化——迭代㉑换轨）：rest =
  传入 fill 原色；hover = `mix_colors(p.panel_bg, fill, 0.9)`、pressed
  = `mix_colors(p.panel_bg, fill, 0.8)`（底统一传 panel_bg、t 是 fill
  权重——官方 AccentFillColor Secondary/Tertiary 画刷 Opacity 直译，
  `ACCENT_HOVER_OPACITY`/`ACCENT_PRESSED_OPACITY` 单源；accent 用法收敛
  dark `#026FC2`/`#0566B0`、light `#196FBF`/`#337FC6`）、disabled 底 =
  `accent_disabled_bg` 官方静态灰直填（fill 吃传入色非硬编码 accent，
  accent 与 danger 一视同仁——disabled 语义非 accent 专属，danger/
  自定义 fill 同归官方灰）
- icon / flat 底色（Subtle 中性淡底档）：rest 全透明；hover =
  `hover_bg`、pressed = `pressed_bg`；disabled 底恒全透明
- hover 淡入 0.083s（`BUTTON_HOVER_ANIM_SECS`）；判定顺序 disabled
  → pressed → hover → rest
- filled：高 `BUTTON_HEIGHT`(32)、圆角 `CORNER_CONTROL`、padding
  `BUTTON_PADDING`(11,5)；文字 `accent_fg`（恒白——本库 accent
  较深白字对比度优）；disabled 文字 `text_muted`
- standard（标准钮档四态色档表——同档同源 drop_down_button 逐字对齐）：
  底 rest `control_fill_default` / hover `control_fill_hover` /
  pressed `control_fill_pressed` / disabled `control_fill_disabled`
  （直填不进插值链）；文字 rest/hover `text_primary`、pressed 收敛
  `text_secondary`（官方 TextFillSecondary）、disabled `text_muted`
  （+ 框架 disabled_alpha 弱化，add_enabled(false) 口径）；描边
  `border_default` 1px 三态一色直填（disabled 同值——egui
  无 Disabled 档）；高 `BUTTON_HEIGHT`(32)、padding `BUTTON_PADDING`、
  圆角 `CORNER_CONTROL`（几何复用现役零新常量）；hover 淡入 0.083s
  （disabled 不进插值链）
- icon：`ICON_BUTTON_SIZE`(26×26) 方形、内容居中（家族显式钉
  `CENTER_CENTER`——组件自包含原则见坑注）；字形 `text_primary`；
  disabled 字形 `text_muted`；tip 悬停 tooltip 且兼作 a11y label
  （`WidgetInfo::labeled` 自设——字形码位串不进读屏）
- flat：padding `FLAT_BUTTON_PADDING`(6,4)；高常态 28（自拼 min_size
  下限——同通道取主题 interact_size.y）、内容更高时随内容（无 32 下限——与
  filled 的档差就是「轻量」，28 = 家族交互件标准高 INTERACT_HEIGHT）；
  文字 `text_primary`；disabled 文字 `text_muted`
- caption：尺寸 = 调用方 rect（demo 收敛官方 40×28）、**无圆角**
  （直角贴边）、字形居中 `text_primary`；hover = 传入 hover_fill；
  pressed = `mix_colors(hover_fill, Color32::BLACK,
  CAPTION_PRESSED_MIX)`；close 特化（is_close=true）hover 库定
  palette token `danger_press`(#C42B1C 深浅同值——传入 hover_fill 对
  close 不生效) + 字形反白 `accent_fg`、pressed 底 =
  `mix_colors(danger_press, Color32::BLACK,
  CAPTION_PRESSED_MIX)`；不进键盘 tab 序（`Sense::CLICK` 手绘，
  鼠标操作面）；无 disabled 档
- 键盘（filled/standard/icon/primary icon/flat/drop_down）：`.sense(Sense::click())`
  （含 FOCUSABLE）显式保活——Tab 聚焦 + Space / Enter 激活由 egui
  集中处理（聚焦合成点击）；聚焦画 `paint_focus_ring`（Outside）
- 无 pressed 位移（Fluent 2 官方 Button 无按下位移）
- **色档总表（四档）**：accent 实底（filled / primary icon，hover/pressed 走 opacity
  阶梯、disabled 官方灰）；Subtle 中性淡底（flat/icon——rest 全透明、
  hover `hover_bg`、pressed `pressed_bg`）；OS 域 caption（无 disabled）；
  **Default 档四态进 Palette `control_fill_*` 四槽**（standard_button 与
  drop_down_button——rest/hover/pressed/disabled 半透明刷收敛实色 + 1px
  描边三态一色，家族带描边成员；详见本页 standard 节与
  drop-down-button.md 色档表——同档同源两成员，色档表共用防漂移）
- primary icon：`ICON_BUTTON_SIZE` 方形、内容居中、无内距无描边、圆角
  `CORNER_CONTROL`——几何与 icon 同壳（值见上方 icon 条）；色档 = accent 实底四态，逐态
  同 filled（fill 取 `accent`）：rest `accent`、hover
  `mix_colors(panel_bg, accent, ACCENT_HOVER_OPACITY)`、pressed
  `mix_colors(panel_bg, accent, ACCENT_PRESSED_OPACITY)`、disabled
  `accent_disabled_bg` 直填不进插值链（禁用态再叠框架 disabled_alpha
  弱化）；字形 `accent_fg`（disabled `text_muted`），字形字号 = 调用方
  `size` 参数；tip 悬停 tooltip 且兼作 a11y label；一次性动作
  （`Role::Button`，无 Toggled 通道）；启用与否读外层 `add_enabled_ui`

## 使用的 token 与常量

token：`accent`、`panel_bg`（mix 基）、`accent_fg`、`text_primary`、`text_secondary`、`text_muted`、
`hover_bg`、`pressed_bg`、`danger_press`、`accent_disabled_bg`、
`control_fill_default` / `control_fill_hover` / `control_fill_pressed` /
`control_fill_disabled`、`border_default`（palette——后五槽经
standard_button 消费）。常量：
`ACCENT_HOVER_OPACITY` / `ACCENT_PRESSED_OPACITY`（indicator.rs 单源）、
`CORNER_CONTROL`、`BUTTON_PADDING`（spec.rs）、`BUTTON_HEIGHT`、
`BUTTON_HOVER_ANIM_SECS`、`ICON_BUTTON_SIZE`、`FLAT_BUTTON_PADDING`、
`CAPTION_PRESSED_MIX`(0.12，button.rs 旁——caption 专有压暗因子，OS 域
无官方锚，不进 tokens.md)。primary_icon_button 的规格值全部取自上列各项
（`ICON_BUTTON_SIZE` / `ACCENT_HOVER_OPACITY` /
`ACCENT_PRESSED_OPACITY` / `BUTTON_HOVER_ANIM_SECS` / `CORNER_CONTROL`）。

## 坑注

- **官方偏离：accent 钮文字槽**——官方 accent 底取
  SystemAccentColorLight2（更浅）故文字用黑（on_accent_fg）；本库
  accent 钉 #0078D4 较深、白字（accent_fg）对比度优。家族分裂现状
  留档：toggle knob 用 on_accent_fg，按钮文字用 accent_fg
- **accent 色档已对齐官方 opacity 阶梯**（迭代㉑换轨——原「dark 方向
  偏离」坑注收口为对齐记录）：hover/pressed = panel_bg 向 fill 插值
  0.9/0.8（官方 AccentFillColor Secondary/Tertiary 画刷 Opacity 直译）、
  disabled 直填官方灰 `accent_disabled_bg`——dark hover #026FC2 比 rest
  深（方向随官方），light hover #196FBF 与旧式 mix(accent, WHITE, 0.10)
  截断逐值相同（零漂）；caption pressed 保 mix（OS 域无官方变体锚，
  见 `CAPTION_PRESSED_MIX` 坑注）
- **BUTTON_HEIGHT 32 无官方正源锚**：官方 Button 模板无 MinHeight
  setter（Button_themeresources.xaml 全文零命中）——官方钉的是
  Padding 11,5,11,6 + 14px 字阶，自然高恰在 32 附近；32 是本库钉值
- **BUTTON_PADDING 非对称收敛**：官方 ButtonPadding 11,5,11,6，
  egui `Vec2` 对称通道容不下 5/6 上下差，收敛 (11,5) 下差取 5；
  内距通道 = 自拼 Frame 的 `inner_margin` 直填 BUTTON_PADDING（家族
  钮不吃全局 Style 槽位——content_dialog 的 egui::Button 载体仍吃
  全局值 (12,6)）；带 1px 描边件（standard/drop_down）inner_margin
  按描边补偿公式减 1px——内容嵌入深（inner_margin + 描边宽 = 总内距）
  恒 BUTTON_PADDING，描边画内沿不扩几何
- **filled enabled 参全库唯一（控件函数口径）**：迁库 drop-in 保面
  （消费方调用点零改）——NavigationItem.enabled 是数据字段 +
  builder 方法，非函数参，不在唯一性断言内；家族新控件口径是外层
  `add_enabled_ui`——两风格并存，新控件勿仿
- **caption close 的 hover_fill 被顶替**：is_close=true 时 hover 库定
  `danger_press`，传入 `hover_fill` 不生效——v0.1.0 语义是 close 吃
  传入值（demo 恰传 danger_press 属视觉巧合）；行为变化已申报
  40-acceptance §五 #8
- **icon 26×26 / flat (6,4) 无官方锚**：v0.1.0 自定值保留；官方无
  IconButton 专属件，flat padding 官方无对应小钮档
- **主题下限顶破自定义尺寸**：钮布局下限 = 主题 `interact_size.y`
  （本库 28——style.rs:81），自拼 min_size 同通道取数与之逐向取大
  （逐向 max）——icon 26×26 须经子 Ui scope 覆盖 `interact_size.y = 26`
  压过（自拼 min_size 同通道读 26——否则命中区 26×28，断言
  假红）；flat 接受该下限（常态 28 高 = 家族交互件标准高
  INTERACT_HEIGHT，轻量档差 < 32 仍成立）；filled 高 32 > 28 天然
  不受此限。迁库基线（40-acceptance §五）：v0.1.0 flat 高随内容
  （≈27）→ 常态 28，≈1px 级微变非回归
- **自拼帧描边直填**（原「载体描边压制」条随载体更换退役改写）：
  自拼 Frame 无 egui 主题 frame 通道——fill-only 件（filled/icon/primary icon/
  flat）状态描边天然不产生（家族状态档只有 fill 档无描边档），
  disabled 亦无描边残留面（描边通道整体不存在）。带描边件
  （standard/drop_down——Default 档定义特征）stroke 1px
  `border_default` 直填，inner_margin 按 egui 帧补偿公式减描边宽
  （expansion 全态恒 0）——总内距恒 BUTTON_PADDING、描边画内沿
  不扩几何。官方偏离随条留档：官方 Subtle rest 描边全透明、
  **hover 现描边**（Btn.xaml），本库按状态档总表 fill-only 实现
  ——设计既定取舍，防未来「对齐官方」时误当回归
- **组件自包含原则**：内容对齐是组件规格，不随宿主布局环境漂移——
  egui atoms 缺省继承外层 Ui 布局的 align2（egui container_atom.rs:183
  `unwrap_or_else(|| ui.layout().align2())`），right_to_left/顶对齐等
  特殊布局环境内容贴顶/漂移、水平位随环境走（icon 定宽件缺省环境即
  水平左贴边 10.5px）；家族钮显式钉 `Align2::CENTER_CENTER`（迭代㉛
  ——caption 手绘显式居中先例同型）后任何布局环境渲染一致（七件
  家族钮全数钉值；content_dialog 的 egui::Button 载体自持横排布局
  免患留档）
- **icon「内容居中」补兑现（⑧ 批盲区）**：⑧ 批 icon_button 留档
  「内容居中」意图当时无对齐裁定（对齐交给载体缺省行为——实现盲区
  非决策），缺省 align2 继承 (LEFT, CENTER) 使 26 定宽字形左贴边
  10.5px、「内容居中」从未兑现；迭代㉛钉 CENTER_CENTER 显式补兑现
  （显式化顺带修现患——icon 定宽件任何环境字形居中）
- **caption pressed 保 mix 无官方锚**：caption 归 OS 域
  （WindowCaptionButton）无官方变体画刷锚，hover_base 是调用方装配色/
  close 红、over 窗面不定底——官方 opacity 阶梯（不定底上不可收敛）
  不适用；`mix(hover_base→BLACK, CAPTION_PRESSED_MIX 0.12)` 是自包含
  压暗式、不依赖底色（因子自 indicator.rs 三常量退役迁址重立真源，
  迭代㉑决策 #6；数值住 button.rs/本页，不进 tokens.md）
- **caption hover_fill 示例值自定**：min/max 示例 #E9E9E9/#2F2F2F
  系是本库示例无官方正源；官方语义锚 =
  WindowCaptionButtonBackgroundPointerOver（资源链归
  SystemControlBackgroundBaseLow，色值在 OS 域未进 xaml 仓）
- **caption 三值并存**：40×28 = dxaml WindowCaptionButton 官方正源
  （demo 收敛此值，g.xaml §15702-15703）；46×36 = v0.1.0 自定无锚
  废弃；36×22 = OS 实测注册表可自定义非稳定规范值。caption 尺寸由
  调用方 rect 决定，库不定死
- **caption 不进键盘链**：手绘 `allocate_rect(rect, Sense::CLICK)`
  ——常量 `Sense::CLICK` 纯 click 非 focusable（`Sense::click()`
  方法自带 FOCUSABLE 会进 Tab 链）；官方 caption 同为鼠标操作面
  （IsTabStop False）；nav 汉堡钮/chevron 口径同源。a11y label 通道
  空（读屏不念钮名）——设计未定义 label 参数（20-api 保面裁定），
  语义命名归独立 API 迭代
- **DefaultButtonStyle 档两成员（standard_button + drop_down_button）**：
  官方普通钮（半透明底+描边）由标准钮补全（迭代㉖——此前由
  drop_down_button 独自承担该档），两成员同档同源（色档表/描边/
  动效逐字对齐，防各自演化漂移）；描边手法家族统一为自拼帧直填——
  两成员 stroke 1px `border_default` 三态一色（原「scope 钉值 vs
  suppress 压制」两手法辨析随 scope 通道退役收口，见「自拼帧描边
  直填」条）；本页其余五钮维持 fill-only（官方 Subtle rest 描边全透明、
  hover 现描边的偏离随旧条留档不变）
- **standard 三条随件坑注**：① 与 filled_button 的分野——filled =
  accent 底 accent_fg 字、hover/pressed 走 accent opacity 阶梯；
  standard = control_fill 系底、hover/pressed 走 control_fill 专槽，
  两档不可互替（push 卡主色档归 primary_push = filled，标准档勿传
  accent 凑数）；② light 档三态差异 ≤2 阶是官方半透明刷在白底上的
  固有限度（hover #FCFCFC / pressed 与 disabled #FDFDFD 同值收敛，
  light rest #FFFFFF 形态由 1px 描边承担——drop_down_button 同款），
  勿按 bug 修；③ 同档同源先例声明见上条
- **primary icon 的官方身份是组合用法**（现象：在官方控件清单里找不到
  「主色图标钮」专属件，官方示例应用的按钮页里带强调色样式的例子只有
  文字钮。根因：官方 Button 的内建样式里 AccentButtonStyle 是「强调色
  实底」档，「把文字换成图标」是官方明文合法的内容用法——两样各自有官方
  定义，同框官方零示范；命令栏系的 AppBarButton 只有 Subtle 底、没有
  accent 档。解法：按 icon 的同口径收录——AccentButtonStyle 的四态画刷
  × 图标内容，色面取 filled_button 现役公式；选型守 Fluent 2 布局指引
  「一个布局只用一枚主色钮」）
- **与纯图标双态钮画面相近、语义不同**（现象：本件 rest 态与
  `toggle_button_icon_only` 的选中态都是 accent 实底 + 白图标。根因：两者
  同属官方 accent 色语言——AccentButtonStyle 四态与 ToggleButton 选中域
  的画刷同源；差别只在语义，一个点一下动一下、一个点了保持。解法：一次性
  动作用本件（`ICON_BUTTON_SIZE` 方形、无 Toggled 通道），开关语义用
  双态钮（几何见 toggle-button.md、带 Toggled 通道）；两件不是彼此的
  冗余，勿合并、勿互替）
- **前景、描边、pressed 前景的三处官方偏离**（现象：图标恒白、pressed 时
  图标不变淡、没有描边。根因：官方深色主题的 accent 底较浅故前景用黑、
  pressed 把前景压到半透明档、rest / hover 的描边是纵向渐变画刷（渐变跨
  3 个单位高、线宽沿默认 1）；本库 accent
  钉得较深（白对比度优）、egui 单色 stroke 画不出纵向渐变。解法：三处都随
  filled_button 的既有坑注（见上方「官方偏离：accent 钮文字槽」与「自拼
  帧描边直填」两条），本件不另立偏离面；日后「对齐官方」时两件同改）
- **淡入载体是颜色插值、不是透明度**（现象：照抄 icon 的淡入写法会让本件
  rest 态整钮透明。根因：icon 的 rest 底全透明，淡入用 alpha 当因子；本件
  rest 是不透明 accent，rest → 目标档的过渡必须在两个不透明色之间走。
  解法：`mix_colors(accent, target, factor)`——filled_button 同式，勿改回
  透明度因子链）
- **禁用态钮内像素是框架弱化合成值**（现象：禁用态钮内采样读到的不是
  `accent_disabled_bg` 的槽值。根因：egui 对禁用 Ui 整体做 0.5 不透明弱化
  （`multiply_opacity(disabled_alpha)`），底色以半透明盖在面板底上，像素
  是两者的合成——dark `#2E3033` / light `#E3E3E3`。解法：像素断言钉合成值
  并给逐通道容差 ±2（合成要过图形后端的混合舍入，换后端可差 1 阶）；槽值
  本体由色板断言钉，两者分工）
- **底色采样点要避开字形墨迹带与圆角带**（现象：拿钮心正中当底色采样点，
  内置字体下恰好读到的是底色。根因：钮心落在字形的方框里——内置替换形
  的内腔、系统真字形的笔画间隙都可能恰好是底色，换一个字形就是墨迹——
  不能当底色采样点；四角 4px 圆角的抗锯齿混色占钮内四角。解法：底色采样
  取两点——中心列顶缘内 3px、左缘内 3px 中行，两点都在墨迹带与圆角带
  之外；内置字体源下实测成立，系统字体源下亦实测成立——实测对象只有
  夹具用的 13 号对勾这一个字形（墨迹包围盒钮内相对 x[8,18] × y[10,17]，
  离采样矩形 A 4 行、离采样矩形 B 2 列——采样矩形 = 以采样点为中心的
  5×5 邻域），不外推其他字形）

## 验收标准

- **断言**（13 面 + standard 9 面 + primary icon 9 面——standard：四态 4 / 描边 1 / clicked 1 / disabled 不触发 1 / 高 1 / 宽 1；primary icon：四态底色像素 4 / 同壳锚 5）：filled 高 32 / disabled 点击不触发；icon 命中 26×26 方形 +
  a11y label == tip 文本；flat 无 32 下限（同文本 flat 高 < BUTTON_HEIGHT——轻量
  档差）；caption 命中区 == 传入 rect 逐值相等 + close hover 红底像素断言
  （#C42B1C）；三钮键盘 Space/Enter 激活；聚焦 `has_focus()` 挂点（Outside 环）；
  `BUTTON_HOVER_ANIM_SECS == 0.083`；filled disabled 底官方灰直填断言
  （accent_disabled_bg #404244/#C8C8C8）、filled hover/pressed opacity
  阶梯值断言（权威表截断值）与 caption pressed mix 公式（含 close 特化
  #AC2518）纯断言锁数学（实现覆盖由快照 + 读图承担——对账
  分工在档）；filled 宽 = 文本宽 + 2×11（item_spacing 归零构造）；
  standard 四态色档表逐态断言（rest 底 control_fill_default+字
  text_primary / hover control_fill_hover+text_primary / pressed
  control_fill_pressed+字收敛 text_secondary / disabled 槽值本体
  control_fill_disabled+text_muted——底色像素采样 + 前景存在性扫描）+
  描边 border_default + clicked() + disabled 点击不触发 + 高 32 + 宽 =
  文本+2×11；primary icon：四态底色像素（dark / light 逐态、两点
  采样——rest / hover / pressed 精确相等、disabled 框架弱化合成值逐通道
  容差 ±2，且不等于标准图标钮同态底色）+ 同壳锚（命中区为
  `ICON_BUTTON_SIZE` 方形、与同框 icon_button 等宽高，`Role::Button` +
  label = tip + 无 Toggled 通道、
  Tab 聚焦后 Space / Enter 各触发一次、hover 弹 tooltip 且弹层文字 =
  tip、禁用时点击不触发 + 无障碍节点报禁用）；全套绿门槛
- **快照**：43 张（primary icon 9：dark rest/hover/pressed/disabled/focus +
  light 四态；filled 8：dark rest/hover/pressed/disabled/focus + light 三态；
  standard 4：dark rest/hover/pressed/disabled——家族惯例含 disabled 张；
  icon 8：dark 五态 + light rest/hover/disabled；flat 6：dark 四态 + light 两态；
  caption 8：dark min/close × rest/hover/pressed + light 两张 hover）裸跑绿；
  家规：RENDER_LOCK 串行、`set_render_cursor(false)`、`with_step_dt(1/60)` 淡入
  收敛、icon/primary icon/caption 字形替换形
- **agent 读图**（8 条 + primary icon 7 条）：四钮 hover 与 rest 区分得开；standard 与 filled
  同框可辨（两档色系分野——control_fill 灰系+描边 vs accent 实底）；filled pressed 比 hover 深；
  聚焦 Outside 环在 accent 底上可见；disabled 三钮弱化可辨且 icon/flat 底无残留；
  caption close hover 红底白字形「像 Win11 标题栏关闭钮」；深浅双主题 filled 白字
  对比度；caption pressed 比 hover 再进一档（Subtle 递进型——caption 是 Subtle 系）且非 close/close 两档可辨；primary icon 7 条——accent 实底与白图标观感
  （系统模式真字形轨）、hover / pressed 阶梯递进（dark 深 / light 浅）、
  禁用灰底弱化、Outside 焦点环与实底间有面板底间隙（左上 1px、右下 2px）
  可辨、与 icon_button 同 26×26 几何、深浅对比、smoke 两排新钮与原钮像素位
- **人验收**（3 条 + primary icon 4 条）：demo 按钮区深浅快切过目（含 standard 新档各态）；hover 淡入 0.083s 手感（实机）；
  消费方迁库实机对照——留消费方批次；primary icon 4 条——demo 按钮区两排
  主色图标钮观感与同位、hover / pressed 手感（无常驻动画宿主）、tooltip
  与键盘聚焦、禁用排弱化且不弹提示
- **迁库预期差异基线**（非回归，消费方对照用）：danger 填充钮 hover 随
  官方 opacity 阶梯向深收敛（原 v0.1.0 dark 反向偏离已随迭代㉑换轨
  消解）；焦点环 Inside→Outside；filled padding (12,6)→(11,5)
  钮宽 −2px；disabled 机制改框架语义；icon/flat disabled 全透明底 + text_muted；
  三钮 pressed 位移取消；caption pressed 公式更换；caption close 的 hover_fill
  参数被库定 `danger_press` 顶替；caption demo 几何 46×36→40×28
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
