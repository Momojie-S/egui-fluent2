# token 表（深 / 浅）

本文件是全库颜色 token 的唯一数值源；代码住 `palette.rs` 的 `Palette`
（深浅各一份），其余文档与测试只引用名字或从这里逐字复制。

| 字段 | 深色 | 浅色 | 语义 |
|---|---|---|---|
| `window_bg` | `#17181A` | `#F6F7F8` | 窗口底（哑光） |
| `panel_bg` | `#1D1F22` | `#FFFFFF` | 面板/卡片底 |
| `input_bg` | `#131416` | `#FFFFFF` | 下沉层（输入框/滚动条） |
| `layer_bg` | `#212223` | `#FAFBFC` | 弹层/层提升底（官方 LayerFillColorDefault 半透明值叠窗底线性实算·舍入口径，见 popup.md 坑注） |
| `hover_bg` | `#26282C` | `#ECEEF0` | 悬停档 |
| `pressed_bg` | `#2C2F33` | `#E2E4E8` | 按下档（hover 深一档） |
| `selected_bg` | `#1B3345` | `#DDEBF8` | 选中淡底（accent 叠 panel 的定值） |
| `border_default` | `#2C2F33` | `#E1E3E6` | 常规描边 |
| `border_focus` | `#3A3D42` | `#C9CDD3` | 按下态描边 |
| `border_strong` | `#3A3D42` | `#D0D3D8` | 分隔线/缩进线 |
| `text_primary` | `#E8EAED` | `#24292F` | 正文 |
| `text_secondary` | `#9AA0A6` | `#57606A` | 次要文字 |
| `text_muted` | `#5F6368` | `#6E7781` | 占位/空态弱化文字 |
| `text_inverse` | `#000000` | `#FFFFFF` | 彩色盘上反色字形（官方 TextFillColorInverse dark 89% 黑半透明系盘上低感知收敛纯黑） |
| `on_accent_fg` | `#000000` | `#FFFFFF` | accent 底上 knob 前景（官方 TextOnAccentFillColorPrimary 直译——深浅反向：dark 黑/light 白，与 accent_fg 恒白不同源） |
| `accent` | `#0078D4` | `#005FB8` | Win11 系统强调蓝 |
| `accent_fg` | `#FFFFFF` | `#FFFFFF` | accent 底反白文字 |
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
| `expander_content_bg` | `#242629` | `#FAFAFA` | 设置卡展开器展开区底（官方 ExpanderContentBackground=CardBackgroundFillColorSecondary `#08FFFFFF`/`#80F6F6F6` 半透明叠加系 over panel_bg 线性实算收敛实色——与 info_bg 同值恰合，官方同源值不同资源，语义位独立保留） |
| `tab_selected_bg` | `#282828` | `#F9F9F9` | 标签视图选中项底（官方 SolidBackgroundFillColorTertiary 实色直译——与现役 selected_bg（ListView accent 系淡底 #1B3345/#DDEBF8）不同源不同值，语义位独立保留） |
| `dialog_bg` | `#202020` | `#F3F3F3` | 内容对话框底（官方 SolidBackgroundFillColorBase 实色直译，v2 正源 ContentDialogBackground——与 layer_bg 不同源不同值，语义位独立保留） |
| `dialog_content_bg` | `#2B2B2B` | `#FFFFFF` | 内容对话框内容区提亮底（官方 ContentDialogTopOverlay=LayerFillColorAlt `#0DFFFFFF` over dialog_bg 线性实算收敛实色；light 档官方纯白不透明直填——Win11 对话框「上白下灰」辨识特征） |
| `dialog_border` | `#424242` | `#C1C1C1` | 内容对话框边框（官方 SurfaceStrokeColorDefault `#66757575` 0.4α 线性叠算收敛实色） |
| `faint_bg` | `#1A1C1F` | `#F0F1F3` | 徽章/斑马纹 faint 底 |
| `code_bg` | `#1A1C1F` | `#F0F1F3` | 代码底 |

## 共享几何 / 动效常量

非颜色规格值的唯一真源，代码住 `src/spec.rs`（`pub(crate)`），单测逐值钉定
（AGENTS.md §5.2 第二层）：

| 常量 | 类型 | 值 | 语义 |
|---|---|---|---|
| `CORNER_CONTROL` | u8 | 4 | 控件圆角（逻辑像素） |
| `CORNER_WINDOW` | u8 | 8 | 窗口/菜单圆角（逻辑像素） |
| `BUTTON_PADDING` | Vec2 | (11.0, 5.0) | 官方 ButtonPadding 11,5,11,6 的 Vec2 收敛（上下差取 5） |
| `ITEM_SPACING_X` / `ITEM_SPACING_Y` | f32 | 8.0 / 8.0 | 条目间距（逻辑像素） |
| `INTERACT_HEIGHT` | f32 | 28.0 | 交互件标准高（逻辑像素） |
| `FONT_SIZE_HEADING` / `FONT_SIZE_TITLE` / `FONT_SIZE_BODY` / `FONT_SIZE_SMALL` / `FONT_SIZE_MONO` | f32 | 16 / 20 / 14 / 12 / 13 | 字阶（逻辑像素；Title = 内容对话框标题档，官方 20 SemiBold 直译） |
| `FOCUS_RING_WIDTH` | f32 | 1.5 | 键盘焦点环宽（逻辑像素） |
| `ANIM_FADE_SECS` | f32 | 0.083 | hover 淡入时长（秒；官方 Bare-Minimum Fade 83ms 直译） |
| `PRESS_OFFSET_Y` | f32 | 1.0 | 按下位移（逻辑像素） |

## 指示器共享层常量

选择类控件（check_box / radio_button）状态档共享层的常量，代码住
`src/widgets/indicator.rs`（`pub(crate)`）——判定顺序与配色推导的单源；
mix 推导与 WinUI 官方变体画刷系同效不同源（见组件页坑注）：

| 常量 | 类型 | 值 | 语义 |
|---|---|---|---|
| `INDICATOR_BORDER_WIDTH` | f32 | 1.0 | 指示器边框宽（逻辑像素；官方 stroke 1px 口径，方圆同参） |
| `DISABLED_ALPHA` | f32 | 0.5 | disabled 弱化 alpha（叠加 egui 框架层后有效 ≈25%，见组件页坑注） |
| `SELECTED_HOVER_MIX` | f32 | 0.10 | 选中 hover：`mix(accent, accent_fg, 0.10)` |
| `SELECTED_PRESSED_MIX` | f32 | 0.12 | 选中 pressed：`mix(accent, BLACK, 0.12)` |
| `DISABLED_SELECTED_MIX` | f32 | 0.45 | disabled 选中底：`mix(accent, window_bg, 0.45)` |

mix 比率与 `INDICATOR_BORDER_WIDTH` 亦被 slider 消费（活动轨/内点三档色、
thumb 外圈描边）——同 WinUI Secondary/Tertiary 派生，ratio 单源。
