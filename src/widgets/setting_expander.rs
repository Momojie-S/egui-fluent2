//! Fluent SettingsExpander（设置卡展开容器；规格：迭代 change 10-ui.md
//! 权威表，正典回写归 docs/dev/components/setting-expander.md 文档阶段）。
//!
//! Windows Community Toolkit SettingsExpander 官方规范直译：header 行
//! （图标 + Header/Description 双行文本列 + 右槽 Content 闭包 + 右缘
//! chevron）+ 可展开子项区（[`settings_expander_item`] 子项纵排 + 每子项
//! 顶部 1px 分隔线）。`expanded` 由调用方持（官方 IsExpanded DP 直译），
//! 点击 header 行置反。子项在 `items` 闭包内逐个排布（egui 无模板机制
//! ——官方 Items/ItemsSource 直译为闭包流；ItemsHeader/Footer 等任意
//! 内容同样在闭包内直放）。
//!
//! 坑注（三轮设计 review + 实现期探针核实的机制结论，随实现留档）：
//!
//! - **官方 Content 是 header 右槽非子项集**（research 补核勘误 2）：
//!   `Content`（ContentProperty）进 header 卡右槽
//!   `SettingsCard ... Content="{TemplateBinding Content}"`，子项走
//!   Items/ItemsSource 进 ItemsRepeater——勿按旧文档「本体内置子项集」
//!   理解
//! - **header 行视觉单层**：官方内嵌 SettingsCard `Background="Transparent"
//!   BorderThickness="0"`——底/边由其后方 ToggleButtonGrid 一层承担，
//!   本库直译为 header 单层手绘，无「卡叠卡」
//! - **壳 MinHeight 生效 68 非 48**（research 勘误 3）：style setter 48
//!   被模板本地 `MinHeight="{TemplateBinding MinHeight}"` 覆盖，生效 =
//!   SettingsCardMinHeight 68
//! - **展开动画 = 平移 + 裁切**（官方 TranslateY + composition clip 非
//!   布局动画直译，家族首例 paint 层裁切——探针已实证可行）：布局瞬到
//!   全高、整块子项内容（底色+边框+子项）画在竖向偏移位
//!   `−(1−t)×实高` 自 header 下方下滑入位（仅子项内容再上提
//!   [`SETTINGS_EXPANDER_CONTENT_LIFT`] 2px、底/边框满位平移——官方
//!   Margin 0,-2,0,0 挂内层 ContentPresenter 直译）+ clip 可见区
//!   [header 底, header 底 + t×实高]。**收起方向不做动画**（布局瞬缩 +
//!   内容瞬隐——收起态闭包不执行无内容可画、布局已缩裁切区落入后继
//!   控件新布局区三重约束下收起动画结构性不可渲染；官方收起 167ms
//!   (1,1,0,1) 规格留档，常量不设）
//! - **裁切管命中**（探针实证）：egui 0.37 `Ui::interact` 的
//!   interact_rect = `clip_rect ∩ rect`（ui.rs:964）——被裁掉部分点击
//!   不命中，动画期子项命中精确收在可见区内（paint 与 hit-test 同源，
//!   无「被裁掉部分仍可命中」问题）
//! - **chevron 静态字形切换**：官方动画载体是 Lottie 生成动画字形
//!   （180° 旋转 + 弹跳），fallback 静态字形本就双枚（E70D/E70E）——
//!   本库字形切换直译 fallback；快照替换形下旋转与切换像素不可分
//!   （research B4）。chevron 底/边各态全透明（WCT 不呈现 SubtleFill
//!   两档直译）、前景恒 text_primary（各态不退档）、disabled 退
//!   text_muted
//! - **窄宽只做文本列换行**：官方 header 卡与子项卡（SettingsCard 派生）
//!   的 ControlSizeTrigger 476/286 卡级换向/折图标本迭代不做（r1-I8
//!   显式偏离——一律文本列窄宽自动换行）
//! - **ExpandCollapse a11y 态 egui 0.37 无挂点**（WidgetInfo 无 expanded
//!   字段——框架 gap；官方 AutomationPeer 也因 mux bug 手动发事件，
//!   microsoft-ui-xaml#3469）：展开语义断言走节点树出现/消失
//! - **底色档淡入与 setting_card::card_fill 同型不同源**：header 三档
//!   （panel_bg/hover_bg/pressed_bg）色链是 ExpanderHeaderBackground 系
//!   资源、前景各态不退档（官方 ExpanderHeaderForegroundPressed=Primary
//!   直译，r1-I6——header 本体是静态卡不可点击，卡 pressed 退档不适用）；
//!   子项可点击态前景 pressed 退档适用（子项本体是可点击卡）。零触碰
//!   纪律（决策 1）下不复用 setting_card 私有 fn，独立实现同算法
//! - **items 实高记忆**：子项区自然高进布局（决定后继控件位置）而动画
//!   偏移量依赖实高先行——per-id Memory temp 记上一帧实测流高作占位
//!   （首帧展开用 [`SETTINGS_EXPANDER_CONTENT_MIN_HEIGHT`] 兜底），实测
//!   变化即 repaint 下帧修正（快照收敛式下终态确定）
//! - `Option<impl Trait>` 实参 `None` 需 turbofish 类型标注
//!   （`None::<&str>` / `None::<fn(&mut Ui)>`）——推断限制（E0283），doc
//!   注释已注明

use egui::{
    Align, Color32, CornerRadius, Id, Layout, Margin, Rect, Response, Role, Sense, Shape, Stroke,
    StrokeKind, TextStyle, TextWrapMode, Ui, UiBuilder, Vec2, WidgetInfo, WidgetText, pos2, vec2,
};

use super::progress::key_spline;
use super::setting_card::{
    SETTINGS_CARD_ACTION_ICON_MARGIN, SETTINGS_CARD_ACTION_ICON_MAX_SIZE,
    SETTINGS_CARD_CONTENT_MIN_WIDTH, SETTINGS_CARD_HEADER_ICON_MARGIN,
    SETTINGS_CARD_HEADER_ICON_MAX_SIZE, SETTINGS_CARD_TEXT_RIGHT_GAP,
};
use crate::icons;
use crate::palette::{Palette, mix_colors, palette};
use crate::spec::{ANIM_FADE_SECS, CORNER_CONTROL};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// header 行最小高 68px（官方壳 MinHeight 生效值——SettingsCardMinHeight，
/// style setter 48 被模板本地值覆盖；research 补核勘误 3）
pub const SETTINGS_EXPANDER_HEADER_MIN_HEIGHT: f32 = 68.0;
/// chevron 布局 cell 32×32（官方 ExpanderChevron FontIcon 容器直译）
pub const SETTINGS_EXPANDER_CHEVRON_SIZE: f32 = 32.0;
/// chevron 字形 16px（官方 ExpanderChevronFontSize 直译；字形在 cell 内居中）
pub const SETTINGS_EXPANDER_CHEVRON_ICON_SIZE: f32 = 16.0;
/// chevron 右外边距 8px（官方 ExpanderChevron Margin "0,0,8,0" 直译；
/// 加 header 右 padding 4 后 chevron 区总占位 44 = 4 + 32 + 8）
pub const SETTINGS_EXPANDER_CHEVRON_MARGIN_RIGHT: f32 = 8.0;
/// 展开内容区最小高 16px（官方 SettingsExpanderContentMinHeight 直译）
pub const SETTINGS_EXPANDER_CONTENT_MIN_HEIGHT: f32 = 16.0;
/// 子项内容上提 2px（官方内层 ContentPresenter Margin "0,-2,0,0" 直译；
/// 仅子项内容上提——展开区底/边框满位不随上提，r1-M9 消歧）
pub const SETTINGS_EXPANDER_CONTENT_LIFT: f32 = 2.0;
/// 展开动画时长 333ms（官方 ExpandDown ExpandContentTranslateStoryboard
/// Spline 333ms 直译；收起方向不做动画——官方 167ms (1,1,0,1) 规格留档
/// 坑注，两常量不设，r1-I1）
pub const SETTINGS_EXPANDER_ANIM_SECS_EXPAND: f32 = 0.333;
/// 展开动画缓动（官方 ExpandDown KeySpline (0,0,0,1) 直译）
pub const SETTINGS_EXPANDER_KEY_SPLINE_EXPAND: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 1.0);
/// 子项最小高 52px（官方 SettingsExpanderItem MinHeight 直译）
pub const SETTINGS_EXPANDER_ITEM_MIN_HEIGHT: f32 = 52.0;
/// 子项左内距 58px（官方 SettingsExpanderItemPadding "58,8,44,8" 直译——
/// 左 58 = 卡 padding 16 + 图标区缩进对齐 header 文本列）
pub const SETTINGS_EXPANDER_ITEM_PADDING_LEFT: f32 = 58.0;
/// 子项纵向内距 8px（官方同上 padding 纵向分量直译）
pub const SETTINGS_EXPANDER_ITEM_PADDING_VERTICAL: f32 = 8.0;
/// 子项右内距 44px（官方 SettingsExpanderItemPadding 右分量直译——chevron
/// 区占位）
pub const SETTINGS_EXPANDER_ITEM_PADDING_RIGHT: f32 = 44.0;
/// 可点击子项右内距 16px（官方 ClickableSettingsExpanderItemPadding
/// "58,8,16,8" 右分量直译——无 chevron 预留；调用方经 `clickable` 参数
/// 显式选）
pub const SETTINGS_EXPANDER_ITEM_PADDING_CLICKABLE_RIGHT: f32 = 16.0;

/// header 行内距（官方 header 卡 Padding "16,16,4,16" 直译——右 4 是
/// chevron 列留位；私有不入 pub 常量面——决策 12 十三枚封顶）
const HEADER_PADDING: Margin = Margin {
    left: 16,
    right: 4,
    top: 16,
    bottom: 16,
};

/// 展开动画锚 temp 子 id salt（per-id Memory temp `(from_expanded,
/// start_time)` 二元组——toggle_switch 手法同构，禁全局常量 id）
const ANIM_ID_SALT: &str = "fluent2_settings_expander_anim";
/// items 实高记忆 temp 子 id salt（占位高度先行依赖——模块坑注）
const FLOW_ID_SALT: &str = "fluent2_settings_expander_flow";
/// description 段节点 id salt（header 行 a11y 段——settings_card 先例）
const DESC_ID_SALT: &str = "fluent2_settings_expander_desc";
/// header 底色淡入动画 id salt（per-id——animate_value_with_time）
const FADE_ID_SALT: &str = "fluent2_settings_expander_fade";
/// 子项 header 段节点 id salt（仅静态态注册——settings_card 同构）
const ITEM_HEADER_ID_SALT: &str = "fluent2_settings_expander_item_header";
/// 子项 description 段节点 id salt（两态都注册）
const ITEM_DESC_ID_SALT: &str = "fluent2_settings_expander_item_desc";
/// 子项底色淡入动画 id salt
const ITEM_FADE_ID_SALT: &str = "fluent2_settings_expander_item_fade";

/// Fluent 设置卡展开容器（Windows Community Toolkit SettingsExpander
/// 直译）：header 行（图标 + Header/Description + 右槽 Content 闭包 +
/// 右缘 chevron）+ 可展开子项区。`expanded` 由调用方持（官方
/// IsExpanded DP 直译）——点击 header 行置反；子项在 `items` 闭包内
/// 用 [`settings_expander_item`] 逐个排布（ItemsHeader/Footer 等任意
/// 内容同样在闭包内直放）。header 行文本列窄宽自动换行（非卡级换向
/// ——官方 header 卡 476/286 换向本迭代不做，r1-I8）；展开动画为
/// 平移+裁切直译（布局瞬到、整块子项内容自 header 下方滑入 333ms；
/// 收起方向瞬隐无动画——官方 167ms 规格留档）。ExpandCollapse a11y
/// 态 egui 0.37 无挂点（框架 gap，坑注）。返回 header 行 `Response`
/// （点击展开节点）。
///
/// `Option<impl Trait>` 推断限制：`None` 实参需类型标注——
/// `None::<&str>`（description）与 `None::<fn(&mut Ui)>`（content）；
/// `Some(..)` 无需标注。
///
/// Content 闭包内控件独立交互（点击不触发展开）；子项点击不冒泡容器
/// （命中隔离，setting_card 同构）。闭包内 Response 不上浮（调用方
/// 闭包内自行消费）。
pub fn settings_expander(
    ui: &mut Ui,
    expanded: &mut bool,
    header: impl Into<WidgetText>,
    description: Option<impl Into<WidgetText>>,
    header_icon: Option<char>,
    content: Option<impl FnOnce(&mut Ui)>,
    items: impl FnOnce(&mut Ui),
) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    // id 预查（peek 不消费——InfoBar 先例）：段节点/动画/记忆 id 全部由
    // 同一基值加盐派生，本体沿自动 id（单命中无撞号面——50-plan）
    let id_base = ui.next_auto_id();
    let desc_id = id_base.with(DESC_ID_SALT);
    let fade_id = id_base.with(FADE_ID_SALT);
    let anim_id = id_base.with(ANIM_ID_SALT);
    let flow_id = id_base.with(FLOW_ID_SALT);

    let header_text: WidgetText = header.into();
    let header_label = header_text.text().to_string();
    let desc_text: Option<WidgetText> = description.map(Into::into);
    let desc_label = desc_text.as_ref().map(|t| t.text().to_string());

    let available = ui.available_width();
    let width = available; // 宽度恒整行撑满

    // 左图标：字形 galley（20 上限 cell + margin 2,0,20,0——settings_card
    // 同构直译）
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
    let icon_present = icon_cell.is_some();
    let icon_area = if icon_present {
        SETTINGS_CARD_HEADER_ICON_MARGIN.left as f32
            + icon_cell.unwrap().x
            + SETTINGS_CARD_HEADER_ICON_MARGIN.right as f32
    } else {
        0.0
    };
    // chevron 区总占位 = header 右 padding 4 + margin 右 8 + cell 32
    //（逐项不重复扣——50-plan 口径）
    let chevron_area = HEADER_PADDING.right as f32
        + SETTINGS_EXPANDER_CHEVRON_MARGIN_RIGHT
        + SETTINGS_EXPANDER_CHEVRON_SIZE;

    // 文本列换行宽预算（50-plan 逐字：available − padding.left(16) −
    // 图标区 − 右沟 24 − Content 预算 120 − chevron 区 44；padding.right
    // 已含在 chevron 区内不重复扣；下限 clamp 0）
    let wrap_width = (available
        - HEADER_PADDING.left as f32
        - icon_area
        - SETTINGS_CARD_TEXT_RIGHT_GAP
        - SETTINGS_CARD_CONTENT_MIN_WIDTH
        - chevron_area)
        .max(0.0);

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

    // 行高 = max(68, padding 纵向 + 文本列自然高)——官方 MinHeight 直译
    let row_h = SETTINGS_EXPANDER_HEADER_MIN_HEIGHT
        .max(HEADER_PADDING.top as f32 + col_h + HEADER_PADDING.bottom as f32);

    // header 行单命中本体（整行 Sense::click——官方 header ToggleButton
    // IsTabStop 直译，自带 FOCUSABLE：Tab 可聚焦 + Enter/Space 白得）
    let (rect, body) = ui.allocate_exact_size(vec2(width, row_h), Sense::click());
    body.widget_info(|| WidgetInfo::labeled(Role::Group, enabled, header_label.clone()));

    // 点击翻转（egui clicked() 抬起帧——含键盘/无障碍合成点击）；动画锚
    // 边沿触发（from = 翻转前值、start = now——combo pill 手法同构）
    if body.clicked() {
        let now = ui.ctx().input(|i| i.time);
        ui.ctx()
            .memory_mut(|mem| mem.data.insert_temp(anim_id, (*expanded, now)));
        *expanded = !*expanded;
    }

    // 展开动画进度 t∈[0,1]（eased）：锚在且 from != 现值 → 时间差插值；
    // 收敛清锚；无锚（初始展开）直落 1.0。收起方向不做动画（坑注——
    // 收起态不进展开区绘制，此值不用）
    let now = ui.ctx().input(|i| i.time);
    let mut progress = 1.0_f32;
    if *expanded {
        let anchor = ui
            .ctx()
            .memory(|mem| mem.data.get_temp::<(bool, f64)>(anim_id));
        match anchor {
            Some((from, start)) if from != *expanded => {
                let linear =
                    ((now - start) / SETTINGS_EXPANDER_ANIM_SECS_EXPAND as f64).clamp(0.0, 1.0);
                if linear < 1.0 {
                    ui.request_repaint(); // 动画期驱动帧推进（进度到位停刷）
                    progress = key_spline(linear as f32, SETTINGS_EXPANDER_KEY_SPLINE_EXPAND);
                } else {
                    // 收敛：清锚，下帧起静态端点
                    ui.ctx()
                        .memory_mut(|mem| mem.data.remove::<(bool, f64)>(anim_id));
                }
            }
            Some(_) => {
                // 锚在但 from == 现值（同帧翻回）：无位移语义，清锚直落
                ui.ctx()
                    .memory_mut(|mem| mem.data.remove::<(bool, f64)>(anim_id));
            }
            None => {}
        }
    }

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let hovered = enabled && body.hovered();
        let pressed = enabled && body.is_pointer_button_down_on();

        // 底/边框 + 圆角分级（决策 8）：收起全四角 4；展开仅顶两角 4、
        // 底两角 0（官方 TopCornerRadiusFilterConverter 直译——拼接缝
        // 双方直角）。色档淡入走 fade_fill（坑注：与
        // setting_card::card_fill 同型不同源）
        let corner = if *expanded {
            CornerRadius {
                nw: CORNER_CONTROL,
                ne: CORNER_CONTROL,
                sw: 0,
                se: 0,
            }
        } else {
            CornerRadius::same(CORNER_CONTROL)
        };
        let fill = fade_fill(ui, fade_id, enabled, hovered, pressed, p);
        painter.rect_filled(rect, corner, fill);
        painter.rect_stroke(
            rect,
            corner,
            Stroke::new(1.0, p.border_default),
            StrokeKind::Inside,
        );

        // 前景档（官方 ExpanderHeaderForeground 各态恒 Primary 直译——
        // hover/pressed 前景不退档，r1-I6；disabled 全退 text_muted——
        // ExpanderHeaderDisabledForeground 直译，值留档不做验收）
        let fg = if enabled {
            p.text_primary
        } else {
            p.text_muted
        };
        let desc_fg = if enabled {
            p.text_secondary
        } else {
            p.text_muted
        };

        let center_y = rect.center().y;
        let col_left = rect.left() + HEADER_PADDING.left as f32 + icon_area;
        let col_top = center_y - col_h * 0.5;
        let header_rect = Rect::from_min_size(pos2(col_left, col_top), header_galley.size());
        let desc_rect = desc_galley.as_ref().map(|g| {
            Rect::from_min_size(pos2(col_left, col_top + header_galley.size().y), g.size())
        });

        // desc 段级 a11y 节点（hover 级不抢命中——settings_card 先例；
        // 本体 label = header 文本、desc 段不同名不撞）
        if let Some(dr) = desc_rect {
            ui.interact(dr, desc_id, Sense::hover()).widget_info(|| {
                WidgetInfo::labeled(Role::Label, enabled, desc_label.clone().unwrap_or_default())
            });
        }

        // 左图标（字形在 20 上限 cell 内居中）
        if icon_present {
            let (g, cell) = (icon_galley.unwrap(), icon_cell.unwrap());
            let cell_rect = Rect::from_min_size(
                pos2(
                    rect.left()
                        + HEADER_PADDING.left as f32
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
                fg,
            );
        }
        painter.galley(header_rect.min, header_galley, fg);
        if let Some(dr) = &desc_rect {
            painter.galley(dr.min, desc_galley.clone().unwrap(), desc_fg);
        }

        // chevron（32 cell 贴右缘 [right−44, right−12] 垂直居中；字形
        // 16px 按 expanded 切 E70D/E70E——决策 6 静态字形切换；底/边全
        // 透明不画，装饰无 a11y 节点——官方 AccessibilityView=Raw 直译）
        let glyph: WidgetText = icons::icon_text(
            if *expanded {
                icons::icon::CHEVRON_UP
            } else {
                icons::icon::CHEVRON_DOWN
            },
            SETTINGS_EXPANDER_CHEVRON_ICON_SIZE,
        )
        .into();
        let gg = glyph.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        );
        let cell_rect = Rect::from_min_size(
            pos2(
                rect.right() - chevron_area,
                center_y - SETTINGS_EXPANDER_CHEVRON_SIZE * 0.5,
            ),
            vec2(
                SETTINGS_EXPANDER_CHEVRON_SIZE,
                SETTINGS_EXPANDER_CHEVRON_SIZE,
            ),
        );
        painter.galley(
            pos2(
                cell_rect.center().x - gg.size().x * 0.5,
                cell_rect.center().y - gg.size().y * 0.5,
            ),
            gg,
            fg,
        );

        // 焦点环（家族化 Outside accent；环角随形态分级——与底/边框同角）
        if body.has_focus() {
            crate::paint_focus_ring(ui, &body, rect, corner);
        }
    }

    // Content 右槽（官方 Content 属性直译——header 右槽非子项集，坑注）：
    // 右对齐锚定反推（右界 = rect.right − chevron 区 44；左界 = 文本列
    // 右缘 + 右沟 24）。闭包子 Ui 执行（样式隔离）+ 命中隔离（本体注册
    // 序在闭包控件前——setting_card r2-M6 同构）
    if let Some(action) = content {
        let col_left = rect.left() + HEADER_PADDING.left as f32 + icon_area;
        let content_right = rect.right() - chevron_area;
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

    // 子项区（展开态）：布局瞬到全高 + 整块内容平移 + 裁切（决策 5
    // 直译——探针已实证可行）
    if *expanded {
        // header allocate 后外层 cursor 带 item_spacing——展开区贴 header
        // 底，先回退（探针坑：家族 spacing 家规下的接缝修正）
        ui.add_space(-ui.spacing().item_spacing.y);

        // 占位高度：items 实高记忆（上一帧实测流高）先行——动画偏移量
        // 依赖实高（模块坑注）；首帧展开 MinHeight 16 兜底
        let remembered = ui.ctx().memory(|mem| mem.data.get_temp::<f32>(flow_id));
        let flow_h = remembered
            .unwrap_or(SETTINGS_EXPANDER_CONTENT_MIN_HEIGHT)
            .max(SETTINGS_EXPANDER_CONTENT_MIN_HEIGHT);
        let (area_rect, _area) = ui.allocate_exact_size(vec2(width, flow_h), Sense::hover());

        // 平移量与裁切区（满位系）：整块内容画在 dy 偏移位；clip 可见区
        // [header 底, header 底 + t×实高]（探针定论——命中跟随 clip）
        let dy = -(1.0 - progress) * flow_h;
        let clip = Rect::from_min_max(
            pos2(rect.left(), rect.bottom()),
            pos2(rect.right(), rect.bottom() + progress * flow_h),
        );

        // 底/边框占位 Shape::Noop（先于子项插入序——流后回填，setting_card
        // 换向分支先例）；带 clip 的 painter（动画期偏移位越界部分裁除）
        let cp = ui.painter().with_clip_rect(clip);
        let bg_idx = cp.add(Shape::Noop);
        let border_idx = cp.add(Shape::Noop);

        // 子项内容子 Ui：max_rect = 占位区再平移 dy、仅子项内容再上提
        // CONTENT_LIFT（探针定论次序——合成偏移 dy − 2；底/边框满位平移
        // 不含 LIFT，r1-M9 消歧）。new_child 不自动推进外层 cursor——
        // 布局推进由上面占位 allocate 承担，流距零（间距全由子项规格
        // 承担——setting_card 换向分支手法）
        let items_rect = area_rect.translate(Vec2::new(0.0, dy - SETTINGS_EXPANDER_CONTENT_LIFT));
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(items_rect)
                .layout(Layout::top_down(Align::LEFT)),
        );
        child.spacing_mut().item_spacing = Vec2::ZERO;
        child.set_clip_rect(clip); // paint + hit 双裁（探针实证）
        items(&mut child);

        // 实测流高（子项区自然高）；变化即记忆更新 + repaint（下帧占位
        // 修正——首帧展开必经此路：16 → 实测）
        let measured = child
            .min_rect()
            .height()
            .max(SETTINGS_EXPANDER_CONTENT_MIN_HEIGHT);
        if remembered != Some(measured) {
            ui.ctx()
                .memory_mut(|mem| mem.data.insert_temp(flow_id, measured));
            ui.request_repaint();
        }

        // 底/边框回填（满位系平移 dy——不含 LIFT）：底 expander_content_bg
        // + 边框 1,0,1,1（官方 ExpanderContentDownBorderThickness 直译）
        // 仅底两角 4、顶两角 0（官方 CornerRadiusConverter (0,0,BR,BL)
        // 直译——拼接缝双方直角）。顶边裁除法：stroke rect 上移 1px +
        // clip 下界 +1（四边 stroke 的顶边线落 [top−1, top] 被裁——净得
        // 左/右/底三边，无角穿帮）
        let content_rect = area_rect.translate(Vec2::new(0.0, dy));
        let content_corner = CornerRadius {
            nw: 0,
            ne: 0,
            sw: CORNER_CONTROL,
            se: CORNER_CONTROL,
        };
        cp.set(
            bg_idx,
            Shape::rect_filled(content_rect, content_corner, p.expander_content_bg),
        );
        let border_clip = clip.intersect(Rect::from_min_max(
            pos2(content_rect.left(), content_rect.top() + 1.0),
            pos2(content_rect.right(), content_rect.bottom()),
        ));
        let bp = ui.painter().with_clip_rect(border_clip);
        bp.set(
            border_idx,
            Shape::rect_stroke(
                content_rect.translate(Vec2::new(0.0, -1.0)),
                content_corner,
                Stroke::new(1.0, p.border_default),
                StrokeKind::Inside,
            ),
        );
    }

    body
}

/// Fluent 设置卡展开器子项档（官方 SettingsExpanderItem 样式档直译）：
/// MinHeight 52、顶部 1px 分隔线（恒含首项——官方 BorderThickness 0,1,0,0
/// 直译，线贴 header 底边）、圆角 0、padding 58,8,44,8（右 44 留 chevron
/// 列占位）；`clickable=true` 时 padding 右收 16（官方
/// ClickableSettingsExpanderItemStyle 直译）+ 可点击态 hover/pressed 档 +
/// 右缘箭头。内部列流与 [`super::setting_card::settings_card`] 横排
/// 同构（图标/文本/Content 三列常驻，无 ActionIcon 常驻列）。窄宽只做
/// 文本列换行（官方子项卡 476/286 换向/折图标不做——同容器 r1-I8
/// 偏离）。返回子项本体 `Response`。
///
/// `Option<impl Trait>` 推断限制：`None` 实参需类型标注——
/// `None::<&str>`（description）与 `None::<fn(&mut Ui)>`（content）。
pub fn settings_expander_item(
    ui: &mut Ui,
    clickable: bool,
    header: impl Into<WidgetText>,
    description: Option<impl Into<WidgetText>>,
    header_icon: Option<char>,
    content: Option<impl FnOnce(&mut Ui)>,
) -> Response {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    // id 预查（同容器口径）
    let id_base = ui.next_auto_id();
    let header_id = id_base.with(ITEM_HEADER_ID_SALT);
    let desc_id = id_base.with(ITEM_DESC_ID_SALT);
    let fade_id = id_base.with(ITEM_FADE_ID_SALT);

    let header_text: WidgetText = header.into();
    let header_label = header_text.text().to_string();
    let desc_text: Option<WidgetText> = description.map(Into::into);
    let desc_label = desc_text.as_ref().map(|t| t.text().to_string());

    let sense = if clickable {
        Sense::click() // 自带 FOCUSABLE
    } else {
        Sense::hover() // 不进焦点链（官方 IsTabStop=false 直译）
    };

    let available = ui.available_width();
    let padding_right = if clickable {
        SETTINGS_EXPANDER_ITEM_PADDING_CLICKABLE_RIGHT
    } else {
        SETTINGS_EXPANDER_ITEM_PADDING_RIGHT
    };
    let action_area = if clickable {
        SETTINGS_CARD_ACTION_ICON_MARGIN.left as f32 + SETTINGS_CARD_ACTION_ICON_MAX_SIZE
    } else {
        0.0
    };

    // 左图标（settings_card 同构：20 上限 cell + margin 2,0,20,0）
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
    let icon_present = icon_cell.is_some();
    let icon_area = if icon_present {
        SETTINGS_CARD_HEADER_ICON_MARGIN.left as f32
            + icon_cell.unwrap().x
            + SETTINGS_CARD_HEADER_ICON_MARGIN.right as f32
    } else {
        0.0
    };

    // 文本列换行宽预算（10-ui 平移式：available − padding.left(58) −
    // padding.right(44/16 按 clickable) − 图标区 − 右沟 24 − Content
    // 预算 120 −（clickable 时箭头区 27）——逐项不重复扣，clamp 0）
    let wrap_width = (available
        - SETTINGS_EXPANDER_ITEM_PADDING_LEFT
        - padding_right
        - icon_area
        - SETTINGS_CARD_TEXT_RIGHT_GAP
        - SETTINGS_CARD_CONTENT_MIN_WIDTH
        - action_area)
        .max(0.0);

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

    // 行高 = max(52, padding 纵向 + 文本列自然高)
    let row_h = SETTINGS_EXPANDER_ITEM_MIN_HEIGHT
        .max(SETTINGS_EXPANDER_ITEM_PADDING_VERTICAL * 2.0 + col_h);

    let (rect, body) = ui.allocate_exact_size(vec2(available, row_h), sense);
    body.widget_info(|| item_body_widget_info(clickable, enabled, header_label.clone()));

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let hovered = clickable && enabled && body.hovered();
        let pressed = clickable && enabled && body.is_pointer_button_down_on();

        // 底色档（静态 panel_bg 恒；可点击 rest/hover/pressed 淡入——
        // 子项无专属资源全继承卡档，research A5）；圆角 0（官方
        // SettingsExpanderItemStyle CornerRadius=0 直译）
        let fill = fade_fill(ui, fade_id, clickable, hovered, pressed, p);
        painter.rect_filled(rect, CornerRadius::same(0), fill);

        // 顶部分隔线 1px（官方 BorderThickness 0,1,0,0 恒含首项直译——
        // 首项线贴 header 底边；线 = 自身 rect 顶缘内 1px rect_filled，
        // 不占位、不计入布局——仅借 menu_separator 绘制次序；色
        // border_default——官方继承卡边刷直译，r1-I7）
        painter.rect_filled(
            Rect::from_min_max(rect.left_top(), pos2(rect.right(), rect.top() + 1.0)),
            CornerRadius::same(0),
            p.border_default,
        );

        // 前景档（settings_card 可点击档直译——子项本体是可点击卡，
        // pressed 前景退档适用；静态恒 Rest）
        let fg = if pressed {
            p.text_secondary
        } else if enabled {
            p.text_primary
        } else {
            p.text_muted
        };
        let desc_fg = if enabled {
            p.text_secondary
        } else {
            p.text_muted
        };

        let center_y = rect.center().y;
        let col_left = rect.left() + SETTINGS_EXPANDER_ITEM_PADDING_LEFT + icon_area;
        let col_top = center_y - col_h * 0.5;
        let header_rect = Rect::from_min_size(pos2(col_left, col_top), header_galley.size());
        let desc_rect = desc_galley.as_ref().map(|g| {
            Rect::from_min_size(pos2(col_left, col_top + header_galley.size().y), g.size())
        });

        // 段级 a11y 节点（静态 header 段 + 两态 desc 段——settings_card
        // register_segments 同构）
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

        // 左图标（字形在 20 上限 cell 内居中）
        if icon_present {
            let (g, cell) = (icon_galley.unwrap(), icon_cell.unwrap());
            let cell_rect = Rect::from_min_size(
                pos2(
                    rect.left()
                        + SETTINGS_EXPANDER_ITEM_PADDING_LEFT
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
                fg,
            );
        }
        painter.galley(header_rect.min, header_galley, fg);
        if let Some(dr) = &desc_rect {
            painter.galley(dr.min, desc_galley.clone().unwrap(), desc_fg);
        }

        // 右缘箭头（仅可点击态；E974 13px 贴右缘垂直居中——settings_card
        // 可点击档直译；箭头不退档）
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
                    rect.right() - padding_right - cell_w,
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
                if enabled {
                    p.text_primary
                } else {
                    p.text_muted
                },
            );
        }

        // 焦点环（仅可点击态；环角 0 随子项方角形态）
        if clickable && body.has_focus() {
            crate::paint_focus_ring(ui, &body, rect, CornerRadius::same(0));
        }
    }

    // Content 右槽（右对齐锚定反推同 settings_card 横排；闭包子 Ui 执行
    // + 命中隔离——本体注册序在闭包控件前）
    if let Some(action) = content {
        let col_left = rect.left() + SETTINGS_EXPANDER_ITEM_PADDING_LEFT + icon_area;
        let content_right = rect.right() - padding_right - action_area;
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
}

/// 子项本体 a11y 信息（双形态分流照 settings_card：可点击 = Role::Button +
/// label = Header 文本；静态 = Role::Group 无名——空串 label 被 egui
/// filter 掉、enabled 槽仍传 ui.is_enabled()）
fn item_body_widget_info(clickable: bool, enabled: bool, header_label: String) -> WidgetInfo {
    if clickable {
        WidgetInfo::labeled(Role::Button, enabled, header_label)
    } else {
        WidgetInfo::labeled(Role::Group, enabled, "")
    }
}

/// 子项段级 a11y 节点（settings_card 同构复制——零触碰纪律下不复用其
/// 私有 fn）：header 段仅静态态注册（可点击态本体 label = Header 文本，
/// 撞名规避）；description 段两态都注册。hover 级不抢命中。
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

/// 底色档淡入（header 行与子项共用算法——Rest panel_bg / hover hover_bg /
/// pressed pressed_bg；官方 ExpanderHeaderBackground 系资源 + 子项继承
/// 卡档直译，research A5）：`active` = 有交互档位（header 行 enabled /
/// 子项 clickable），false 恒 Rest 底。动画值 0→1 rest→hover、1→2
/// hover→pressed（与 setting_card::card_fill 同型不同源——坑注）；
/// kittest run() 跑到动画收敛——快照终态色确定。
fn fade_fill(
    ui: &Ui,
    fade_id: Id,
    active: bool,
    hovered: bool,
    pressed: bool,
    p: &Palette,
) -> Color32 {
    if !active {
        return p.panel_bg;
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
        mix_colors(p.panel_bg, p.hover_bg, t.clamp(0.0, 1.0))
    } else {
        mix_colors(p.hover_bg, p.pressed_bg, (t - 1.0).clamp(0.0, 1.0))
    }
}
