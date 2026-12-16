//! Fluent 水平滑块（规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/slider.md 文档阶段）。
//!
//! WinUI Slider：4px 圆角轨 + 双层 thumb（22 外圈 + accent 内点），命中行高
//! 32px（交互区大于视觉轨）。egui 原生 Slider 功能完备但几何与状态语言不是
//! Fluent（8px 轨 / 20 行 / 单实心方 thumb），本模块全自绘（check_box 先例）。
//!
//! 坑注（迭代五轮 review 实锤的机制结论，随实现留档）：
//!
//! - **触发域分层**（r2-I1/r3-I1）：官方模板里两套 CommonStates 挂载位置不同
//!   ——模板根态组只动 Fill/Background（色档：活动轨三档 + 内点色三档，触发
//!   域=整行）；thumb 自身模板态组只动 CompositeTransform scale（尺寸档：
//!   rest 12 / hover 14 / pressed 9，触发域=thumb 域）。判定顺序两域共用
//!   disabled → pressed → hovered（全库惯例）；thumb 域命中=指针位 × thumb
//!   外接 22 方区。scrub 按轨道时指针不在 thumb 外接区（连续拖动 thumb 恒随
//!   指针例外）→ 尺寸保持 rest、色仍走 pressed 档；stepped 大步长吸附偏出
//!   时同此（官方 GetClosestStep「最近步点+夹回」同语义）
//! - **行程映射**（r1-M6 留档）：thumb 中心行程 = 行宽 − [`SLIDER_THUMB_OUTER`]
//!   （两端各内缩外圈半径 11px）。官方实为按 thumb 18 内缩（MoveThumbToPoint，
//!   22 视觉外溢 2px）；本库按外观 22 内缩（端点 thumb 不出界）是有意偏离。
//!   值/点击/拖动映射统一按行程计算，端点=内缩位
//! - **步进网格**（r1 实锤）：写入统一走 `start + round((v-start)/step)*step`
//!   再 clamp——start 相对式，负值范围天然成立；网格点 ±step 过 round 无浮点
//!   累积；step 不整除范围时 max 仅 End 键可达（点击/拖动/←→ 吸附到次末步点）
//! - **AccessKit**：节点 role=Slider + 当前值——egui 0.38 实际签名
//!   `WidgetInfo::slider(enabled, value: f64, label)`（output.rs:731），无范围
//!   参数，范围不入 AccessKit；屏幕阅读器 Increment/Decrement/SetValue 动作本迭代不接（egui
//!   原生有接，后续要对齐再翻）
//! - **内点 rest 12 标称档**（r2-N4 留档）：官方 Normal 态 scale 0.86 的净视觉
//!   ≈10.3px，本库取基准 12px（hover 14 = 12×1.167、pressed 9 = 12×0.71 两档
//!   按官方 scale 净尺寸，rest 有意取整档）；缩放动画未引入（egui 无动画基建
//!   且快照帧敏感），落静态三档尺寸
//! - **合成点击拒绝**（收口 review I1）：egui 对聚焦可点击控件合成 Space/Enter
//!   「主键点击」（FAKE_PRIMARY_CLICKED，context.rs）与 accesskit Click——合成
//!   点击没有位置语义，放行会把指针悬停位当点击位写进值（实测：聚焦后指针
//!   悬行内按 Space，值静默跳到悬停位）。点击跳值判定用
//!   [`Response::clicked_by`]（真主键指针点击才算），不用 `clicked()`（后者
//!   含合成点击）。**与 check_box 方向相反**：checkbox 依赖合成点击承接键盘
//!   Space/Enter 切换（`clicked()` 是正确选择），slider 要拒——键盘调值走
//!   ←→/Home/End 专属通道，两者是有意反例，勿互抄
//! - **行程零卫语句**（收口 review M2）：行宽 ≤ 22 的极端布局下行程为 0，
//!   指针映射除零产 NaN 会永久污染 `*value`（NaN 传播 + AccessKit 写 NaN）
//!   ——`value_at` 对 `travel <= 0` 返回范围中点（几何退化，无映射语义可言）

use std::ops::RangeInclusive;

use egui::{
    CornerRadius, EventFilter, Key, PointerButton, Rect, Response, Sense, Stroke, Ui, WidgetInfo,
    pos2, vec2,
};

use super::indicator::{self, ACCENT_HOVER_OPACITY, ACCENT_PRESSED_OPACITY, IndicatorState};
use super::paint_focus_ring;
use crate::palette::{mix_colors, palette};
use crate::spec::CORNER_CONTROL;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 命中行高 32px（官方 `SliderHorizontalHeight`；视觉轨垂直居中）
const SLIDER_ROW_HEIGHT: f32 = 32.0;
/// 轨道高 4px（官方 `SliderTrackThemeHeight`）
const SLIDER_TRACK_HEIGHT: f32 = 4.0;
/// 轨道圆角 2px（官方 `SliderTrackCornerRadius`）
const SLIDER_TRACK_CORNER: u8 = 2;
/// thumb 外圈直径 22×22（官方 Thumb 18 + Margin=-2 的外观尺寸）
const SLIDER_THUMB_OUTER: f32 = 22.0;
/// thumb 内点 rest 直径 12px（官方基准尺寸；scale 动画未引入，见模块坑注）
const SLIDER_THUMB_DOT: f32 = 12.0;
/// thumb 内点 hover 直径 14px（官方 scale 1.167 净尺寸；指针在 thumb 上）
const SLIDER_THUMB_DOT_HOVER: f32 = 14.0;
/// thumb 内点 pressed 直径 9px（官方 scale 0.71 净尺寸；拖动 thumb 中）
const SLIDER_THUMB_DOT_PRESSED: f32 = 9.0;
/// 连续键盘步进比率（←→ 一次 = 范围 × 1/50；官方 SmallChange 默认值未查到，
/// 本库近似——见模块坑注）
const SLIDER_KEYBOARD_STEP_RATIO: f32 = 1.0 / 50.0;

/// Fluent 滑块（水平）：4px 轨 + 双层 thumb（22 外圈 + accent 内点）、
/// 行高 32、点击轨道跳转、拖动 scrub、键盘 ←→/Home/End。连续值。
/// 当前值反馈由调用方布局（官方建议值标签放滑块下方）。
pub fn slider(ui: &mut Ui, value: &mut f32, range: RangeInclusive<f32>) -> Response {
    slider_impl(ui, value, range, None)
}

/// 同 [`slider`]，带步进吸附（step > 0：点击/拖动/键盘全部落到步点网格；
/// `step <= 0` panic——编程错误）。
pub fn slider_stepped(
    ui: &mut Ui,
    value: &mut f32,
    range: RangeInclusive<f32>,
    step: f32,
) -> Response {
    assert!(
        step > 0.0,
        "slider_stepped: step 必须 > 0，得到 {step}（编程错误）"
    );
    slider_impl(ui, value, range, Some(step))
}

fn slider_impl(
    ui: &mut Ui,
    value: &mut f32,
    range: RangeInclusive<f32>,
    step: Option<f32>,
) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());

    let (start, end) = (*range.start(), *range.end());

    // 整行命中区（交互区大于视觉轨，几何表）；宽度随可用宽（egui 默认 100
    // 太窄，WinUI 滑块通常通栏）
    let (row_rect, mut response) = ui.allocate_exact_size(
        vec2(ui.available_width(), SLIDER_ROW_HEIGHT),
        Sense::click_and_drag(), // 自带 FOCUSABLE：Tab 可聚焦
    );

    // thumb 中心行程 = 行宽 − 外圈直径（两端各内缩 11px；行程映射见模块坑注）
    let travel = (row_rect.width() - SLIDER_THUMB_OUTER).max(0.0);
    // 指针 x → 行程百分比 → 值（点击/拖动同一映射；travel=0 卫语句见模块坑注）
    let value_at = |x: f32| -> f32 {
        if travel <= 0.0 {
            return (start + end) * 0.5;
        }
        let t = ((x - row_rect.left() - SLIDER_THUMB_OUTER * 0.5) / travel).clamp(0.0, 1.0);
        start + t * (end - start)
    };
    // 值 → thumb 中心 x（绘制与 thumb 域命中同一几何）
    let span = end - start;
    let t = if span > 0.0 {
        (*value - start) / span
    } else {
        0.0
    };
    let thumb_center_x = row_rect.left() + SLIDER_THUMB_OUTER * 0.5 + travel * t.clamp(0.0, 1.0);

    // 写入统一吸附（步进网格见模块坑注）：stepped 落 `start+round((v-start)/
    // step)*step` 网格并 clamp；连续即原值 + clamp
    let snap = |v: f32| -> f32 {
        let v = match step {
            Some(step) => start + ((v - start) / step).round() * step,
            None => v,
        };
        v.clamp(start.min(end), start.max(end))
    };

    // ---- 写入（指针 + 键盘，同帧至多一笔，收尾统一 apply + mark_changed）----
    let mut new_value: Option<f32> = None;

    // 指针：按住即按指针 x 跳转（press 帧即写——egui press 与点击隔帧、拖动
    // 悬置期 `dragged()` 为 false，判定用 is_pointer_button_down_on + 指针位，
    // r1-M7）；release 帧的真主键点击补一笔同位写入（防极快点击 press/release
    // 合帧漏跳；`clicked_by` 拒 Space/Enter/accesskit 合成点击——无位置语义，
    // 见模块坑注）。指针位：pressed 期间走 interact_pointer_pos（被交互时非
    // None），纯 hover 期该通道恒 None、hover_pos 兜底
    let pressed = response.is_pointer_button_down_on();
    if enabled && (pressed || response.clicked_by(PointerButton::Primary)) {
        response.request_focus(); // 点击行授焦（官方点击控件即聚焦口径）
        let pos = response
            .interact_pointer_pos()
            .or_else(|| response.hover_pos());
        if let Some(pos) = pos {
            new_value = Some(snap(value_at(pos.x)));
        }
    }

    // 键盘（聚焦后；点击授焦次帧可见，测试 click → run → key_press 序列成立）：
    // ←→ 步进（stepped=step、连续=范围×比率，写入落步点网格）、Home=min、
    // End=max（原始端点直写，不经吸附——step 不整除范围时 max 仅 End 可达）。
    // 轴向箭头焦点逃逸屏蔽对齐 egui 原生（set_focus_lock_filter，同
    // slider_core 手法）
    if response.has_focus() {
        ui.memory_mut(|mem| {
            mem.set_focus_lock_filter(
                response.id,
                EventFilter {
                    horizontal_arrows: true,
                    ..EventFilter::default()
                },
            );
        });
        let step_amount = step.unwrap_or((end - start) * SLIDER_KEYBOARD_STEP_RATIO);
        let (dec, inc) = ui.input(|input| {
            (
                input.num_presses(Key::ArrowLeft),
                input.num_presses(Key::ArrowRight),
            )
        });
        let (home, end_key) =
            ui.input(|input| (input.key_pressed(Key::Home), input.key_pressed(Key::End)));
        if dec > 0 {
            new_value = Some(snap(*value - step_amount * dec as f32));
        }
        if inc > 0 {
            new_value = Some(snap(*value + step_amount * inc as f32));
        }
        if home {
            new_value = Some(start);
        }
        if end_key {
            new_value = Some(end);
        }
    }

    if let Some(v) = new_value
        && *value != v
    {
        *value = v;
        response.mark_changed();
    }

    // AccessKit：role=Slider + 当前值（签名见模块坑注）
    response.widget_info(|| WidgetInfo::slider(enabled, *value as f64, ""));

    if ui.is_rect_visible(row_rect) {
        let painter = ui.painter();

        // ---- 状态档（触发域分层见模块坑注）----
        // 色档：判定域=整行（disabled → pressed → hovered 全库惯例），活动轨
        // 三档与内点色三档同源同值（hover/pressed 走官方 opacity 阶梯——
        // panel_bg 向 accent 插值 0.9/0.8，复用 indicator ACCENT_*_OPACITY
        // 常量）；disabled 不另设档——框架 disabled_alpha 对 painter 整体
        // 弱化（Ui::disable 实锤）
        let state = indicator::indicator_state(enabled, pressed, response.hovered());
        let accent_tone = match state {
            IndicatorState::Pressed => mix_colors(p.panel_bg, p.accent, ACCENT_PRESSED_OPACITY),
            IndicatorState::Hovered => mix_colors(p.panel_bg, p.accent, ACCENT_HOVER_OPACITY),
            // Rest 与 Disabled 同 accent（disabled 走框架 alpha）
            _ => p.accent,
        };

        // 绘制顺序：背轨（全宽）→ 活动轨（左端至 thumb 中心）→ thumb 外圈 → 内点
        let track_rect = Rect::from_center_size(
            row_rect.center(),
            vec2(row_rect.width(), SLIDER_TRACK_HEIGHT),
        );
        // 背轨恒 border_strong（官方 Normal/PointerOver/Pressed 同资源，不变色）
        painter.rect_filled(
            track_rect,
            CornerRadius::same(SLIDER_TRACK_CORNER),
            p.border_strong,
        );
        // 活动轨：轨带左端至 thumb 中心（同背轨 4px 带；值=min 时 11px 起始段可见）
        let active_rect = Rect::from_min_max(
            pos2(row_rect.left(), track_rect.top()),
            pos2(thumb_center_x, track_rect.bottom()),
        );
        painter.rect_filled(
            active_rect,
            CornerRadius::same(SLIDER_TRACK_CORNER),
            accent_tone,
        );

        // thumb 外圈 22 圆：panel_bg 底 + 1px border_strong 描边（官方外圈
        // ControlSolidFillColorDefault + Elevation 描边在本库色板的映射口径，
        // 见模块坑注；描边画在圆内侧，同 radio 半线宽内缩惯例）
        let thumb_rect = Rect::from_center_size(
            pos2(thumb_center_x, row_rect.center().y),
            vec2(SLIDER_THUMB_OUTER, SLIDER_THUMB_OUTER),
        );
        let thumb_center = thumb_rect.center();
        let outer_radius = SLIDER_THUMB_OUTER * 0.5;
        painter.circle_filled(thumb_center, outer_radius, p.panel_bg);
        painter.circle_stroke(
            thumb_center,
            outer_radius - indicator::INDICATOR_BORDER_WIDTH * 0.5,
            Stroke::new(indicator::INDICATOR_BORDER_WIDTH, p.border_strong),
        );

        // 内点：色=accent 三档（色档同源）；尺寸档触发域=thumb 域（外接 22
        // 方区命中）——hover 14 / pressed 9 / 其余 rest 12
        let pointer_pos = response
            .interact_pointer_pos()
            .or_else(|| response.hover_pos());
        let thumb_zone = enabled && pointer_pos.is_some_and(|pos| thumb_rect.contains(pos));
        let dot_diameter = if pressed && thumb_zone {
            SLIDER_THUMB_DOT_PRESSED
        } else if thumb_zone {
            SLIDER_THUMB_DOT_HOVER
        } else {
            SLIDER_THUMB_DOT
        };
        painter.circle_filled(thumb_center, dot_diameter * 0.5, accent_tone);

        // 焦点：整行 Outside 环（官方 FocusBorder 覆盖整行口径）
        if response.has_focus() {
            paint_focus_ring(ui, &response, row_rect, CORNER_CONTROL);
        }
    }

    response
}
