//! Fluent 按钮家族六钮：[`filled_button`]（实底主操作）/[`standard_button`]
//! （标准钮——官方 DefaultButtonStyle 档，迭代㉖补齐）/[`icon_button`]
//! （行内图标操作）/[`primary_icon_button`]（主色图标钮）/
//! [`flat_text_button`](扁平次级操作)/[`caption_button_at`]
//! （标题栏钮）（规格真源：button-family change 10-ui.md + 预装档迭代
//! 10-preset-cards.md standard_button 节，正典回写归
//! docs/dev/components/button.md）。
//!
//! 官方对应面：filled = AccentButtonStyle；**standard = DefaultButtonStyle**
//! （半透明 control_fill 底 + 1px 描边——官方标准钮即非 AccentButton 的
//! 默认钮；drop_down_button 是同档加 flyout 变体，规格独立成页）；
//! flat / icon = SubtleButtonStyle（官方无 IconButton 专属件——icon 是
//! Subtle + 图标内容的组合用法）；primary icon = AccentButtonStyle ×
//! 图标内容（与 icon 同类的组合用法——官方同样无专属件）；caption =
//! WindowCaptionButton。
//!
//! 载体（迭代㉛手法）：[`egui::WidgetAtom`] 直构 + 显式
//! `.align2(CENTER_CENTER)`（家族前缀 [`button_atom`]）+ **fill 每帧按
//! 状态算好直填自拼 Frame**；hover 淡入 `animate_value_with_time` 0.083s
//! （与 toggle 精确值对齐）。焦点环 Outside（家族口径）；判定顺序
//! disabled → pressed → hover → rest（家族总则）；无 pressed 位移
//! （Fluent 2 官方 Button 无按下位移）。键盘 Tab / Space / Enter 激活由
//! `.sense(Sense::click())`（含 FOCUSABLE）显式保活 + a11y label 由
//! widget_info 自设——键盘激活 egui 集中处理、不随载体丢失；label 与
//! 状态档 frame 原由 egui::Button 载体白得，换 WidgetAtom 后库代码自担。
//!
//! **组件自包含原则（迭代㉛ BA-2）**：内容对齐是组件规格，不随宿主布局
//! 环境漂移——egui atoms 缺省继承外层 Ui 布局（egui container_atom.rs:183
//! `unwrap_or_else(|| ui.layout().align2())`），right_to_left/顶对齐等
//! 特殊环境内容贴顶/漂移、水平位随环境走（icon 定宽件在缺省环境即水平
//! 左贴边 10.5px）；显式钉死后任何布局环境渲染一致。本批七处
//! egui::Button 载体逐一判定显式化（六件入改；content_dialog 自持横排
//! 免患留档；caption 手绘显式居中先例原样）——入库后主项目「button 壳」
//! （空盒+盒内居中两段式适配）可退役。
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
//!   `Vec2` 对称通道容不下 5/6 上下差，收敛 (11,5) 下差取 5；自拼 Frame
//!   后内距 = inner_margin 直填 BUTTON_PADDING（带描边件 −1px 描边补偿
//!   ——见「自拼帧描边直填」条）；全局 Style 槽位 (12,6) 不动——
//!   content_dialog 的 egui::Button 仍吃全局值（BA-3 免患留档件）
//! - **自拼 min_size 的主题下限**：egui Button 主题通道 min_size =
//!   (0, interact_size.y)（egui default_style.rs:101 仅 Y 轴）经 builder
//!   值逐向取大——自拼版同通道取数 `spacing.interact_size.y`（本库 28
//!   ——style.rs:81）逐向 max（[`button_min_size`]）；icon 26×26 须经子
//!   Ui scope 覆盖 `interact_size.y = 26` 压过（同通道读 26——否则命中区
//!   26×28，尺寸断言假红）；flat 接受该下限（常态 28 高 = 家族交互件
//!   标准高 INTERACT_HEIGHT，轻量档差 < 32 仍成立）；filled 高 32 > 28
//!   天然不受此限
//! - **自拼帧描边直填**（原「载体描边压制」条随 egui::Button 载体退役
//!   改写）：自拼帧无 egui 主题 frame 通道——fill-only 件（filled/icon/
//!   primary icon/flat/hyperlink）状态描边天然不产生（家族状态档总表只有 fill 档无
//!   描边档：官方 Subtle rest 是含描边在内的全透明、**hover 现描边**——
//!   本库按状态档总表 fill-only 实现，官方偏离随条留档防未来「对齐官方」
//!   时误当回归；Accent elevation 描边是 egui 单色 stroke 无法表达的纵向
//!   渐变——toggle knob On 描边「省略」先例同款）；1px 描边件（standard/
//!   drop_down——Default 档定义特征）stroke 1px border_default 直填，
//!   内距按 egui frame.rs:312 公式 `inner_margin += expansion + 旧 stroke
//!   宽 − 新 stroke 宽` 补偿——expansion 全态缺省恒 0（本库未覆盖）、
//!   自拼帧基准 Frame::NONE 旧宽 0，塌缩为 −1px（[`button_inner_margin`]）
//!   ：总内距（inner+stroke，egui frame.rs total_margin——inner_rect =
//!   钮 rect − 总内距、内容嵌入深 = 两者之和）仍 = BUTTON_PADDING，内容
//!   沿 11px 嵌入零漂移（A12/sb_width 宽 = 文本+2×11 绿断言锚）。「勿改
//!   用 builder `.stroke(Stroke::NONE)`」陷阱句随主题 frame 通道退役失去
//!   指涉，删除
//! - **内容居中补兑现（⑧ 批盲区补记）**：⑧ 批 10-ui.md icon_button 节
//!   「内容居中」意图在 egui 缺省环境实际未兑现——缺省 align2 继承
//!   (LEFT,CENTER)，icon 定宽 26 的字形左贴边 10.5px（环境继承盲区
//!   实证）；本批钉 CENTER_CENTER 显式补兑现（icon 定宽件顺带修现患——
//!   快照 icon 8 张有意漂移重生成归档 BA-4 集合）。「显式化顺带修现患」
//!   是壳退役叙事的一部分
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
//! - **primary icon 是组合用法，与纯图标双态钮画面相近、语义不同**：官方
//!   无「主色图标钮」专属件，Gallery 对「AccentButtonStyle × 图标内容」
//!   零示范；本件按 icon_button 同口径收录（AccentButtonStyle 四态画刷 ×
//!   图标内容），色面取 filled_button 现役公式——前景恒白 / pressed 前景
//!   不降档 / 无描边三处官方偏离随上方「官方偏离：accent 钮文字槽」等
//!   既有条目，不新增申报面。rest 态与 toggle_button_icon_only 的选中态
//!   同为 accent 实底 + 白图标（两处画刷同源），差别在语义：本件点一下
//!   动一下（Role::Button、无 Toggled 通道），双态钮点了保持——不是
//!   重复件。选型守 Fluent 2 布局指引：一个布局只放一枚主色钮
//! - **primary icon 的淡入载体是颜色插值**：rest 底是不透明 accent，
//!   rest → 目标档的过渡走 `mix_colors(accent, target, factor)`
//!   （filled_button 同式）；照抄 icon_button 的 `with_alpha(target,
//!   factor)` 会让 rest 态整钮透明

use egui::{
    Align2, Color32, Context, CornerRadius, Frame, Id, IntoAtoms, Margin, Rect, Response, Role,
    Sense, Stroke, TextStyle, TextWrapMode, Ui, Vec2, WidgetAtom, WidgetInfo, WidgetText,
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
    let p = palette(ui.ctx().theme());
    let text = text.into();
    // a11y label 取原始文本（着色前的纯文本面——hyperlink/drop_down 先例）
    let label = text.text().to_owned();
    // 文字槽（官方偏离坑注：本库 accent 较深，白字对比度优）
    let text = text.color(if enabled { p.accent_fg } else { p.text_muted });
    // hover/pressed 取上一帧 response（真实 id 预读——content_dialog 迭代⑯
    // 手法）——1 帧延迟由淡入过渡抹平
    let id = ui.next_auto_id();
    let (hovered, pressed) = prev_pointer_state(ui.ctx(), id);
    // 底色每帧按状态算好再传。官方 opacity 阶梯泛化（迭代㉑决策 #5——单轨
    // 泛化，fill 吃任意色、danger/自定义同享官方结构）：底统一传 panel_bg、
    // t 是 fill 权重 0.9/0.8（fill@0.9/0.8 over panel_bg）；pressed → hover
    // → rest
    let fill_out = if enabled {
        let target = if pressed {
            mix_colors(p.panel_bg, fill, ACCENT_PRESSED_OPACITY)
        } else if hovered {
            mix_colors(p.panel_bg, fill, ACCENT_HOVER_OPACITY)
        } else {
            fill
        };
        // rest → 目标档淡入插值（disabled 不进插值链——content_dialog 先例）
        let factor = hover_fade_factor(ui.ctx(), id, hovered || pressed);
        mix_colors(fill, target, factor)
    } else {
        // disabled 档直落：底 = 官方静态灰 accent_disabled_bg 直填
        //（迭代㉑换轨——disabled 语义非 accent 专属，danger/自定义 fill
        // 同归灰；fill 原色不再参与）；add_enabled(false) 断交互 + 框架
        // disabled 语义透传（弱化由框架乘 disabled_alpha——单重弱化，
        // 两层口径见 indicator DISABLED_ALPHA 坑注）
        p.accent_disabled_bg
    };
    // 自拼帧（fill-only——无描边，模块坑注「自拼帧描边直填」）；内距
    // inner_margin 直填 BUTTON_PADDING（坑注——原子 Ui scope 覆盖通道随
    // 载体退役）
    let frame = Frame {
        fill: fill_out,
        inner_margin: button_inner_margin(BUTTON_PADDING, Stroke::NONE),
        corner_radius: CornerRadius::same(CORNER_CONTROL),
        ..Frame::default()
    };
    let atom = button_atom(ui, text)
        .frame(frame)
        .min_size(button_min_size(Vec2::new(0.0, BUTTON_HEIGHT), ui));
    let resp = if enabled {
        ui.add(atom)
    } else {
        ui.add_enabled(false, atom)
    };
    // a11y：Role::Button + label=文本（widget_info 自设——egui::Button 时代
    // 由载体白得，换 WidgetAtom 后库代码自担）
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), &label));
    if resp.has_focus() {
        paint_focus_ring(ui, &resp, resp.rect, CORNER_CONTROL);
    }
    resp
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
/// 描边 `border_default` 直填三态一色（disabled 同值——egui 无 Disabled
/// 档）。动效 rest → 目标档淡入 0.083s（disabled 不进链）；几何复用
/// BUTTON_HEIGHT / BUTTON_PADDING / CORNER_CONTROL 现役（零新几何常量）。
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
    let text = text.into();
    // a11y label 取原始文本（着色前的纯文本面——filled/drop_down 先例）
    let label = text.text().to_owned();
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
    let bg = if enabled {
        mix_colors(p.control_fill_default, target_bg, factor)
    } else {
        // disabled 档直落：底 = control_fill_disabled 直填不进插值链
        //（drop_down_button 同款）+ add_enabled(false) 断交互 + 框架
        // disabled_alpha 弱化；描边三态一色无 disabled 独立档（egui 无
        // Disabled 档——同值直填，原 Inactive 钉值语义随载体退役）
        p.control_fill_disabled
    };
    let fg_color = if enabled { fg_color } else { p.text_muted };
    // Default 档定义特征：1px border_default 描边直填（三态一色——原
    // pin_carrier_stroke scope 钉值随载体退役）；内距按描边补偿公式 −1px
    //（button_inner_margin——总内距仍 BUTTON_PADDING，内容沿 11px 嵌入
    // 零漂移）
    let stroke = Stroke::new(1.0, p.border_default);
    let frame = Frame {
        fill: bg,
        stroke,
        inner_margin: button_inner_margin(BUTTON_PADDING, stroke),
        corner_radius: CornerRadius::same(CORNER_CONTROL),
        ..Frame::default()
    };
    let atom = button_atom(ui, text.color(fg_color))
        .frame(frame)
        .min_size(button_min_size(Vec2::new(0.0, BUTTON_HEIGHT), ui));
    let resp = if enabled {
        ui.add(atom)
    } else {
        ui.add_enabled(false, atom)
    };
    // a11y：Role::Button + label=文本（widget_info 自设——载体句坑注）
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &label));
    if resp.has_focus() {
        paint_focus_ring(ui, &resp, resp.rect, CORNER_CONTROL);
    }
    resp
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
        // scope 覆盖 interact_size.y = 26 压过主题下限 28（fix-r3 证据链，
        // 手法保留——button_min_size 同通道读 26：不覆盖则命中区 26×28，
        // 尺寸断言假红，见模块坑注「自拼 min_size 的主题下限」）；
        // button_padding 归零不再需要——内距改自拼帧 inner_margin 直填
        ui.style_mut().spacing.interact_size.y = ICON_BUTTON_SIZE;
        let id = ui.next_auto_id();
        let (hovered, pressed) = prev_pointer_state(ui.ctx(), id);
        // Subtle 淡底档：淡入 = alpha 因子（mix_colors 只吃不透明色，
        // 透明 rest 走 with_alpha 0→1——收敛即 hover_bg/pressed_bg 原色）
        let target_bg = if pressed { p.pressed_bg } else { p.hover_bg };
        let factor = hover_fade_factor(ui.ctx(), id, hovered || pressed);
        // 自拼帧：内距 (0,0)（padding 归零语义随载体退役直填）+ fill-only
        // 无描边（模块坑注「自拼帧描边直填」）
        let frame = Frame {
            fill: with_alpha(target_bg, factor),
            inner_margin: button_inner_margin(Vec2::ZERO, Stroke::NONE),
            corner_radius: CornerRadius::same(CORNER_CONTROL),
            ..Frame::default()
        };
        let resp = ui.add_enabled(
            enabled,
            button_atom(ui, text.clone())
                .frame(frame)
                .min_size(button_min_size(Vec2::splat(ICON_BUTTON_SIZE), ui)),
        );
        // tip 走 Fluent 弹层档（tooltip()——WinUI ToolTip 档；行为变化申报：
        // 原 on_hover_text 的 egui 内建弹层不再出现；tip 兼 a11y label 链不变）
        crate::tooltip(&resp, tip);
        // tip 即 label：覆盖默认字形码位串 label（info_bar 关闭钮先例；
        // egui::Button 时代载体给 Role::Button 码位串 label，现直接自设）
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), tip));
        if resp.has_focus() {
            paint_focus_ring(ui, &resp, resp.rect, CORNER_CONTROL);
        }
        resp
    })
    .inner
}

/// 主色图标钮（AccentButtonStyle + 图标内容的组合用法——官方无专属件）：
/// 行内最重要的那一个动作，点一下触发一次。与 [`icon_button`] 同壳同签名
/// （26×26 方形，`tip` 必填、兼作无障碍名与 tooltip），唯色档为 accent
/// 实底——四态底色同 [`filled_button`]：rest `accent`、hover / pressed 走
/// opacity 阶梯 0.9 / 0.8、disabled 官方静态灰直填；图标 `accent_fg`
/// （disabled `text_muted`）。`size` 是图标字形字号。启用与否走外层
/// `add_enabled_ui`。
///
/// 选型：一个布局只放一枚主色钮——其余行内图标动作用 [`icon_button`]；
/// 需要「点了保持」的开关语义用 `toggle_button_icon_only`。
///
/// 规格见 docs/dev/components/button.md。
pub fn primary_icon_button(ui: &mut Ui, glyph: char, size: f32, tip: &str) -> Response {
    let p = palette(ui.ctx().theme());
    let enabled = ui.is_enabled();
    // 前景槽：accent 底上反白（icon_button 取 text_primary）
    let text: WidgetText = icon_text(glyph, size)
        .color(if enabled { p.accent_fg } else { p.text_muted })
        .into();
    ui.scope(|ui| {
        // scope 覆盖 interact_size.y = 26 压过主题下限 28（icon_button 同手法——
        // 不覆盖则命中区 26×28，见模块坑注「自拼 min_size 的主题下限」）
        ui.style_mut().spacing.interact_size.y = ICON_BUTTON_SIZE;
        let id = ui.next_auto_id();
        let (hovered, pressed) = prev_pointer_state(ui.ctx(), id);
        // 底色：accent 实底四态（filled_button 家族公式，fill ≡ accent）。
        //   rest 是不透明 accent——淡入走颜色插值，不是 icon_button 的透明度
        //   因子链（那条链在 rest 态会让整钮透明）
        let fill = if enabled {
            let target = if pressed {
                mix_colors(p.panel_bg, p.accent, ACCENT_PRESSED_OPACITY)
            } else if hovered {
                mix_colors(p.panel_bg, p.accent, ACCENT_HOVER_OPACITY)
            } else {
                p.accent
            };
            let factor = hover_fade_factor(ui.ctx(), id, hovered || pressed);
            mix_colors(p.accent, target, factor)
        } else {
            // disabled 档直落：官方静态灰直填，不进插值链
            p.accent_disabled_bg
        };
        // 自拼帧：内距零 + fill-only 无描边（同 icon_button）
        let frame = Frame {
            fill,
            inner_margin: button_inner_margin(Vec2::ZERO, Stroke::NONE),
            corner_radius: CornerRadius::same(CORNER_CONTROL),
            ..Frame::default()
        };
        let resp = ui.add_enabled(
            enabled,
            button_atom(ui, text.clone())
                .frame(frame)
                .min_size(button_min_size(Vec2::splat(ICON_BUTTON_SIZE), ui)),
        );
        crate::tooltip(&resp, tip);
        // tip 即 label（覆盖默认字形码位串）；Role::Button、无 Toggled 通道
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
/// padding (6,4)（v0.1.0 自定无官方锚，坑注）；无钉高——常态 28 高（自拼
/// min_size 下限 = (0, 主题 interact_size.y 28)（[`button_min_size`] 同通道
/// 取数），内容更高时随内容，无 32 下限（与 filled 的档差就是「轻量」）；
/// rest 全透明，hover/pressed 走 Subtle 中性淡底档；文字 `text_primary`
/// （disabled `text_muted`）。
pub fn flat_text_button(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    let p = palette(ui.ctx().theme());
    let enabled = ui.is_enabled();
    let text = text.into();
    // a11y label 取原始文本（着色前的纯文本面）
    let label = text.text().to_owned();
    let text = text.color(if enabled {
        p.text_primary
    } else {
        p.text_muted
    });
    let id = ui.next_auto_id();
    let (hovered, pressed) = prev_pointer_state(ui.ctx(), id);
    let target_bg = if pressed { p.pressed_bg } else { p.hover_bg };
    let factor = hover_fade_factor(ui.ctx(), id, hovered || pressed);
    // 自拼帧（fill-only 无描边——模块坑注「自拼帧描边直填」）；只取下限
    // (0, interact_size.y 28) 不设钉高——接受主题 28 下限（决策 #1：家族
    // 交互节奏对齐；下限归零会让 flat 跌破家族标准交互高）
    let frame = Frame {
        fill: with_alpha(target_bg, factor),
        inner_margin: button_inner_margin(FLAT_BUTTON_PADDING, Stroke::NONE),
        corner_radius: CornerRadius::same(CORNER_CONTROL),
        ..Frame::default()
    };
    let resp = ui.add_enabled(
        enabled,
        button_atom(ui, text)
            .frame(frame)
            .min_size(button_min_size(Vec2::ZERO, ui)),
    );
    // a11y：Role::Button + label=文本（widget_info 自设——载体句坑注）
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &label));
    if resp.has_focus() {
        paint_focus_ring(ui, &resp, resp.rect, CORNER_CONTROL);
    }
    resp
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

/// 家族载体公共前缀（迭代㉛——`egui::Button` 换 [`egui::WidgetAtom`] 直构，
/// 原载体坑注/退役清单见模块坑注）：
///
/// - **`.align2(CENTER_CENTER)`（BA-2）**：内容对齐显式钉死为组件规格——
///   egui atoms 缺省继承外层 Ui 布局（egui container_atom.rs:183
///   `unwrap_or_else(|| ui.layout().align2())`），right_to_left/顶对齐等
///   特殊环境内容贴顶/漂移、水平位随环境走（icon 定宽件缺省环境左贴边
///   10.5px）；显式居中 = 官方 Button 规格（图标+标签在钮内居中），任何
///   布局环境渲染一致（主项目「button 壳」退役的治本点）。
/// - **`.sense(Sense::click())`**：含 FOCUSABLE——键盘 Tab 聚焦 + Space/
///   Enter 激活由 egui 集中处理（context 层对 focusable click 控件注入
///   点击事件），不随载体更换丢失（A8a/A8b/A8c 断言照旧把关）。
/// - **字体取主题 Body 档解析值（BA-1 ①）**：egui 主题 ButtonStyle 的
///   字体通道 = `TextStyle::Body` resolve（含 override_font_id 链——egui
///   default_style.rs:89）；现役字阶表 Body = Button = proportional 14
///   等效（style.rs:97-98），按主题值取、不硬编码 `TextStyle` 档——防
///   未来 Body/Button 分叉时手拼钮静默不走字阶表。
pub(crate) fn button_atom<'a>(ui: &Ui, atoms: impl IntoAtoms<'a>) -> WidgetAtom<'a> {
    let font = ui
        .style()
        .override_font_id
        .clone()
        .unwrap_or_else(|| TextStyle::Body.resolve(ui.style()));
    WidgetAtom::new(atoms)
        .sense(Sense::click())
        .fallback_font(font)
        .align2(Align2::CENTER_CENTER)
}

/// 自拼帧内距（描边补偿——BA-1 ③）：egui 帧总内距 = inner_margin +
/// stroke 宽（egui frame.rs total_margin——inner_rect = 钮 rect − 总内距，
/// 内容嵌入深 = 两者之和）；主题通道按 egui frame.rs:312 公式
/// `inner_margin += expansion + 旧 stroke 宽 − 新 stroke 宽` 补偿使总内距
/// 不随描边漂。自拼帧复刻该式——expansion 全态缺省恒 0（本库未覆盖）、
/// 基准 Frame::NONE 旧 stroke 宽 0，塌缩为 `−= 新 stroke 宽`：1px 描边件
/// （standard/drop_down）inner_margin = BUTTON_PADDING − 1px = (10,4)、
/// 总内距仍 = BUTTON_PADDING（内容沿 11px 嵌入零漂移——A12/sb_width
/// 宽 = 文本+2×11 绿断言锚）；无描边件补偿 0、原值直填。pub(crate)：
/// 家族共享（drop_down/hyperlink 同法）
pub(crate) fn button_inner_margin(padding: Vec2, stroke: Stroke) -> Margin {
    let m = Margin::from(padding);
    let w = stroke.width as i8;
    Margin {
        left: m.left - w,
        right: m.right - w,
        top: m.top - w,
        bottom: m.bottom - w,
    }
}

/// 自拼 min_size 下限（BA-1 ②）：同通道取数 `spacing.interact_size.y`
/// （本库 28——style.rs:81）逐向 max——egui Button 主题通道 min_size =
/// (0, interact_size.y)（egui default_style.rs:101 仅 Y 轴）经 builder 值
/// at_least 合成，自拼直复刻该合成式；icon 经子 Ui scope 覆盖
/// interact_size.y = 26 时本函数同通道读 26（scope 覆盖手法保留）。
/// pub(crate)：家族共享（drop_down/hyperlink 同法）
pub(crate) fn button_min_size(min: Vec2, ui: &Ui) -> Vec2 {
    min.max(Vec2::new(0.0, ui.style().spacing.interact_size.y))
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
