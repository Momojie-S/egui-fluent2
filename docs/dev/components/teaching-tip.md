# teaching_tip（+ `TeachingTip` / `TeachingTipResponse` / `TipPlacement` / `TailVisibility` / `HeroContentPlacement`）

## 用途

半持久内容丰富指导气泡（WinUI 3 TeachingTip 直译）：显式 `open` 开合（非
悬停提示），Target 模式带尾巴锚定宿主控件、非目标模式挂窗缘；内容面五槽
（标题/副标题/正文/icon/hero 通栏图）+ 头部 ✕ + 底部 action 钮，14 成员
方位枚举 + 择位矩阵自动回退。新功能宣告/教学引导场景；轻量悬停提示归
tooltip，全屏阻断确认归 content_dialog。

## 规格

### 本体

- 可见气泡口径：宽 304~320（`BUBBLE_MIN_WIDTH`/`BUBBLE_MAX_WIDTH`）、高
  上限 504（`BUBBLE_MAX_HEIGHT`，超高截断——官方走 ScrollViewer 滚动，
  坑注申报）；官方 320/336/40/520 四值是含边带**外层矩形**口径，可见气泡
  = 外层 −16（换算链见坑注）；圆角 `CORNER_WINDOW`(8)；底色
  `teaching_tip_bg`（官方 SolidBackgroundFillColorTertiary 直译，与
  `tab_selected_bg` 同值异源、语义位独立保留互不引用）；描边 1px
  `border_default`（**尾侧开边**——官方 ContentBorderThickness 尾侧 0
  直译，描边连续性由尾巴多边形过渡线承担）
- 顶 1px 高光（`TOP_HIGHLIGHT_HEIGHT`，色 dark `#0DFFFFFF` / light
  `#99FFFFFF`）：Bottom 系三档（尾朝上）**绕尾两段式**（左段 = 左缘→尾
  左缘、右段 = 尾右缘→右缘——官方 TopHighlightLeft/Right 直译），其余档
  通条一线
- 内容区 padding 12（`CONTENT_MARGIN`）；标题 14（`FONT_SIZE_BODY`）+
  Bold 族（官方 Title 继承默认 14、SemiBold 无库内通道收敛申报，坑注）；
  副标题/正文 14 regular；icon 槽右距 12（`ICON_RIGHT_MARGIN`）；正文与
  标题距 12、按钮行与正文距 12、双钮中缝 8；标题行右距 28（✕ 让位）
- 载体 = egui `Popup`（家族 light dismiss/两帧自锁/关闭当帧渲染机制）；
  尾巴/方位/择位是 `PopupAnchor::Position` 手工落位之上的自绘层；尾巴
  多边形越界段走层 painter 外绘（egui painter 裁切为屏不入 rect，阴影
  先例同法）

### 组成件

- **尾巴**：多边形本体 20×10（`TAIL_BODY_LONG_SIDE`/
  `TAIL_BODY_SHORT_SIDE`，xaml PlacementStates 顶点直译：Top 系
  `0,0 10,10 20,0` 朝下 / Bottom 系 `0,10 10,0 20,10` 朝上 / Left 系
  `0,0 10,10 0,20` 朝右 / Right 系 `10,0 0,10 10,20` 朝左）；体内侧 2px
  （`TAIL_OCCLUSION`）侵入气泡、多边形画在气泡之上被同底色填充遮切 →
  **可见尾 16 长 × 8 短**（`TAIL_VISIBLE_LONG_SIDE`/
  `TAIL_VISIBLE_SHORT_SIDE`——气泡与目标的间隙 = 8）；外缘两条斜边描边
  （`border_default` 色）充当尾侧过渡线；**尖点恒指目标中心**；带副词档
  只换对齐（TopRight 左对齐 / Top 居中 / TopLeft 右对齐）
- **头部 ✕ 关闭钮**：40×40 命中区（`CLOSE_BUTTON_SIZE`）、字形 16px
  `CLOSE`(E711)（`CLOSE_GLYPH_SIZE`）、Subtle 四态链（rest 透明 / hover
  `hover_bg` / pressed `pressed_bg` / disabled `text_muted`）；**绝对
  rect 锚定「非 Hero 区」顶右角**（官方 NonHeroContentRootGrid 直子 +
  VerticalAlignment=Top 直译——命中区顶恒钉该区顶、标题行高无关；
  **hero-Top 档命中顶 = hero 底**、无 hero 档 = 气泡顶）；字形 16px 于
  命中区居中 → 字形顶 = 命中顶 + 12 == 标题文本顶（官方字形-标题顶对齐
  设计）；light dismiss 档自动移除（官方 Note 直译）；a11y
  `Role::Button` label「关闭」
- **底部 action 钮**：可选一个 `standard_button` 文本钮（官方
  ActionButtonContent 直译），点击置 `action_clicked`、**气泡留存不关**
  （官方语义）
- **HeroContent 通栏槽**：**full-bleed**——贴气泡边、宽 = 气泡全宽（官方
  HeroContentBorder 挂 ContentRootGrid Row 0/2 直译），不在 ContentMargin
  12 之内（与标题行/action 行的 12 间距由相邻帧 padding 承担）；
  fit-width 保纵横比（窄图放大贴满、宽图缩至贴满——官方 Stretch=Uniform
  直译）；**圆角承接 = egui `Image::corner_radius` 逐角半径**：hero-Top
  顶角 `CORNER_WINDOW`(8) / 底角 0、hero-Bottom 镜像（顶角 0 / 底角 8，
  官方 Top/BottomCornerRadiusFilterConverter 直译——贴边侧 = 气泡圆角、
  另一侧 0，与气泡 frame 圆角同径无缝）；槽位三档
  （`HeroContentPlacement`）：Top = 标题列之上 / Bottom = 按钮行之下 /
  Auto 首期静态 ≡ Top（官方动态换位不做，坑注申报）；通道 =
  `egui::load::SizedTexture` 单通道（调用方 `ctx.load_texture` 装填，
  零新依赖，坑注申报）
- **icon 槽**：标题左侧 `WidgetText` 码位（推荐 16px 经 `icon_text`）
- **正文槽**：`content(...)` ↔ 官方 Content——Title / Subtitle / Content
  三槽分立，标题列下方独立文本

### 开合与关闭

- 显式 `open: &mut bool`（消费方持态——flyout 家族同构）；返回
  `TeachingTipResponse`：`response`（气泡体级命中）+ `close_clicked` +
  `action_clicked`
- 头部 ✕ 点击 → `close_clicked=true` 且 open 写回 false；action 点击 →
  `action_clicked=true`（不关——官方 action 后留存语义）
- **light dismiss 档**（`light_dismiss(true)` opt-in，默认档 = 官方默认
  半持久）：点外关 + 头部 ✕ 自动移除 + 底色 `layer_bg` 代用（亚克力不可
  达，坑注申报）
- **Esc 关闭 = 载体机制**（egui Popup should_close 无条件含 Escape——
  官方无 Esc 判定，默认档申报偏离，坑注；light dismiss 档 Esc 关与官方
  轻扫关闭语义相合）
- 关闭路径契约：open 写回 false 且 `close_clicked == false` 的路径三种
  ——Esc / light dismiss 点外 / 放不下强制关
- **放不下强制关**：择位矩阵全 false → open 写回 false（官方直译「不
  显示无可达关闭钮的 tip」）；时序前提 = 气泡尺寸未收敛帧（首帧）跳过
  判定不写 false（两帧自锁——防贴边场景首帧误判开而立关）

### 定位与择位

- Target 模式：尾恒指目标中心——`PopupAnchor::Position` 手工落位；官方
  逐档公式定位**外层矩形**，本库 Area = 可见气泡，落位 = 官式结果 +
  (`SHORT_SIDE_BAND`, `SHORT_SIDE_BAND`) 即 +(8, 8)；副词身位 = ∓20
  （外层缘→尾尖 28 − 短边带 8）；尾尖画在气泡 rect 尾侧缘外 ∓8（= 目标
  该侧缘上）
- **择位阈值 = 外层当量重建**（官方择位条件的量全是外层矩形口径——本库
  可见口径按外层当量代入官方公式，阈值行为与官方逐档一致，无偏离申报）：
  择位 tipHeight/tipWidth = 可见 + 24、contentHeight/contentWidth = 可见
  + 16、MinimumTipEdgeToTailCenter = 28 不换算（外层缘→尾尖距离，本库
  几何同构）
- **十三档择位矩阵**（官方 DetermineEffectivePlacementTargeted 逐条件
  直译；**可用性对全部 13 档生效——含固定首选档，空间不足同样回退**；
  Auto 在矩阵初始化处恒 false 不占预算条件）：
  1. **Hero 三组条件**（Hero 存在时）：① hero 区高 > 非 Hero 区高 − 尾
     本体长边 20 → 排 Left/Right（**高度比较条件非「存在即排」**——hero
     低于阈值时 Left/Right 仍可选）；② HeroContentPlacement=Bottom → 排
     Top/TopRight/TopLeft/RightTop/LeftTop/Center 六档；③ =Top → 排
     Bottom/BottomLeft/BottomRight/RightBottom/LeftBottom 五档（Auto 不
     落②③）
  2. **目标出窗条件**：目标左/右/上/下缘出窗 → 对应三系档全排；目标水平
     中点出窗 → 顶/底系 + Center 全排；垂直中点出窗 → 左/右系 + Center
     全排
  3. **可用空间条件**（逐档判据归属——−28 系副词档纵向专属、四角档的
     −28 在横向作用在 contentWidth 上；判据量按外层当量，见上条）：

     | 档 | 纵向判据 | 横向判据 |
     |---|---|---|
     | Top | tipHeight vs 上方空间 | contentWidth/2（双侧） |
     | Bottom | tipHeight vs 下方空间 | contentWidth/2（双侧） |
     | TopRight | tipHeight vs 上方空间 | contentWidth − 28 vs 右方 + 目标半宽 |
     | TopLeft | tipHeight vs 上方空间 | contentWidth − 28 vs 左方 + 目标半宽 |
     | BottomRight | tipHeight vs 下方空间 | contentWidth − 28 vs 右方 + 目标半宽 |
     | BottomLeft | tipHeight vs 下方空间 | contentWidth − 28 vs 左方 + 目标半宽 |
     | Left | contentHeight/2 vs 上/下方 + 目标半高（双侧） | tipWidth vs 左方空间 |
     | Right | contentHeight/2 vs 上/下方 + 目标半高（双侧） | tipWidth vs 右方空间 |
     | LeftTop | contentHeight − 28 vs 上方 + 目标半高 | tipWidth vs 左方空间 |
     | LeftBottom | contentHeight − 28 vs 下方 + 目标半高 | tipWidth vs 左方空间 |
     | RightTop | contentHeight − 28 vs 上方 + 目标半高 | tipWidth vs 右方空间 |
     | RightBottom | contentHeight − 28 vs 下方 + 目标半高 | tipWidth vs 右方空间 |
     | Center | tipHeight vs 上方 + 目标半高 | contentWidth/2（双侧） |

  4. **回退序**：基序 Top > Bottom > Left > Right > 四角 > 四角副词 >
     Center（十三档，Auto 不入序）+ 偏好族三组交换（Bottom 族 Top/Bottom
     互换、Left/Right 族横向优先）+ 偏好档旋转队首；Auto = 基序原样；
     全 false → 强制关
- **非目标模式**（anchor = None）：无尾挂窗缘——Auto≡Bottom（窗底居中）
  + 窗缘裕量 24（`UNTARGETED_WINDOW_MARGIN`，官方硬编码
  s_untargetedTipWindowEdgeMargin 非 PlacementMargin 属性）+ Center = 窗
  正中（无尾）；可见气泡口径净空 = 24 + 8 = **32**
- **非目标固定方位七档**：Top 贴顶居中 / Left 贴左垂直居中 / Right 贴右
  垂直居中 / 四角等价类贴角（TopLeft≡LeftTop、TopRight≡RightTop、
  BottomLeft≡LeftBottom、BottomRight≡RightBottom——两词顺序同组 Near/Far
  组合）；三公式直译：Near = 窗缘 + 24、Far = 窗远缘 − (24 + 气泡尺寸)、
  Center = 双轴居中（PlacementMargin 恒 0 口径）；落位由 PreferredPlacement
  直取公式、与择位结果无关（非目标判据只有装不下——生效择位恒 Bottom）
- **非目标 + `TailVisibility::Visible`**：生效择位恒 Bottom ⇒ Visible 尾
  恒朝上、顶缘居中，与 placement 档无关
- 尾可见性三档（`TailVisibility`）：Auto = 有 Target 才出尾（默认）/
  Visible = 强出（含非目标）/ Collapsed = 恒藏（Target 档也藏——无尾锚
  定保留、落位不变、尾侧开边合拢成全框连续描边）

### 动效

- 出场：83ms 淡入（`ANIM_FADE_SECS`——官方 300ms「从尾尖长大」缩放不可
  达降档申报，坑注）；退场动画不做（官方 200ms 缩回 + 动画完真关——家
  族即时关惯例申报，坑注）

## 使用的 token 与常量

token：`teaching_tip_bg`、`layer_bg`（light dismiss 档底代用）、
`border_default`、`text_primary`、`text_muted`（✕ disabled 前景）、
`hover_bg`、`pressed_bg`、`CORNER_WINDOW`、`CORNER_CONTROL`（✕ hover/
pressed 底圆角与焦点环角）、`FONT_SIZE_BODY`、`ANIM_FADE_SECS`、
`FOCUS_RING_WIDTH`。

组件专有常量（住 src/widgets/teaching_tip.rs 旁，二十枚 pub）：
`BUBBLE_MIN_WIDTH`、`BUBBLE_MAX_WIDTH`、`BUBBLE_MAX_HEIGHT`、
`TAIL_BODY_LONG_SIDE`、`TAIL_BODY_SHORT_SIDE`、`TAIL_OCCLUSION`、
`TAIL_VISIBLE_LONG_SIDE`、`TAIL_VISIBLE_SHORT_SIDE`、`TAIL_MARGIN`、
`SHORT_SIDE_BAND`、`CONTENT_MARGIN`、`CLOSE_BUTTON_SIZE`、
`CLOSE_GLYPH_SIZE`、`TITLE_RIGHT_MARGIN`、`ICON_RIGHT_MARGIN`、
`BUTTON_ROW_GAP`、`TOP_HIGHLIGHT_HEIGHT`、`TOP_HIGHLIGHT_DARK`、
`TOP_HIGHLIGHT_LIGHT`、`UNTARGETED_WINDOW_MARGIN`。另有私有派生量
`OUTER_MINUS_VISIBLE`(16) / `MIN_TIP_EDGE_TO_TAIL_CENTER`(28)——择位外
层当量重建的内部系数，不入公开 API 面。

**规格锚口径**：`TITLE_RIGHT_MARGIN`(28) 与 `BUTTON_ROW_GAP`(8) 是规格
锚非布局消费——前者的布局消费由 `CLOSE_BUTTON_SIZE` 40 = 28 + 12 padding
官方换算承担（标题行帧右 padding 0、标题列右让位 = ✕ 命中区 40），后者
是官方双钮中缝、本库单 action 钮无消费场景；`TAIL_MARGIN`(10) 同为换算
申报值不参与本库布局。

icons：`CLOSE`(E711) 现役复用（零新增）。

## 坑注

- **出场动画降档、退场动画不做**：官方出场是 300ms「从尾尖长大」缩放
  （TeachingTip.h）——egui Area 无缩放通道，取家族 Bare Minimum 档淡入
  `ANIM_FADE_SECS`(83ms) 申报；官方退场 200ms 缩回 + 动画完真关也不做
  （家族即时关惯例申报）
- **滚动不做、可见气泡 = 外层 −16 换算**：官方宽差 16 / 超高走
  ScrollViewer 滚动——本库内容自然高 + 气泡高上限 504 截断申报；官方
  320/336/40/520 四值是含边带**外层矩形**口径（外层 5×5 Grid 列/行 =
  [短边 8, 尾隙 10, *, 尾隙 10, 短边 8]，ContentRootGrid 跨中 3 列/行把
  两个 10px 尾隙带包在自身之内——气泡内部 padding，只排除两侧 8px 短边
  带）→ 可见气泡 = 外层 −16：本库 304~320 / 高上限 504；官方 MinHeight
  40 → 可见口径 24（实际内容 padding 24 + 标题行恒高于此，地板不触底、
  不显式设置）——引官方数值勿拿外层值直填
- **亚克力代用 `layer_bg`**：light dismiss 档官方底色
  TeachingTipTransientBackground = AcrylicInAppFillColorDefault（亚克力
  材质）——egui 无亚克力，取 `layer_bg` 代用；尾巴填充随气泡同步换底
  （官方 LightDismiss 态 TailPolygon.Fill 直译）
- **越界显示不做**：官方 ShouldConstrainToRootBounds 可关（越界绘制）——
  本库恒 true（egui Area 机制边界），放不下走择位回退 / 强制关
- **Closing Cancel/Deferral 不做**：立即式无异步关闭仲裁——官方关闭前
  可取消 / 异步延迟（Deferral）通道无对位，关闭路径即时生效
- **底部自定义 close 换位不做**：官方 CloseButtonContent 可把关闭钮换到
  底部——本库头部 ✕ + 底部 action 首期口径
- **Esc 关闭 = 载体机制申报偏离**：官方无 Esc 判定——egui `Popup::show`
  的 should_close 无条件含 Escape 判定（在 show() 内部求值，show 的内容
  闭包内不可拦截；show 之前的全局消费式拦截可达，但须吞噬式截走同帧其他
  Escape 消费方——得不偿失弃案）；默认档偏离申报，light dismiss 档 Esc
  关与官方轻扫关闭语义相合
- **PlacementMargin 属性不做**：官方四向 offset 属性 Target/非目标档都
  消费——本库恒 0 等价申报；非目标 24px 裕量是官方硬编码
  s_untargetedTipWindowEdgeMargin 非 PlacementMargin；可见气泡口径净空
  = 24 + 短边带 8 = 32（换算见坑注 2）
- **标题字重收敛**：官方标题 14 SemiBold（Title 无 FontSize 继承默认
  14）——库字体族仅 regular/bold 无 SemiBold 通道，14 Body + Bold 族
  收敛申报；标题/副标题同 14 档、层级区分靠字重 = 官方同构
- **hero 通道申报**：`egui::load::SizedTexture` 单通道（调用方
  `ctx.load_texture` 装填）——`image` crate 是 dev-dep 进不了 src，零新
  依赖；官方 hero 语义主体即图像，文本横幅非 hero 语义不做
- **尾巴遮切口径**：多边形本体 20×10、体内侧 2px（`TAIL_OCCLUSION`）画
  在气泡之上被同底色填充遮切 → 可见尾 16 长 × 8 短（官方注释原文直译：
  「尾巴设计为 8×16，实现为 10×20 部分被内容遮切——为使气泡描边跟随尾
  形、且不在尾的气泡侧画描边」）；外缘两条斜边描边充当尾侧过渡线，与
  气泡尾侧开边配合成连续描边
- **层外点击不吸收**（light dismiss 档）：popup 家族既有差异——开层时
  点击层外控件 = 关层**且该控件照常触发**（egui hit-test 单目标模型）；
  官方 light dismiss 为吸收式
- **非官方形态**：无（本件官方正源，WinUI 3 TeachingTip 逐条直译）；
  状态提示件见 state-tool-tip.md（qfw 非官方形态 opt-in）

## 验收标准

- **断言**：常量组逐字（304/320/504/8/10/12/40/16/28/1/2）；palette
  `teaching_tip_bg` 双值（dark `#282828` / light `#F9F9F9`）；尾巴顶点
  四系直译 + 可见尾 16 长 × 8 短（`TAIL_OCCLUSION` 2 遮切）；Target 四
  主档定位 oracle（尾尖 == 目标该侧缘中点、气泡 rect 该侧缘 == 目标缘
  ∓ 8）+ TopRight 副词对齐（尾尖 X == 目标中心 X、气泡左缘 == 目标中心
  X − 20）+ 目标 Center（尾尖 == 目标中心点 X/Y 两轴、气泡底缘 == 目标
  中心 Y − 8）与非目标 Center（窗正中、无尾）分立两条；择位回退（首选档
  空间不足 → 回退档出现，含固定首选档——场景构造按外层当量阈值口径：择
  位 tipHeight = 可见 + 24、contentHeight − 28 = 可见高 H − 12）；Hero
  三组官方条件逐条（①高度阈值排 Left/Right + 低于阈值仍可选的反例；
  ②Bottom 排顶系六档；③Top 排底系五档）；全部不足 → open 写回 false 强
  制关（首帧尺寸未定不判——首帧 open 仍 true、第二帧 false）；light
  dismiss 档 ✕ 移除 + 点外关；✕ 点击 `close_clicked` + open=false；
  action 点击 `action_clicked` 且 open 不变；非目标 Auto = 窗底居中（气
  泡底缘 = 窗底 − 32）；非目标固定档抽验（Top：气泡顶缘 = 窗顶 + 32 横
  向居中；BottomLeft：左缘 = 窗左 + 32、底缘 = 窗底 − 32）；非目标 +
  Visible 尾可见（尾朝上顶缘居中）；Target + Collapsed 尾隐藏（尾多边
  形节点不存在、尾侧描边闭合 = 开边合拢）；Esc 按下 open=false（载体机
  制申报偏离）；三槽渲染契约（content/subtitle/icon）；hero fit-width
  贴气泡全宽；✕ 右贴边双场景 / 多行标题行高无关 / 标题顶 12 /
  hero-Bottom 槽序（按钮行之下）/ 尾色与气泡同源；全套绿门槛
- **快照**：12 张（dark top/bottom/left/right/top-right/untargeted-bottom/
  untargeted-visible/hero-top/light-dismiss + light top/light
  untargeted-bottom + dark action）+ smoke 重生成与窗高核对必带；快照字
  体 = 内置字体链——✕ E711/CJK 落替换形（`allow_missing_glyphs`），读图
  层知晓
- **agent 读图**：12 张逐张——尾巴指向正确 / 压边描边连续（尾侧无断线、
  多边形过渡线衔接）/ Bottom 档高光绕尾两段断开 / 圆角 8 / 高光线可见 /
  icon-标题-正文-按钮行排布 / hero 贴边圆角承接、fit-width 无变形 /
  light dismiss 底较常档略暗 / 深浅对比；字形判占位/位置/着色不判形状
- **人验收**：淡入降档观感拍板（官方缩放不可达申报）；四向方位手感（尾
  恒指锚件、副词档右偏观感）
- 权威全文：change `10-teaching-tip.md`「测试面」表（.temp 过程档案，清
  理后以本节为准）
