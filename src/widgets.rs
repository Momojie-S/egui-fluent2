//! Fluent 2 手绘控件集（SPEC §5）。
//!
//! # 为什么自绘（实测根因，勿用 egui 原生 Button 替代）
//!
//! - egui 0.37 的 Button 显式 `.fill()` 会**覆盖全局状态档**（widget_style 后
//!   无条件 `frame.fill(fill)`），hover/pressed 永远无反馈
//! - `Button::frame(false)` / `Label::sense(click)` 零 hover 反馈，且后者只有
//!   文字矩形可点——「点了没反应 / 悬浮没反应」的根因
//!
//! 本库控件统一实现 Fluent 交互状态档：任何可交互控件 hover 必须有可见反馈、
//! pressed 比 hover 再深一档；自绘控件 `has_focus()` 时画 accent 焦点环
//! （`Sense::click` 自带 FOCUSABLE，无环则 Tab 键盘焦点全隐形）。
//!
//! 按下态判定一律优先 `is_pointer_button_down_on()`（按下时 hovered 恒真，
//! else-if 顺序写反会让 pressed 不可达）。

use crate::icons::icon_text;
use crate::palette::{mix_colors, palette};
use egui::{
    Color32, Context, CornerRadius, FontId, Frame, Id, Margin, ModalResponse, Pos2, Rect,
    Response, RichText, Sense, TextStyle, Theme, Ui, Vec2, WidgetText, lerp, pos2,
};

// ---------------------------------------------------------------------------
// 按钮
// ---------------------------------------------------------------------------

/// 实底按钮（primary/danger 等 accent/danger 填充钮）：自绘 Fluent 状态交替——
/// hover 提亮 10%、pressed 压暗 12% + 下移 1px、disabled 压暗混底色（禁用不止
/// 视于 hover）。尺寸复刻 egui Button（button_padding + Button 字阶）
pub fn filled_button(
    ui: &mut Ui,
    text: impl Into<WidgetText>,
    fill: Color32,
    enabled: bool,
) -> Response {
    let p = palette(ui.ctx().theme());
    let label: String = text.into().text().to_string();
    let font_id = FontId::proportional(ui.text_style_height(&TextStyle::Button));
    let galley = ui.painter().layout_no_wrap(label, font_id, p.accent_fg);
    let padding = ui.style().spacing.button_padding;
    let size = galley.size() + 2.0 * padding;
    let (rect, resp) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let (fill, dy) = if !enabled {
        (mix_colors(fill, p.window_bg, 0.45), 0.0)
    } else if resp.is_pointer_button_down_on() {
        (mix_colors(fill, Color32::BLACK, 0.12), 1.0)
    } else if resp.hovered() {
        (mix_colors(fill, p.accent_fg, 0.10), 0.0)
    } else {
        (fill, 0.0)
    };
    let rect = rect.translate(Vec2::new(0.0, dy));
    ui.painter_at(rect)
        .rect_filled(rect, CornerRadius::same(4), fill);
    ui.painter().galley(
        Pos2::new(
            rect.left() + padding.x,
            rect.center().y - 0.5 * galley.size().y,
        ),
        galley,
        p.accent_fg,
    );
    paint_focus_ring(ui, &resp, rect, 4);
    resp.widget_info(|| egui::WidgetInfo::new(egui::Role::Button));
    resp
}

/// 行内小图标按钮（26×26）：自绘 Fluent subtle 状态——hover 0.08s 淡入底色
/// （Fluent Bare-Minimum Fade 83ms 取整）、pressed 深一档 + 下移 1px；
/// `tip` 必填（纯图标按钮必带 tooltip，可用性约定）
pub fn icon_button(ui: &mut Ui, glyph: char, size: f32, tip: &str) -> Response {
    let p = palette(ui.ctx().theme());
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
    let t = ui
        .ctx()
        .animate_value_with_time(resp.id, if resp.hovered() { 1.0 } else { 0.0 }, 0.08);
    if t > 0.01 {
        let base = if resp.is_pointer_button_down_on() {
            p.pressed_bg
        } else {
            p.hover_bg
        };
        let a = (base.a() as f32 * t) as u8;
        let fill = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), a);
        ui.painter_at(rect)
            .rect_filled(rect, CornerRadius::same(4), fill);
    }
    let dy = if resp.is_pointer_button_down_on() {
        1.0
    } else {
        0.0
    };
    ui.painter().text(
        rect.center() + Vec2::new(0.0, dy),
        egui::Align2::CENTER_CENTER,
        glyph.to_string(),
        FontId::proportional(size),
        p.text_primary,
    );
    paint_focus_ring(ui, &resp, rect, 4);
    let resp = resp.on_hover_text(tip);
    resp.widget_info(|| egui::WidgetInfo::new(egui::Role::Button));
    resp
}

/// 扁平文本按钮（设置行 label、次级动作）：整块命中 + hover 0.08s 淡入底 +
/// pressed 下移 1px——`Label::sense(click)` 只有文字矩形可点且 hover 零反馈
pub fn flat_text_button(ui: &mut Ui, text: &str) -> Response {
    let p = palette(ui.ctx().theme());
    let font = FontId::proportional(14.0);
    let gal = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), p.text_primary);
    let pad = Vec2::new(6.0, 4.0);
    let (rect, resp) = ui.allocate_exact_size(gal.size() + 2.0 * pad, Sense::click());
    let t = ui
        .ctx()
        .animate_value_with_time(resp.id, if resp.hovered() { 1.0 } else { 0.0 }, 0.08);
    if t > 0.01 {
        let base = if resp.is_pointer_button_down_on() {
            p.pressed_bg
        } else {
            p.hover_bg
        };
        let a = (base.a() as f32 * t) as u8;
        let fill = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), a);
        ui.painter_at(rect)
            .rect_filled(rect, CornerRadius::same(4), fill);
    }
    let dy = if resp.is_pointer_button_down_on() {
        1.0
    } else {
        0.0
    };
    ui.painter().galley(
        Pos2::new(
            rect.left() + pad.x,
            rect.center().y - 0.5 * gal.size().y + dy,
        ),
        gal,
        p.text_primary,
    );
    paint_focus_ring(ui, &resp, rect, 4);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), text));
    resp
}

/// Win11 标题栏 caption 按钮（46×36 命中区惯例）：**绝对坐标**命中——标题栏
/// 禁用布局式定位（`new_child` 的 available_width 无限值 / `with_layout` child
/// 不渲染两条老坑），统一 `allocate_rect`。注意 `allocate_rect` 不推进布局光标，
/// 调用方自行 `add_space`。close 位 hover 用 [`palette::Palette::danger_press`]、
/// hover 时文字反白（Win11 close 红惯例），调用方经 `hover_fill`/`is_close` 控制
pub fn caption_button_at(
    ui: &mut Ui,
    rect: Rect,
    glyph: char,
    size: f32,
    hover_fill: Color32,
    is_close: bool,
) -> Response {
    let resp = ui.allocate_rect(rect, Sense::click());
    let p = palette(ui.ctx().theme());
    let painter = ui.painter_at(rect);
    // 按下档优先判定（按下时 hovered 恒真，else-if 顺序会让 pressed 不可达）
    if resp.is_pointer_button_down_on() {
        painter.rect_filled(rect, CornerRadius::ZERO, hover_fill.gamma_multiply(0.6));
    } else if resp.hovered() {
        painter.rect_filled(rect, CornerRadius::ZERO, hover_fill);
    }
    let text_color = if is_close && resp.hovered() {
        p.accent_fg
    } else {
        p.text_primary
    };
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph.to_string(),
        FontId::proportional(size),
        text_color,
    );
    paint_focus_ring(ui, &resp, rect, 0);
    resp.widget_info(|| egui::WidgetInfo::new(egui::Role::Button));
    resp
}

// ---------------------------------------------------------------------------
// 开关 / 分段选择器
// ---------------------------------------------------------------------------

/// Fluent ToggleSwitch：40×20 胶囊 + 12px 圆钮，0.12s 滑动动画；on = accent（蓝）、
/// off = 灰。点击翻转（内部写 `*on` 并 `mark_changed`）。
///
/// off 态 hover = rest（border_focus）加深 14% 黑——两主题同向加深；**不能用
/// hover_bg**（深色下它比 rest 更暗，hover 反而消失，实测踩坑）
pub fn toggle_switch(ui: &mut Ui, on: &mut bool) -> Response {
    let size = Vec2::new(40.0, 20.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let ctx = ui.ctx().clone();
    let p = palette(ctx.theme());
    // 滑动动画：0 → 1（off → on）
    let t = ctx.animate_value_with_time(resp.id, if *on { 1.0 } else { 0.0 }, 0.12);
    let off_bg = if resp.hovered() {
        mix_colors(p.border_focus, Color32::BLACK, 0.14)
    } else {
        p.border_focus
    };
    let bg = mix_colors(off_bg, p.accent, t);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(size.y as u8 / 2), bg);
    let knob_r = 6.0; // 12px 直径
    let knob_x = lerp(
        (rect.left() + 4.0 + knob_r)..=(rect.right() - 4.0 - knob_r),
        t,
    );
    painter.circle_filled(pos2(knob_x, rect.center().y), knob_r, p.accent_fg);
    paint_focus_ring(ui, &resp, rect, 10);
    resp.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::CheckBox,
            ui.is_enabled(),
            *on,
            if *on { "开启" } else { "关闭" },
        )
    });
    resp
}

/// 分段选择器（连体容器）：共享 1px 描边圆角容器 + 内嵌各段（active=accent 丸），
/// 段间 2px；返回被点击段下标。无图标语义的段 `glyph` 传 `None`。
///
/// **不是两颗独立按钮**——中缝留空的独立钮不是 Fluent 分段控件语义（实测审计
/// 修订）。命中区 = 整座容器一次 allocate，手动分段 `ui.interact`（id 后缀 `.with(i)`）
pub fn seg_control(ui: &mut Ui, items: &[(Option<char>, &str)], active: usize) -> Option<usize> {
    let p = palette(ui.ctx().theme());
    let font = FontId::proportional(13.0);
    // 预排各段 galley 定宽（active 色差不影响宽度：字体同号同字号）
    let galleys: Vec<_> = items
        .iter()
        .map(|(glyph, text)| {
            let g = ui
                .painter()
                .layout_no_wrap(text.to_string(), font.clone(), p.text_primary);
            let icon_w = if glyph.is_some() { 13.0 } else { 0.0 };
            let gap = if glyph.is_some() { 4.0 } else { 0.0 };
            (g, icon_w, gap)
        })
        .collect();
    let seg_h = 24.0; // 容器 inner_margin 2 → 总高 28（=控件行 interact_size）
    let mut total_w = 4.0; // 容器内距 2×2
    for (g, icon_w, gap) in &galleys {
        total_w += icon_w + gap + g.size().x + 16.0 + 2.0; // 段内距 8×2 + 段距 2
    }
    total_w -= 2.0; // 末段无段距
    let (rect, container) =
        ui.allocate_exact_size(Vec2::new(total_w, seg_h + 4.0), Sense::hover());
    // 容器底：hover_bg 实底 + 1px 描边（Fluent 分段控件底座）
    ui.painter_at(rect)
        .rect_filled(rect, CornerRadius::same(5), p.hover_bg);
    ui.painter_at(rect).rect_stroke(
        rect,
        CornerRadius::same(5),
        egui::Stroke::new(1.0, p.border_default),
        egui::StrokeKind::Inside,
    );
    // 命中区整座容器逐段划分（allocate_exact_size 一次，手动分段命中）
    let mut clicked = None;
    let mut x = rect.left() + 2.0;
    for (i, ((glyph, text), (g, icon_w, gap))) in items.iter().zip(&galleys).enumerate() {
        let seg_w = icon_w + gap + g.size().x + 16.0;
        let seg_rect = Rect::from_min_size(pos2(x, rect.top() + 2.0), Vec2::new(seg_w, seg_h));
        let seg_resp = ui.interact(seg_rect, container.id.with(i), Sense::click());
        let is_active = i == active;
        let color = if is_active {
            p.accent_fg
        } else {
            p.text_primary
        };
        let (fill, dy) = if is_active {
            if seg_resp.is_pointer_button_down_on() {
                (mix_colors(p.accent, Color32::BLACK, 0.12), 1.0)
            } else if seg_resp.hovered() {
                (mix_colors(p.accent, p.accent_fg, 0.10), 0.0)
            } else {
                (p.accent, 0.0)
            }
        } else if seg_resp.is_pointer_button_down_on() {
            (p.pressed_bg, 1.0)
        } else if seg_resp.hovered() {
            (p.pressed_bg, 0.0)
        } else {
            (Color32::TRANSPARENT, 0.0)
        };
        let draw_rect = seg_rect.translate(Vec2::new(0.0, dy));
        if fill != Color32::TRANSPARENT {
            ui.painter_at(draw_rect)
                .rect_filled(draw_rect, CornerRadius::same(3), fill);
        }
        let cy = draw_rect.center().y - 0.5 * g.size().y;
        let mut tx = draw_rect.left() + 8.0;
        if let Some(gc) = glyph {
            ui.painter().text(
                pos2(tx + icon_w * 0.5, draw_rect.center().y),
                egui::Align2::CENTER_CENTER,
                gc.to_string(),
                font.clone(),
                color,
            );
            tx += icon_w + gap;
        }
        // 逐段重排着色 galley（宽度同号不变）
        let colored = ui
            .painter()
            .layout_no_wrap(text.to_string(), font.clone(), color);
        ui.painter().galley(pos2(tx, cy), colored, p.text_primary);
        if seg_resp.clicked() {
            clicked = Some(i);
        }
        paint_focus_ring(ui, &seg_resp, seg_rect, 3);
        seg_resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::RadioButton, ui.is_enabled(), is_active, *text)
        });
        x += seg_w + 2.0;
    }
    clicked
}

// ---------------------------------------------------------------------------
// 列表行 / 卡片 / 徽章
// ---------------------------------------------------------------------------

/// 卡片容器底（panel_bg 满宽 + 1px 描边 + 圆角 8 + 内距 12，Win11 设置卡片惯例）。
/// 配合 `egui::Frame::from(card_frame(theme)).show(ui, |ui| …)` 使用；卡片内容
/// 常需 `ui.set_min_width(...)` 定宽（流式内容会缩成内容宽）
pub fn card_frame(theme: Theme) -> Frame {
    let p = palette(theme);
    Frame::new()
        .fill(p.panel_bg)
        .stroke(egui::Stroke::new(1.0, p.border_default))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(12))
}

/// 固定列表行（与条目行同壳的通用行）：34px、全宽、hover 底、圆角 6、左缘内缩 10、
/// 图标 13、选中态 = 淡 accent 底 + 左缘 3px accent 条（Win11 ListView 规范，
/// §5 控件规格）。行点击 = 选中由调用方按 `resp.clicked()` 处理
pub fn fixed_list_row(ui: &mut Ui, glyph: char, text: &str, selected: bool) -> Response {
    let p = palette(ui.ctx().theme());
    let row_h = 34.0;
    let row_w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(row_w, row_h), Sense::click());
    if selected || resp.hovered() {
        ui.painter_at(rect).rect_filled(
            rect,
            CornerRadius::same(6),
            if selected { p.selected_bg } else { p.hover_bg },
        );
    }
    if selected {
        let bar_y0 = rect.top() + 4.0;
        let bar_y1 = rect.bottom() - 4.0;
        ui.painter_at(rect).rect_filled(
            Rect::from_min_max(
                pos2(rect.left() + 3.0, bar_y0),
                pos2(rect.left() + 6.0, bar_y1),
            ),
            CornerRadius::same(2),
            p.accent,
        );
    }
    let mut content = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    content.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(icon_text(glyph, 13.0).color(p.text_secondary));
        ui.label(RichText::new(text).size(14.0).color(p.text_primary));
    });
    paint_focus_ring(ui, &resp, rect, 6);
    resp
}

/// 胶囊小徽章（faint_bg + 1px 描边 + 圆角 4，11px 次要色文字）：状态标注
/// （「只读」等），subtle 不喧宾夺主
pub fn badge(ui: &mut Ui, text: &str) {
    let p = palette(ui.ctx().theme());
    Frame::new()
        .fill(p.faint_bg)
        .stroke(egui::Stroke::new(1.0, p.border_default))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).color(p.text_secondary));
        });
}

// ---------------------------------------------------------------------------
// 焦点环
// ---------------------------------------------------------------------------

/// 键盘焦点环：Tab 聚焦的自绘控件画 1.5px accent 圆角描边——Space/Enter 实际可
/// 触发（`Sense::click` 含 FOCUSABLE），无环则焦点全隐形。所有自绘控件收尾必调
pub fn paint_focus_ring(ui: &Ui, resp: &Response, rect: Rect, radius: u8) {
    if resp.has_focus() {
        ui.painter_at(rect).rect_stroke(
            rect,
            CornerRadius::same(radius),
            egui::Stroke::new(1.5, palette(ui.ctx().theme()).accent),
            egui::StrokeKind::Inside,
        );
    }
}

// ---------------------------------------------------------------------------
// 布局 helper（约定封装，坑注随迁）
// ---------------------------------------------------------------------------

/// 居中 Modal + 内容宽度「min/max 双夹」。
///
/// 坑（实测封装）：`egui::Modal` 是 Area——内容 ui 的 `available_width()` =
/// 全屏未收敛，只设 `set_min_width` 会被首帧 Area 默认 600 宽**锁死**：卡片/RTL
/// 行会溢出弹窗、纯内容卡缩成内容宽。双夹后内容闭包内直接布局即可。
///
/// `id` 必须逐帧稳定（`Id::unique("xxx")` 是按 source 的确定性哈希，天然稳定；
/// 勿引入逐次递增式 id），否则打断「按下帧→抬起帧」的点击配对。
///
/// # 示例
///
/// ```text
/// let res = show_modal(ui.ctx(), Id::unique("confirm"), 320.0, |ui| {
///     ui.label("确认删除？");
/// });
/// if res.should_close() { /* Esc / 点外部 / ✕ */ }
/// ```
pub fn show_modal<T>(
    ctx: &Context,
    id: impl Into<Id>,
    width: f32,
    content: impl FnOnce(&mut Ui) -> T,
) -> ModalResponse<T> {
    egui::Modal::new(id.into()).show(ctx, |ui| {
        ui.set_min_width(width);
        ui.set_max_width(width);
        content(ui)
    })
}

/// 右到左一行式布局（工具行/弹窗底部按钮行的约定封装）。
///
/// 坑（实测钉死）：`Layout::right_to_left(align)` 的参数是 **cross_align（垂直
/// 对齐）**——传 `Align::Center` 会让行在「剩余可用高度」（可能是整个面板）里
/// 垂直居中，症状即标题行浮在面板正中、弹窗各行四散。一行式 RTL 行一律垂直
/// TOP（本函数钉死，勿改参数）；行内控件错位用间距微调，不用 Center 兜底。
pub fn rtl_row<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), content)
        .inner
}
