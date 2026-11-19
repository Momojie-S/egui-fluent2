//! Fluent 按钮家族五钮：[`filled_button`]（实底主操作）/[`standard_button`]
//! （标准钮——官方 DefaultButtonStyle 档，迭代㉖补齐）/[`icon_button`]
//! （行内图标操作）/[`flat_text_button`](扁平次级操作)/[`caption_button_at`]
//! （标题栏钮）（规格真源：button-family change 10-ui.md + 预装档迭代
//! 10-preset-cards.md standard_button 节，正典回写归
//! docs/dev/components/button.md）。
//!
//! 官方对应面：filled = AccentButtonStyle；**standard = DefaultButtonStyle**
//! （半透明 control_fill 底 + 1px 描边——官方标准钮即非 AccentButton 的
//! 默认钮；drop_down_button 是同档加 flyout 变体，规格独立成页）；
//! flat / icon = SubtleButtonStyle（官方无 IconButton 专属件——icon 是
//! Subtle + 图标内容的组合用法）；caption = WindowCaptionButton。
//!
//! 载体（迭代⑯手法）：`egui::Button` + **fill 每帧按状态算好再传**——绕开
//! egui Button 显式 `.fill()` 覆盖全局状态档坑（hover/pressed 无反馈）的
//! 消解式；hover 淡入 `animate_value_with_time` 0.083s（与 toggle 精确值
//! 对齐）。焦点环 Outside（家族口径）；判定顺序 disabled → pressed →
//! hover → rest（家族总则）；无 pressed 位移（Fluent 2 官方 Button 无按
//! 下位移）。键盘 Tab / Space / Enter 激活与 a11y label（文本钮）由
//! egui::Button 白得。
//!
//! 坑注（与组件页同源）：
//!
//! - **官方偏离：accent 钮文字槽**——官方 accent 底取
//!   SystemAccentColorLight2（更浅）故文字用黑（on_accent_fg）；本库
//!   accent 钉 #0078D4 较深、白字（accent_fg）对比度优。家族分裂现状
//!   留档：toggle knob 用 on_accent_fg，按钮文字用 accent_fg
//! - **accent 色档已对齐官方 opacity 阶梯**（迭代㉑换轨，原「dark 方向
//!   偏离」坑注收口为对齐记录）：hover/pressed = panel_bg 向 fill 插值
//!   0.9/0.8（官方 AccentFillColor Secondary/Tertiary 画刷 Opacity 直译，
//!   ACCENT_HOVER/ACCENT_PRESSED_OPACITY 单源）、disabled 直填官方灰
//!   `accent_disabled_bg`（danger/自定义 fill 同享）——dark hover #026FC2
//!   比 rest 深（方向随官方）、light hover #196FBF 与旧式
//!   mix(accent, WHITE, 0.10) 逐值相同（零漂）；caption pressed 保 mix
//!   （OS 域无官方锚——见 `CAPTION_PRESSED_MIX`）
//! - **BUTTON_PADDING 非对称收敛**：官方 ButtonPadding 11,5,11,6，egui
//!   `Vec2` 对称通道容不下 5/6 上下差，收敛 (11,5) 下差取 5；egui
//!   Button 无 padding API——内距真源是主题 `spacing.button_padding`，
//!   per-widget 内距经子 Ui 作用域覆盖（全局 Style 槽位 (12,6) 不动——
//!   content_dialog 的 egui::Button 仍吃全局值）
//! - **Button 主题下限顶破自定义尺寸**：egui Button 的 atom 布局下限 =
//!   主题 `interact_size.y`（本库 28——style.rs:81），builder min_size
//!   与之逐向取大（`Vec2::at_least` = 逐向 max）——icon 26×26 须经子
//!   Ui scope 覆盖 `interact_size.y = 26` 压过（否则命中区 26×28，尺寸
//!   断言假红）；flat 接受该下限（常态 28 高 = 家族交互件标准高
//!   INTERACT_HEIGHT，轻量档差 < 32 仍成立）；filled 高 32 > 28 天然
//!   不受此限
//! - **载体描边压制**：egui Button 主题 frame 自带 `widgets.*.bg_stroke`
//!   （border_default 1px 状态描边——实测 rest/disabled 浮一圈未申报的
//!   残条）；家族状态档总表只有 fill 档无描边档（官方 Subtle rest 是含
//!   描边在内的全透明、**hover 现描边**——本库按状态档总表 fill-only
//!   实现，suppress 连 hover 态描边一并归零，官方偏离随条留档防未来
//!   「对齐官方」时误当回归；Accent elevation 描边是 egui 单色 stroke
//!   无法表达的纵向渐变——toggle knob On 描边「省略」先例同款），三钮
//!   在子 Ui scope 内把 inactive/hovered/active 三态 bg_stroke 归零
//!   压制（info_bar 压 bg_stroke 先例同向；WidgetState 无 Disabled 档
//!   ——disabled 归 Inactive 态 + painter opacity 弱化，三态归零即
//!   全覆盖）。**勿改用 builder `.stroke(Stroke::NONE)`**：主题 frame
//!   的 `apply_stroke_and_expansion_without_layout_shift` 已按 1px
//!   描边宽预扣内距做布局补偿，builder 后换 0 不退补偿——实测响应
//!   矩形缩 2px（A12 文本+2×11 假红）；scope 层归零让补偿式读到 0，
//!   几何不受扰
//! - **caption close 的 hover_fill 被顶替**：is_close=true 时 hover 库定
//!   `danger_press`，传入 `hover_fill` 不生效——v0.1.0 语义是 close 吃
//!   传入值（demo 恰传 danger_press 属视觉巧合）；行为变化已申报
//!   40-acceptance §五 #8
//! - **caption hover_fill 示例值自定**：min/max 示例 #E9E9E9/#2F2F2F
//!   系是本库示例无官方正源；官方语义锚 =
//!   WindowCaptionButtonBackgroundPointerOver（资源链归
//!   SystemControlBackgroundBaseLow，色值在 OS 域未进 xaml 仓）
//! - **caption 三值并存**：40×28 = dxaml WindowCaptionButton 官方正源
//!   （demo 收敛此值，g.xaml §15702-15703）；46×36 = v0.1.0 自定无锚
//!   废弃；36×22 = OS 实测注册表可自定义非稳定规范值。caption 尺寸由
//!   调用方 rect 决定，库不定死
//! - **caption 不进键盘链**：手绘 `allocate_rect(rect, Sense::CLICK)`
//!   ——常量 `Sense::CLICK` 纯 click 非 focusable（`Sense::click()`
//!   方法自带 FOCUSABLE 会进 Tab 链）；官方 caption 同为鼠标操作面
//!   （IsTabStop False）；nav 汉堡钮/chevron 口径同源

use egui::{
    Color32, Context, Id, Rect, Response, Role, Sense, Stroke, TextStyle, TextWrapMode, Ui, Vec2,
    WidgetInfo, WidgetText,
};

use super::indicator::{ACCENT_HOVER_OPACITY, ACCENT_PRESSED_OPACITY, with_alpha};
use super::paint_focus_ring;
use crate::icons::icon_text;
use crate::palette::{mix_colors, palette};
use crate::spec::{BUTTON_PADDING, CORNER_CONTROL};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 实底钮高 32（本库钉值——官方无钉高：ButtonPadding 11,5,11,6 + 14px 字阶
/// 自然高恰在 32 附近，官方正源无 MinHeight setter）
pub const BUTTON_HEIGHT: f32 = 32.0;
/// hover 淡入时长 83ms（官方 BrushTransition 0.083s 直译；与
/// TOGGLE_SWITCH_ANIM_SECS 精确值对齐——与 spec.rs ANIM_FADE_SECS 0.083
/// 归一一致）
pub const BUTTON_HOVER_ANIM_SECS: f32 = 0.083;
/// 图标钮 26×26 边长（v0.1.0 自定值保留——官方无 IconButton 专属几何锚）
pub const ICON_BUTTON_SIZE: f32 = 26.0;
/// 扁平钮内距 (6,4)（v0.1.0 自定值保留——官方 Subtle 档 Padding 同
/// ButtonPadding 11,5,11,6，无对应小钮档）
pub const FLAT_BUTTON_PADDING: Vec2 = Vec2::new(6.0, 4.0);

/// caption pressed 压暗比率 0.12（控件专有规格层——数值住 button.rs /
/// button.md，不进 tokens.md；自 indicator.rs 三常量退役迁址重立真源，
/// 迭代㉑决策 #6）
///
/// 坑注：caption 归 OS 域（WindowCaptionButton）无官方变体画刷锚，
/// hover_base 是调用方装配色/close 红、over 窗面不定底——官方 opacity
/// 阶梯（不定底上不可收敛）不适用；mix(hover_base→BLACK, 0.12) 是自包含
/// 压暗式、不依赖底色，泛化性优于直降
pub const CAPTION_PRESSED_MIX: f32 = 0.12;

/// hover 淡入动画锚 salt（由响应 id 派生，禁全局常量 id——toggle/combo 先例）
const HOVER_ANIM_ID_SALT: &str = "fluent2_button_hover_anim";

/// 实底钮（AccentButtonStyle 直译 + danger 扩展语义）：主操作。
///
/// fill 裸传任意底色（accent / danger 皆可——色档公式吃传入色非硬编码
/// accent），hover/pressed/disabled 走家族色档公式；文字恒反白
/// `accent_fg`（disabled `text_muted`）；enabled 参全库唯一（控件函数
/// 口径——迁库 drop-in 保面，与家族 `add_enabled_ui` 外层口径并存，
/// 新控件勿仿）。
pub fn filled_button(
    ui: &mut Ui,
    text: impl Into<WidgetText>,
    fill: Color32,
    enabled: bool,
) -> Response {
    let mut text = text.into();
    ui.scope(|ui| {
        // 内距 per-widget 生效：子 Ui 作用域覆盖主题 button_padding
        //（egui Button 无 padding API——见模块坑注）
        ui.style_mut().spacing.button_padding = BUTTON_PADDING;
        suppress_carrier_stroke(ui);
        let p = palette(ui.ctx().theme());
        // 文字槽（官方偏离坑注：本库 accent 较深，白字对比度优）
        text = text.color(if enabled { p.accent_fg } else { p.text_muted });
        let frame = egui::Button::new(text)
            .min_size(Vec2::new(0.0, BUTTON_HEIGHT))
            .corner_radius(CORNER_CONTROL);
        let resp = if enabled {
            // 底色每帧按状态算好再传；hover/pressed 取上一帧 response
            //（真实 id 预读——content_dialog 迭代⑯手法）——1 帧延迟由淡入
            // 过渡抹平
            let id = ui.next_auto_id();
            let (hovered, pressed) = prev_pointer_state(ui.ctx(), id);
            // 官方 opacity 阶梯泛化（迭代㉑决策 #5——单轨泛化，fill 吃任意
            // 色、danger/自定义同享官方结构）：底统一传 panel_bg、t 是 fill
            // 权重 0.9/0.8（fill@0.9/0.8 over panel_bg）；pressed → hover → rest
            let target = if pressed {
                mix_colors(p.panel_bg, fill, ACCENT_PRESSED_OPACITY)
            } else if hovered {
                mix_colors(p.panel_bg, fill, ACCENT_HOVER_OPACITY)
            } else {
                fill
            };
            // rest → 目标档淡入插值（disabled 不进插值链——content_dialog 先例）
            let factor = hover_fade_factor(ui.ctx(), id, hovered || pressed);
            ui.add(frame.fill(mix_colors(fill, target, factor)))
        } else {
            // disabled 档直落：底 = 官方静态灰 accent_disabled_bg 直填
            //（迭代㉑换轨——disabled 语义非 accent 专属，danger/自定义 fill
            // 同归灰；fill 原色不再参与）；add_enabled(false) 断交互 + 框架
            // disabled 语义透传（弱化由框架乘 disabled_alpha——单重弱化，
            // 两层口径见 indicator DISABLED_ALPHA 坑注）
            ui.add_enabled(false, frame.fill(p.accent_disabled_bg))
        };
        if resp.has_focus() {
            paint_focus_ring(ui, &resp, resp.rect, CORNER_CONTROL);
        }
        resp
    })
    .inner
}

/// 标准钮（DefaultButtonStyle 直译——官方标准钮 = 非 AccentButton 的默认
/// 钮；迭代㉖ PC-5 补齐，push 卡内件是首个消费方）：半透明 `control_fill`
/// 底 + 1px 描边 + `text_primary` 文字。
///
/// **同档同源先例：drop_down_button（㉓ DD-1）即 DefaultButtonStyle 档
/// 现役全链**——色档/描边/动效逐字对齐该先例（防两处标准档各自演化漂移；
/// 差异仅在内容面：本件纯文本、无 chevron、无 flyout 编排）。四态色档：
/// rest 底 `control_fill_default` + 字 `text_primary`、hover
/// `control_fill_hover` + `text_primary`、pressed `control_fill_pressed` +
/// 字收敛 `text_secondary`（官方 TextFillSecondary——家族文字三态收敛
/// 先例）、disabled 直填 `control_fill_disabled` 不进插值链 + 字
/// `text_muted`（+ 框架 disabled_alpha 弱化，add_enabled(false) 口径）；
/// 描边 `border_default`、disabled 描边走 Inactive 态钉值（egui 无
/// Disabled 档——[`pin_carrier_stroke`] 三态钉值覆盖）。动效 rest →
/// 目标档淡入 0.083s（disabled 不进链）；几何复用 BUTTON_HEIGHT /
/// BUTTON_PADDING / CORNER_CONTROL 现役（零新几何常量）。
///
/// 坑注（与组件页同源）：① 与 filled_button 的分野——filled = accent 底
/// accent_fg 字、hover/pressed 走 accent opacity 阶梯；standard =
/// control_fill 系底、hover/pressed 走 control_fill 专槽——两档不可互替
/// （push 卡主色档归 primary_push = filled，标准档勿传 accent 凑数）；
/// ② light 档三态差异 ≤2 阶是官方半透明刷在白底上的固有限度（hover
/// #FCFCFC / pressed 与 disabled #FDFDFD 同值收敛，light rest #FFFFFF
/// 形态由 1px 描边承担——drop_down_button 同款，勿按 bug 修）；③ 同档
/// 同源先例声明见上。
pub fn standard_button(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    let p = palette(ui.ctx().theme());
    let enabled = ui.is_enabled();
    let text: WidgetText = text.into();
    ui.scope(|ui| {
        // 内距 per-widget 生效：子 Ui 作用域覆盖主题 button_padding（egui
        // Button 无 padding API——家族坑注同法）；描边钉值（Default 档
        // 定义特征——suppress 压制手法在本档不适用）
        ui.style_mut().spacing.button_padding = BUTTON_PADDING;
        pin_carrier_stroke(ui, p);
        let id = ui.next_auto_id();
        let (hovered, pressed) = prev_pointer_state(ui.ctx(), id);
        // 色档四态（PC-5 表——drop_down_button 色档段逐字对齐；判定序
        // pressed → hover → rest）：底 rest/hover/pressed 走 Palette
        // control_fill 系，前景 rest/hover text_primary、pressed 收敛
        // text_secondary（官方 TextFillSecondary）
        let (target_bg, fg_color) = if pressed {
            (p.control_fill_pressed, p.text_secondary)
        } else if hovered {
            (p.control_fill_hover, p.text_primary)
        } else {
            (p.control_fill_default, p.text_primary)
        };
        // rest → 目标档淡入插值 0.083s（disabled 不进插值链）
        let factor = hover_fade_factor(ui.ctx(), id, hovered || pressed);
        let bg = mix_colors(p.control_fill_default, target_bg, factor);
        let text_widget = if enabled {
            text.color(fg_color)
        } else {
            text.color(p.text_muted)
        };
        let frame = egui::Button::new(text_widget)
            .min_size(Vec2::new(0.0, BUTTON_HEIGHT))
            .corner_radius(CORNER_CONTROL);
        let resp = if enabled {
            ui.add(frame.fill(bg))
        } else {
            // disabled 档直落：底 = control_fill_disabled 直填不进插值链
            //（drop_down_button 同款）+ add_enabled(false) 断交互 + 框架
            // disabled_alpha 弱化；描边走 Inactive 态钉值（egui 无
            // Disabled 档——pin_carrier_stroke 三态钉值覆盖）
            ui.add_enabled(false, frame.fill(p.control_fill_disabled))
        };
        if resp.has_focus() {
            paint_focus_ring(ui, &resp, resp.rect, CORNER_CONTROL);
        }
        resp
    })
    .inner
}

/// 图标钮（SubtleButtonStyle + 图标内容组合用法）：行内图标操作
/// （工具条、行尾操作）。
/// 26×26 方形（v0.1.0 自定值——官方无 IconButton 专属几何锚，坑注）；
/// rest 全透明，hover/pressed 走 Subtle 中性淡底档（非 mix 公式）；
/// tooltip 必填（裸图标无文字必须给读法），tip 兼作 a11y label
/// （`WidgetInfo::labeled` 覆盖 egui 默认字形码位串——info_bar 关闭钮
/// 先例同构）。
pub fn icon_button(ui: &mut Ui, glyph: char, size: f32, tip: &str) -> Response {
    let p = palette(ui.ctx().theme());
    let enabled = ui.is_enabled();
    let text: WidgetText = icon_text(glyph, size)
        .color(if enabled {
            p.text_primary
        } else {
            p.text_muted
        })
        .into();
    ui.scope(|ui| {
        // scope 双覆盖（fix-r3 证据链）：button_padding 归零（字形 + 默认
        // 内距会顶破 26×26，min_size 只保下限）；interact_size.y = 26 压过
        // 主题下限 28（不覆盖则命中区 26×28——见模块坑注）
        let s = ui.style_mut();
        s.spacing.button_padding = Vec2::ZERO;
        s.spacing.interact_size.y = ICON_BUTTON_SIZE;
        suppress_carrier_stroke(ui);
        let id = ui.next_auto_id();
        let (hovered, pressed) = prev_pointer_state(ui.ctx(), id);
        // Subtle 淡底档：淡入 = alpha 因子（mix_colors 只吃不透明色，
        // 透明 rest 走 with_alpha 0→1——收敛即 hover_bg/pressed_bg 原色）
        let target_bg = if pressed { p.pressed_bg } else { p.hover_bg };
        let factor = hover_fade_factor(ui.ctx(), id, hovered || pressed);
        let resp = ui.add_enabled(
            enabled,
            egui::Button::new(text)
                .fill(with_alpha(target_bg, factor))
                .min_size(Vec2::splat(ICON_BUTTON_SIZE))
                .corner_radius(CORNER_CONTROL),
        );
        // tip 走 Fluent 弹层档（tooltip()——WinUI ToolTip 档；行为变化申报：
        // 原 on_hover_text 的 egui 内建弹层不再出现；tip 兼 a11y label 链不变）
        crate::tooltip(&resp, tip);
        // tip 即 label：覆盖 egui 默认字形码位串 label（info_bar 关闭钮先例）
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), tip));
        if resp.has_focus() {
            paint_focus_ring(ui, &resp, resp.rect, CORNER_CONTROL);
        }
        resp
    })
    .inner
}

/// 扁平文字钮（SubtleButtonStyle 直译）：轻量次级操作（行内文字命令、
/// 对话框次按钮）。
///
/// padding (6,4)（v0.1.0 自定无官方锚，坑注）；无 min_size——常态 28 高
/// （egui Button 主题 interact_size.y 下限，与家族交互件标准高对齐）、
/// 内容更高时随内容，无 32 下限（与 filled 的档差就是「轻量」）；rest
/// 全透明，hover/pressed 走 Subtle 中性淡底档；文字 `text_primary`
/// （disabled `text_muted`）。
pub fn flat_text_button(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    let p = palette(ui.ctx().theme());
    let enabled = ui.is_enabled();
    let mut text = text.into();
    text = text.color(if enabled {
        p.text_primary
    } else {
        p.text_muted
    });
    ui.scope(|ui| {
        // 只覆盖内距，不覆盖 interact_size——接受主题 28 下限（决策 #1：
        // 家族交互节奏对齐；scope 归零会让 flat 跌破家族标准交互高）
        ui.style_mut().spacing.button_padding = FLAT_BUTTON_PADDING;
        suppress_carrier_stroke(ui);
        let id = ui.next_auto_id();
        let (hovered, pressed) = prev_pointer_state(ui.ctx(), id);
        let target_bg = if pressed { p.pressed_bg } else { p.hover_bg };
        let factor = hover_fade_factor(ui.ctx(), id, hovered || pressed);
        let resp = ui.add_enabled(
            enabled,
            egui::Button::new(text)
                .fill(with_alpha(target_bg, factor))
                .corner_radius(CORNER_CONTROL),
        );
        if resp.has_focus() {
            paint_focus_ring(ui, &resp, resp.rect, CORNER_CONTROL);
        }
        resp
    })
    .inner
}

/// 标题栏钮（WindowCaptionButton 直译）：eframe 自绘标题栏的最小化/
/// 最大化/关闭钮。rect 由调用方布局（标题栏右缘贴边排布；绝对坐标
/// 命中，手绘 `allocate_rect`——egui::Button 载体不适配绝对坐标，本
/// 家族手绘路线唯一成员；`allocate_rect` 不推进布局光标，调用方自行
/// `add_space`）。is_close=true 时 hover 库定 `p.danger_press`，传入
/// hover_fill 不生效（见模块坑注）；pressed = hover 基色向 BLACK 混
/// 12%（家族公式双式：非 close 从传入 hover_fill 起、close 从
/// danger_press 起；因子 = `CAPTION_PRESSED_MIX`——OS 域无官方锚，保
/// mix 自包含压暗式）。无圆角（直角贴边）；不进键盘 tab 序；无
/// disabled 档（标题栏钮无此语义）。a11y label 通道空（读屏不念
/// 钮名）——设计未定义 label 参数（20-api 保面裁定），语义命名归
/// 独立 API 迭代。
pub fn caption_button_at(
    ui: &mut Ui,
    rect: Rect,
    glyph: char,
    size: f32,
    hover_fill: Color32,
    is_close: bool,
) -> Response {
    let p = palette(ui.ctx().theme());
    let enabled = ui.is_enabled();
    // 绝对坐标命中：`Sense::CLICK` 常量纯 click 非 focusable——不进
    // tab 序（`Sense::click()` 方法自带 FOCUSABLE，勿改用——nav
    // 汉堡钮/chevron 先例同源）
    let resp = ui.allocate_rect(rect, Sense::CLICK);
    // hover/pressed 本帧即知（response 已在手——无载体钮的 1 帧预读）；
    // 判定序 pressed → hover（disabled 档不存在）
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    // hover 基色（close 特化：库定红，传入 hover_fill 不生效——M6 库定裁定）
    let hover_base = if is_close { p.danger_press } else { hover_fill };
    // hover 淡入 0.083s（rest 全透明 → hover 基色，alpha 因子链与
    // icon/flat 同款——hover_fade_factor 同 SALT/同时长/同 0-1 目标，
    // 逐参等价）
    let factor = hover_fade_factor(ui.ctx(), resp.id, hovered || pressed);
    // pressed 档直落 caption 专有公式（hover 基色向 BLACK 混
    // CAPTION_PRESSED_MIX 0.12——OS 域无官方变体锚，保 mix；实色即切
    // 不透明）；非 pressed 走 alpha 淡入链
    let fill = if pressed {
        mix_colors(hover_base, Color32::BLACK, CAPTION_PRESSED_MIX)
    } else {
        with_alpha(hover_base, factor)
    };
    // 字形：close hover/按下反白 accent_fg（白字形于红底——Win11 惯例）
    let text_color = if is_close && (hovered || pressed) {
        p.accent_fg
    } else {
        p.text_primary
    };
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if fill.a() > 0 {
            painter.rect_filled(rect, 0u8, fill); // 无圆角——直角贴边
        }
        let text: WidgetText = icon_text(glyph, size).color(text_color).into();
        let galley = text.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        );
        painter.galley(rect.center() - galley.size() * 0.5, galley, text_color);
    }
    // a11y：Role::Button、label 通道空（码位串不暴露给读屏——icon 的
    // tip 覆盖先例在此无对应参数，调用方标题语义自持）
    resp.widget_info(|| {
        let mut info = WidgetInfo::new(Role::Button);
        info.enabled = enabled;
        info
    });
    resp
}

/// 上一帧响应的 hover/pressed（真实 id 预读——content_dialog 迭代⑯手法：
/// fill 须在 add 前算好，1 帧延迟由淡入过渡抹平）。pub(crate)：家族共享
/// （drop_down_button 同款 1 帧预读）
pub(crate) fn prev_pointer_state(ctx: &Context, id: Id) -> (bool, bool) {
    let prev = ctx.read_response(id);
    (
        prev.as_ref().is_some_and(|r| r.hovered()),
        prev.as_ref().is_some_and(|r| r.is_pointer_button_down_on()),
    )
}

/// 载体描边压制（模块坑注）：scope 内把 egui 主题按钮三态 `bg_stroke`
/// 归零——家族状态档只有 fill 档；须在 scope 层做（主题补偿式按作用域
/// 内描边宽预扣内距，builder 后换 0 不退补偿、几何缩 2px）。pub(crate)：
/// 家族共享（hyperlink_button 同为透明底家族件）
pub(crate) fn suppress_carrier_stroke(ui: &mut Ui) {
    let v = &mut ui.style_mut().visuals.widgets;
    v.inactive.bg_stroke = Stroke::NONE;
    v.hovered.bg_stroke = Stroke::NONE;
    v.active.bg_stroke = Stroke::NONE;
}

/// 载体描边钉值（Default 档定义特征——半透明底 + 1px 描边；DD-7 家族
/// 首个带描边成员交付，迭代㉖随 [`standard_button`] 落地自
/// drop_down_button.rs 提升家族共享——prev_pointer_state /
/// hover_fade_factor 反向引用先例同型）：scope 内把主题三态 `bg_stroke`
/// 显式钉 1px `border_default`——inactive/hovered/active 统一，框架补偿
/// 式按此宽预扣内距（布局不受扰）；disabled 落 Inactive 同被覆盖（egui
/// 0.37 WidgetState 无 Disabled 档）。suppress 全员压制手法（filled/icon/
/// flat）在带描边件上不适用——勿混淆两手法。
pub(crate) fn pin_carrier_stroke(ui: &mut Ui, p: &crate::palette::Palette) {
    let stroke = Stroke::new(1.0, p.border_default);
    let v = &mut ui.style_mut().visuals.widgets;
    v.inactive.bg_stroke = stroke;
    v.hovered.bg_stroke = stroke;
    v.active.bg_stroke = stroke;
}

/// hover 淡入因子（rest 0 → hover/pressed 1，0.083s；动画期框架自驱动
/// repaint——快照经足步推进收敛终态）。pub(crate)：家族共享（drop_down_button
/// 同 SALT/同时长/同 0-1 目标）
pub(crate) fn hover_fade_factor(ctx: &Context, id: Id, active: bool) -> f32 {
    ctx.animate_value_with_time(
        id.with(HOVER_ANIM_ID_SALT),
        if active { 1.0 } else { 0.0 },
        BUTTON_HOVER_ANIM_SECS,
    )
}
