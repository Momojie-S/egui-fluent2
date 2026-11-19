//! Fluent ComboBox（组合框 / 下拉选择；规格：迭代 change 10-ui.md 权威表，
//! 正典回写归 docs/dev/components/combo-box.md 文档阶段）。
//!
//! WinUI ComboBox：关闭态按钮（当前选中 + ChevronDown 箭头，无选中显示
//! placeholder）→ 点击展开列表弹层 → 点项选择即关。弹层复用 egui 0.37
//! [`Popup`]（kind(Menu)——层内方向键导航白得；Escape 关层是 Popup 对一切
//! kind 的通用路径；Enter/Space 提交也是白得：聚焦的 `Sense::click` 控件在
//! Enter/Space 帧得合成点击 → `clicked()` 真 → 项点选择即关同路径自动覆盖，
//! 零编排补件）。开合态 Memory 自持（每 viewport 单实例 = 多 ComboBox 同窗
//! 互斥，官方「一次只开一个下拉」语义直译），调用方只管 `selected`。
//!
//! 关闭态按钮视觉首次落地（家族无公开 button widget，不促生——范围外）：
//! Frame 换框家族模式的手绘等效（menu_item 手法）——底 `input_bg`、1px
//! `border_default` 边、`CORNER_CONTROL` 圆角、官方 padding "12,5,0,7"。
//!
//! 坑注（八轮设计 review + 实现期核实的机制结论，随实现留档）：
//!
//! - **`open_memory` 必须条件式**（`anchor.clicked().then_some(Toggle)`，egui
//!   自家 `from_toggle_button_response` 正典用法）：恒 `Some(Toggle)` 被 show
//!   逐帧执行 `toggle_id` → 弹层每帧翻转闪烁
//! - **弹层宽度链是两段式**：builder `.width(max(锚件宽, 80))` 定下限 + 内容
//!   `set_min_width(available.max(最长项文本宽 + 34))` 撑宽。裸 `set_min_width`
//!   下限模式不成立——链上无 `.width()` 时 Area default_size 回退 600×400，
//!   item 拉伸手法把内容填满首帧 max_rect → 弹层恒撑 600 与锚宽无关（实测
//!   教训）；而手绘 item 的 galley 宽不进 min_rect（egui 自家 ComboBox 的
//!   撑宽靠 Label widget 贡献），长项撑宽必须预算最长项（into_galley 一次
//!   遍历）顶 min_rect 才有「下帧放大」通路
//! - **`alternatives` 传可重迭代源**（数组/切片）：`impl IntoIterator` 按值
//!   迭代器（如 `vec.into_iter()`）首帧耗尽，弹层开着第二帧起内容空（内容
//!   闭包逐帧执行——egui 自家 ComboBox 同坑）
//! - **关闭态底色与官方方向相反**：官方 ControlFill 系为半透明白叠加「亮于
//!   底」，本库收敛 `input_bg` 实色下沉（输入控件族与 text_edit 同底 32 同
//!   高）；pressed 前景退 `text_secondary`（官方 Pressed 前景档直译——选中
//!   文本与 placeholder 同退）；placeholder 的 Pressed 档官方退 Tertiary，
//!   本库不随动恒 `text_secondary`
//! - **关闭态文本纵向偏上 ≈2px 为预期形态**：官方 padding 上 5/下 7 按官方
//!   行高 ≈20 恰满 32 高（5+20+7=32），内置字体行高 16 → 5+16+7=28 靠 min
//!   尺寸顶到 32——直译 padding 维持，勿按 bug 修
//! - **pill 压缩动画（pressed 167ms ScaleY 0.625）**：pressed 起点存 per-item
//!   Memory temp（id 派生 salt——combo_item 无状态参数，边沿触发动画需时间
//!   锚），`ctx.time` 差值经 key_spline 插值；释放瞬回（temp 清除即回全高，
//!   无反向动画——官方松开有 storyboard 反向压缩，取舍不做）。快照不拍
//!   pressed 帧（动画态无静态意义），常量断言兜底
//! - **打开时首焦点 = 第一项**（egui Menu kind 内建语义，官方是滚到选中项
//!   并聚焦）——「初始焦点=选中项」不做，方向键可达选中项；Escape 关层后
//!   焦点不回本体（egui close_popup 路径无焦点回置，家族弹层同）
//! - **关闭态键盘差异**：官方纯 Up/Down 原位改选、F4/Alt+Down 开层、open 态
//!   Tab 关层；本库关闭态方向键走 egui 焦点链不改选、F4/Alt+Down/Tab 无
//!   对应动作——不另做
//! - **关闭态 a11y Role=ComboBox**：`WidgetInfo::labeled(Role::ComboBox, …)`
//!   构造成立（expand/collapse 状态语义框架不承载，字段表无该字段——r8 源码
//!   级核销）；role+label 辨析唯一性成立（item=MenuItem）
//! - **Ctrl+点击选中项取消选择**（官方空选交互）未实现——selected 为
//!   Option 可表达空选，交互面后置

use egui::{
    Align, CornerRadius, Frame, Layout, Margin, Popup, PopupCloseBehavior, PopupKind, Rect,
    Response, Role, ScrollArea, Sense, SetOpenCommand, Stroke, StrokeKind, TextStyle, TextWrapMode,
    Ui, WidgetInfo, WidgetText, lerp, pos2, vec2,
};

use super::progress::{corner_radius, key_spline};
use crate::icons;
use crate::palette::palette;
use crate::spec::{CORNER_CONTROL, CORNER_WINDOW};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 关闭态高 32px（官方 `ComboBoxMinHeight`）
pub const COMBO_HEIGHT: f32 = 32.0;
/// 关闭态最小宽 64px（官方 `ComboBoxThemeMinWidth`）
pub const COMBO_MIN_WIDTH: f32 = 64.0;
/// 关闭态内容 padding（官方 ComboBoxPadding "12,5,0,7"；右缘间距由箭头列承担）
pub const COMBO_PADDING: Margin = Margin {
    left: 12,
    right: 0,
    top: 5,
    bottom: 7,
};
/// 箭头列宽 38px（官方模板 Grid 列 1 固定列）
pub const COMBO_ARROW_COLUMN_WIDTH: f32 = 38.0;
/// 箭头字形字号（官方 ChevronDown glyph 尺寸档）
pub const COMBO_ARROW_GLYPH_SIZE: f32 = 12.0;
/// 箭头右距（官方箭头 Margin "0,0,14,0" 右距直译）
pub const COMBO_ARROW_MARGIN_RIGHT: f32 = 14.0;
/// 弹层最小宽（官方 `ComboBoxPopupThemeMinWidth`）
pub const COMBO_POPUP_MIN_WIDTH: f32 = 80.0;
/// 弹层高度上限（官方 `MaxDropDownHeight`；超出滚动）
pub const COMBO_MAX_DROPDOWN_HEIGHT: f32 = 504.0;
/// 弹层内容 margin（官方内容 Margin "0,4"——上下 4 横 0）
pub const COMBO_CONTENT_MARGIN: Margin = Margin::symmetric(0, 4);
/// combo_item padding（官方 ComboBoxItemThemePadding "11,5,11,7"）
pub const COMBO_ITEM_PADDING: Margin = Margin {
    left: 11,
    right: 11,
    top: 5,
    bottom: 7,
};
/// combo_item 外边距（官方 LayoutRoot Margin "5,2,5,2"；横向沟 5、纵向项距 2+2=4）
pub const COMBO_ITEM_MARGIN: Margin = Margin::symmetric(5, 2);
/// combo_item 圆角 3（官方 ComboBoxItemCornerRadius；非 CORNER_CONTROL 4）
pub const COMBO_ITEM_CORNER: f32 = 3.0;
/// 选中 pill 高（官方 ComboBoxItemPillHeight）
pub const COMBO_PILL_HEIGHT: f32 = 16.0;
/// 选中 pill 宽（官方 ComboBoxItemPillWidth）
pub const COMBO_PILL_WIDTH: f32 = 3.0;
/// 选中 pill 圆角（官方 ComboBoxItemPillCornerRadius）
pub const COMBO_PILL_CORNER: f32 = 1.5;
/// pill 按压压缩比（官方 `ComboBoxItemPillMinScale`：ScaleY 16→10）
pub const COMBO_PILL_PRESSED_SCALE: f32 = 0.625;
/// pill 按压动画时长（官方 `ComboBoxItemScaleAnimationDuration` 167ms）
pub const COMBO_PILL_SCALE_ANIM_SECS: f32 = 0.167;

/// pill 按压起点 temp 子 id salt（由 item id 派生，禁全局常量 id——text_edit
/// 锁存先例；combo_item 无状态参数，边沿触发动画需时间锚）
const PILL_PRESS_ID_SALT: &str = "fluent2_combo_pill_press";
/// pill 压缩缓动（官方 KeySpline(0,0,0,1)——决策 10；只借 progress 曲线，
/// 其循环动画形态不适用边沿触发）
const KEY_SPLINE_PILL: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 1.0);

/// Fluent ComboBox：单值下拉选择。关闭态按钮（当前选中 + ChevronDown 箭头，
/// 无选中显示 placeholder）；点击展开列表弹层（至少与按钮同宽、内容可撑宽、
/// 上限窗宽、上限 504 高滚动）；点项选择即关；键盘 Enter（及 Space）提交
/// 焦点项，Escape 关；方向键移动焦点不提交（egui Menu kind 内建）；多
/// ComboBox 同窗互斥（一次只开一个）。开合态自持（Memory），调用方只管
/// `selected`。
///
/// `selected` 为 `None` 时显示 placeholder；选择后置 `Some(值)` 并关层。
/// `alternatives` 传可重迭代源（数组/切片）——按值迭代器（如
/// `vec.into_iter()`）首帧耗尽，弹层开着第二帧起内容为空。
/// 空选取消交互（官方 Ctrl+点击选中项）未实现（坑注）。
pub fn combo_box<T: PartialEq + Clone>(
    ui: &mut Ui,
    selected: &mut Option<T>,
    placeholder: impl Into<WidgetText>,
    alternatives: impl IntoIterator<Item = (T, impl Into<WidgetText>)>,
) {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());

    // 项集每帧收集（内容闭包逐帧执行——调用方须传可重迭代源，模块坑注）；
    // 弹层内容与关闭态显示共用这一份
    let items: Vec<(T, WidgetText)> = alternatives
        .into_iter()
        .map(|(value, label)| (value, label.into()))
        .collect();
    let selected_label = selected.as_ref().and_then(|sel| {
        items
            .iter()
            .find(|(value, _)| value == sel)
            .map(|(_, label)| label.text().to_string())
    });

    // 关闭态显示文本：选中项 label 或 placeholder
    let shown_text: WidgetText = match &selected_label {
        Some(label) => label.clone().into(),
        None => placeholder.into(),
    };
    let shown_label = shown_text.text().to_string();
    let shown_galley = shown_text.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    // 自然宽 = padding 左 12 + 文本 + 箭头列 38 + 边框实占 2（1px 描边左右各
    // 1）——右缘间距由箭头列承担（官方 padding "12,5,0,7"）
    let natural_width =
        COMBO_PADDING.left as f32 + shown_galley.size().x + COMBO_ARROW_COLUMN_WIDTH + 2.0;

    // 关闭态本体（menu_item 手法：allocate + 手绘，视觉参数 = Frame 换框
    // 家族模式 text_edit.rs 先例的等效直绘）
    let (rect, anchor) = ui.allocate_exact_size(
        vec2(natural_width.max(COMBO_MIN_WIDTH), COMBO_HEIGHT),
        Sense::click(), // 自带 FOCUSABLE：Tab 可聚焦
    );

    // 开合判定（决策 13 连体直角前置：在弹层构造前取值；两 fn 均 pub，
    // 默认 id 与 from_response 构造链一致）
    let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&anchor));

    anchor.widget_info(|| WidgetInfo::labeled(Role::ComboBox, enabled, shown_label.clone()));

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let pressed = enabled && anchor.is_pointer_button_down_on();
        let hovered = enabled && anchor.hovered();

        // open 期间底部两内角直角（决策 13 KeepInteriorCornersSquare——弹层
        // gap 0 贴紧，连体视觉成立）；其余圆角不变
        let corner = if open {
            CornerRadius {
                nw: CORNER_CONTROL,
                ne: CORNER_CONTROL,
                sw: 0,
                se: 0,
            }
        } else {
            CornerRadius::same(CORNER_CONTROL)
        };

        // 底色档：disabled 维持 input_bg（官方 ControlFillColorDisabled 收敛）；
        // hover/pressed 换档（官方 ControlFill Secondary/Tertiary → 家族收敛）
        let fill = if pressed {
            p.pressed_bg
        } else if hovered {
            p.hover_bg
        } else {
            p.input_bg
        };
        painter.rect_filled(rect, corner, fill);
        painter.rect_stroke(
            rect,
            corner,
            Stroke::new(1.0, p.border_default),
            StrokeKind::Inside,
        );

        // 文本档（官方前景档 A1.3）：pressed 退 text_secondary（选中文本与
        // placeholder 同退——r4-I1 补钉）；placeholder text_secondary；
        // disabled text_muted。位置 = padding 左上直落（上 5/下 7 非对称——
        // 内置字体行高下文本偏上 ≈2px 为预期形态，模块坑注）
        let text_color = if !enabled {
            p.text_muted
        } else if pressed {
            p.text_secondary
        } else if selected_label.is_some() {
            p.text_primary
        } else {
            p.text_secondary
        };
        painter.galley(
            pos2(
                rect.left() + COMBO_PADDING.left as f32,
                rect.top() + COMBO_PADDING.top as f32,
            ),
            shown_galley,
            text_color,
        );

        // 箭头列：右缘右距 14、垂直居中（官方模板 Grid 列 1；渲染走
        // Proportional 族链尾，快照内置字体无 MDL2 为替换形——判位置不判字形）
        let glyph: WidgetText =
            icons::icon_text(icons::icon::CHEVRON_DOWN, COMBO_ARROW_GLYPH_SIZE).into();
        let glyph_galley = glyph.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        );
        painter.galley(
            pos2(
                rect.right() - COMBO_ARROW_MARGIN_RIGHT - glyph_galley.size().x,
                rect.center().y - glyph_galley.size().y * 0.5,
            ),
            glyph_galley,
            if enabled {
                p.text_secondary
            } else {
                p.text_muted
            },
        );

        // 本体聚焦环（Outside accent——家族先例；官方 2px 外扩 + 本体 pill 的
        // 复合高亮层不做，决策 9）。圆角随连体直角联动（overall-r1 M-2）：
        // 直接传本体 open 感知 `corner`（同一 is_id_open 判定来源），open 态
        // 底部两向随本体置 0，复合态（聚焦+展开）环与本体直角不错位
        if anchor.has_focus() {
            crate::paint_focus_ring(ui, &anchor, rect, corner);
        }
    }

    // 弹层（决策 16：combo_box.rs 自构造，popup.rs 零改动；不走 Popup::menu
    // helper——menu_style 注入污染先例）。open_memory 必须条件式——恒 Some
    // (Toggle) 被 show 逐帧执行 toggle_id，弹层每帧翻转闪烁（模块坑注）
    let frame = Frame {
        inner_margin: COMBO_CONTENT_MARGIN,
        fill: p.layer_bg,
        stroke: Stroke::new(1.0, p.border_default),
        corner_radius: CornerRadius::same(CORNER_WINDOW),
        ..Frame::new()
    };
    let content = |ui: &mut Ui| {
        // 撑宽预算（r6-I-2 甲案）：手绘 item 的 galley 宽不进 min_rect，
        // 预算最长项顶 min_rect 才有「长项下帧放大」通路；34 = item padding
        // 左右 22 + 沟 10 + 弹层 stroke 2
        let mut max_text_width = 0.0_f32;
        for (_, label) in &items {
            let galley = label.clone().into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            max_text_width = max_text_width.max(galley.size().x);
        }
        ui.set_min_width(ui.available_width().max(max_text_width + 34.0));
        // 项距全由 item margin 上下 2+2 承担，勿叠 egui 默认项距（menu 同款）
        ui.spacing_mut().item_spacing.y = 0.0;
        ScrollArea::vertical()
            .max_height(COMBO_MAX_DROPDOWN_HEIGHT)
            .show(ui, |ui| {
                for (value, label) in &items {
                    let is_selected = selected.as_ref() == Some(value);
                    let item = combo_item(ui, label.clone(), is_selected);
                    // 项点选择即关（决策 7）：置值 → 内容 Ui close（Area
                    // closable 标签链上溯，当帧渲染完再关）。Enter/Space 提交
                    // 走同一 clicked() 路径白得（决策 15，零编排补件）
                    if item.clicked() {
                        *selected = Some(value.clone());
                        ui.close();
                    }
                }
            });
    };
    let _ = Popup::from_response(&anchor)
        .open_memory(anchor.clicked().then_some(SetOpenCommand::Toggle))
        .kind(PopupKind::Menu)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .layout(Layout::top_down(Align::LEFT))
        .gap(0.0)
        .frame(frame)
        .width(anchor.rect.width().max(COMBO_POPUP_MIN_WIDTH))
        .show(content);
}

/// ComboBox 列表项：selected 淡底 + 左缘 accent pill（16×3）+ 官方
/// ComboBoxItem 规格直译（padding 11,5,11,7 / 沟 5 / 圆角 3）。
/// 命中区 = item 本体；`clicked()` 为选择判定（层随 combo_box 编排关闭）。
/// 公开扩展点：调用方可自绘富文本 item 行（家族 menu_item 同等公开面）。
///
/// 面向纵向列表容器设计：横向 Ui 下前后 add_space 翻转为横向间距、本体宽 =
/// 行内剩余宽（色档判读无碍——rich 快照 disabled 行即此用法）。
pub fn combo_item(ui: &mut Ui, label: impl Into<WidgetText>, selected: bool) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    let text = label.into();
    let label_text = text.text().to_string();
    let galley = text.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    // 自然高 = item padding 纵和（5+7=12）+ 文本行高（内置字体 16 → 28.0，
    // 决策 14 断言钉算式实测；快照环境恒定字体）
    let natural_height =
        COMBO_ITEM_PADDING.top as f32 + COMBO_ITEM_PADDING.bottom as f32 + galley.size().y;

    // 纵向前后各 2px（XAML margin 上下不折叠：相邻 2+2=4——项距全由这里承担）
    ui.add_space(COMBO_ITEM_MARGIN.top as f32);
    let response = ui
        .horizontal(|ui| {
            // 左沟（官方 gutter 5）：命中区不含沟（点沟=点弹层体=不选择不关层）
            ui.add_space(COMBO_ITEM_MARGIN.left as f32);
            let (rect, response) = ui.allocate_exact_size(
                vec2(
                    ui.available_width() - COMBO_ITEM_MARGIN.right as f32,
                    natural_height,
                ),
                Sense::click(), // 自带 FOCUSABLE：方向键可聚焦 + Enter/Space 白得
            );
            // AccessKit：role=MenuItem + selected 态（kittest toggled 断言通道；
            // egui Button selected 先例 research B4.3）
            response.widget_info(|| {
                WidgetInfo::selected(Role::MenuItem, enabled, selected, label_text.clone())
            });

            if ui.is_rect_visible(rect) {
                let painter = ui.painter();
                let pressed = enabled && response.is_pointer_button_down_on();
                let hovered = enabled && response.hovered();

                // 底色档序（10-ui 镜像表：hover/pressed 判定优先于 selected 底）
                // Rest 透明 / hover hover_bg / pressed pressed_bg / selected
                // hover_bg（与 hover 同刷）/ selected+hover pressed_bg（进一档——Subtle 递进型）/
                // selected+pressed hover_bg（回浅）
                let fill = if !enabled {
                    None
                } else if pressed {
                    Some(if selected { p.hover_bg } else { p.pressed_bg })
                } else if hovered {
                    Some(if selected { p.pressed_bg } else { p.hover_bg })
                } else if selected {
                    Some(p.hover_bg)
                } else {
                    None
                };
                if let Some(fill) = fill {
                    painter.rect_filled(rect, corner_radius(COMBO_ITEM_CORNER), fill);
                }

                // 选中 pill（决策 10）：左缘 accent 竖条 16×3 圆角 1.5，仅
                // selected 呈现（恒显，不随 hover 消失）；pressed 压缩 16→10
                //（0.625、167ms、KeySpline(0,0,0,1)）——pressed 起点存 per-item
                // Memory temp，释放瞬回（清 temp 即回全高，无反向动画——决策 10
                // 取舍）
                if selected {
                    let pill_height = pill_height_with_press(ui, &response);
                    let pill_rect = Rect::from_min_size(
                        pos2(rect.left(), rect.center().y - pill_height * 0.5),
                        vec2(COMBO_PILL_WIDTH, pill_height),
                    );
                    painter.rect_filled(pill_rect, corner_radius(COMBO_PILL_CORNER), p.accent);
                }

                // 文本档（官方 A3.3）：pressed/selected+pressed 退
                // text_secondary，其余 text_primary，disabled text_muted
                let text_color = if !enabled {
                    p.text_muted
                } else if pressed {
                    p.text_secondary
                } else {
                    p.text_primary
                };
                painter.galley(
                    pos2(
                        rect.left() + COMBO_ITEM_PADDING.left as f32,
                        rect.top() + COMBO_ITEM_PADDING.top as f32,
                    ),
                    galley,
                    text_color,
                );

                // 焦点环（Outside）：层内方向键导航聚焦为必然运行态（menu_item
                // 同构；圆角 = COMBO_ITEM_CORNER 名义值 round 落 u8 槽位——
                // 3.0→3，round 放大非截断，corner_radius 先例同口径）
                if response.has_focus() {
                    crate::paint_focus_ring(ui, &response, rect, COMBO_ITEM_CORNER.round() as u8);
                }
            }
            response
        })
        .inner;
    ui.add_space(COMBO_ITEM_MARGIN.bottom as f32);
    response
}

/// pill 按压动画高度：pressed 边沿记起点（per-item Memory temp，text_edit 锁存
/// 先例）→ ctx.time 差值经 key_spline 167ms 插值 16→10；释放瞬回（清 temp 即
/// 回全高）。动画期 request_repaint 驱动帧推进。
fn pill_height_with_press(ui: &Ui, response: &Response) -> f32 {
    let pill_id = response.id.with(PILL_PRESS_ID_SALT);
    let now = ui.ctx().input(|input| input.time);
    let pressed_now = response.is_pointer_button_down_on();
    let mut press_start = ui.ctx().memory(|mem| mem.data.get_temp::<f64>(pill_id));
    if pressed_now {
        if press_start.is_none() {
            ui.ctx()
                .memory_mut(|mem| mem.data.insert_temp(pill_id, now));
            press_start = Some(now);
        }
    } else if press_start.is_some() {
        // 释放瞬回：清锚即回全高（决策 10——无反向动画）
        ui.ctx().memory_mut(|mem| mem.data.remove::<f64>(pill_id));
        press_start = None;
    }
    match press_start {
        Some(start) => {
            let progress = ((now - start) / COMBO_PILL_SCALE_ANIM_SECS as f64).clamp(0.0, 1.0);
            let height = lerp(
                COMBO_PILL_HEIGHT..=(COMBO_PILL_HEIGHT * COMBO_PILL_PRESSED_SCALE),
                key_spline(progress as f32, KEY_SPLINE_PILL),
            );
            if progress < 1.0 {
                ui.request_repaint(); // 动画期驱动帧推进（进度到位停刷）
            }
            height
        }
        None => COMBO_PILL_HEIGHT,
    }
}
