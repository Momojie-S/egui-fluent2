# token 表（深 / 浅）

本文件是全库颜色 token 的唯一数值源；代码住 `palette.rs` 的 `Palette`
（深浅各一份），其余文档与测试只引用名字或从这里逐字复制。

| 字段 | 深色 | 浅色 | 语义 |
|---|---|---|---|
| `window_bg` | `#17181A` | `#F6F7F8` | 窗口底（哑光） |
| `panel_bg` | `#1D1F22` | `#FFFFFF` | 面板/卡片底 |
| `card_bg` | `#282A2D` | `#FFFFFF` | 卡 rest 底（官方 CardBackgroundFillColorDefault `#0DFFFFFF`/`#B3FFFFFF` over panel_bg 截断收敛——card 地基，迭代㉔；light 与 panel_bg 同值仍留语义位，形态由描边承担） |
| `input_bg` | `#131416` | `#FFFFFF` | 下沉层（输入框/滚动条） |
| `layer_bg` | `#212223` | `#FAFBFC` | 弹层/层提升底（官方 LayerFillColorDefault 半透明值叠窗底线性实算·舍入口径，见 popup.md 坑注） |
| `hover_bg` | `#26282C` | `#ECEEF0` | 悬停档 |
| `pressed_bg` | `#2C2F33` | `#E2E4E8` | 按下档（hover 再**进**一档——Subtle 递进型：dark 下更亮 / light 下字面更深；总则两型声明见 style.md） |
| `card_hover` | `#2F3134` | `#ECEEF0` | 卡 hover 档·卡系·按压下沉链（dark：qfw 卡 hover 白 a21 `#15FFFFFF` over panel_bg 截断实算——官方无卡状态刷；light：Subtle 收敛档 = hover_bg light 值；与 `divider` dark 同值异源恰合——语义槽独立保留不得互用，总则两型声明见 style.md） |
| `card_pressed` | `#242629` | `#E2E4E8` | 卡 pressed 档·卡系·按压下沉（dark：qfw 卡 pressed 白 a8 `#08FFFFFF`——严格截断 #242628、取历史口径 #242629 对齐同源槽 card.md 坑注③；light：Subtle 收敛档 = pressed_bg light 值；总则两型声明见 style.md） |
| `selected_bg` | `#1B3345` | `#DDEBF8` | 选中淡底（accent 叠 panel 的定值） |
| `border_default` | `#2C2F33` | `#E1E3E6` | 常规描边 |
| `card_border` | `#1A1B1E` | `#F0F0F0` | 卡描边（官方 CardStrokeColorDefault `#19000000`/`#0F000000` 收敛——dark 暗化方向与 border_default（亮化）相反，两槽不可互用） |
| `informational` | `#9D9D9D` | `#8A8A8A` | InfoBadge 信息档底（官方 SystemFillColorSolidNeutral 实色直译——中性灰语义位独立，`text_muted` 不同源不冒用，迭代㉕） |
| `hyperlink_hover` | `#A4A5A6` | `#666666` | 超链接钮 hover 前景（官方 SystemControlPageTextBaseMediumBrush `#99FFFFFF`/`#99000000` over panel_bg 截断收敛实色——官方两级灰化第一级，迭代㉕） |
| `hyperlink_pressed` | `#77787A` | `#999999` | 超链接钮 pressed 前景（官方 SystemControlHighlightBaseMediumLowBrush `#66FFFFFF`/`#66000000` 同法收敛——第二级灰化，迭代㉕） |
| `pivot_header_fg` | `#A4A5A6` | `#666666` | Pivot 标题项未选中前景（官方 SystemControlForegroundBaseMedium `#99FFFFFF`/`#99000000`——60% α 阶 over panel_bg 截断收敛实色；与 `hyperlink_hover` 同源同值、语义位独立保留互不引用（HL-3 同法先例），迭代㉞） |
| `pivot_header_fg_hover` | `#D1D2D2` | `#333333` | Pivot 标题项 hover/pressed 前景（未选中变亮档与选中变暗档同槽——官方 SystemControlHighlightAltBaseMediumHigh `#CCFFFFFF`/`#CC000000`——80% α 阶同法截断；dark round 参考 `#D2D2D3` 不取，迭代㉞） |
| `breadcrumb_fg_hover` | `#CBCCCC` | `#616161` | 面包屑 inline 项 hover 前景（官方 TextFillColorSecondary dark `#C5FFFFFF`/light `#9E000000` over panel_bg 截断收敛实色——官方 α 阶直算第一级，与 `pivot_header_fg_hover` 同法先例，迭代㊱） |
| `breadcrumb_fg_pressed` | `#949597` | `#8D8D8D` | 面包屑 inline 项 pressed 前景（官方 TextFillColorTertiary dark `#87FFFFFF`/light `#72000000` 同法收敛——第二级，迭代㊱） |
| `pips_pager_fg` | `#98999A` | `#8D8D8D` | PipsPager 圆点与导航钮 rest·选中前景（官方 ControlStrongFillColorDefault `#8BFFFFFF`/`#72000000` over panel_bg 截断收敛实色——官方同 token 双消费（pip/导航钮）单槽族，迭代㊴） |
| `pips_pager_fg_active` | `#CBCCCC` | `#616161` | PipsPager 圆点与导航钮 hover·pressed 前景（官方 TextFillColorSecondary `#C5FFFFFF`/`#9E000000` 同法截断——与 `breadcrumb_fg_hover` 同源同值、语义位独立保留互不引用，迭代㊴） |
| `pips_pager_fg_disabled` | `#545658` | `#AEAEAE` | PipsPager 圆点与导航钮 disabled 前景（官方 ControlStrongFillColorDisabled `#3FFFFFFF`/`#51000000` 同法截断——框架 disabled_alpha 单重承载不另乘，segmented 坑注口径，迭代㊴） |
| `scrollbar_fg` | `#98999A` | `#8D8D8D` | 滚动条 thumb 全态 + 箭头 rest 前景 + 箭头 pressed 底（官方 ControlStrongFillColorDefault `#8BFFFFFF`/`#72000000` over panel_bg 截断收敛实色——thumb 三态同色单槽族；与 `pips_pager_fg` 同 token 同值语义位独立，迭代㊵） |
| `scrollbar_fg_active` | `#CBCCCC` | `#616161` | 滚动条箭头 hover·pressed 前景（官方 TextFillColorSecondary `#C5FFFFFF`/`#9E000000` 同法截断——与 `pips_pager_fg_active`/`breadcrumb_fg_hover` 同源同值语义位独立，迭代㊵） |
| `scrollbar_fg_disabled` | `#545658` | `#AEAEAE` | 滚动条箭头 disabled 前景（官方 ControlStrongFillColorDisabled `#3FFFFFFF`/`#51000000` 同法截断——只在禁用后的收回过渡期内可见（禁用的条随后全隐），迭代㊵） |
| `scrollbar_track_bg` | `#2C2C2C` | `#F9F9F9` | 滚动条轨道底（官方 AcrylicInAppFillColorDefault FallbackColor 逐字直译——官方无实时模糊环境退化值即本库渲染条件，零换系，迭代㊵） |
| `scrollbar_button_hover_bg` | `#383838` | `#F0F0F0` | 滚动条箭头 hover 底（官方 SubtleFillColorSecondary `#0FFFFFFF`/`#09000000` over track fallback 截断收敛——dark 44+211×15/255=56.41→56 / light 249×246/255=240.21→240，迭代㊵） |
| `combo_overlay_focused_pressed_bg` | `#2D2F32` | `#E7E7E7` | 可编辑下拉 overlay 带聚焦 pressed 底（官方 ComboBoxFocusedDropDownBackgroundPointerPressed = ControlAltFillColorQuarternary 同法实算——与 `toggle_off_pressed_bg` 同源同值、语义位独立保留互不引用，TT-8 口径，迭代㊳） |
| `border_focus` | `#3A3D42` | `#C9CDD3` | 按下态描边 |
| `border_strong` | `#3A3D42` | `#D0D3D8` | 分隔线/缩进线 |
| `divider` | `#2F3134` | `#F0F0F0` | 分隔线专槽（官方 DividerStrokeColorDefault `#15FFFFFF`/`#0F000000` 收敛——menu_separator 已换轨本槽；与 border_strong 不同源不同值） |
| `text_primary` | `#E8EAED` | `#24292F` | 正文 |
| `text_secondary` | `#9AA0A6` | `#57606A` | 次要文字 |
| `text_muted` | `#5F6368` | `#6E7781` | 占位/空态弱化文字 |
| `text_inverse` | `#000000` | `#FFFFFF` | 彩色盘上反色字形（官方 TextFillColorInverse dark 89% 黑半透明系盘上低感知收敛纯黑） |
| `on_accent_fg` | `#000000` | `#FFFFFF` | accent 底上 knob 前景（官方 TextOnAccentFillColorPrimary 直译——深浅反向：dark 黑/light 白，与 accent_fg 恒白不同源） |
| `accent` | `#0078D4` | `#005FB8` | Win11 系统强调蓝（accent 系钉官方默认盘观察值，不随用户系统强调色——运行时读系统强调色超 egui 能力边界，坑注留档） |
| `accent_fg` | `#FFFFFF` | `#FFFFFF` | accent 底反白文字 |
| `accent_disabled_bg` | `#404244` | `#C8C8C8` | accent disabled 档（官方 AccentFillColorDisabledBrush 静态灰 `#28FFFFFF`/`#37000000` over panel_bg 按 mix_colors 截断语义收敛实色；dark B 通道 68.667 截断 68、round 参考 #404245 不取，light 恰 200.0——disabled 换系申报：官方灰无 accent 色相，现役褪色蓝观感身份变化） |
| `control_fill_default` | `#2A2C2F` | `#FFFFFF` | 控件 DefaultButtonStyle 档 rest 底（官方 ControlFillColorDefaultBrush 半透明刷 over panel_bg 线性实算收敛实色——drop_down_button 消费，button 家族第四档；light rest 官方即纯白，形态由 1px 描边承担） |
| `control_fill_hover` | `#303134` | `#FCFCFC` | Default 档 hover 底（官方 ControlFillColorSecondaryBrush 同法实算） |
| `control_fill_pressed` | `#242629` | `#FDFDFD` | Default 档 pressed 底（官方 ControlFillColorTertiaryBrush 同法实算） |
| `control_fill_disabled` | `#27292C` | `#FDFDFD` | Default 档 disabled 底（官方 ControlFillColorDisabledBrush 同法实算；light 与 pressed 同值收敛——半透明刷在白底固有限度） |
| `success` | `#6CCB5F` | `#0F7B0F` | 成功（官方 SystemFillColorSuccess 盘色——info-bar 迭代由 GitHub 系值升级对齐） |
| `warning` | `#FCE100` | `#9D5D00` | 警告（官方 SystemFillColorCaution 盘色——同上升级） |
| `danger` | `#FF99A4` | `#C42B1C` | 错误/删除（官方 SystemFillColorCritical 盘色——同上升级） |
| `danger_press` | `#C42B1C` | `#C42B1C` | 标题栏 ✕ hover 红（深浅同值；与 light danger 同值恰合官方同源） |
| `info_bg` | `#242629` | `#FAFAFA` | Informational 信息条底（官方 `#08FFFFFF`/`#80F6F6F6` 半透明叠加系 over panel 线性实算收敛实色） |
| `success_bg` | `#393D1B` | `#DFF6DD` | Success 信息条底（官方 SystemFillColorSuccessBackground 直译） |
| `warning_bg` | `#433519` | `#FFF4CE` | Warning 信息条底（官方 SystemFillColorCautionBackground 直译） |
| `error_bg` | `#442726` | `#FDE7E9` | Error 信息条底（官方 SystemFillColorCriticalBackground 直译） |
| `toggle_off_bg` | `#1A1C1F` | `#F9F9F9` | 开关 Off 静止底（官方 ControlAltFillColorSecondary 半透明叠加系 over panel_bg 线性实算收敛实色——深色与 faint_bg 同值恰合） |
| `toggle_off_hover_bg` | `#27292C` | `#F0F0F0` | 开关 Off 悬停底（官方 ControlAltFillColorTertiary 同法实算） |
| `toggle_off_pressed_bg` | `#2D2F32` | `#E7E7E7` | 开关 Off 按下底（官方 ControlAltFillColorQuarternary 同法实算） |
| `segmented_bg` | `#1A1C1F` | `#F9F9F9` | 分段容器底（官方 ControlAltFillColorSecondary over panel_bg 线性实算收敛实色——基值沿 `toggle_off_bg` 历史 round 口径对齐同源槽（card_pressed 坑注③先例），与 `toggle_off_bg` 同源同值、语义位独立保留互不引用，迭代㉝） |
| `segmented_item_hover_bg` | `#27292C` | `#F0F0F0` | 分段项 hover 底（官方 SubtleFillColorSecondary dark `#0FFFFFFF`/light `#09000000` over segmented_bg 实算截断——dark 与 `segmented_item_selected_bg` 同值恰合，迭代㉝） |
| `segmented_item_pressed_bg` | `#222427` | `#F3F3F3` | 分段项 pressed 底（官方 SubtleFillColorTertiary dark `#0AFFFFFF`/light `#06000000` 同法实算截断；light 比 hover 浅为官方 α 阶梯方向，迭代㉝） |
| `segmented_item_selected_bg` | `#27292C` | `#FDFDFD` | 分段项选中底（官方 ControlFillColorDefault dark `#0FFFFFFF`/light `#B3FFFFFF` 同法实算截断，迭代㉝） |
| `expander_content_bg` | `#242629` | `#FAFAFA` | 设置卡展开器展开区底（官方 ExpanderContentBackground=CardBackgroundFillColorSecondary `#08FFFFFF`/`#80F6F6F6` 半透明叠加系 over panel_bg 线性实算收敛实色——与 info_bg 同值恰合，官方同源值不同资源，语义位独立保留） |
| `tab_selected_bg` | `#282828` | `#F9F9F9` | 标签视图选中项底（官方 SolidBackgroundFillColorTertiary 实色直译——与现役 selected_bg（ListView accent 系淡底 #1B3345/#DDEBF8）不同源不同值，语义位独立保留） |
| `teaching_tip_bg` | `#282828` | `#F9F9F9` | TeachingTip 气泡底（官方 SolidBackgroundFillColorTertiary 实色直译——与 `tab_selected_bg` 同值异源（同源官方 token），语义位独立保留互不引用，迭代㉜） |
| `dialog_bg` | `#202020` | `#F3F3F3` | 内容对话框底（官方 SolidBackgroundFillColorBase 实色直译，v2 正源 ContentDialogBackground——与 layer_bg 不同源不同值，语义位独立保留） |
| `dialog_content_bg` | `#2B2B2B` | `#FFFFFF` | 内容对话框内容区提亮底（官方 ContentDialogTopOverlay=LayerFillColorAlt `#0DFFFFFF` over dialog_bg 线性实算收敛实色；light 档官方纯白不透明直填——Win11 对话框「上白下灰」辨识特征） |
| `dialog_border` | `#424242` | `#C1C1C1` | 内容对话框边框（官方 SurfaceStrokeColorDefault `#66757575` 0.4α 线性叠算收敛实色） |
| `faint_bg` | `#1A1C1F` | `#F0F1F3` | 徽章/斑马纹 faint 底 |
| `code_bg` | `#1A1C1F` | `#F0F1F3` | 代码底 |

## 共享几何 / 动效常量

非颜色规格值的唯一真源，代码住 `src/spec.rs`（`pub(crate)` 纪律值；
公开档常量单条 re-export——`BUTTON_PADDING` / `FONT_SIZE_*` /
`SCROLL_*` 先例），单测逐值钉定（AGENTS.md §5.2 第二层）：

| 常量 | 类型 | 值 | 语义 |
|---|---|---|---|
| `CORNER_CONTROL` | u8 | 4 | 控件圆角（逻辑像素） |
| `CORNER_WINDOW` | u8 | 8 | 窗口/菜单圆角（逻辑像素） |
| `BUTTON_PADDING` | Vec2 | (11.0, 5.0) | 官方 ButtonPadding 11,5,11,6 的 Vec2 收敛（上下差取 5） |
| `ITEM_SPACING_X` / `ITEM_SPACING_Y` | f32 | 8.0 / 8.0 | 条目间距（逻辑像素） |
| `INTERACT_HEIGHT` | f32 | 28.0 | 交互件标准高（逻辑像素） |
| `FONT_SIZE_SMALL` / `FONT_SIZE_BODY` / `FONT_SIZE_BODY_LARGE` / `FONT_SIZE_SUBTITLE` / `FONT_SIZE_TITLE` / `FONT_SIZE_TITLE_LARGE` / `FONT_SIZE_DISPLAY` | f32 | 12 / 14 / 18 / 20 / 28 / 40 / 68 | 字阶九档（逻辑像素；官方 Typography ramp 官方序——Caption 12 / Body 14 / Body Large 18 / Subtitle 20 / Title 28 / Title Large 40 / Display 68；Strong 系字重映射见 typography.md；封装函数族 `label_*` 同名档） |
| `FONT_SIZE_HEADING` / `FONT_SIZE_MONO` | f32 | 16 / 13 | 非 ramp 档（本库既有消费面：`ui-bold` 命名族标题档 16 / Monospace 13——官方 ramp 无 16 档，坑注申报） |
| `FOCUS_RING_WIDTH` | f32 | 1.5 | 键盘焦点环宽（逻辑像素） |
| `ANIM_FADE_SECS` | f32 | 0.083 | hover 淡入时长（秒；官方 Bare-Minimum Fade 83ms 直译） |
| `PRESS_OFFSET_Y` | f32 | 1.0 | 按下位移（逻辑像素） |

### 滚动样式常量（公开档——lib.rs 单条 re-export）

| 常量 | 类型 | 值 | 语义 |
|---|---|---|---|
| `SCROLL_BAR_SIZE` | f32 | 12.0 | 滚动条总宽（= 展开 thumb 宽 = 箭头钮边长；官方 ScrollBarSize） |
| `SCROLL_BAR_THIN_WIDTH` | f32 | 8.0 | 收起态 thumb 宽（官方 ScrollBarVerticalThumbMinWidth） |
| `SCROLL_BAR_THUMB_OFFSET` | f32 | 2.0 | 收起态 thumb 偏移（官方 ScrollBarThumbOffset） |
| `SCROLL_BAR_THUMB_MIN_LENGTH` | f32 | 30.0 | thumb 最小长（官方 ScrollBarVerticalThumbMinHeight） |
| `SCROLL_BAR_CORNER_RADIUS` | u8 | 3 | thumb/root 圆角（官方 ScrollBarCornerRadius；轨道 6 = ×2 converter） |
| `SCROLL_BAR_MARGIN` | f32 | 1.0 | 条与视口边距（官方 ScrollViewScrollBarsMargin） |
| `SCROLL_BAR_HIT_BAND` | f32 | 16.0 | 覆盖命中带（learn「overlaid as 16px」布局建议——唯一非模板几何值） |
| `SCROLL_ARROW_SIZE` | f32 | 12.0 | 箭头钮边长（官方 ScrollBarSize 同值） |
| `SCROLL_ARROW_GLYPH_SIZE` | f32 | 8.0 | 箭头字形字号（官方 ScrollBarButtonArrowIconFontSize） |
| `SCROLL_ARROW_PRESSED_SCALE` | f32 | 0.875 | 箭头按压缩放（官方 ScrollBarButtonArrowScalePressed；Discrete 16ms 跳入保持） |
| `SCROLL_ARROW_GLYPH_MARGIN` | f32 | 4.0 | 箭头字形钮内偏移（朝 thumb 侧 4px 非几何居中——官方 ScrollBarVerticalDecreaseMargin 等四键族） |
| `SCROLL_EXPAND_DELAY_SECS` | f32 | 0.40 | 展开起始延迟（官方 ScrollBarExpandBeginTime） |
| `SCROLL_CONTRACT_DELAY_SECS` | f32 | 0.50 | 收回起始延迟（官方 ScrollBarContractBeginTime） |
| `SCROLL_HIDE_DELAY_SECS` | f32 | 2.0 | 停止滚动全隐延迟（官方出处在容器侧——ScrollView 倒计时 `s_noIndicatorCountdown` 与过渡关键帧 `ScrollViewScrollBarsSeparatorContractDelay` 同为 2s；ScrollBar 资源键 `ScrollBarContractDelay` 同值但仅声明、模板零引用） |
| `SCROLL_WIDTH_ANIM_SECS` | f32 | 0.167 | thumb 宽度展开/收起时长（官方 Expand/Contract 双键同值收敛单常量） |
| `SCROLL_REPEAT_SECS` | f64 | 0.05 | 箭头/轨道按住重复间隔（官方 RepeatButton Interval 50ms） |
| `SCROLL_SMALL_CHANGE_DIVISOR` | f32 | 8.0 | 步进档比（SmallChange = max(1, viewport/8)——官方 s_defaultViewportToSmallChangeRatio） |

透明度时长 0.083s 复用 `ANIM_FADE_SECS`（官方
ScrollBarOpacityChangeDuration 恰同值——不另立）。缓动 = 官方
KeySpline "0,0,0,1" 直译——复用 `progress::key_spline` 求值（非时长
常量不立值，插值锚住 scroll_viewer.rs）。

## 指示器共享层常量与 accent 交互档

选择类控件（check_box / radio_button）状态档共享层的常量，代码住
`src/widgets/indicator.rs`（`pub(crate)`）——判定顺序与配色推导的单源；
accent 交互档（hover/pressed/disabled）为官方 AccentFill 系画刷直译
（迭代㉑换轨——rest→hover→pressed 是同一条变体色的 opacity 阶梯
1.0→0.9→0.8，disabled 是独立的静态灰系）：

| 常量 | 类型 | 值 | 语义 |
|---|---|---|---|
| `INDICATOR_BORDER_WIDTH` | f32 | 1.0 | 指示器边框宽（逻辑像素；官方 stroke 1px 口径，方圆同参） |
| `DISABLED_ALPHA` | f32 | 0.5 | disabled 弱化 alpha（两层口径：底=框架 `disabled_alpha` 单重弱化、选中标记=gamma 0.5×框架 0.5 双重，见组件页坑注） |
| `ACCENT_HOVER_OPACITY` | f32 | 0.9 | accent hover 档：官方 AccentFillColorSecondary 画刷 Opacity 0.9 直译——`mix_colors(panel_bg, accent, 0.9)`（t 是 accent 权重），收敛 dark `#026FC2` / light `#196FBF` |
| `ACCENT_PRESSED_OPACITY` | f32 | 0.8 | accent pressed 档：官方 AccentFillColorTertiary 画刷 Opacity 0.8 直译——`mix_colors(panel_bg, accent, 0.8)`，收敛 dark `#0566B0` / light `#337FC6` |
| `accent_disabled_bg` | Color32 | 见上表 | accent disabled 档：官方静态灰收敛实色直填（palette 字段，值见颜色表行） |

两 opacity 被全 accent 交互面消费（check_box / radio / toggle / slider /
filled_button / content_dialog 五家同式 `mix_colors(panel_bg, accent|fill,
t)`）——opacity 单源；收敛值按本库 `mix_colors` `f32 as u8` **截断**口径
实算（断言与文档一律随截断值，官方 round 参考值不入表）。
`INDICATOR_BORDER_WIDTH` 亦被 slider 消费（thumb 外圈描边）。caption
pressed 的 0.12 压暗因子是控件专有规格（button.rs `CAPTION_PRESSED_MIX`，
OS 域无官方变体锚）——数值住 button.md，不进本文件。
