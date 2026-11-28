//! 设计 token 与手绘位取色（docs/dev/foundations/tokens.md）。
//!
//! 手绘位取色唯一入口 [`palette()`]：每帧传 `ctx.theme()`（crate 级铁律 1）。

use egui::{Color32, Theme};

/// Win11 Fluent 色板：字段即实现验收标准（docs/dev/foundations/tokens.md）。
///
/// - `pressed_bg` = hover 再进一档（Fluent Subtle Tertiary 档——Subtle 递进型：
///   dark 下更亮 / light 下字面更深；总则两型声明见 style.md）
/// - `selected_bg` = Win11 ListView 选中淡底（accent 叠 panel_bg 的定值，非运行时派生）
/// - `danger_press` = 标题栏 ✕ hover 红（Win11 close，深浅同值）
pub struct Palette {
    pub window_bg: Color32,
    pub panel_bg: Color32,
    /// 下沉层（TextEdit/滚动条）
    pub input_bg: Color32,
    /// 弹层/层提升底（flyout/menu_flyout；官方 LayerFillColorDefault 半透明值
    /// 叠窗底的线性实算，见 popup.md 坑注）
    pub layer_bg: Color32,
    pub hover_bg: Color32,
    pub pressed_bg: Color32,
    pub selected_bg: Color32,
    pub border_default: Color32,
    pub border_focus: Color32,
    /// 分隔线/缩进线
    pub border_strong: Color32,
    /// 分隔线专槽（官方 DividerStrokeColorDefault `#15FFFFFF`/`#0F000000`
    /// 收敛——menu_separator 已换轨本槽；与 border_strong 不同源不同值）
    pub divider: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    /// 占位/空态等弱化手绘文字（egui 禁用态走 disabled_alpha，无独立槽位）
    pub text_muted: Color32,
    /// Win11 系统强调蓝（深色 #0078D4 / 浅色 #005FB8）
    pub accent: Color32,
    /// accent 底上的反白文字（filled_button / 选中态文字）
    pub accent_fg: Color32,
    /// accent 底上正文前景（官方 TextOnAccentFillColorPrimary 直译——深色
    /// 主题是黑：官方深色 knob On 为黑，accent_fg 恒白不可复用）
    pub on_accent_fg: Color32,
    /// accent disabled 档（官方 AccentFillColorDisabledBrush 静态灰
    /// `#28FFFFFF`/`#37000000` over panel_bg 按 mix_colors 截断语义收敛
    /// 实色——换系申报：官方灰无 accent 色相，现役褪色蓝观感身份变化，
    /// 迭代㉑决策 #3）。dark `#404244`（B 通道 68.667 截断 68，round 参考
    /// #404245 不取）/ light `#C8C8C8`（恰 200.0 两口径同值）
    pub accent_disabled_bg: Color32,
    /// 控件 DefaultButtonStyle 档 rest 底（官方 `ControlFillColorDefaultBrush`
    /// 半透明刷 over panel_bg 线性实算收敛实色，两遍验算在案——button 家族
    /// 第四档承载，迭代㉓ DD-1；light rest 官方即纯白 `#FFFFFF`，形态由 1px
    /// 描边承担）
    pub control_fill_default: Color32,
    /// Default 档 hover 底（官方 ControlFillColorSecondaryBrush 同法实算）
    pub control_fill_hover: Color32,
    /// Default 档 pressed 底（官方 ControlFillColorTertiaryBrush 同法实算）
    pub control_fill_pressed: Color32,
    /// Default 档 disabled 底（官方 ControlFillColorDisabledBrush 同法实算）
    pub control_fill_disabled: Color32,
    /// 开关 Off 底（官方 ControlAltFillColorSecondary 半透明值 over panel_bg
    /// 线性实算收敛实色，info_bg 先例同法）
    pub toggle_off_bg: Color32,
    /// 开关 Off hover 底（官方 ControlAltFillColorTertiary 同法实算）
    pub toggle_off_hover_bg: Color32,
    /// 开关 Off pressed 底（官方 ControlAltFillColorQuarternary 同法实算）
    pub toggle_off_pressed_bg: Color32,
    /// 分段容器底（官方 ControlAltFillColorSecondary over panel_bg 线性实算
    /// 收敛实色——基值沿 `toggle_off_bg` 历史 round 口径对齐同源槽
    /// （card_pressed 坑注③先例），与 `toggle_off_bg` 同源同值、语义位
    /// 独立保留互不引用，迭代㉝）
    pub segmented_bg: Color32,
    /// 分段项 hover 底（官方 SubtleFillColorSecondary dark `#0FFFFFFF`/
    /// light `#09000000` over segmented_bg 实算截断——dark 与
    /// `segmented_item_selected_bg` 同值恰合，迭代㉝）
    pub segmented_item_hover_bg: Color32,
    /// 分段项 pressed 底（官方 SubtleFillColorTertiary dark `#0AFFFFFF`/
    /// light `#06000000` 同法实算截断；light 比 hover 浅为官方 α 阶梯
    /// 方向，迭代㉝）
    pub segmented_item_pressed_bg: Color32,
    /// 分段项选中底（官方 ControlFillColorDefault dark `#0FFFFFFF`/
    /// light `#B3FFFFFF` 同法实算截断，迭代㉝）
    pub segmented_item_selected_bg: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    /// 标题栏 ✕ hover 红（Win11 close，深浅同值 #C42B1C）
    pub danger_press: Color32,
    /// InfoBar 信息档底（官方 SystemFillColorAttentionBackground `#08FFFFFF`
    /// over panel_bg `#1D1F22` 线性实算收敛实色）
    pub info_bg: Color32,
    /// InfoBar 成功档底（官方 SystemFillColorSuccessBackground 实色直抄）
    pub success_bg: Color32,
    /// InfoBar 警告档底（官方 SystemFillColorCautionBackground 实色直抄）
    pub warning_bg: Color32,
    /// InfoBar 错误档底（官方 SystemFillColorCriticalBackground 实色直抄）
    pub error_bg: Color32,
    /// 设置卡展开器展开区底（官方 ExpanderContentBackground =
    /// CardBackgroundFillColorSecondary 半透明系 over panel_bg 线性实算
    /// 收敛实色，info_bg 先例同法；与 info_bg 同值恰合——官方同源值不同
    /// 资源，语义位独立保留）
    pub expander_content_bg: Color32,
    /// TabView 选中项底（官方 SolidBackgroundFillColorTertiary 实色直译
    /// ——tab 专属选中视觉锚，与现役 accent 系 `selected_bg` 不同源不同
    /// 值，语义位独立保留——expander_content_bg 先例）
    pub tab_selected_bg: Color32,
    /// TeachingTip 气泡底（官方 SolidBackgroundFillColorTertiary 实色直译
    /// ——与 `tab_selected_bg` 同值异源（同源官方 token），语义位独立保留
    /// 互不引用——expander_content_bg/info_bg 先例，迭代㉜ TT-8）
    pub teaching_tip_bg: Color32,
    /// 彩色盘上反色前景（官方 TextFillColorInverse `#E4000000` 89% 黑半透明
    /// 系——盘上低感知，收敛实色）
    pub text_inverse: Color32,
    /// 内容对话框底（官方 SolidBackgroundFillColorBase 实色直译——v2 正源
    /// ContentDialogBackground；与现役 layer_bg 不同源不同值，语义位独立
    /// 保留先例 tab_selected_bg）
    pub dialog_bg: Color32,
    /// 内容对话框内容区提亮底（官方 ContentDialogTopOverlay = LayerFillColorAlt
    /// `#0DFFFFFF` over dialog_bg 线性实算收敛实色，info_bg 先例同法；light 档
    /// 官方即纯白不透明直填——Win11 对话框「上白下灰」辨识特征）
    pub dialog_content_bg: Color32,
    /// 内容对话框边框（官方 SurfaceStrokeColorDefault `#66757575` 线性叠算
    /// 0.4α 收敛实色——dark 叠 dialog_bg 得 #424242，light 叠 #F3F3F3 得
    /// #C1C1C1；research 勘误 12 同法验算）
    pub dialog_border: Color32,
    /// 卡底（官方 CardBackgroundFillColorDefault `#0DFFFFFF`/`#B3FFFFFF` over
    /// panel_bg 截断收敛——card 地基 rest 档，迭代㉔；light 与 panel_bg 同值
    /// 仍留语义位，形态由描边承担）
    pub card_bg: Color32,
    /// 卡 hover 底（dark：qfw 卡 hover 白 a21 `#15FFFFFF` over panel_bg 截断
    /// 实算——官方无卡状态刷；light：Subtle 收敛档 = hover_bg light 值。与
    /// divider dark 同值异源恰合，语义槽独立保留不得互用——info_bg 先例）
    pub card_hover: Color32,
    /// 卡 pressed 底（dark：qfw 卡 pressed 白 a8 `#08FFFFFF`——严格截断
    /// #242628、取历史口径 #242629 对齐同源槽 info_bg/expander_content_bg
    /// 坑注③；light：Subtle 收敛档 = pressed_bg light 值。卡系按压下沉型，
    /// style.md 总则两型声明）
    pub card_pressed: Color32,
    /// 卡描边（官方 CardStrokeColorDefault `#19000000`/`#0F000000` 收敛——
    /// dark 暗化方向与 border_default（亮化）相反，两槽不可互用）
    pub card_border: Color32,
    /// InfoBadge 信息档底（官方 SystemFillColorSolidNeutral 实色直译——
    /// 中性灰语义位独立，text_muted 不同源不冒用，迭代㉕ IB-3）
    pub informational: Color32,
    /// 超链接钮 hover 前景（官方 SystemControlPageTextBaseMediumBrush
    /// `#99FFFFFF`/`#99000000` over panel_bg 截断收敛实色——官方两级灰化
    /// hover 档，迭代㉕ HL-3）
    pub hyperlink_hover: Color32,
    /// 超链接钮 pressed 前景（官方 SystemControlHighlightBaseMediumLowBrush
    /// `#66FFFFFF`/`#66000000` 同法收敛——第二级灰化，迭代㉕ HL-3）
    pub hyperlink_pressed: Color32,
    /// Pivot 标题项未选中前景（官方 SystemControlForegroundBaseMedium
    /// `#99FFFFFF`/`#99000000`——60% α 阶 over panel_bg 截断收敛实色；
    /// 与 `hyperlink_hover` 同源同值、语义位独立保留互不引用（HL-3 同法
    /// 先例），迭代㉞）
    pub pivot_header_fg: Color32,
    /// Pivot 标题项 hover/pressed 前景（未选中变亮档与选中变暗档同槽
    /// ——官方 SystemControlHighlightAltBaseMediumHigh `#CCFFFFFF`/
    /// `#CC000000`——80% α 阶同法截断；dark round 参考 `#D2D2D3` 不取，
    /// 迭代㉞）
    pub pivot_header_fg_hover: Color32,
    /// 面包屑 inline 项 hover 前景（官方 TextFillColorSecondary dark
    /// `#C5FFFFFF`/light `#9E000000` α 阶 over panel_bg 截断收敛实色
    /// ——官方 α 阶直算第一级，与 `pivot_header_fg_hover` 同法先例，迭代㊱；
    /// mix_colors 截断验算：dark 197+29×(58/255)=203.596→203 /
    /// 197+31×(58/255)=204.051→204 / 197+34×(58/255)=204.733→204 =
    /// #CBCCCC；light 255×(97/255)=97.0→97 = #616161）
    pub breadcrumb_fg_hover: Color32,
    /// 面包屑 inline 项 pressed 前景（官方 TextFillColorTertiary dark
    /// `#87FFFFFF`/light `#72000000` 同法收敛——第二级，迭代㊱；
    /// mix_colors 截断验算：dark 135+29×(120/255)=148.647→148 /
    /// 135+31×(120/255)=149.588→149 / 135+34×(120/255)=151.0→151 =
    /// #949597（B 恰整数）；light 255×(141/255)=141.0→141 = #8D8D8D）
    pub breadcrumb_fg_pressed: Color32,
    /// 可编辑下拉 overlay 带聚焦 pressed 底（官方
    /// ComboBoxFocusedDropDownBackgroundPointerPressed =
    /// ControlAltFillColorQuarternary 同法实算——与 `toggle_off_pressed_bg`
    /// 同源同值、语义位独立保留互不引用，TT-8 口径，迭代㊳）
    pub combo_overlay_focused_pressed_bg: Color32,
    /// PipsPager 圆点与导航钮 rest·选中前景（官方
    /// ControlStrongFillColorDefault `#8BFFFFFF`/`#72000000` α 阶 over
    /// panel_bg 截断收敛实色——官方同 token 双消费（pip/导航钮）单槽族，
    /// 迭代㊴；mix_colors 截断验算：dark 29+226×(139/255)=152.19→152 /
    /// 31+224×(139/255)=153.10→153 / 34+221×(139/255)=154.47→154 =
    /// #98999A；light 255×(141/255)=141.0→141 = #8D8D8D）
    pub pips_pager_fg: Color32,
    /// PipsPager 圆点与导航钮 hover·pressed 前景（官方
    /// TextFillColorSecondary `#C5FFFFFF`/`#9E000000` 同法截断——与
    /// `breadcrumb_fg_hover` 同源同值、语义位独立保留互不引用，TT-8
    /// 口径，迭代㊴；dark #CBCCCC / light #616161 验算同 breadcrumb 行）
    pub pips_pager_fg_active: Color32,
    /// PipsPager 圆点与导航钮 disabled 前景（官方
    /// ControlStrongFillColorDisabled `#3FFFFFFF`/`#51000000` 同法截断
    /// ——框架 disabled_alpha 单重承载不另乘，segmented 坑注口径，迭代㊴；
    /// mix_colors 截断验算：dark 29+226×(63/255)=84.83→84 / 31+224×(63/255)
    /// =86.34→86 / 34+221×(63/255)=88.60→88 = #545658；light
    /// 255×(174/255)=174.0→174 = #AEAEAE）
    pub pips_pager_fg_disabled: Color32,
    /// 滚动条 thumb 全态 + 箭头 rest 前景 + 箭头 pressed 底（官方
    /// ControlStrongFillColorDefault `#8BFFFFFF`/`#72000000` α 阶 over
    /// panel_bg 截断收敛实色——thumb 三态同色（rest/PointerOver/Pressed
    /// 三键同指 ControlStrong）单槽族，迭代㊵；与 `pips_pager_fg` 同 token
    /// 同值、语义位独立）
    pub scrollbar_fg: Color32,
    /// 滚动条箭头 hover·pressed 前景（官方
    /// ScrollBarButtonArrowForegroundPointerOver/Pressed = TextFillColorSecondary
    /// `#C5FFFFFF`/`#9E000000` 同法截断——与 `pips_pager_fg_active` /
    /// `breadcrumb_fg_hover` 同源同值、语义位独立保留互不引用，迭代㊵）
    pub scrollbar_fg_active: Color32,
    /// 滚动条箭头 disabled 前景（官方 ScrollBarButtonArrowForegroundDisabled
    /// = ControlStrongFillColorDisabled `#3FFFFFFF`/`#51000000` 同法截断
    /// ——只在禁用后的 0.5s 收回过渡期内可见（禁用的条随后全隐；过渡期内
    /// 轨道与箭头由框架 disabled_alpha 单重承载），迭代㊵）
    pub scrollbar_fg_disabled: Color32,
    /// 滚动条轨道底（官方 AcrylicInAppFillColorDefault 的 FallbackColor
    /// 逐字直译——[AC] L44 dark `#2C2C2C` / L96 light `#F9F9F9`：官方
    /// 「无实时模糊环境」退化值即本库渲染条件，零换系申报，迭代㊵）
    pub scrollbar_track_bg: Color32,
    /// 滚动条箭头 hover 底（官方 ScrollBarButtonBackgroundPointerOver =
    /// SubtleFillColorSecondary `#0FFFFFFF`/`#09000000` over track fallback
    /// 截断收敛实色——基底 = `scrollbar_track_bg`（expanded 态已知底），
    /// dark 44+211×(15/255)=56.41→56 = `#383838` / light 249×(246/255)
    /// =240.21→240 = `#F0F0F0`，迭代㊵）
    pub scrollbar_button_hover_bg: Color32,
    pub faint_bg: Color32,
    pub code_bg: Color32,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// 深色主题（默认）：Win11 深色分层 + 系统强调蓝
pub const DARK: Palette = Palette {
    window_bg: rgb(0x17, 0x18, 0x1A),
    panel_bg: rgb(0x1D, 0x1F, 0x22),
    input_bg: rgb(0x13, 0x14, 0x16),
    layer_bg: rgb(0x21, 0x22, 0x23),
    hover_bg: rgb(0x26, 0x28, 0x2C),
    pressed_bg: rgb(0x2C, 0x2F, 0x33),
    // accent #0078D4 以 ~30% 叠加在 panel_bg 上的近似值（Win11 ListView 淡底）
    selected_bg: rgb(0x1B, 0x33, 0x45),
    border_default: rgb(0x2C, 0x2F, 0x33),
    border_focus: rgb(0x3A, 0x3D, 0x42),
    border_strong: rgb(0x3A, 0x3D, 0x42),
    divider: rgb(0x2F, 0x31, 0x34),
    text_primary: rgb(0xE8, 0xEA, 0xED),
    text_secondary: rgb(0x9A, 0xA0, 0xA6),
    text_muted: rgb(0x5F, 0x63, 0x68),
    accent: rgb(0x00, 0x78, 0xD4),
    accent_fg: rgb(0xFF, 0xFF, 0xFF),
    on_accent_fg: rgb(0x00, 0x00, 0x00),
    accent_disabled_bg: rgb(0x40, 0x42, 0x44),
    // DropDownButton DefaultButtonStyle 档四态（ControlFill 系半透明刷 over
    // panel_bg 线性实算收敛实色——迭代㉓ DD-1；官方资源映射 ControlFillColor
    // Default/Secondary/Tertiary/Disabled 直译）
    control_fill_default: rgb(0x2A, 0x2C, 0x2F),
    control_fill_hover: rgb(0x30, 0x31, 0x34),
    control_fill_pressed: rgb(0x24, 0x26, 0x29),
    control_fill_disabled: rgb(0x27, 0x29, 0x2C),
    toggle_off_bg: rgb(0x1A, 0x1C, 0x1F),
    toggle_off_hover_bg: rgb(0x27, 0x29, 0x2C),
    toggle_off_pressed_bg: rgb(0x2D, 0x2F, 0x32),
    // 分段四槽（迭代㉝——ControlAlt/Subtle/ControlFill 系半透明刷 over
    // 对应底实算截断收敛实色；segmented_bg 与 toggle_off_bg 同源同值、
    // 语义位独立保留互不引用——SG-5）
    segmented_bg: rgb(0x1A, 0x1C, 0x1F),
    segmented_item_hover_bg: rgb(0x27, 0x29, 0x2C),
    segmented_item_pressed_bg: rgb(0x22, 0x24, 0x27),
    segmented_item_selected_bg: rgb(0x27, 0x29, 0x2C),
    // 语义色 = 官方盘色（SystemFillColorSuccess/Caution/Critical；原 GitHub
    // 系值随 InfoBar 迭代升级，消费面 = style.rs warn/error 预览槽 + InfoBar 盘）
    success: rgb(0x6C, 0xCB, 0x5F),
    warning: rgb(0xFC, 0xE1, 0x00),
    danger: rgb(0xFF, 0x99, 0xA4),
    danger_press: rgb(0xC4, 0x2B, 0x1C),
    info_bg: rgb(0x24, 0x26, 0x29),
    success_bg: rgb(0x39, 0x3D, 0x1B),
    warning_bg: rgb(0x43, 0x35, 0x19),
    error_bg: rgb(0x44, 0x27, 0x26),
    expander_content_bg: rgb(0x24, 0x26, 0x29),
    tab_selected_bg: rgb(0x28, 0x28, 0x28),
    teaching_tip_bg: rgb(0x28, 0x28, 0x28),
    text_inverse: rgb(0x00, 0x00, 0x00),
    // ContentDialog 三槽（v2 正源——迭代⑯；TopOverlay/SurfaceStroke 半透明
    // 系 over dialog_bg 线性实算收敛实色，info_bg 先例同法）
    dialog_bg: rgb(0x20, 0x20, 0x20),
    dialog_content_bg: rgb(0x2B, 0x2B, 0x2B),
    dialog_border: rgb(0x42, 0x42, 0x42),
    // 卡片地基四槽（迭代㉔ CS-1/CS-5——CardBackground/CardStroke 系半透明刷
    // over panel_bg 线性实算收敛实色，info_bg 先例同法；卡系按压下沉型链
    // rest→hover 提亮→pressed 下沉，style.md 总则两型声明）
    card_bg: rgb(0x28, 0x2A, 0x2D),
    card_hover: rgb(0x2F, 0x31, 0x34),
    card_pressed: rgb(0x24, 0x26, 0x29),
    card_border: rgb(0x1A, 0x1B, 0x1E),
    // 反馈与输入补形态三槽（迭代㉕：InfoBadge informational 档 / HyperlinkButton
    // 两级灰化 hover·pressed——SystemFillColorSolidNeutral 与 BaseMedium(Low)
    // 半透明系 over panel_bg 截断收敛实色）
    informational: rgb(0x9D, 0x9D, 0x9D),
    hyperlink_hover: rgb(0xA4, 0xA5, 0xA6),
    hyperlink_pressed: rgb(0x77, 0x78, 0x7A),
    // Pivot 标题前景两槽（迭代㉞——BaseMedium/AltBaseMediumHigh 60%/80% α
    // 阶 over panel_bg 截断收敛实色；pivot_header_fg 与 hyperlink_hover
    // 同源同值、语义位独立保留互不引用——PV-7）
    pivot_header_fg: rgb(0xA4, 0xA5, 0xA6),
    pivot_header_fg_hover: rgb(0xD1, 0xD2, 0xD2),
    // 面包屑 inline 前景两槽（迭代㊱——TextFillColorSecondary/Tertiary α 阶
    // over panel_bg 截断收敛实色，hyperlink/pivot 先例同法；实算验算随
    // 字段 doc）
    breadcrumb_fg_hover: rgb(0xCB, 0xCC, 0xCC),
    breadcrumb_fg_pressed: rgb(0x94, 0x95, 0x97),
    // 可编辑下拉 overlay 带聚焦 pressed 槽（迭代㊳——ControlAltFillColorQuarternary
    // 同法实算；与 toggle_off_pressed_bg 同源同值、语义位独立保留互不引用）
    combo_overlay_focused_pressed_bg: rgb(0x2D, 0x2F, 0x32),
    // PipsPager 前景三槽（迭代㊴——ControlStrong 前景系 α 阶 over panel_bg
    // 截断收敛实色；官方同 token 双消费（pip/导航钮）单槽族，实算验算随
    // 字段 doc）
    pips_pager_fg: rgb(0x98, 0x99, 0x9A),
    pips_pager_fg_active: rgb(0xCB, 0xCC, 0xCC),
    pips_pager_fg_disabled: rgb(0x54, 0x56, 0x58),
    // 滚动条五槽（迭代㊵——ControlStrong/TextSecondary/ControlStrongDisabled
    // 前景族 + Acrylic Fallback 轨道底 + Subtle over track 收敛 hover 底，
    // 实算验算随字段 doc）
    scrollbar_fg: rgb(0x98, 0x99, 0x9A),
    scrollbar_fg_active: rgb(0xCB, 0xCC, 0xCC),
    scrollbar_fg_disabled: rgb(0x54, 0x56, 0x58),
    scrollbar_track_bg: rgb(0x2C, 0x2C, 0x2C),
    scrollbar_button_hover_bg: rgb(0x38, 0x38, 0x38),
    faint_bg: rgb(0x1A, 0x1C, 0x1F),
    code_bg: rgb(0x1A, 0x1C, 0x1F),
};

/// 浅色主题：Win11 浅色分层 + 浅色强调蓝 #005FB8
pub const LIGHT: Palette = Palette {
    window_bg: rgb(0xF6, 0xF7, 0xF8),
    panel_bg: rgb(0xFF, 0xFF, 0xFF),
    input_bg: rgb(0xFF, 0xFF, 0xFF),
    layer_bg: rgb(0xFA, 0xFB, 0xFC),
    hover_bg: rgb(0xEC, 0xEE, 0xF0),
    pressed_bg: rgb(0xE2, 0xE4, 0xE8),
    // accent #005FB8 以 ~14% 叠加在白面板上的近似值
    selected_bg: rgb(0xDD, 0xEB, 0xF8),
    border_default: rgb(0xE1, 0xE3, 0xE6),
    border_focus: rgb(0xC9, 0xCD, 0xD3),
    border_strong: rgb(0xD0, 0xD3, 0xD8),
    divider: rgb(0xF0, 0xF0, 0xF0),
    text_primary: rgb(0x24, 0x29, 0x2F),
    text_secondary: rgb(0x57, 0x60, 0x6A),
    text_muted: rgb(0x6E, 0x77, 0x81),
    accent: rgb(0x00, 0x5F, 0xB8),
    accent_fg: rgb(0xFF, 0xFF, 0xFF),
    on_accent_fg: rgb(0xFF, 0xFF, 0xFF),
    accent_disabled_bg: rgb(0xC8, 0xC8, 0xC8),
    // Default 档四态（同 DARK 注；light 半透明刷在白底上收敛——hover/pressed/
    // disabled 三态差异 ≤2 阶，固有限度坑注随组件页）
    control_fill_default: rgb(0xFF, 0xFF, 0xFF),
    control_fill_hover: rgb(0xFC, 0xFC, 0xFC),
    control_fill_pressed: rgb(0xFD, 0xFD, 0xFD),
    control_fill_disabled: rgb(0xFD, 0xFD, 0xFD),
    toggle_off_bg: rgb(0xF9, 0xF9, 0xF9),
    toggle_off_hover_bg: rgb(0xF0, 0xF0, 0xF0),
    toggle_off_pressed_bg: rgb(0xE7, 0xE7, 0xE7),
    // 分段四槽（同 DARK 注）
    segmented_bg: rgb(0xF9, 0xF9, 0xF9),
    segmented_item_hover_bg: rgb(0xF0, 0xF0, 0xF0),
    segmented_item_pressed_bg: rgb(0xF3, 0xF3, 0xF3),
    segmented_item_selected_bg: rgb(0xFD, 0xFD, 0xFD),
    // 语义色 = 官方盘色（light danger 与 danger_press 同值恰合——标题栏 ✕ 与
    // Error 盘官方同源，各自独立 token 保留）
    success: rgb(0x0F, 0x7B, 0x0F),
    warning: rgb(0x9D, 0x5D, 0x00),
    danger: rgb(0xC4, 0x2B, 0x1C),
    danger_press: rgb(0xC4, 0x2B, 0x1C),
    info_bg: rgb(0xFA, 0xFA, 0xFA),
    success_bg: rgb(0xDF, 0xF6, 0xDD),
    warning_bg: rgb(0xFF, 0xF4, 0xCE),
    error_bg: rgb(0xFD, 0xE7, 0xE9),
    expander_content_bg: rgb(0xFA, 0xFA, 0xFA),
    tab_selected_bg: rgb(0xF9, 0xF9, 0xF9),
    teaching_tip_bg: rgb(0xF9, 0xF9, 0xF9),
    text_inverse: rgb(0xFF, 0xFF, 0xFF),
    // ContentDialog 三槽（同 DARK 注；light TopOverlay 官方即纯白不透明直填）
    dialog_bg: rgb(0xF3, 0xF3, 0xF3),
    dialog_content_bg: rgb(0xFF, 0xFF, 0xFF),
    dialog_border: rgb(0xC1, 0xC1, 0xC1),
    // 卡片地基四槽（同 DARK 注；light 卡 hover/pressed 取库内 Subtle 收敛档
    // ——qfw 白 a64 over 白 panel 恒白不可直译、官方无卡状态刷）
    card_bg: rgb(0xFF, 0xFF, 0xFF),
    card_hover: rgb(0xEC, 0xEE, 0xF0),
    card_pressed: rgb(0xE2, 0xE4, 0xE8),
    card_border: rgb(0xF0, 0xF0, 0xF0),
    // 反馈与输入补形态三槽（同 DARK 注；light 三值均官方盘色/截断收敛直译）
    informational: rgb(0x8A, 0x8A, 0x8A),
    hyperlink_hover: rgb(0x66, 0x66, 0x66),
    hyperlink_pressed: rgb(0x99, 0x99, 0x99),
    // Pivot 标题前景两槽（同 DARK 注）
    pivot_header_fg: rgb(0x66, 0x66, 0x66),
    pivot_header_fg_hover: rgb(0x33, 0x33, 0x33),
    // 面包屑 inline 前景两槽（同 DARK 注）
    breadcrumb_fg_hover: rgb(0x61, 0x61, 0x61),
    breadcrumb_fg_pressed: rgb(0x8D, 0x8D, 0x8D),
    // 可编辑下拉 overlay 带聚焦 pressed 槽（同 DARK 注；light
    // ControlAltFillColorQuarternary 截断同法）
    combo_overlay_focused_pressed_bg: rgb(0xE7, 0xE7, 0xE7),
    // PipsPager 前景三槽（同 DARK 注）
    pips_pager_fg: rgb(0x8D, 0x8D, 0x8D),
    pips_pager_fg_active: rgb(0x61, 0x61, 0x61),
    pips_pager_fg_disabled: rgb(0xAE, 0xAE, 0xAE),
    // 滚动条五槽（同 DARK 注；light 三值均官方盘色截断收敛/退化值直译）
    scrollbar_fg: rgb(0x8D, 0x8D, 0x8D),
    scrollbar_fg_active: rgb(0x61, 0x61, 0x61),
    scrollbar_fg_disabled: rgb(0xAE, 0xAE, 0xAE),
    scrollbar_track_bg: rgb(0xF9, 0xF9, 0xF9),
    scrollbar_button_hover_bg: rgb(0xF0, 0xF0, 0xF0),
    faint_bg: rgb(0xF0, 0xF1, 0xF3),
    code_bg: rgb(0xF0, 0xF1, 0xF3),
};

/// 手绘位取色唯一入口：**每帧传 `ctx.theme()`**（system 偏好下 OS 深浅切换时
/// 手绘位跟随），禁止启动时缓存 Theme
pub fn palette(theme: Theme) -> &'static Palette {
    match theme {
        Theme::Dark => &DARK,
        Theme::Light => &LIGHT,
    }
}

/// 两色线性插值（a 向 b 走 t∈\[0,1\]）；Color32 无内建 mix，手写 u8 插值；
/// 只支持不透明色——调用处 fill 均为实底
pub fn mix_colors(a: Color32, b: Color32, t: f32) -> Color32 {
    let lr = a.r() as f32 + (b.r() as f32 - a.r() as f32) * t;
    let lg = a.g() as f32 + (b.g() as f32 - a.g() as f32) * t;
    let lb = a.b() as f32 + (b.b() as f32 - a.b() as f32) * t;
    Color32::from_rgb(lr as u8, lg as u8, lb as u8)
}
