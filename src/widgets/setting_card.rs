//! Fluent SettingCard（设置卡；规格：迭代 change 10-ui.md 权威表，正典回写归
//! docs/dev/components/setting-card.md 文档阶段）。
//!
//! Windows 11 设置应用形态（Windows Community Toolkit SettingsCard 官方规范
//! 直译）：左图标 + Header/Description 双行文本列 + 右侧动作区（闭包槽）+
//! 可点击态右缘箭头。双形态一函数：`clickable` = 官方 IsClickEnabled 直译
//! ——false 静态形态（无 hover/pressed 档、不进 Tab 链），true 可点击形态
//! （hover/pressed 档 + Enter/Space 提交 + 焦点环）。宽度不足
//! [`SETTINGS_CARD_WRAP_THRESHOLD`] 时动作区换向到文本行下方（行距
//! [`SETTINGS_CARD_WRAP_SPACING`]），不足 [`SETTINGS_CARD_WRAP_NO_ICON_THRESHOLD`]
//! 再折叠左图标（官方 ControlSizeTrigger 双阈值直译）。
//!
//! 坑注（三轮设计 review + 实现期核实的机制结论，随实现留档）：
//!
//! - **官方 ActionIcon 字形是 E974**（`SettingsCard.cs` 构造器直引
//!   `"\ue974"`）——E76C 是 ChevronRight 小箭头、E970 是 ChevronRightSmall，
//!   勿按记忆 E76C 误引（icons.rs 同口径）
//! - **换向态官方模板三裁定**（RightWrapped/RightWrappedNoIcon 态直译）：
//!   行 1 文本列右沟 24 回收为 0（HeaderPanel.Margin=0）；行 2 Content 对齐
//!   文本列左缘（Grid 行 2 Column=1 + HorizontalContentAlignment=Left）且
//!   区域右界收 ActionIcon 区（可点击收 14+13、静态只收 padding——宽内容
//!   不压右缘箭头）；ActionIcon 不落行 2，跨两行贴右缘全卡高垂直居中
//!   （Grid.RowSpan="2" 直译）
//! - **文本列换行宽预算**（r1-I2）：横排 = available − padding×2 − 图标区 −
//!   右沟 24 − Content 预算 120（`SETTINGS_CARD_CONTENT_MIN_WIDTH` 语义复用）
//!   − ActionIcon 区；换向态行 1 同式（右沟回收 0、无 Content 区）；下限
//!   clamp 0。溢出策略：文本列按预算钉死不随 Content 实宽压缩；Content 实宽
//!   超预算 120 右对齐锚定向左侵入右沟、仍超则与文本列视觉重叠——官方 Grid
//!   星形列自适应两遍测量本库无对应机制，归调用方自管
//! - **恒高 68 与居中位**：官方 MinHeight 直译，单行/双行横排文本都恒高
//!   （本库行高 16 双行 32 + padding 32 = 64 < 68，文本居中位偏上 ≈2px 属
//!   预期形态，combo 同族坑注——勿按 bug 修）；换向态总高 =
//!   max(MIN_HEIGHT, padding×2 + 行 1 实高 + 行距 + 行 2 实高)（官方 MinHeight
//!   挂模板根、`*` 行取内容实高吸收富余）
//! - **静态态无名本体构造**（实现期核实项结论）：egui 0.38
//!   `response.rs:1050` fill_accesskit_node_from_widget_info 对空串 label 显式
//!   `filter(|label| !label.is_empty())`——`WidgetInfo::labeled(Role::Group,
//!   enabled, "")` 产生**无名**节点，与 `WidgetInfo::new(Role::Group)` 产物
//!   一致；取 labeled 形式是为让 enabled 槽传 `ui.is_enabled()`（`new` 硬编码
//!   enabled=true，丢失禁用态）
//! - **本体注册序先于 Content 闭包控件**（hit-test 隔离前提，r2-M6）：同 id
//!   二次 interact 回填全卡矩形（WidgetRects 同 id 合并 rect last-wins、注册
//!   序保首次——egui widget_rect.rs insert 实读）；禁止流后首挂可点击本体
//!   （注册序落后成最上层 click 命中会吞 Content 点击）
//! - **Content 槽样式隔离**：闭包包子 Ui（scope_builder）执行——直接 style_mut
//!   落外层 ui 即样式泄漏（InfoBar r3-m4 先例）
//! - **官方 SetAccessibleContentName**（Content 槽内控件自动挂 Header 名）egui
//!   无挂点——调用方自管；HeaderIcon/ActionIcon 手绘无 a11y 节点（官方
//!   AutomationProperties.AccessibilityView="Raw" 直译）
//! - header 必填收敛（官方 Header 可空、实用上主语义）；disabled 形态不做
//!   （决策 9）；ActionIconToolTip / IsActionIconVisible=false 形态不做
//!   （恒显示逻辑收敛，决策 7）；RTL 镜像不做（家族口径）
//! - `Option<impl Trait>` 实参 `None` 需 turbofish 类型标注
//!   （`None::<&str>` / `None::<fn(&mut Ui)>`）——推断限制（E0283），doc
//!   注释已注明

use egui::{
    Align, Color32, CornerRadius, Direction, Id, Layout, Margin, Rect, Response, Role, Sense,
    Shape, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, UiBuilder, Vec2, WidgetInfo,
    WidgetText, pos2, vec2,
};
use std::ops::RangeInclusive;

use super::button::{filled_button, standard_button};
use super::combo_box::combo_box;
use super::hyperlink_button::hyperlink_button;
use super::slider::slider_stepped;
use super::toggle_switch::toggle_switch;
use super::typography::label_body;
use crate::icons;
use crate::palette::{mix_colors, palette};
use crate::spec::{ANIM_FADE_SECS, CORNER_CONTROL};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 本体最小宽 148px（官方 `SettingsCardMinWidth`；宽度恒整行撑满，本值只作
/// 极窄窗兜底——横向溢出属预期）
pub const SETTINGS_CARD_MIN_WIDTH: f32 = 148.0;
/// 本体最小高 68px（官方 `SettingsCardMinHeight`；横排恒等，换向态取内容
/// 自然高与本值的 max）
pub const SETTINGS_CARD_MIN_HEIGHT: f32 = 68.0;
/// 内距 16 四向（官方 `SettingsCardPadding` "16,16,16,16"）
pub const SETTINGS_CARD_PADDING: Margin = Margin::same(16);
/// 左图标最大尺寸 20px（官方 `SettingsCardHeaderIconMaxSize`；字形字号与
/// 布局 cell 上限同源）
pub const SETTINGS_CARD_HEADER_ICON_MAX_SIZE: f32 = 20.0;
/// 左图标外边距（官方 `SettingsCardHeaderIconMargin` "2,0,20,0"；右沟 20
/// 到文本列）
pub const SETTINGS_CARD_HEADER_ICON_MARGIN: Margin = Margin {
    left: 2,
    right: 20,
    top: 0,
    bottom: 0,
};
/// 右缘箭头最大尺寸 13px（官方 `SettingsCardActionIconMaxSize`；Viewbox
/// 13×13 直译）
pub const SETTINGS_CARD_ACTION_ICON_MAX_SIZE: f32 = 13.0;
/// 右缘箭头外边距（官方 `SettingsCardActionIconMargin` "14,0,0,0"；
/// Content 区→箭头唯一沟）
pub const SETTINGS_CARD_ACTION_ICON_MARGIN: Margin = Margin {
    left: 14,
    right: 0,
    top: 0,
    bottom: 0,
};
/// Content 区最小宽 120px（官方 `SettingsCardContentMinWidth`；语义复用为
/// 横排文本列换行宽预算的 Content 预算，实际最小宽归闭包内控件自守——官方
/// 重刷 ComboBox/Slider/TextBox MinWidth 是内容控件属性非卡片属性）
pub const SETTINGS_CARD_CONTENT_MIN_WIDTH: f32 = 120.0;
/// 文本列右沟 24px（官方 HeaderPanel Margin "0,0,24,0"；换向态回收为 0）
pub const SETTINGS_CARD_TEXT_RIGHT_GAP: f32 = 24.0;
/// 换向行距 8px（官方 `SettingsCardVerticalHeaderContentSpacing`）
pub const SETTINGS_CARD_WRAP_SPACING: f32 = 8.0;
/// 换向阈值：available 低于此宽 Content 换到行 2（官方
/// `SettingsCardWrapThreshold`；严格小于——官方模板注释 "less than" 直译）
pub const SETTINGS_CARD_WRAP_THRESHOLD: f32 = 476.0;
/// 折图标阈值：available 低于此宽再折叠左图标（官方
/// `SettingsCardWrapNoIconThreshold`；严格小于同上）
pub const SETTINGS_CARD_WRAP_NO_ICON_THRESHOLD: f32 = 286.0;

/// 本体节点 id salt（由 `next_auto_id` 派生——裸 next_auto_id 撞号会吞
/// a11y 节点，InfoBar 先例；换向态本体 interact 显式 id 用）
const BODY_ID_SALT: &str = "fluent2_setting_card_body";
/// header 段节点 id salt（仅静态态注册）
const HEADER_ID_SALT: &str = "fluent2_setting_card_header";
/// description 段节点 id salt（两态都注册）
const DESC_ID_SALT: &str = "fluent2_setting_card_description";
/// hover/pressed 底色淡入动画 id salt（per-card——animate_value_with_time）
const FADE_ID_SALT: &str = "fluent2_setting_card_fade";

/// Fluent 设置卡（Windows 11 设置应用形态，Windows Community Toolkit
/// SettingsCard 官方规范直译）：左图标、Header/Description 双行文本列、
/// 右侧动作区（闭包槽）与可点击态右缘箭头。`clickable` = 官方
/// IsClickEnabled 直译——false 静态形态（无 hover/pressed 档、不进
/// Tab 链），true 可点击形态（hover/pressed 档 + Enter/Space 提交 +
/// 焦点环）；返回本体 `Response`（可点击态消费 `clicked()`，静态态
/// 恒 false）。宽度不足 476 时动作区换向到文本行下方（行距 8），
/// 不足 286 再折叠左图标（官方 ControlSizeTrigger 双阈值直译）。
///
/// `Option<impl Trait>` 推断限制：`None` 实参需类型标注——
/// `None::<&str>`（description）与 `None::<fn(&mut Ui)>`（content）；
/// `Some(..)` 无需标注。
///
/// Content 闭包内控件独立交互（点击不触发本体 `clicked()`）；闭包内
/// Response 不上浮（调用方闭包内自行消费，InfoBar action 同口径）。
pub fn settings_card(
    ui: &mut Ui,
    clickable: bool,
    header: impl Into<WidgetText>,
    description: Option<impl Into<WidgetText>>,
    header_icon: Option<char>,
    content: Option<impl FnOnce(&mut Ui)>,
) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    // id 预查（peek 不消费——InfoBar 先例）：本体与各段节点全部由同一基值
    // 加盐派生，杜绝撞号吞 a11y 节点
    let id_base = ui.next_auto_id();
    let body_id = id_base.with(BODY_ID_SALT);
    let header_id = id_base.with(HEADER_ID_SALT);
    let desc_id = id_base.with(DESC_ID_SALT);
    let fade_id = id_base.with(FADE_ID_SALT);

    let header_text: WidgetText = header.into();
    let header_label = header_text.text().to_string();
    let desc_text: Option<WidgetText> = description.map(Into::into);
    let desc_label = desc_text.as_ref().map(|t| t.text().to_string());

    let sense = if clickable {
        Sense::click() // 自带 FOCUSABLE：Tab 可聚焦（官方 IsTabStop=true 直译）
    } else {
        Sense::hover() // 不进焦点链（官方 IsTabStop=false 直译）
    };

    let available = ui.available_width();
    let width = available.max(SETTINGS_CARD_MIN_WIDTH);
    let wrapped = available < SETTINGS_CARD_WRAP_THRESHOLD;
    let fold_icon = available < SETTINGS_CARD_WRAP_NO_ICON_THRESHOLD;

    // 左图标：字形 galley（HEADER_ICON_MAX_SIZE 作字号）+ 布局 cell（Viewbox
    // MaxSize 直译——实际字形尺寸 clamp 到上限）
    let icon_galley = header_icon.map(|code| {
        let glyph: WidgetText = icons::icon_text(code, SETTINGS_CARD_HEADER_ICON_MAX_SIZE).into();
        glyph.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        )
    });
    let icon_cell = icon_galley.as_ref().map(|g| {
        vec2(
            g.size().x.min(SETTINGS_CARD_HEADER_ICON_MAX_SIZE),
            g.size().y.min(SETTINGS_CARD_HEADER_ICON_MAX_SIZE),
        )
    });
    let icon_present = icon_cell.is_some() && !fold_icon;
    let icon_area = if icon_present {
        SETTINGS_CARD_HEADER_ICON_MARGIN.left as f32
            + icon_cell.unwrap().x
            + SETTINGS_CARD_HEADER_ICON_MARGIN.right as f32
    } else {
        0.0
    };
    // ActionIcon 区 = margin left 14 + 箭头 13（r1-M4 勘误口径：唯一沟）
    let action_area = if clickable {
        SETTINGS_CARD_ACTION_ICON_MARGIN.left as f32 + SETTINGS_CARD_ACTION_ICON_MAX_SIZE
    } else {
        0.0
    };

    // 文本列换行宽预算（10-ui 预算式钉死；下限 clamp 0——r2-M4）
    let wrap_width = if wrapped {
        // 换向态行 1：右沟 24 回收 0、无 Content 区（官方 HeaderPanel
        // Margin=0 直译）
        (available
            - SETTINGS_CARD_PADDING.left as f32
            - SETTINGS_CARD_PADDING.right as f32
            - icon_area
            - action_area)
            .max(0.0)
    } else {
        // 横排：available − padding×2 − 图标区 − 右沟 24 − Content 预算
        // 120（CONTENT_MIN_WIDTH 语义复用）− ActionIcon 区
        (available
            - SETTINGS_CARD_PADDING.left as f32
            - SETTINGS_CARD_PADDING.right as f32
            - icon_area
            - SETTINGS_CARD_TEXT_RIGHT_GAP
            - SETTINGS_CARD_CONTENT_MIN_WIDTH
            - action_area)
            .max(0.0)
    };

    // 文本列 galley（Header 14px Body / Description 12px Small，自动换行
    // ——官方 TextWrapping=Wrap 直译）
    let header_galley =
        header_text
            .clone()
            .into_galley(ui, Some(TextWrapMode::Wrap), wrap_width, TextStyle::Body);
    let desc_galley = desc_text
        .map(|t| t.into_galley(ui, Some(TextWrapMode::Wrap), wrap_width, TextStyle::Small));
    let col_w = header_galley
        .size()
        .x
        .max(desc_galley.as_ref().map_or(0.0, |g| g.size().x));
    let col_h = header_galley.size().y + desc_galley.as_ref().map_or(0.0, |g| g.size().y);

    if !wrapped {
        // ---- 横排：图标? + 文本列(+右沟 24) + Content(右对齐) + ActionIcon?
        //      单行，恒高 68，文本垂直居中 ----
        let (rect, body) = ui.allocate_exact_size(vec2(width, SETTINGS_CARD_MIN_HEIGHT), sense);
        body.widget_info(|| body_widget_info(clickable, enabled, header_label.clone()));

        let center_y = rect.center().y;
        let col_left = rect.left() + SETTINGS_CARD_PADDING.left as f32 + icon_area;
        let col_top = center_y - col_h * 0.5;
        let header_rect = Rect::from_min_size(pos2(col_left, col_top), header_galley.size());
        let desc_rect = desc_galley.as_ref().map(|g| {
            Rect::from_min_size(pos2(col_left, col_top + header_galley.size().y), g.size())
        });

        // 段级 a11y 节点（静态 header；description 两态都设——hover 级不抢
        // 命中 + 加盐 id，InfoBar 段级先例全套）
        register_segments(
            ui,
            clickable,
            enabled,
            &header_label,
            desc_label.as_deref(),
            header_id,
            desc_id,
            header_rect,
            desc_rect,
        );

        if ui.is_rect_visible(rect) {
            let hovered = clickable && enabled && body.hovered();
            let pressed = clickable && enabled && body.is_pointer_button_down_on();
            let painter = ui.painter();
            // 四档色面（底/边框——官方 BackgroundTransition 83ms 淡入 =
            // ANIM_FADE_SECS；边框恒 border_default——3px elevation 渐变收敛
            // 同 combo 坑注）
            let fill = tristate_fill(
                ui,
                fade_id,
                clickable,
                hovered,
                pressed,
                p.panel_bg,
                p.hover_bg,
                p.pressed_bg,
            );
            painter.rect_filled(rect, CornerRadius::same(CORNER_CONTROL), fill);
            painter.rect_stroke(
                rect,
                CornerRadius::same(CORNER_CONTROL),
                Stroke::new(1.0, p.border_default),
                StrokeKind::Inside,
            );

            // 前景档（官方 PointerOver 恒 Primary / Pressed 三 presenter 退
            // Secondary 直译；Description 官方恒 Secondary 不随态变）
            let header_color = if pressed {
                p.text_secondary
            } else {
                p.text_primary
            };
            let icon_color = if pressed {
                p.text_secondary
            } else {
                p.text_primary
            };

            // 左图标（字形在 20 上限 cell 内居中；前景随卡片前景档）
            if icon_present {
                let (g, cell) = (icon_galley.unwrap(), icon_cell.unwrap());
                let cell_rect = Rect::from_min_size(
                    pos2(
                        rect.left()
                            + SETTINGS_CARD_PADDING.left as f32
                            + SETTINGS_CARD_HEADER_ICON_MARGIN.left as f32,
                        center_y - cell.y * 0.5,
                    ),
                    cell,
                );
                painter.galley(
                    pos2(
                        cell_rect.center().x - g.size().x * 0.5,
                        cell_rect.center().y - g.size().y * 0.5,
                    ),
                    g,
                    icon_color,
                );
            }
            painter.galley(header_rect.min, header_galley, header_color);
            if let Some(dr) = &desc_rect {
                painter.galley(dr.min, desc_galley.clone().unwrap(), p.text_secondary);
            }

            // 右缘箭头（仅可点击态；13 上限 cell 贴右缘垂直居中；官方
            // Pressed 态只 retarget 三 presenter——箭头不退档，r1-M2）
            if clickable {
                let glyph: WidgetText = icons::icon_text(
                    icons::icon::CHEVRON_RIGHT_MED,
                    SETTINGS_CARD_ACTION_ICON_MAX_SIZE,
                )
                .into();
                let gg = glyph.into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextStyle::Body,
                );
                let cell_w = gg.size().x.min(SETTINGS_CARD_ACTION_ICON_MAX_SIZE);
                let cell_h = gg.size().y.min(SETTINGS_CARD_ACTION_ICON_MAX_SIZE);
                let cell_rect = Rect::from_min_size(
                    pos2(
                        rect.right() - SETTINGS_CARD_PADDING.right as f32 - cell_w,
                        center_y - cell_h * 0.5,
                    ),
                    vec2(cell_w, cell_h),
                );
                painter.galley(
                    pos2(
                        cell_rect.center().x - gg.size().x * 0.5,
                        cell_rect.center().y - gg.size().y * 0.5,
                    ),
                    gg,
                    p.text_primary,
                );
            }

            // 焦点环（家族化 Outside accent——官方 UseSystemFocusVisuals 口径；
            // 仅可点击态）
            if clickable && body.has_focus() {
                crate::paint_focus_ring(ui, &body, rect, CORNER_CONTROL);
            }
        }

        // Content 区（右对齐锚定反推：bar.right − padding − ActionIcon 区，
        // r1-M4 勘误口径；左界 = 文本列右缘 + 右沟 24——Content 实宽超预算
        // 右对齐锚定向左侵入右沟，归调用方自管）。闭包子 Ui 执行（样式隔离
        // InfoBar r3-m4 先例）+ right_to_left(Center) 右贴锚、实宽左向生长、
        // 68 高内垂直居中
        if let Some(action) = content {
            let content_right = rect.right() - SETTINGS_CARD_PADDING.right as f32 - action_area;
            let region_left = (col_left + col_w + SETTINGS_CARD_TEXT_RIGHT_GAP).min(content_right);
            let region = Rect::from_min_max(
                pos2(region_left, rect.top()),
                pos2(content_right.max(region_left), rect.bottom()),
            );
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(region)
                    .layout(Layout::right_to_left(Align::Center)),
                |ui| action(ui),
            );
        }

        body
    } else {
        // ---- 换向：行 1 = 图标? + 文本列（右沟回收 0）· 行 2 = Content
        //      （行距 8，对齐文本列左缘）· ActionIcon 跨两行贴右缘 ----
        // 背景/描边占位（Shape::Noop 占插入序，Frame::show 同手法）——内容流
        // 渲染完按实际范围回填（InfoBar 纵排先例）
        let bg_shape_idx = ui.painter().add(Shape::Noop);
        let border_shape_idx = ui.painter().add(Shape::Noop);

        // 本体先挂（占位矩形最小高 68；流后二次 interact 回填全卡矩形——同 id
        // 合并 rect last-wins、注册序保首次，本体注册序仍在闭包控件前，r2-M6）
        let placeholder =
            Rect::from_min_size(ui.cursor().min, vec2(width, SETTINGS_CARD_MIN_HEIGHT));
        let body_first = ui.interact(placeholder, body_id, sense);
        body_first.widget_info(|| body_widget_info(clickable, enabled, header_label.clone()));
        let visible = ui.is_rect_visible(placeholder);

        let flow = ui.scope_builder(
            UiBuilder::new().layout(Layout::top_down(Align::LEFT)),
            |ui| {
                // 流内行距全由规格间距组精确承担（egui 默认 item_spacing 8 不入数；
                // InfoBar 纵排先例；外层不受影响——隔离在子 Ui 内）
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let x0 = ui.cursor().left();
                let y0 = ui.cursor().top();
                ui.add_space(SETTINGS_CARD_PADDING.top as f32);
                let line1_top = ui.cursor().top();
                let icon_h = if icon_present {
                    icon_cell.unwrap().y
                } else {
                    0.0
                };
                let line1_h = col_h.max(icon_h);
                let col_left = x0 + SETTINGS_CARD_PADDING.left as f32 + icon_area;
                let col_top = line1_top + (line1_h - col_h) * 0.5;
                let header_rect =
                    Rect::from_min_size(pos2(col_left, col_top), header_galley.size());
                let desc_rect = desc_galley.as_ref().map(|g| {
                    Rect::from_min_size(pos2(col_left, col_top + header_galley.size().y), g.size())
                });

                register_segments(
                    ui,
                    clickable,
                    enabled,
                    &header_label,
                    desc_label.as_deref(),
                    header_id,
                    desc_id,
                    header_rect,
                    desc_rect,
                );

                // 交互态（帧级标志——同一 id 两次 interact 取值一致；前景只有
                // pressed 退档，hover 不变档——底色淡入在流后 tristate_fill 统一算）
                let pressed = clickable && enabled && body_first.is_pointer_button_down_on();
                let header_color = if pressed {
                    p.text_secondary
                } else {
                    p.text_primary
                };
                let icon_color = if pressed {
                    p.text_secondary
                } else {
                    p.text_primary
                };

                if visible {
                    let painter = ui.painter();
                    // 左图标（cell 在行 1 实高带内垂直居中）
                    if icon_present {
                        let (g, cell) = (icon_galley.unwrap(), icon_cell.unwrap());
                        let cell_rect = Rect::from_min_size(
                            pos2(
                                x0 + SETTINGS_CARD_PADDING.left as f32
                                    + SETTINGS_CARD_HEADER_ICON_MARGIN.left as f32,
                                line1_top + (line1_h - cell.y) * 0.5,
                            ),
                            cell,
                        );
                        painter.galley(
                            pos2(
                                cell_rect.center().x - g.size().x * 0.5,
                                cell_rect.center().y - g.size().y * 0.5,
                            ),
                            g,
                            icon_color,
                        );
                    }
                    painter.galley(header_rect.min, header_galley, header_color);
                    if let Some(dr) = &desc_rect {
                        painter.galley(dr.min, desc_galley.clone().unwrap(), p.text_secondary);
                    }
                }
                ui.add_space(line1_h);

                // 行 2 Content（行距 8；对齐文本列左缘——官方 HorizontalContentAlignment
                // =Left 直译；区域右界 = 卡右 − padding − ActionIcon 区，宽内容
                // 不压右缘箭头，r2-M7）
                if content.is_some() {
                    ui.add_space(SETTINGS_CARD_WRAP_SPACING);
                }
                if let Some(action) = content {
                    let right_bound = x0 + width - SETTINGS_CARD_PADDING.right as f32 - action_area;
                    let region = Rect::from_min_max(
                        pos2(col_left.min(right_bound.max(col_left)), ui.cursor().top()),
                        pos2(right_bound.max(col_left), ui.max_rect().bottom()),
                    );
                    ui.scope_builder(
                        UiBuilder::new()
                            .max_rect(region)
                            .layout(Layout::left_to_right(Align::Min)),
                        |ui| action(ui),
                    );
                }
                ui.add_space(SETTINGS_CARD_PADDING.bottom as f32);
                // 流不足最小高时补足差值（本体恒 ≥ 68——占布局也要算全卡高，
                // 防后继控件与卡底重叠；内容自然高超 68 时零差值不消费）
                let consumed = ui.cursor().top() - y0;
                let shortfall = SETTINGS_CARD_MIN_HEIGHT - consumed;
                if shortfall > 0.0 {
                    ui.add_space(shortfall);
                }
            },
        );

        // 全卡矩形（r2-I1 官方直译：max(MIN_HEIGHT, padding×2 + 行 1 实高 +
        // 行距 + 行 2 实高)——流范围已含 padding×2 与行距）
        let flow_rect = flow.response.rect;
        let card = Rect::from_min_max(
            pos2(flow_rect.left(), flow_rect.top()),
            pos2(
                flow_rect.left() + width,
                (flow_rect.top() + SETTINGS_CARD_MIN_HEIGHT).max(flow_rect.bottom()),
            ),
        );

        // 本体二次 interact（同 id：rect last-wins 回填全卡矩形；帧级交互标志
        // 两次取值一致，本函数返回此权威 Response）
        let body = ui.interact(card, body_id, sense);
        body.widget_info(|| body_widget_info(clickable, enabled, header_label.clone()));

        // 底色 + 描边回填（先于内容插入序——内容画在底色之上）
        let fill = tristate_fill(
            ui,
            fade_id,
            clickable,
            clickable && enabled && body.hovered(),
            clickable && enabled && body.is_pointer_button_down_on(),
            p.panel_bg,
            p.hover_bg,
            p.pressed_bg,
        );
        let painter = ui.painter();
        painter.set(
            bg_shape_idx,
            Shape::rect_filled(card, CornerRadius::same(CORNER_CONTROL), fill),
        );
        painter.set(
            border_shape_idx,
            Shape::rect_stroke(
                card,
                CornerRadius::same(CORNER_CONTROL),
                Stroke::new(1.0, p.border_default),
                StrokeKind::Inside,
            ),
        );

        // 右缘箭头（跨两行贴右缘全卡高垂直居中——官方 Grid.RowSpan="2" 直译，
        // margin left 14 已折入 action_area）
        if clickable && visible {
            let glyph: WidgetText = icons::icon_text(
                icons::icon::CHEVRON_RIGHT_MED,
                SETTINGS_CARD_ACTION_ICON_MAX_SIZE,
            )
            .into();
            let gg = glyph.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            let cell_w = gg.size().x.min(SETTINGS_CARD_ACTION_ICON_MAX_SIZE);
            let cell_h = gg.size().y.min(SETTINGS_CARD_ACTION_ICON_MAX_SIZE);
            let cell_rect = Rect::from_min_size(
                pos2(
                    card.right() - SETTINGS_CARD_PADDING.right as f32 - cell_w,
                    card.center().y - cell_h * 0.5,
                ),
                vec2(cell_w, cell_h),
            );
            painter.galley(
                pos2(
                    cell_rect.center().x - gg.size().x * 0.5,
                    cell_rect.center().y - gg.size().y * 0.5,
                ),
                gg,
                p.text_primary,
            );

            // 焦点环（仅可点击态）
            if body.has_focus() {
                crate::paint_focus_ring(ui, &body, card, CORNER_CONTROL);
            }
        }

        body
    }
}

/// 本体 a11y 信息（决策 11 双形态分流）：可点击 = Role::Button + label =
/// Header 文本（官方 GetNameCore 直译）；静态 = Role::Group 无名（空串 label
/// 被 egui filter 掉——见模块坑注，enabled 槽仍传 ui.is_enabled()）。
fn body_widget_info(clickable: bool, enabled: bool, header_label: String) -> WidgetInfo {
    if clickable {
        WidgetInfo::labeled(Role::Button, enabled, header_label)
    } else {
        WidgetInfo::labeled(Role::Group, enabled, "")
    }
}

/// 段级 a11y 节点（横排/换向两分支共用）：header 段仅静态态注册（可点击态
/// 本体 label = Header 文本，撞名规避——kittest label 双匹配 panic 坑，
/// 决策 11）；description 段两态都注册（官方 Description presenter 不标 Raw
/// 仍可达直译）。hover 级不抢命中（InfoBar 段级先例）。
#[allow(clippy::too_many_arguments)]
fn register_segments(
    ui: &Ui,
    clickable: bool,
    enabled: bool,
    header_label: &str,
    desc_label: Option<&str>,
    header_id: Id,
    desc_id: Id,
    header_rect: Rect,
    desc_rect: Option<Rect>,
) {
    if !clickable {
        ui.interact(header_rect, header_id, Sense::hover())
            .widget_info(|| WidgetInfo::labeled(Role::Label, enabled, header_label.to_string()));
    }
    if let Some(dr) = desc_rect {
        ui.interact(dr, desc_id, Sense::hover()).widget_info(|| {
            WidgetInfo::labeled(
                Role::Label,
                enabled,
                desc_label.unwrap_or_default().to_string(),
            )
        });
    }
}

/// 三态底色淡入（rest→hover→pressed；`enabled=false` 早退返 `rest`）——
/// **档正源 = 设置卡本体**：hover 与 pressed 底切换同走
/// ANIM_FADE_SECS 淡入（官方 BackgroundTransition 83ms 挂模板根、两态
/// 底色变更同过渡——r2-M3 钉死），动画值 0→1 rest→hover、1→2
/// hover→pressed。setting_expander 的 header 行（官方
/// ExpanderHeaderBackground 系同锚 83ms）与子项复用本档——出处同型
/// 不同源、数值恰合（`use super::setting_card::tristate_fill` 引用，
/// 晋升先例 number_box→text_edit）；card 地基同函数消费卡档三色
/// （card_bg/card_hover/card_pressed——CS-6 泛化三色显式传入，同插值
/// 公式与 ANIM_FADE_SECS 同锚）。kittest run() 跑到动画收敛——
/// 快照终态色确定。
#[allow(clippy::too_many_arguments)]
pub(crate) fn tristate_fill(
    ui: &Ui,
    fade_id: Id,
    enabled: bool,
    hovered: bool,
    pressed: bool,
    rest: Color32,
    hover: Color32,
    pressed_fill: Color32,
) -> Color32 {
    if !enabled {
        return rest;
    }
    let target = if pressed {
        2.0
    } else if hovered {
        1.0
    } else {
        0.0
    };
    let t = ui
        .ctx()
        .animate_value_with_time(fade_id, target, ANIM_FADE_SECS);
    if t <= 1.0 {
        mix_colors(rest, hover, t.clamp(0.0, 1.0))
    } else {
        mix_colors(hover, pressed_fill, (t - 1.0).clamp(0.0, 1.0))
    }
}

// ---------------------------------------------------------------------------
// 预装档设置卡六组装函数（迭代㉖——qfw 五件便捷封装层对位：官方无独立
// 「预装卡」控件，五件 = 官方 SettingsCard 静态形态 + Content 槽装现役
// 控件的组装糖；规格真源 docs/dev/components/preset-setting-cards.md）
// ---------------------------------------------------------------------------

/// 值标签与滑块的间隙 6px（qfw RangeSettingCard 布局间距直译——本迭代
/// 唯一新增常量，住 setting_card.rs 旁合规）
pub const RANGE_VALUE_LABEL_SPACING: f32 = 6.0;

/// 组装内核（六件共用——PC-1 家族内聚）：静态卡
/// `settings_card(clickable=false)` + content 闭包脚手架；内件 Response
/// 经 Option 上浮——「闭包内 Response 不上浮」的现役面在组装层收口为
/// 唯一合法上浮通道（返回内件 Response，PC-2）。
fn preset_card(
    ui: &mut Ui,
    header: impl Into<WidgetText>,
    description: Option<impl Into<WidgetText>>,
    header_icon: Option<char>,
    content: impl FnOnce(&mut Ui) -> Response,
) -> Response {
    let mut inner: Option<Response> = None;
    // HRTB 传播 workaround：content 先擦除为 Box<dyn FnOnce>（tests/
    // setting_card.rs ContentFn 先例同型）——「impl FnOnce 捕获进闭包再
    // 传泛型参数」的嵌套传播 rustc 推不动（implementation of FnOnce is
    // not general enough），擦除为具体 Box 后外层闭包 HRTB 成立
    let content: Box<dyn FnOnce(&mut Ui) -> Response + '_> = Box::new(content);
    let body = settings_card(
        ui,
        false,
        header,
        description,
        header_icon,
        Some(|ui: &mut Ui| {
            inner = Some(content(ui));
        }),
    );
    // content 闭包横排/换向两分支必执行（settings_card 现役面）——
    // unwrap_or 本体兜底纯防御
    inner.unwrap_or(body)
}

/// 开关预装卡（qfw SwitchSettingCard 对位）：静态设置卡 + 右槽纯开关
/// [`toggle_switch`]。
///
/// **无伴随文本**（PC-3——官方卡内 ToggleSwitch 是紧凑无文本形态、模板
/// MinWidth 0；qfw SwitchButton 的 On/Off 随态文本不采——「WinUI 3 官方 >
/// qfw 实现」既定口径，差异坑注申报）。`checked` 调用方持（立即式写回）；
/// 返回内件 Response（`changed()`/`clicked()` 双通道——toggle 现役
/// mark_changed 在档 + 调用方每帧读 `*checked`）。
pub fn switch_setting_card(
    ui: &mut Ui,
    header: impl Into<WidgetText>,
    description: Option<impl Into<WidgetText>>,
    header_icon: Option<char>,
    checked: &mut bool,
) -> Response {
    preset_card(ui, header, description, header_icon, |ui| {
        toggle_switch(ui, checked)
    })
}

/// 滑杆预装卡（qfw RangeSettingCard 对位）：静态设置卡 + 右槽值标签 +
/// 步进滑杆 [`slider_stepped`]。
///
/// - **值标签内置**（PC-4a）：egui Label 载体（Body 14、默认 text_primary
///   ——kittest 文本通道可断言），显示 `{}`（f32 Display 最短表示：整数
///   步进自动无小数点、小数步进不失真——`format!("{}", 1.0f32) == "1"`）；
///   **无格式通道**（扩展位留档——需单位/百分比后缀时调用方暂用
///   [`settings_card`] 手工组装）
/// - **排布钉死**（PC-4a）：右槽内 left_to_right = 值标签（固有宽、垂直
///   居中）→ 间距 [`RANGE_VALUE_LABEL_SPACING`] → 滑块吃满剩余宽（标签
///   在滑块左侧——qfw 直译）；item_spacing 归零精确承担 6（规格间距组
///   精确承担先例）；垂直对齐随宿主分支（横排右槽 Center 居中、换向行 2
///   Min 顶对齐）
/// - **滑块宽浮动**（PC-4c）：吃满右槽剩余宽——qfw setMinimumWidth 268 /
///   官方 SettingsCardContentMinWidth 120 均下限语义非定值（两套数值坑注
///   申报），本库右槽宽随文本列实宽浮动是 settings_card 现役布局
/// - **f32 底座**（PC-4b）：逐参镜像 [`slider_stepped`] 现役签名——
///   `step <= 0` panic 语义随现役；int 版不做（f32 底座不双轨）
///
/// 返回内件 Response（`changed()`——拖动/点击/键盘变更置位）。
pub fn range_setting_card(
    ui: &mut Ui,
    header: impl Into<WidgetText>,
    description: Option<impl Into<WidgetText>>,
    header_icon: Option<char>,
    value: &mut f32,
    range: RangeInclusive<f32>,
    step: f32,
) -> Response {
    preset_card(ui, header, description, header_icon, |ui| {
        ui.with_layout(
            Layout::left_to_right(
                // 横排右槽宿主 = right_to_left(Center) → 居中；换向行 2
                // 宿主 = left_to_right(Min) → 顶对齐（行 2 region 纵向
                // 无界，Center 会下漂——随宿主分支取对齐）
                if ui.layout().main_dir() == Direction::LeftToRight {
                    Align::Min
                } else {
                    Align::Center
                },
            ),
            |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                label_body(ui, format!("{value}"));
                ui.add_space(RANGE_VALUE_LABEL_SPACING);
                slider_stepped(ui, value, range, step)
            },
        )
        .inner
    })
}

/// 按钮预装卡（qfw PushSettingCard 对位）：静态设置卡 + 右槽标准钮
/// [`standard_button`]。
///
/// 内件 = **standard_button**（PC-5 🔁 重裁——官方标准钮档 DefaultButtonStyle
/// 本迭代新立补齐，本卡是首个消费方；qfw QPushButton 默认档对位——qfw
/// qss 具体形态未捕获，以本库标准钮档为准申报）。返回内件 Response
/// （`clicked()`——唯一信号通道）。
pub fn push_setting_card(
    ui: &mut Ui,
    header: impl Into<WidgetText>,
    description: Option<impl Into<WidgetText>>,
    header_icon: Option<char>,
    text: impl Into<WidgetText>,
) -> Response {
    preset_card(ui, header, description, header_icon, |ui| {
        standard_button(ui, text)
    })
}

/// 主色按钮预装卡（qfw PrimaryPushSettingCard 对位——objectName
/// primaryButton 直译）：静态设置卡 + 右槽实底钮
/// [`filled_button`](ui, text, accent, true)。
///
/// filled 文字 accent_fg 现役规则恰是 accent 底正确配（设计预授权核对
/// 结论——本库 accent 钉 #0078D4 较深、白字对比度优，家族分裂坑注在档
/// button.rs）。返回内件 Response（`clicked()`——唯一信号通道）。
pub fn primary_push_setting_card(
    ui: &mut Ui,
    header: impl Into<WidgetText>,
    description: Option<impl Into<WidgetText>>,
    header_icon: Option<char>,
    text: impl Into<WidgetText>,
) -> Response {
    let p = palette(ui.ctx().theme());
    preset_card(ui, header, description, header_icon, |ui| {
        filled_button(ui, text, p.accent, true)
    })
}

/// 超链接预装卡（qfw HyperlinkCard 对位）：静态设置卡 + 右槽超链接钮
/// [`hyperlink_button`]。
///
/// **不收 url**（PC-6——HL-2 既定：库无 URI 宿主语义，收 url 无消费
/// 通道；`clicked()` 归调用方，打开 URL 动作调用方自接；qfw「点击自开
/// QUrl」差异坑注申报）。命名统一 `*_setting_card` 后缀（qfw 类名
/// HyperlinkCard 对照申报）。返回内件 Response（`clicked()`）。
pub fn hyperlink_setting_card(
    ui: &mut Ui,
    header: impl Into<WidgetText>,
    description: Option<impl Into<WidgetText>>,
    header_icon: Option<char>,
    text: impl Into<WidgetText>,
) -> Response {
    preset_card(ui, header, description, header_icon, |ui| {
        hyperlink_button(ui, text)
    })
}

/// 下拉选择预装卡（qfw ComboBoxSettingCard 对位）：静态设置卡 + 右槽
/// [`combo_box`]。
///
/// `selected` 调用方持 `&mut Option<T>`（立即式范式——选中变更同步经
/// 调用方每帧读 `*selected`，research G9 天然成立）；`placeholder` 显式参
/// （未选中态显示文本）；`alternatives` 是 `(值, 显示文本)` 值-文本对
/// （qfw optionToText + userData 藏值同构直译）。
///
/// doc 两点现役限制（镜像 [`combo_box`] 现役 doc）：`alternatives` 传
/// **可重迭代源**（数组/切片——按值迭代器如 `vec.into_iter()` 首帧耗尽，
/// 弹层开着第二帧起内容为空）；泛型推断受限时需 turbofish
/// `combo_box_setting_card::<T>`。
///
/// **返回本体 Response**（G8：[`combo_box`] 返回 `()` 无内件 Response
/// 可浮——本体是静态卡、恒无交互语义 `clicked()` 恒 false；组装函数
/// 返回类型统一 `egui::Response`、语义分档申报）。combo 弹层行为全随
/// 现役零改动（两段式撑宽——坑注：**弹层宽 ≠ 卡宽 ≠ 本体宽**，弹层宽
/// 对位右槽 combo 本体、随现役撑宽规则，防误期）。
pub fn combo_box_setting_card<T: PartialEq + Clone>(
    ui: &mut Ui,
    header: impl Into<WidgetText>,
    description: Option<impl Into<WidgetText>>,
    header_icon: Option<char>,
    selected: &mut Option<T>,
    placeholder: impl Into<WidgetText>,
    alternatives: impl IntoIterator<Item = (T, impl Into<WidgetText>)>,
) -> Response {
    // combo_box 返回 ()——不经 preset_card 内核（无内件 Response 可浮），
    // 直接返回本体 Response；泛型实参先收敛为具体类型（placeholder→
    // WidgetText、alternatives→Vec 逐项 into）再捕获——HRTB 嵌套传播
    // 同 preset_card 内核 workaround
    let placeholder: WidgetText = placeholder.into();
    let items: Vec<(T, WidgetText)> = alternatives
        .into_iter()
        .map(|(value, label)| (value, label.into()))
        .collect();
    settings_card(
        ui,
        false,
        header,
        description,
        header_icon,
        Some(|ui: &mut Ui| {
            combo_box(ui, selected, placeholder, items);
        }),
    )
}
