//! Fluent 流式布局（qfw FlowLayout / AdaptiveFlowLayout 直译；非官方形态 opt-in）。
//! 规格真源：docs/dev/components/flow-layout.md（设计期：10-ui / 20-api）。
//!
//! 两个入口（纯布局、零绘制、零状态、无 a11y 语义）：
//!
//! - [`flow_layout`] / [`FlowLayout`]：按顺序左到右排项、放不下（严格 `>`）
//!   换行；行高 = 行内最高项；行内项左上对齐、保持自身自然尺寸。适合标签组、
//!   按钮组、混合尺寸小件的自动换行。
//! - [`adaptive_flow_layout`] / [`AdaptiveFlowLayout`]：按最小项宽算每行列数、
//!   把可用宽等分成等宽卡片（可设最大卡宽封顶）；每项装进固定宽 cell（高随
//!   内容）。适合卡片墙 / 设置卡列表 / 图片网格等希望每行填满、随可用宽自动
//!   增减列数的场景。
//!
//! 选型：单行横排用 `ui.horizontal*`；一列纵排用 `ui.vertical` /
//! `Layout::top_down`。
//!
//! 坑注（实测教训）：
//!
//! 1. **超宽首项撑宽容器**：首项宽于可用宽时放首行并溢出右缘（egui
//!    `layout.rs:517` 首项不换行），且容器 `min_rect`/`max_rect` 被内容撑到
//!    超宽项右缘——`InnerResponse.response.rect` 宽 = 内容宽，同一父级后续
//!    sibling 的位置与父可用宽都会被撑大。本件不钳制（Q1-a 裁定：接受 egui
//!    语义）；需避免请自行给项限宽。
//! 2. **`ui.horizontal` / `scope_builder` 作复合项不换行**：其可用宽语义是
//!    剩余宽而非自然宽（`initial_size.x = available_size_before_wrap().x`）或
//!    直接 `advance_cursor_after_rect` 绕过 wrap 判定。组合项请用
//!    `allocate_ui_with_layout(vec2(w, 0.0), …)` 固定宽包装。
//! 3. **`wrap_mode` 传播三面**：
//!    - Flow 容器 `style_mut().wrap_mode = Some(TextWrapMode::Extend)` 会沿
//!      `Arc` clone-on-write 继承到全部子 Ui（含固定宽子 Ui）。固定宽子 Ui 内
//!      要换行**必须显式重置** `ui.style_mut().wrap_mode`：子 Ui 用 `top_down`
//!      时置 `None` 即可，横排子 Ui 须显式 `Some(TextWrapMode::Wrap)`（`None`
//!      走 `ui.rs:628-645` 回落：横排 `left_to_right` 非 wrap 子 Ui 落回
//!      `Extend` 不换行，`top_down` 子 Ui 回落 `Wrap`）。
//!    - Adaptive 外层**显式** `ui.style_mut().wrap_mode =
//!      Some(TextWrapMode::Wrap)`（不依赖竖排 `top_down` 默认 `Wrap`）——保证
//!      嵌套在 Flow（`Extend`）内时 cell 仍按卡宽换行。
//!    - 直接 `ui.label` 在 Flow 容器内是单行原子项（Extend）；**不要**用
//!      `Label::wrap_mode(TextWrapMode::Wrap)` 作 Flow 项——其多行分支用
//!      `ui.max_rect().left()` 定位并按行 `allocate_rect`，会压住前项且被 tail
//!      压住。文本要换行请放进固定宽子 Ui 并显式重置 `wrap_mode`（见本坑注第 1 小节）。
//! 4. **`wrap_mode` / `item_spacing` 作用域隔离**：两者改在
//!    `allocate_ui_with_layout` 的子 Ui 上，不改父 Ui。
//! 5. **容器宽度必须 `set_min_width(avail)`**：不设时子 Ui 收缩到内容右缘，
//!    父布局后续项错位。
//! 6. **Adaptive cell 用 `set_min_width(w)` + `set_max_width(w)`**：只
//!    `set_min_width` 时内容溢出不收紧、只 `set_max_width` 时内容小于 `w` 时
//!    cell 会收缩；两者同用得精确 `w`，cell 内 `ui.available_width() = w`。
//!    cell 用 `Layout::top_down(Align::Min)` 不强拉（不拉伸）直接子控件，
//!    子控件保持自然宽。
//! 7. **Adaptive 必须显式 `end_row()`**：egui 自然 wrap 按宽度换行；`max`
//!    封顶使 `item_w` 变小时同一行会塞入超过 `cols` 个项，故每 `cols` 项用
//!    `end_row()` 强制换行（判据 `index.is_multiple_of(cols)`）。`max_w`
//!    封顶只钳 `item_w`、不重算 `columns`、行尾留白。
//! 8. **空闭包推进父级 `item_spacing`**：空容器响应 rect 高 0（y 不变），但
//!    `scope_dyn_shrunk` 的 `advance_cursor_after_rect` 使后续项起点 + 父
//!    `item_spacing.y`——连续空布局会留出纵向空隙。
//! 9. **容器 hover 不抢子项点击**：子 Ui 默认 `Sense::hover`（非 click），
//!    注册序在子项之前（下层）；`hit_test` 同层 tie 取后者 → 子项交互件命中
//!    优先，容器 `Response.clicked()` 恒 false。
//! 10. **负 `item_w` 会触发 egui debug_assert**（`ui.rs:1586-1589`
//!     `debug_assert!(desired_size.x >= 0.0 && desired_size.y >= 0.0)`）——
//!     `max_w` 可能为负时钳 0（`item_w.max(0.0)`）；负 `h_sp`/`v_sp` 钳 0。
//!     **零宽 cell 只对零尺寸内容成立**：`item_w = 0` 且
//!     `allocate_exact_size(0×20)` 得 0 宽 cell；普通内容如 `ui.label("a")`
//!     按自然宽溢出（不 panic，也不守零宽）。
//! 11. **Adaptive 空闭包仍算 cols**：无 cell 时 `cols`/`item_w` 无副作用，
//!     `InnerResponse` 只有 rect 高 0（无需短路返回）。
//! 12. **`qfw` `isTight` / 隐藏项**：immediate-mode 调用方不调用该项即不占
//!     位，等价 `isTight=True`；无「占位但不可见」开关（`ui.add_visible(false,
//!     ...)` 会保留占位但仍是 flow 项）。
//! 13. **Adaptive cell 文本换行靠外层显式 `Wrap` 重置**（不是「依赖竖排默
//!     认」）：`Ui::wrap_mode()` 的默认判定（`ui.rs:628-645`）只在
//!     `style.wrap_mode == None` 时生效——本件不依赖它。极端：`min_w ≤ 0` →
//!     1 列（`min_w ∈ (−h_sp, 0)` 同入 `min_w ≤ 0` 分支，不再按
//!     `min_w + h_sp > 0` 算出极大列数）。
//! 14. **无动画**：qfw `needAni` 默认关；immediate-mode 无 retained item
//!     动画通道，本件不做逐项几何动画 / 防抖（qfw 默认值亦为关）。

use egui::{Align, InnerResponse, Layout, TextWrapMode, Ui, vec2};

/// FlowLayout 默认水平项间距（qfw `_horizontalSpacing = 10`，flow_layout.py:29）。
pub const FLOW_LAYOUT_DEFAULT_HORIZONTAL_SPACING: f32 = 10.0;
/// FlowLayout 默认行间距（qfw `_verticalSpacing = 10`，flow_layout.py:28）。
pub const FLOW_LAYOUT_DEFAULT_VERTICAL_SPACING: f32 = 10.0;
/// AdaptiveFlowLayout 默认最小项宽（qfw `_widgetMinimumWidth = 200`，flow_layout.py:251）。
pub const ADAPTIVE_FLOW_LAYOUT_DEFAULT_WIDGET_MINIMUM_WIDTH: f32 = 200.0;
/// AdaptiveFlowLayout 默认水平间距（继承 qfw FlowLayout 默认 10，flow_layout.py:29）。
pub const ADAPTIVE_FLOW_LAYOUT_DEFAULT_HORIZONTAL_SPACING: f32 = 10.0;
/// AdaptiveFlowLayout 默认行间距（继承 qfw FlowLayout 默认 10，flow_layout.py:28）。
pub const ADAPTIVE_FLOW_LAYOUT_DEFAULT_VERTICAL_SPACING: f32 = 10.0;

/// Fluent 流式布局薄函数（默认间距 10.0 / 10.0——qfw FlowLayout 默认值直译）。
///
/// 容器宽 = 调用点 `available_width()` 撑满；内容区宽 = 容器宽；项按自然尺寸
/// 左到右排布、放不下（严格大于）换行；行高 = 行内最高项；行内项左上对齐
/// （`Align::Min`）。空闭包返回高 0 容器。零绘制、零状态、无 a11y 语义。
///
/// 容器内 `wrap_mode = Extend`（继承到全部子 Ui）：直接 `ui.label` 为单行原子项；
/// 固定宽子 Ui 内要换行须显式重置 `wrap_mode`——子 Ui 用 `top_down` 时置 `None`
/// 即可，横排子 Ui 须显式 `Some(TextWrapMode::Wrap)`。
///
/// 返回 `InnerResponse<R>`：`response.rect` = 容器矩形（宽 = `avail`、高 = 内容
/// 总高），`inner` = `add_contents` 返回值。
///
/// 注意：qfw 非官方形态（opt-in）——WinUI 3 稳定 api 无 FlowLayout 对位控件。
pub fn flow_layout<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    FlowLayout::new().show(ui, add_contents)
}

/// Fluent FlowLayout builder（全参数形态——薄函数 [`flow_layout`] 为默认间距
/// 便捷入口；qfw FlowLayout 直译，无动画无对齐无方向）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowLayout {
    horizontal_spacing: f32,
    vertical_spacing: f32,
}

impl Default for FlowLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl FlowLayout {
    /// 新建布局：默认水平间距 10.0 / 垂直间距 10.0
    /// （`FLOW_LAYOUT_DEFAULT_HORIZONTAL_SPACING` / `_VERTICAL_SPACING`）。
    pub fn new() -> Self {
        Self {
            horizontal_spacing: FLOW_LAYOUT_DEFAULT_HORIZONTAL_SPACING,
            vertical_spacing: FLOW_LAYOUT_DEFAULT_VERTICAL_SPACING,
        }
    }

    /// 同行相邻项间距（qfw `horizontalSpacing` 直译；负值钳 0）。
    pub fn horizontal_spacing(mut self, horizontal_spacing: f32) -> Self {
        self.horizontal_spacing = horizontal_spacing;
        self
    }

    /// 行间距（qfw `verticalSpacing` 直译；负值钳 0）。
    pub fn vertical_spacing(mut self, vertical_spacing: f32) -> Self {
        self.vertical_spacing = vertical_spacing;
        self
    }

    /// 渲染：见 [`flow_layout`]。
    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let avail = ui.available_width().max(0.0);
        ui.allocate_ui_with_layout(
            vec2(avail, 0.0),
            Layout::left_to_right(Align::Min).with_main_wrap(true),
            |ui| {
                ui.set_min_width(avail);
                ui.spacing_mut().item_spacing = vec2(
                    self.horizontal_spacing.max(0.0),
                    self.vertical_spacing.max(0.0),
                );
                ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
                add_contents(ui)
            },
        )
    }
}

/// Fluent AdaptiveFlowLayout 薄函数（默认最小项宽 200.0、最大项宽 None、
/// 间距 10.0 / 10.0——qfw AdaptiveFlowLayout 默认值直译）。
///
/// 按最小项宽算每行列数：`min_w > 0` 时
/// `cols = max(1, floor((avail + h_sp) / (min_w + h_sp)))`，否则 1 列；
/// 卡宽 `item_w = floor((avail − (cols−1)·h_sp) / cols)`（单列 = `avail`）；
/// 若设 `max_w` 且 `item_w > max_w` 则 `item_w = max_w`（列数不重算）；
/// `item_w` 钳 `≥ 0`。每 `cols` 项强制换行（`ui.end_row()`）。
/// 外层显式 `wrap_mode = Wrap`（cell 内文本按卡宽换行，嵌套 Extend 作用域仍成立）。
/// 闭包参数 `&mut AdaptiveFlowLayoutUi` 提供 `.item(|ui| …)`：每项占一个固定宽
/// `item_w` 的 `Layout::top_down(Align::Min)` cell（内 `available_width() == item_w`，
/// `set_min_width(item_w)` + `set_max_width(item_w)`）；cell 高 = 内容自然高。
///
/// 注意：qfw 非官方形态（opt-in）——WinUI 3 稳定 api 无 AdaptiveFlowLayout 对位控件。
pub fn adaptive_flow_layout<R>(
    ui: &mut Ui,
    add_contents: impl FnOnce(&mut AdaptiveFlowLayoutUi<'_>) -> R,
) -> InnerResponse<R> {
    AdaptiveFlowLayout::new().show(ui, add_contents)
}

/// Fluent AdaptiveFlowLayout builder（全参数形态——薄函数 [`adaptive_flow_layout`]
/// 为默认档便捷入口；qfw AdaptiveFlowLayout 直译，无动画无对齐）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptiveFlowLayout {
    widget_minimum_width: f32,
    widget_maximum_width: Option<f32>,
    horizontal_spacing: f32,
    vertical_spacing: f32,
}

impl Default for AdaptiveFlowLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl AdaptiveFlowLayout {
    /// 新建布局：最小项宽 200.0
    /// （`ADAPTIVE_FLOW_LAYOUT_DEFAULT_WIDGET_MINIMUM_WIDTH`）、
    /// 最大项宽 None（默认不封顶）、
    /// 水平/垂直间距 10.0 / 10.0（`ADAPTIVE_FLOW_LAYOUT_DEFAULT_HORIZONTAL_SPACING` /
    /// `ADAPTIVE_FLOW_LAYOUT_DEFAULT_VERTICAL_SPACING`）。
    pub fn new() -> Self {
        Self {
            widget_minimum_width: ADAPTIVE_FLOW_LAYOUT_DEFAULT_WIDGET_MINIMUM_WIDTH,
            widget_maximum_width: None,
            horizontal_spacing: ADAPTIVE_FLOW_LAYOUT_DEFAULT_HORIZONTAL_SPACING,
            vertical_spacing: ADAPTIVE_FLOW_LAYOUT_DEFAULT_VERTICAL_SPACING,
        }
    }

    /// 最小项宽（qfw `widgetMinimumWidth` / `setWidgetMinimumWidth` 直译——决定
    /// 每行列数的阈值；非硬下限，仅参与列数公式）。`≤ 0` 时退化 1 列（卡宽 =
    /// 可用宽）。
    pub fn widget_minimum_width(mut self, widget_minimum_width: f32) -> Self {
        self.widget_minimum_width = widget_minimum_width;
        self
    }

    /// 最大项宽封顶（qfw `widgetMaximumWidth` / `setWidgetMaximumWidth` 直译，
    /// 默认 `None` = 不封顶）：设值且均分卡宽大于它时把卡宽钳到该值，**列数不重算**
    /// （行尾留白）。参数 `impl Into<Option<f32>>`：`.widget_maximum_width(160.0)`
    /// 或 `.widget_maximum_width(None)` 均可。负值会把卡宽钳到 0（防御；零宽 cell
    /// 只对零尺寸内容成立，普通内容按自然宽溢出）。
    pub fn widget_maximum_width(mut self, widget_maximum_width: impl Into<Option<f32>>) -> Self {
        self.widget_maximum_width = widget_maximum_width.into();
        self
    }

    /// 同行相邻 cell 间距（qfw `horizontalSpacing` 直译；负值钳 0）。
    pub fn horizontal_spacing(mut self, horizontal_spacing: f32) -> Self {
        self.horizontal_spacing = horizontal_spacing;
        self
    }

    /// 行间距（qfw `verticalSpacing` 直译；负值钳 0）。
    pub fn vertical_spacing(mut self, vertical_spacing: f32) -> Self {
        self.vertical_spacing = vertical_spacing;
        self
    }

    /// 渲染：见 [`adaptive_flow_layout`]。
    pub fn show<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut AdaptiveFlowLayoutUi<'_>) -> R,
    ) -> InnerResponse<R> {
        let avail = ui.available_width().max(0.0);
        let h_sp = self.horizontal_spacing.max(0.0);
        let v_sp = self.vertical_spacing.max(0.0);
        let (columns, item_width) = adaptive_metrics(
            avail,
            self.widget_minimum_width,
            self.widget_maximum_width,
            h_sp,
        );
        ui.allocate_ui_with_layout(
            vec2(avail, 0.0),
            Layout::left_to_right(Align::Min).with_main_wrap(true),
            |ui| {
                ui.set_min_width(avail);
                ui.spacing_mut().item_spacing = vec2(h_sp, v_sp);
                ui.style_mut().wrap_mode = Some(TextWrapMode::Wrap);
                let mut state = AdaptiveFlowLayoutUi {
                    ui,
                    columns,
                    item_width,
                    index: 0,
                };
                add_contents(&mut state)
            },
        )
    }
}

/// AdaptiveFlowLayout 闭包上下文：逐项登记 cell（只由本件 `show` /
/// `adaptive_flow_layout` 构造并交予闭包；无公开构造函数，不能跨帧保存）。
pub struct AdaptiveFlowLayoutUi<'a> {
    ui: &'a mut Ui,
    columns: usize,
    item_width: f32,
    index: usize,
}

impl<'a> AdaptiveFlowLayoutUi<'a> {
    /// 一个固定宽 cell（宽 = `item_w`；`Layout::top_down(Align::Min)`；内
    /// `available_width() == item_w`；高 = 内容自然高）。返回该 cell 的
    /// `InnerResponse<R>`（`response.rect` = cell 矩形、`inner` = `add_contents`
    /// 返回值）。调用序满 `cols` 项时在 cell 前调用 `ui.end_row()` 强制换行。
    ///
    /// 不可在 `add_contents` 内递归调用 `.item`（会借用 `self` 冲突——Rust
    /// 借用检查器会拦；cell 内嵌套布局用 `flow_layout`/`adaptive_flow_layout`
    /// 另开容器）。
    pub fn item<R>(&mut self, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        if self.index > 0 && self.index.is_multiple_of(self.columns) {
            self.ui.end_row();
        }
        self.index += 1;
        let w = self.item_width;
        self.ui
            .allocate_ui_with_layout(vec2(w, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_min_width(w);
                ui.set_max_width(w);
                add_contents(ui)
            })
    }
}

fn adaptive_metrics(avail: f32, min_w: f32, max_w: Option<f32>, h_sp: f32) -> (usize, f32) {
    let columns = if min_w > 0.0 {
        (((avail + h_sp) / (min_w + h_sp)).floor()).max(1.0) as usize
    } else {
        1
    };
    let mut item_width = if columns > 1 {
        ((avail - (columns as f32 - 1.0) * h_sp) / columns as f32).floor()
    } else {
        avail
    };
    if let Some(max) = max_w
        && item_width > max
    {
        item_width = max;
    }
    (columns, item_width.max(0.0))
}
