//! Fluent 开关（规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/toggle-switch.md 文档阶段）。
//!
//! WinUI ToggleSwitch（标准版直译）：40×20 胶囊轨道 + 圆 knob 双态切换，
//! 两形态共用一个交互内核（轨道/动画/键盘/色档/焦点/a11y 全量一致）：
//!
//! - [`toggle_switch`] **纯开关件**：命中区 40×30 精确占位（40 宽
//!   × 命中高 30——官方 SwitchAreaGrid Margin "0,5" 直译），不拉满
//!   `available_width`——消费方自行控制外距与并排布局（设置卡片右缘、
//!   列表行内等装配位）；节点无 label
//! - [`toggle_switch_labeled`] **整行带 label 形态**：命中区拉满
//!   `available_width`（点文字也切换，check_box 家族同构）、轨道贴行
//!   左缘、label 组合即 a11y label（官方 Header 角色对应）
//!
//! 迁移指引：原三参 `toggle_switch(ui, checked, text)`（紧凑迭代前签名）
//! 一律改 [`toggle_switch_labeled`]；纯开关场景用 [`toggle_switch`]。
//!
//! 视觉与机制（迭代⑫ 交付逐项）：Off 半透明黑系收敛底（ControlAltFill
//! 三档 over panel_bg 线性实算，palette 实色字段）+ On accent 底；knob
//! 位移 83ms (0,0,0,1) 边沿触发动画（combo pill 手法全套——per-id Memory
//! temp 时间锚 + key_spline）；尺寸静态三档（rest 12 / hover 14 / pressed
//! 17×14——slider「尺寸动画不做」取舍先例，pressed 锚定直译：Off 向右伸、
//! On 向左伸）。a11y `Role::Switch` + Toggled（官方 ControlType=Button +
//! Toggle pattern ≙ accesskit 专属 switch 角色，set_toggled 直达）。
//!
//! 坑注（官方偏离与取舍，随实现留档）：
//!
//! - **knob 位移动画是家族简化**：官方位移走 RepositionThemeAnimation（无
//!   keySpline 帧语义），本库 83ms (0,0,0,1) spline 是 combo pill 同型的
//!   家族简化
//! - **尺寸档 / 颜色档直切**：官方尺寸帧 83ms、disabled 恢复 250ms、颜色帧
//!   83ms 线性——本库尺寸三档与颜色档全部随态直切无淡入（check_box/radio
//!   家族口径）
//! - **键盘 Enter 白得**：官方仅 Space 触发（`HandlesKey` 不含 Enter）、
//!   Enter 不切换——egui `clicked()` 白得机制 Space+Enter 皆触发，家族
//!   check_box 同口径，接受偏离
//! - **On/Off 文本槽 / Header / 拖拽 / MinWidth 154 不做**：labeled 形态
//!   text 即标签与 a11y label（家族口径，纯件无文本列）；拖拽是触控增强
//!   非目标（官方 Dragging 全链留档备将来）；MinWidth 语义被命中区设计
//!   覆盖（labeled 整行 / 纯件精确占位）；knob On 描边
//!   （CircleElevationBorderBrush 纵向渐变）egui 单色 stroke 无渐变，省略
//! - **焦点目标收敛本体视觉件**：官方焦点环钉整命中区含文本列 +
//!   FocusVisualMargin 外扩，本库对轨道 rect（40×20）画 Outside 环、环角 10
//!   随轨道胶囊形态（CORNER_CONTROL=4 是方角控件档，胶囊控件环角随形）——
//!   两形态同构（紧凑迭代核实项 1 实现期确认，结论回填 10-ui）
//! - **rest ±1 margin 忽略**：官方 knob On/Off margin（0,0,1,0 / -1,0,0,0）
//!   是 knob Center 对齐的 1px 偏心修正，本库整像素制忽略（rest 中心 =
//!   容器中心与 On/Off 位移位直给）

use egui::{
    CornerRadius, Id, Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui,
    Vec2, WidgetInfo, WidgetText, pos2, vec2,
};

use super::indicator::{
    ACCENT_HOVER_OPACITY, ACCENT_PRESSED_OPACITY, DISABLED_ALPHA, INDICATOR_BORDER_WIDTH,
    IndicatorState, indicator_state, with_alpha,
};
use super::progress::key_spline;
use crate::palette::{mix_colors, palette};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 轨道宽 40（官方模板 OuterBorder 直译）
pub const TOGGLE_SWITCH_WIDTH: f32 = 40.0;
/// 轨道高 20
pub const TOGGLE_SWITCH_HEIGHT: f32 = 20.0;
/// 胶囊圆角 10（半高满圆头）
pub const TOGGLE_SWITCH_CORNER_RADIUS: f32 = 10.0;
/// knob 视觉 12×12（rest 档）
pub const TOGGLE_SWITCH_KNOB_SIZE: f32 = 12.0;
/// knob hover 档 14×14
pub const TOGGLE_SWITCH_KNOB_SIZE_HOVER: f32 = 14.0;
/// knob pressed 宽 17（pressed 高 = [`TOGGLE_SWITCH_KNOB_SIZE_HOVER`] 14；
/// 圆角恒 7——官方 Pressed storyboard 只动画宽高无圆角帧）
pub const TOGGLE_SWITCH_KNOB_PRESSED_WIDTH: f32 = 17.0;
/// On 态 knob 位移量程 20（官方 KnobTranslateTransform X=20）
pub const TOGGLE_SWITCH_TRAVEL: f32 = 20.0;
/// 命中行高 30（官方 40 高本体内 SwitchAreaGrid margin 0,5 → 净命中 5+20+5）
pub const TOGGLE_SWITCH_HIT_HEIGHT: f32 = 30.0;
/// 轨道与文本列间隔 12（官方模板列间隔直译）
pub const TOGGLE_SWITCH_TEXT_GAP: f32 = 12.0;
/// knob 位移动画时长 83ms（官方 ControlFasterAnimationDuration 值；官方位移
/// 走 RepositionThemeAnimation，本库 83ms (0,0,0,1) 是家族简化——模块坑注）
pub const TOGGLE_SWITCH_ANIM_SECS: f32 = 0.083;
/// knob 位移缓动（官方 ControlFastOutSlowInKeySpline；KEY_SPLINE_PILL 同值，
/// 语义名属 combo 故自持）
pub const TOGGLE_SWITCH_KEY_SPLINE: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 1.0);

/// knob 容器 20×20（官方 SwitchKnob Grid 直译——容器贴轨道左缘，knob rest
/// 中心 = 容器中心，On 态 +[`TOGGLE_SWITCH_TRAVEL`]）
const KNOB_CONTAINER_SIZE: f32 = 20.0;
/// knob 视觉圆角 7（官方 SwitchKnobOn/Off CornerRadius；pressed 恒 7）
const KNOB_CORNER_RADIUS: u8 = 7;
/// knob pressed 拉伸起点距轨道左缘 3（官方 SwitchKnobOff pressed 锚定
/// Left + margin 3 直译；On pressed 锚定 Right 落在 [left+20, left+37]）
const KNOB_PRESSED_ANCHOR: f32 = 3.0;
/// knob 位移动画锚 temp 子 id salt（由响应 id 派生，禁全局常量 id——combo
/// pill 先例）
const KNOB_ANIM_ID_SALT: &str = "fluent2_toggle_knob_anim";

/// Fluent 开关（纯开关件）：40×20 胶囊轨道 + 圆 knob 双态、On accent
/// 底 + 位移动画、命中区 40×30（官方 SwitchAreaGrid Margin "0,5"
/// 直译）。`checked` 调用方持；Space 切换白得；整行命中带 label 的
/// 形态见 [`toggle_switch_labeled`]。
pub fn toggle_switch(ui: &mut Ui, checked: &mut bool) -> Response {
    // 纯件命中区 40×30 精确占位——不读 available_width（与 labeled 形态
    // 的本质差异）；消费方自行控制外距与并排布局
    switch_impl(
        ui,
        checked,
        vec2(TOGGLE_SWITCH_WIDTH, TOGGLE_SWITCH_HIT_HEIGHT),
        None,
    )
}

/// Fluent 开关（整行带 label 形态）：命中区拉满 `available_width`、
/// 轨道贴行左缘、label 组合（官方 Header 角色对应；check_box 家族
/// 同构口径）。交互/视觉与纯件一致。
pub fn toggle_switch_labeled(
    ui: &mut Ui,
    checked: &mut bool,
    text: impl Into<WidgetText>,
) -> Response {
    let text = text.into();
    // 整行命中区（轨道 + gap + label 一个 Response，check_box 家族同构）；
    // 轨道贴行左缘、垂直居中于命中行（官方 margin 0,5 直译的布局落位：行高
    // 30，轨道 top 偏移 = (30−20)/2 = 5）
    switch_impl(
        ui,
        checked,
        vec2(ui.available_width(), TOGGLE_SWITCH_HIT_HEIGHT),
        Some(text),
    )
}

/// 交互内核（两形态共用全量）：命中区分配/轨道绘制/动画/键盘/色档/焦点
/// 环/a11y。`hit_size` = 命中区尺寸（纯件 40×30 / labeled 整行宽×30——
/// 分配只发生在内核一次，壳只算尺寸）；`label` = Some 即画文本列并作
/// a11y label，None 即纯件（无文本列、a11y 空标签——role 通道恒在）。
fn switch_impl(
    ui: &mut Ui,
    checked: &mut bool,
    hit_size: Vec2,
    label: Option<WidgetText>,
) -> Response {
    let enabled = ui.is_enabled();

    let (row_rect, mut response) = ui.allocate_exact_size(hit_size, Sense::click());
    let track_rect = Rect::from_min_size(
        pos2(
            row_rect.left(),
            row_rect.center().y - TOGGLE_SWITCH_HEIGHT * 0.5,
        ),
        vec2(TOGGLE_SWITCH_WIDTH, TOGGLE_SWITCH_HEIGHT),
    );

    let label_str = label
        .as_ref()
        .map_or(String::new(), |text| text.text().to_string());

    if response.clicked() {
        // knob 位移动画锚（边沿触发）：from = 翻转前值、start = now（combo
        // pill 手法——per-id Memory temp；from != 翻转后值即起动画）
        let now = ui.ctx().input(|input| input.time);
        let anim_id = response.id.with(KNOB_ANIM_ID_SALT);
        ui.ctx()
            .memory_mut(|mem| mem.data.insert_temp(anim_id, (*checked, now)));
        *checked = !*checked;
        response.mark_changed();
    }
    // AccessKit：role=Switch + toggled 态（set_toggled 直达；未选中也写
    // Toggled::False，radio/check_box 同口径；纯件空标签——紧凑迭代口径）
    response
        .widget_info(|| WidgetInfo::selected(Role::Switch, enabled, *checked, label_str.clone()));

    if ui.is_rect_visible(row_rect) {
        // ---- 状态档（10-ui 权威表）：判定复用 indicator 共享层（disabled →
        // pressed → hovered 判定序），配色本组件自持（双态色面表逐字；On 底
        // hover/pressed 走官方 opacity 阶梯常量引用——ACCENT_*_OPACITY 单源）
        let pressed = response.is_pointer_button_down_on();
        let hovered = response.hovered();
        let state = indicator_state(enabled, pressed, hovered);
        let p = palette(ui.ctx().theme());

        let (fill, stroke, knob_fg) = match (state, *checked) {
            (IndicatorState::Disabled, false) => (
                // 官方 ControlAltFillColorDisabled 全透明直译：底不画
                None,
                // disabled 描边 0.5 alpha（indicator disabled 描边先例）
                Some(with_alpha(p.border_strong, DISABLED_ALPHA)),
                // 原值不叠 alpha——egui Ui::disable 自动乘 0.5（家族口径）
                p.text_muted,
            ),
            (IndicatorState::Disabled, true) => (
                // 官方 AccentFillColorDisabled 静态灰直填（迭代㉑换轨——换
                // 系申报：官方灰丢 accent 色相，现役褪色蓝观感身份变化）
                Some(p.accent_disabled_bg),
                None,
                // 官方 TextOnAccentFillColorDisabled 白系——与 On 态 knob 黑
                // 反向（r2-I1）；原值不叠 alpha（同上口径）
                p.accent_fg,
            ),
            (IndicatorState::Pressed, false) => (
                Some(p.toggle_off_pressed_bg),
                Some(p.border_strong),
                p.text_secondary,
            ),
            (IndicatorState::Hovered, false) => (
                Some(p.toggle_off_hover_bg),
                Some(p.border_strong),
                p.text_secondary,
            ),
            (IndicatorState::Rest, false) => (
                Some(p.toggle_off_bg),
                Some(p.border_strong),
                p.text_secondary,
            ),
            (IndicatorState::Pressed, true) => (
                // 官方 AccentFillColorTertiary @0.8 over panel_bg（opacity
                // 阶梯 mix 等价式——t 是 accent 权重）
                Some(mix_colors(p.panel_bg, p.accent, ACCENT_PRESSED_OPACITY)),
                None,
                p.on_accent_fg,
            ),
            (IndicatorState::Hovered, true) => (
                // 官方 AccentFillColorSecondary @0.9 over panel_bg（同上式）
                Some(mix_colors(p.panel_bg, p.accent, ACCENT_HOVER_OPACITY)),
                None,
                p.on_accent_fg,
            ),
            (IndicatorState::Rest, true) => (Some(p.accent), None, p.on_accent_fg),
        };

        let painter = ui.painter();
        // 轨道：胶囊填充 + 1px Inside 描边（Off 态；On 态官方描边厚 0 不画）
        let corner = CornerRadius::same(TOGGLE_SWITCH_CORNER_RADIUS as u8);
        if let Some(fill) = fill {
            painter.rect_filled(track_rect, corner, fill);
        }
        if let Some(stroke) = stroke {
            painter.rect_stroke(
                track_rect,
                corner,
                Stroke::new(INDICATOR_BORDER_WIDTH, stroke),
                StrokeKind::Inside,
            );
        }

        // knob 形态（尺寸静态三档——slider 取舍先例）：pressed 17×14 锚定
        // 直译（Off 向右伸占 [left+3, left+20]、On 向左伸占 [left+20,
        // left+37]，r1-I2）；rest/hover 同位异径（rest 12 / hover 14）；
        // disabled 落 rest 档 12。圆角恒 7（rect 形态统一绘制——官方 Pressed
        // 帧只动画宽高，r1-M8）
        let knob_rect = if enabled && pressed {
            let top = track_rect.center().y - TOGGLE_SWITCH_KNOB_SIZE_HOVER * 0.5;
            let size = vec2(
                TOGGLE_SWITCH_KNOB_PRESSED_WIDTH,
                TOGGLE_SWITCH_KNOB_SIZE_HOVER,
            );
            let left = if *checked {
                // On pressed 向左伸：左缘贴位移终点（left+TRAVEL = left+20）
                track_rect.left() + TOGGLE_SWITCH_TRAVEL
            } else {
                // Off pressed 向右伸：左缘 = left+3，右缘贴 knob 容器右
                //（left+3+17 = left+20）
                track_rect.left() + KNOB_PRESSED_ANCHOR
            };
            Rect::from_min_size(pos2(left, top), size)
        } else {
            let size = if enabled && hovered {
                TOGGLE_SWITCH_KNOB_SIZE_HOVER
            } else {
                TOGGLE_SWITCH_KNOB_SIZE
            };
            let center_x = track_rect.left()
                + KNOB_CONTAINER_SIZE * 0.5
                + TOGGLE_SWITCH_TRAVEL * knob_travel_t(ui, response.id, *checked);
            Rect::from_center_size(pos2(center_x, track_rect.center().y), vec2(size, size))
        };
        painter.rect_filled(knob_rect, CornerRadius::same(KNOB_CORNER_RADIUS), knob_fg);

        // 文字（labeled 形态）：轨道右侧 TEXT_GAP 起，行内垂直居中；
        // hover/pressed 不变色，disabled → text_muted。字号走 Style 的
        // Body 档（家族口径）；纯件无文本列
        if let Some(text) = label {
            let text_color = if enabled {
                p.text_primary
            } else {
                p.text_muted
            };
            let galley = text.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            painter.galley(
                pos2(
                    track_rect.right() + TOGGLE_SWITCH_TEXT_GAP,
                    row_rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                text_color,
            );
        }

        // 焦点：对轨道 rect 画 Outside 环（环角 10 随轨道胶囊形态——模块
        // 坑注；Inside 在 accent 选中底上不可见，家族决策 5 同因）——两形态
        // 同构（命中区形状与环目标解耦，紧凑迭代核实项 1 确认）
        if response.has_focus() {
            crate::paint_focus_ring(ui, &response, track_rect, TOGGLE_SWITCH_CORNER_RADIUS as u8);
        }
    }

    response
}

/// knob 位移进度 t∈\[0,1\]（0 = Off 位、1 = On 位）：checked 边沿触发 83ms
/// (0,0,0,1) 动画——per-id Memory temp 时间锚（combo pill 手法全套）+
/// ctx.time 差值经 key_spline 插值 + 动画期 request_repaint；Off→On t:
/// 0→1、On→Off 反向（1−eased）；无锚 / 已收敛按 checked 直落端点（run()
/// 可收敛——快照兼容）。
fn knob_travel_t(ui: &Ui, id: Id, checked: bool) -> f32 {
    let anim_id = id.with(KNOB_ANIM_ID_SALT);
    let now = ui.ctx().input(|input| input.time);
    let anchor = ui
        .ctx()
        .memory(|mem| mem.data.get_temp::<(bool, f64)>(anim_id));
    match anchor {
        Some((from, start)) if from != checked => {
            let progress = ((now - start) / TOGGLE_SWITCH_ANIM_SECS as f64).clamp(0.0, 1.0);
            if progress < 1.0 {
                ui.request_repaint(); // 动画期驱动帧推进（进度到位停刷）
            } else {
                // 收敛：清锚，下帧起静态端点
                ui.ctx()
                    .memory_mut(|mem| mem.data.remove::<(bool, f64)>(anim_id));
            }
            let eased = key_spline(progress as f32, TOGGLE_SWITCH_KEY_SPLINE);
            if from { 1.0 - eased } else { eased }
        }
        _ => {
            if anchor.is_some() {
                // 锚在但 from == checked（同帧翻回）：无位移语义，清锚直落
                ui.ctx()
                    .memory_mut(|mem| mem.data.remove::<(bool, f64)>(anim_id));
            }
            if checked { 1.0 } else { 0.0 }
        }
    }
}
