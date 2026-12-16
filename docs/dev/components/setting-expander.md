# settings_expander / settings_expander_item

## 用途

设置卡展开容器（Windows Community Toolkit SettingsExpander 直译）：
header 行（图标 + Header/Description + 右槽 Content + 右缘 chevron）
+ 可展开子项区。用于设置页的分组收纳——一组相关设置项折叠在 header
行之下，点击 header 行展开/收起。子项用 `settings_expander_item`
（子项档卡：MinHeight 52、顶部分隔线、圆角 0）；任意内容（如 InfoBar
作子项区头槽）直接在 `items` 闭包内直放。

## 规格

### settings_expander（容器）

- header 行：最小高 68（`SETTINGS_EXPANDER_HEADER_MIN_HEIGHT`）、
  宽度整行撑满、视觉单层（底/边框一层承担——官方内嵌卡 Transparent
  直译）、圆角分级（收起全四角 `CORNER_CONTROL` / 展开后仅顶两角）；
  内距 16 四向右收 4（官方 Padding 16,16,4,16 直译）
- header 四列流：图标区（20px，margin 2,0,20,0）→ 文本列（Header 14
  + Description 12 纵排，右沟 24）→ Content 右槽（闭包）→ chevron 列
  （32×32、margin 右 8、贴右缘——占位 44）；chevron 字形 16px：收起
  `CHEVRON_DOWN`(E70D) / 展开 `CHEVRON_UP`(E70E)、前景恒
  `text_primary`（pressed 不退——官方 chevron 前景各态恒直译）；
  文本列 wrap 宽预算式 `available − padding.left(16) − 图标区 −
  右沟 24 − Content 预算 120 − chevron 区 44（含右 padding 4 +
  字形区 32 + margin 右 8）`，clamp 0
- header 色档（继承 settings_card 卡档）：Rest `panel_bg` +
  `border_default`；hover `hover_bg`；pressed `pressed_bg` + 文本/图标
  pressed 前景**不退档**（官方 ExpanderHeaderForegroundPressed=Primary
  直译——header 本体是静态卡不可点击，卡 pressed 退档不适用）；
  disabled 全退 `text_muted`；底色档切换走 `ANIM_FADE_SECS` 淡入
  （卡档同款）
- 子项区：内容区 MinHeight 16（`SETTINGS_EXPANDER_CONTENT_MIN_HEIGHT`、
  实高 = `max(16, items 流高)`）、全出血、边框 1,0,1,1、仅子项内容
  上提 2px（`CONTENT_LIFT`——展开区底/边框满位不随上提）、底色
  `expander_content_bg`、圆角仅底两角 `CORNER_CONTROL`；子项纵排、
  每子项顶部 1px 分隔线 `border_default`（官方样式只覆 Thickness 不
  动 Brush——继承卡边刷 CardStrokeColorDefault 直译）
- 开合：`expanded` 调用方持（官方 IsExpanded DP 直译）；点 header 行
  置反；展开动画平移+裁切直译（布局瞬到全高、**整块子项内容**（底/
  边框+子项）画在 `−(1−t)×实高` 偏移位自 header 下方滑入 + 裁切——
  展开 333ms (0,0,0,1)；**收起方向瞬隐无动画**——布局瞬缩 + 闭包不
  执行下收起动画结构性不可渲染，官方 167ms 规格留档坑注）
- 键盘：header 行 Tab 可聚焦 + Enter/Space 提交白得 + `paint_focus_ring`
  （环角随形：收起态全四角 4 / 展开态仅顶两角 4、底两角 0——与底/
  边框圆角分级同角）
- a11y：header 行 `Role::Group` + label=header 文本 + desc 段级节点；
  chevron 装饰无节点；ExpandCollapse 态 egui 无挂点（框架 gap——坑注）

### settings_expander_item（子项档）

- 最小高 52（`SETTINGS_EXPANDER_ITEM_MIN_HEIGHT`）、padding 58,8,44,8
  （左 58 对齐 header 文本列缩进、右 44 chevron 区占位）、圆角 0、
  顶部 1px 分隔线；内部列流与 settings_card 横排同构（图标/文本/
  Content 三列常驻，无 ActionIcon 常驻列——可点击子项另加右缘
  箭头列）；文本列 wrap 宽预算式 `available − padding.left(58) −
  padding.right(44/16 按 clickable) − 图标区 − 右沟 24 − Content
  预算 120 −（clickable 时箭头区 27 = margin 14 + 箭头 13）`，clamp 0
- `clickable=true`：padding 右收 16（官方 ClickableSettingsExpanderItem
  Style 直译）+ hover/pressed 档（hover_bg/pressed_bg + 前景退档）+
  右缘箭头 E974（settings_card 可点击档直译）
- 色面全继承卡档（官方子项无专属资源直译）

## 使用的 token 与常量

token：`panel_bg`、`hover_bg`、`pressed_bg`、`border_default`、
`expander_content_bg`、`text_primary`、
`text_secondary`、`text_muted`、`CORNER_CONTROL`、`FONT_SIZE_BODY`、
`FONT_SIZE_SMALL`、`FOCUS_RING_WIDTH`、`ANIM_FADE_SECS`。

组件专有常量（住 src/widgets/setting_expander.rs 旁，十三个）：
`SETTINGS_EXPANDER_HEADER_MIN_HEIGHT`、`SETTINGS_EXPANDER_CHEVRON_SIZE`、
`SETTINGS_EXPANDER_CHEVRON_ICON_SIZE`、
`SETTINGS_EXPANDER_CHEVRON_MARGIN_RIGHT`、
`SETTINGS_EXPANDER_CONTENT_MIN_HEIGHT`、`SETTINGS_EXPANDER_CONTENT_LIFT`、
`SETTINGS_EXPANDER_ANIM_SECS_EXPAND`、
`SETTINGS_EXPANDER_KEY_SPLINE_EXPAND`、
`SETTINGS_EXPANDER_ITEM_MIN_HEIGHT`、`SETTINGS_EXPANDER_ITEM_PADDING_LEFT`、
`SETTINGS_EXPANDER_ITEM_PADDING_VERTICAL`、`SETTINGS_EXPANDER_ITEM_PADDING_RIGHT`、
`SETTINGS_EXPANDER_ITEM_PADDING_CLICKABLE_RIGHT`。
icons：`CHEVRON_UP`(E70E) 真新增；`CHEVRON_DOWN`(E70D)、
`CHEVRON_RIGHT_MED`(E974，可点击子项右缘箭头) 现役复用。

## 坑注

- 官方「SettingsExpander is an ItemsControl」是滞留旧版描述——当前
  main 是 `Control` + 自实现 Items 基建；`Content` 属性是 header 右槽
  （非子项集），子项走 `Items`/`ItemsSource`——本库签名按真实语义：
  content 闭包=header 右槽、items 闭包=子项区
- 官方壳 Expander `MinHeight=48`（style setter）被模板本地
  TemplateBinding 覆盖——生效 68（`SettingsCardMinHeight`）；勿按 48 抄
- header 卡官方 Transparent 无自绘——底/边由其后 ToggleButtonGrid 一
  层承担；本库视觉单层直绘（不存在卡叠卡）
- 官方展开动画本体是内容 `TranslateY` 平移 + composition clip（非布
  局高度动画）——本库同构直译：布局瞬到全高、**整块内容（底/边框+
  子项，官方 RenderTransform 挂 ExpanderContent Border 本体）**画在
  负偏移位滑入 + 裁切；**收起方向本库不做动画**（布局瞬缩 + 闭包不
  执行 + 后继控件后绘在上三重约束下结构性不可渲染）——官方收起
  167ms (1,1,0,1) 规格留档，收起 200ms Visibility 时序由瞬隐覆盖
- header pressed 前景官方恒 Primary 不退档（ExpanderHeaderForeground
  Pressed=Primary；header 内嵌卡是静态卡 IsClickEnabled=False，可点
  击卡的 pressed 退档不适用）——勿套 settings_card 可点击档
- 子项分隔线官方继承卡边刷（样式只覆 Thickness 不动 Brush）=
  `border_default`——非 border_strong（menu_separator 惯性勿带入）
- 窄宽行为（header 行与子项）：官方 header 内嵌卡与子项都是
  SettingsCard 实例（子项样式派生自 SettingsCard）、其
  476/286 卡级换向/折图标触发器对本控件两态均生效——本库一律
  不做（只做文本列窄宽换行），显式偏离留档
- chevron 官方是 Lottie 动画字形（180° 旋转 + 弹跳）——本库静态字形
  切换 E70D/E70E（官方 fallback 字形本就双枚）；快照替换形环境下旋转
  与字形切换像素不可分（方框 180° 对称）
- chevron 底/边框官方各态全透明（WCT 不呈现 mux Expander 的 SubtleFill
  两档）——hover 视觉由整个 header 行承担，勿给 chevron 补 hover 底
- `expander_content_bg` 与 `info_bg` 深浅两值同值恰合（官方同源值
  #08FFFFFF/#80F6F6F6 不同资源）——语义位独立保留（danger_press 先例）
- 子项判定官方是「子项是 SettingsCard 且 IsClickEnabled」（非
  ButtonBase 类型检查）→ 本库归调用方经 `clickable` 参数显式选
  padding 档
- ItemsHeader/ItemsFooter 官方样例（InfoBar 头槽/自定义卡尾槽）的
  egui 等效写法 = items 闭包内直接放对应内容——无框架槽必要
- ExpandCollapse a11y 态 egui 0.38 WidgetInfo 无 expanded 字段（框架
  gap）——展开语义测试走节点树（子项 label 出现/消失）
- 仅子项内容上提 2px：官方 `Margin="0,-2,0,0"` 挂内层 ContentPresenter
  （仅子项内容上提、展开区底/边框满位不随上提；与
  header 底边贴合修正，官方无文字出处）——负 margin 在 egui 侧用
  y 偏移直译
- 官方收起 Visibility 时序：CollapseDown 在 200ms 切 Collapsed（Down
  方向唯一暴露）——Up 方向是 mux Expander 通用能力，SettingsExpander
  无方向属性，本库同收敛 Down 单向
- 展开动画偏移依赖子项区实高，而 items 实高闭包跑完才知——per-id
  Memory temp 记上一帧实测流高作占位（首帧展开以
  `SETTINGS_EXPANDER_CONTENT_MIN_HEIGHT` 16 兜底，实测变化即重绘下帧
  修正）。后果：每个实例**首次**展开的动画首帧是「16px 窄条跳到全高」
  的占位跳变，第二帧起实测流高到位平滑；此后展开记忆在档平滑起滑。
  收敛式断言与快照（收敛帧占位精确）不受影响
- egui 0.38 `Ui::interact` 的 interact_rect = `clip_rect ∩ rect`
  （ui.rs:1088）——动画期子项命中矩形跟随裁切：被裁掉部分点击不命中、
  可见段命中精确归属，无需额外的动画期命中收口
- 展开区边框 1,0,1,1 的顶边裁除法：egui `rect_stroke` 四边同宽无逐边
  宽——stroke rect 上移 1px + clip 下界 +1（顶边线被裁、左右底三边与
  底角弧完整），无角穿帮；官方 1,0,1,1 直译等效
- header allocate 后外层 cursor 自带 `item_spacing.y`（8px）——展开区
  占位前须 `add_space(−spacing)` 回退，展开区才贴 header 底（缺回退
  会出 8px 缝）
- header 底色档淡入复用 `setting_card::tristate_fill`（卡档正源
  pub(crate)——header 系官方同锚 83ms，色档单点收敛；改淡入逻辑只动
  一处）
- 焦点环角随形：header 行展开态焦点环底两角 0（与底/边框圆角分级同
  角，`CornerRadius` 字面量直给 `paint_focus_ring`）、收起态恒 4、
  子项恒 0——家族「环角 4」口径按形态延伸

## 验收标准

容器（settings_expander）：

- **断言**：规格值（header 行高 68 收起态恒等；十三常量值前置逐字）；icons
  `CHEVRON_UP=E70E` 红先真新增；palette `expander_content_bg` 两值逐字；开合
  （click_accesskit 驱动——坐标 click 会误点 Content 槽 toggle；展开语义断言
  通道 = 子项节点树出现/消失）；键盘提交（header 行 Group 角色，label 直连
  focus → Space/Enter 白得）；Content 右槽命中隔离（闭包 flag 翻、expanded
  不翻）；全套绿门槛
- **快照**：9 张（dark collapsed/expanded/collapsed-hover/-pressed/-focused/
  expanded-focused + light collapsed/expanded/expanded-hover）动画收敛后拍、
  裸跑绿
- **agent 读图**：9 张逐张（载体点名）——收起形态（全四角圆角 + chevron 朝下
  占位形）、展开形态（子项区底色带 + 顶部分隔线 + 圆角分级 + chevron 朝上）、
  hover/pressed 区分 + pressed 前景**不退档**（恒 text_primary）、焦点环醒目
  且**环角随形**（展开态底两角 0、收起恒 4、子项恒 0）、子项档形态（52 高 +
  左缩进 58 + 可点击子项右 padding 收窄）、深浅对比
- **人验收**：demo 实机展开收起动画手感、子项可点击、Content 槽开关、深浅切换；
  **专门过目**：每实例首次展开的首帧 16px 占位跳变（items 实高记忆机制后果，
  首展后平滑）

子项档（settings_expander_item）：

- **断言**：子项高 52（载体 = items 闭包内捕获 Response rect——静态子项 Group
  无名、段节点 rect 是文本高非卡高）；clickable=true 可点击且不触发容器开合
  （命中隔离——子项点击不冒泡容器）
- **agent 读图**：随 expanded 载体覆盖（子项档缩进/分隔线/可点击箭头）

权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）。
