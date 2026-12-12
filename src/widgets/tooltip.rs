//! tooltip / tooltip_bottom——悬停/键盘聚焦提示（WinUI 3 ToolTip 直译，
//! 弹层家族成员）。
//!
//! 附着于控件的 [`Response`]，悬停或键盘聚焦时显示 Fluent 档弹层——
//! 工具条图标钮读法、表单字段说明、状态缩写释义。注入路径：egui
//! [`Tooltip::for_widget`] + pub `popup` 字段覆写（align / frame /
//! open）——时序/单例/层内互斥/点击滚动关闭白得 egui 判定链。
//!
//! # 规格（权威见 docs/dev/components/tooltip.md）
//!
//! - 视觉：`layer_bg` 底 + 1px `border_default` + 圆角
//!   [`CORNER_CONTROL`](crate::spec::CORNER_CONTROL)(4)（官方 ToolTip
//!   特例——弹层家族 Flyout/Menu 是 8，官方自身分叉两处各跟官方）+
//!   [`TOOLTIP_PADDING`](9,6,9,8) + 内容 [`TOOLTIP_MAX_WIDTH`](320)
//!   上限 + 文字 [`FONT_SIZE_SMALL`](crate::spec::FONT_SIZE_SMALL)(12)
//!   `text_primary` 自动换行；无阴影
//! - 动画：开启淡入 [`TOOLTIP_FADE_SECS`](0.083s)——本库自实现的淡入
//!   （官方 FadeInThemeAnimation 直译）；egui 弹层另自带一条淡入叠在
//!   上面（`style.animation_time`，egui 缺省 0.2 秒，`Popup` 没有关它
//!   的开关——弹层家族共性，见 popup.rs 模块坑注）；关闭即移除无淡出
//!   （egui 数据态）
//! - 定位：上方居中于锚件（放不下显式翻下方）/ 下方居中（放不上翻
//!   上方）——`align_alternatives` 显式对侧切片，勿留 None（None 默认
//!   回退 15 档全参与，越出上下两档定义）；锚点是 widget 矩形非指针
//! - 时序：首显 0.8s（install_styles 钉 `interaction.tooltip_delay`
//!   ——官方默认系统档 SPI 2×400ms 直译）；grace 0.2s 窗口内换锚立即
//!   显；键盘聚焦即时显（focus 分支不吃 delay）
//!
//! # 坑注（实测教训，正典 tooltip.md 同源）
//!
//! - **弹层家族圆角分叉**：官方 ToolTip 4（ControlCornerRadius）vs
//!   Flyout/Menu 8（OverlayCornerRadius）是官方自身分档——本库两处各
//!   跟官方，tooltip 勿「统一」改 8、flyout 勿改 4
//! - **官方「5 秒自动消失」是死代码**：SPI_GETMESSAGEDURATION 取值后
//!   零消费、close timer 零挂接（main 开源面）——egui 亦无自动关闭，
//!   两边实况一致，勿按 UWP 文档补做
//! - **无 Esc 关闭**：should_show_tooltip 全链无 Escape 判定；Popup 的
//!   Esc 关闭链只服务 open_popups 注册的 Menu/Flyout（Tooltip kind 不
//!   注册、OpenKind::Open/Closed 分支空操作——按 Esc 至多一帧闪烁即
//!   重开）；官方 Esc 亦不关 tooltip——两边 Esc 面恰好一致。键盘关闭
//!   唯一官方入口 Ctrl down→up 不复刻（egui 无该键序判定）；滚动/点击
//!   关闭是 egui 链语义
//! - **键盘聚焦触发是自实现**：egui 判定链 enabled 路径强制指针悬停、
//!   无 focus 通道——组合开条件（`should_show_tooltip(resp, true) ||
//!   (resp.has_focus() && 无他属 tooltip 开)`）对齐官方 GotFocus UIA
//!   判定；open 条件逐帧重估、失焦自动关。**交互边**（P1 探针实测，
//!   跟实现、申报与官方差异）：(a) 悬停→Tab 交接让位——焦点分支被
//!   owner temp 压住不开、指针撤离后至多一帧滞后顶上（纯
//!   `|| has_focus` 实测持续双开非 1 帧瞬态——判定链「own tooltip
//!   open + 指针在锚件 rect → 提前 true」短路在 prev-pass claim 检查
//!   之前，悬停侧每帧复活；a″ 让位手法消灭之）；(b) 焦点驻留压倒悬停
//!   接管（单向优先，官方「新开优先」双向）；(c) 聚焦触发即时显
//!   （focus 分支不吃 delay，官方键盘档走 800ms）
//! - **focus 分支单例让位走自维护 owner temp**：egui
//!   `prev_pass_state`/pass_state claim 读写是 pub(crate) 不可外读——
//!   show 成功写 `(owner_id, pass_nr)` temp（[Id::unique] 哈希源进程
//!   稳定），focus 分支读 `owner≠self && pass+1≥当前 pass` 即让位；
//!   **temp key 按 viewport 分桶**（`with(ctx.viewport_id())`——ctx.data
//!   是 Context 级共享而 cumulative_pass_nr 按 viewport 计数，不分会
//!   主窗记账压制副窗键盘 tooltip）。多窗口推演（kittest 单窗口测不了
//!   多 viewport，实机自测留待消费方）：主窗 show 记账写主窗 key、副窗
//!   focus 分支读副窗 key 得 None 不让位——副窗键盘 tooltip 正常开；
//!   pass 写读同 viewport 同桶，数值可比。**key 求值须在 data 闭包
//!   外**：闭包持 Context 锁期间再调 viewport_id()（同样取锁）会同
//!   线程重入死锁（实测踩坑：epaint RwLock 10s DEBUG PANIC，恰在
//!   tooltip 真显的帧触发）。单窗口内跨层互斥（比 egui
//!   每层口径严）、跨窗口互不压制（每窗口一枚）；只记本库 tooltip()
//!   路径——消费方直接用 egui on_hover_text 残余链不进 owner 记账，
//!   focus 分支对其不让位
//! - **首显 0.8s 是系统参数派生值**：官方 = SPI_GETMOUSEHOVERTIME×2
//!   （默认 400ms，用户系统可变）；本库钉 0.8 直译默认系统档，系统参数
//!   不可读。生效面 = 全部 tooltip 链（install_styles 槽位改动波及
//!   on_hover_text 残余调用点——本库已无，调用方可能有）
//! - **重显窗口语义比官方快**：grace 0.2s 与官方 BETWEEN_SHOW_DELAY
//!   200ms 数值恰合，但窗口内 egui 立即显（0ms）vs 官方 600ms——不调
//! - **安全区不复刻**：官方 owner∪tooltip 凸包内保持（静止也算）；
//!   egui 纯文本离锚即关（仅交互内容有射线保开）——宽 tooltip 场景
//!   egui 先关
//! - **锚点是 widget 矩形非指针**：官方 Top 档「上方居中于指针」在
//!   egui 语境对位为「上方居中于锚件」——大锚件（长按钮）时聚中不聚
//!   指针
//! - **MaxWidth 走 set_max_width**：`Popup::width` 是初始尺寸提示
//!   （Area::default_width——contents smaller shrink、overflow grow），
//!   非上限——320 上限走内容闭包 `ui.set_max_width`（egui
//!   on_hover_text 同款）；外框宽 = 内容 + padding 18 + stroke 2
//!   （≤ 340）
//! - **淡入载体（P4 定稿分支 C）**：Fluent frame 经
//!   `.frame(fluent.multiply_with_opacity(alpha))` 注入 + 内容闭包
//!   `ui.set_opacity(alpha)`——frame 自身色乘透明度与内容同 α 全覆盖
//!   （frame 原样注入实测撕裂：底由 Area 层 Ui 画、内容 set_opacity
//!   管不到）。**alpha 计时**：egui `animate_value_with_time` 新 id
//!   首帧直达目标值不能驱动从 0 起的淡入——出生时间戳手法（temp 存
//!   首次显帧 `ctx.time`，α=((t-birth)/FADE).clamp(0,1)，α<1 时
//!   request_repaint 推进）
//! - **a11y 显式保全（P2 定稿）**：describe_for_accessibility 私有、
//!   on_hover_text 会双弹层——accesskit_node_builder +
//!   has_accesskit_node 写链逐条件复刻（description 空则置；role≠Label
//!   且 labelled_by 空且 label 空/空白才 set_label）；弹层内容节点
//!   Label 以值具名（accesskit Role::Label 语义 value 即名字）
//! - **icon_button tip 通道已切换**：签名不变、弹层换 Fluent 档（行为
//!   变化申报）；tip 兼 a11y label 链不变
//! - **关闭等待动画不可达**：官方 IsOpen=false 等 FadeOut 完才真关；
//!   egui 弹层存在性是数据态、关闭即移除——无淡出是有意为之非缺失
//! - **Mouse/Left/Right 档不做**：官方 PlacementMode 五成员（Top 默认/
//!   Bottom/Left/Right/Mouse 显式 opt-in 且键盘回落 Top）；系统默认
//!   偏移 Keyboard 12·Mouse 20·Touch 44、Mouse 档纵移 11、双轴 2px
//!   容差、PlacementRect 避让矩形——全部留档不复刻
//! - **富内容闭包不做**：`Tooltip.popup` 字段 pub——整体替换或 builder
//!   方法链（align/align_alternatives/frame/width）调用方可自覆写组合
//!   富内容——本库只提供纯文本两函数
//! - **disabled 默认不弹；opt-in 变体见 [`tooltip_on_disabled`]**
//!   （迭代㉙改写）：官方 ToolTips Guidelines 无 disabled 条目、WinUI 实机
//!   默认不弹（2026-11-19-tooltip 档案裁定「首期不做」）——默认路径维持
//!   不弹；使用方点名触发、按非官方形态方法论（2026-11-20 登记）以可选项
//!   提供、默认不启用。变体判定链与上游 `Tooltip::for_disabled` 同源
//!   （`open(!enabled && should_show_tooltip)`，disabled 分支内部 =
//!   `ctx.rect_contains_pointer`——控件不吃输入但指针在 rect 内可判），
//!   delay/grace 链在分支之后照常生效、时序同现役档
//! - **官方两代模板差异**：老链 OuterBorderEdge/无圆角/Padding
//!   8,5,8,7/实色底 vs v2 InnerBorderEdge/圆角 4/Padding 9,6,9,8/
//!   亚克力——本库锚 v2；官方两套背景键并存（ToolTipBackground 兼容键
//!   vs ToolTipBackgroundBrush 样式用键）引错键拿旧值
//! - **自动化事件不模拟**：官方 ToolTipOpened/Closed 广播——egui 无
//!   自动化事件通道
//! - **多 tooltip 堆叠语义不引入**：egui 多次 on_hover_text 竖排堆叠
//!   是内建行为；本函数路径单 tooltip（官方全局单例同构）

use egui::{
    Context, CornerRadius, Frame, Id, Margin, RectAlign, Response, Role, Stroke, Tooltip, Ui,
    WidgetText,
};

use crate::palette::{Palette, palette};
use crate::spec::{CORNER_CONTROL, FONT_SIZE_SMALL};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 弹层内容最大宽（官方 ToolTipMaxWidth 320）
pub const TOOLTIP_MAX_WIDTH: f32 = 320.0;

/// 开启淡入时长（官方 FadeInThemeAnimation 直译；家族精确档）
pub const TOOLTIP_FADE_SECS: f32 = 0.083;

/// 弹层内容 padding（官方 ToolTipBorderPadding "9,6,9,8" 直译，
/// 非对称 Margin 载体——FLYOUT_PADDING 同型先例）
pub const TOOLTIP_PADDING: Margin = Margin {
    left: 9,
    right: 9,
    top: 6,
    bottom: 8,
};

/// Top 档翻面备选（放不下翻下方——显式切片，勿留 None）
const TOP_ALTERNATIVES: &[RectAlign] = &[RectAlign::BOTTOM];

/// Bottom 档翻面备选（放不上翻上方）
const BOTTOM_ALTERNATIVES: &[RectAlign] = &[RectAlign::TOP];

/// focus 分支让位 owner temp 的 salt（key = 稳定源 + viewport 分桶，见
/// [`owner_key`]；[Id::unique] 哈希源进程稳定）
const OWNER_KEY_SOURCE: &str = "fluent_tooltip_owner";

/// 淡入出生时间戳 temp 的 salt（key = 锚件 id 派生）
const FADE_BIRTH_SALT: &str = "fluent_tooltip_fade_birth";

/// 悬停/键盘聚焦提示——Fluent 档弹层，默认上方居中于锚件（放不下翻
/// 下方）。
///
/// `resp` 为锚控件 Response；`text` 纯文本自动换行。每帧调用（跟随
/// 控件渲染路径）；disabled 默认不弹（opt-in 变体见
/// [`tooltip_on_disabled`]）。时序：首显 0.8s（install_styles
/// 钉 `tooltip_delay`）、grace 0.2s 窗口内换锚立即显、键盘聚焦即时显
/// 且失焦自动关。
///
/// owner 记账边界：键盘聚焦分支的单例让位**按 viewport 一枚记账**
/// （同窗口跨层互斥、跨窗口互不压制；多窗口推演与自测边界见模块坑注
/// 「focus 分支单例让位」条）——只记本库 `tooltip`/`tooltip_bottom`
/// 路径，消费方直接用 egui `on_hover_text` 的残余链不进记账，聚焦
/// 分支对其不让位。
///
/// 富内容（控件/多段排版）不做封装——`egui::Tooltip::for_widget(&resp)`
/// 后覆写 pub `popup` 字段的 builder 链（align / align_alternatives /
/// frame / width / open）可自组合；`egui::Tooltip::for_enabled(&resp)`
/// 是纯悬停语义的现成入口（判定链白得，无键盘聚焦分支）。
pub fn tooltip(resp: &Response, text: impl Into<String>) {
    tooltip_directional(resp, text, RectAlign::TOP, TOP_ALTERNATIVES, false);
}

/// 下方档变体：弹层在锚件下方居中（放不上翻上方）。时序、owner 记账
/// 边界与富内容自组合指引同 [`tooltip`]（模块坑注为全量契约）。
pub fn tooltip_bottom(resp: &Response, text: impl Into<String>) {
    tooltip_directional(resp, text, RectAlign::BOTTOM, BOTTOM_ALTERNATIVES, false);
}

/// [`tooltip`] 的 disabled opt-in 变体（**非官方形态**——官方 ToolTips
/// Guidelines 无 disabled 条目、WinUI 默认不弹；使用方点名触发、按
/// 非官方形态方法论以可选项提供、默认不启用——坑注申报）：disabled 控件
/// 悬停弹、enabled 控件行为与 [`tooltip`] 完全一致（同一条 open 组合链，
/// 仅 disabled 分支分叉）。判定链与 egui 上游 `Tooltip::for_disabled`
/// 同源（`!enabled && should_show_tooltip`——disabled 分支内部 =
/// `ctx.rect_contains_pointer`）；时序吃 `tooltip_delay`/grace 同现役档。
pub fn tooltip_on_disabled(resp: &Response, text: impl Into<String>) {
    tooltip_directional(resp, text, RectAlign::TOP, TOP_ALTERNATIVES, true);
}

/// [`tooltip_bottom`] 的 disabled opt-in 变体（非官方形态坑注同
/// [`tooltip_on_disabled`]）：disabled 控件悬停弹（弹层在锚件下方，
/// 方位档同 [`tooltip_bottom`]）、enabled 控件行为与 [`tooltip_bottom`]
/// 完全一致。
pub fn tooltip_bottom_on_disabled(resp: &Response, text: impl Into<String>) {
    tooltip_directional(resp, text, RectAlign::BOTTOM, BOTTOM_ALTERNATIVES, true);
}

/// 两方向共用路径（P1 a″ 组合开条件 + P4 分支 C 淡入载体）；
/// `on_disabled` = disabled 分叉开关（现役两函数传 false——默认路径
/// 零扰动；opt-in 变体传 true）。
fn tooltip_directional(
    resp: &Response,
    text: impl Into<String>,
    align: RectAlign,
    alternatives: &'static [RectAlign],
    on_disabled: bool,
) {
    let text = text.into();
    let ctx = resp.ctx.clone();

    // 组合开条件（P1 a″ 定稿 + 迭代㉙ disabled 分叉）：enabled 分支 = 现役链
    // 逐字（egui 判定链 || focus 分支——让位他属 tooltip，见模块坑注交互边
    // (a)）；disabled 分支 = 上游 Tooltip::for_disabled 判定语义对齐
    // （containers/tooltip.rs L63-68：`for_disabled` =
    // `open(!response.enabled() && should_show_tooltip(response, true))`，
    // disabled 分支内部 = `ctx.rect_contains_pointer(layer_id, rect)`——
    // 控件不吃输入但指针在 rect 内可判；delay/grace/only-when-still 链在
    // 分支之后照常生效、变体白得）
    let other_open = other_tooltip_open(&ctx, resp.id);
    let open = if resp.enabled() {
        Tooltip::should_show_tooltip(resp, true) || (resp.has_focus() && !other_open)
    } else {
        on_disabled && Tooltip::should_show_tooltip(resp, true)
    };

    // 淡入 alpha（仅开态推进；关闭帧恒 1 不触动画记账）
    let alpha = if open { fade_alpha(&ctx, resp) } else { 1.0 };

    let mut t = Tooltip::for_widget(resp);
    t.popup = t
        .popup
        .align(align)
        .align_alternatives(alternatives)
        .frame(fluent_frame(palette(ctx.theme()), alpha))
        .open(open);
    if t.show(|ui| content(ui, &text, alpha)).is_some() {
        remember_owner(&ctx, resp.id);
    }

    // a11y 显式保全（P2）：与弹层链并行、每帧幂等
    preserve_accessibility(resp, &text);
}

/// Fluent 档弹层 frame（layer_bg + 1px border_default + CORNER_CONTROL +
/// TOOLTIP_PADDING；无阴影——家族纪律）。alpha 经
/// `multiply_with_opacity` 乘入 frame 自身色（P4 分支 C 全覆盖淡入）。
fn fluent_frame(p: &Palette, alpha: f32) -> Frame {
    Frame {
        inner_margin: TOOLTIP_PADDING,
        fill: p.layer_bg,
        stroke: Stroke::new(1.0, p.border_default),
        corner_radius: CornerRadius::same(CORNER_CONTROL),
        ..Frame::new()
    }
    .multiply_with_opacity(alpha)
}

/// 弹层内容：small 字号 text_primary 自动换行 + 320 上限（set_max_width
/// ——`Popup::width` 是初始尺寸提示非上限）；opacity 覆盖文字侧（底/边
/// 由 frame.multiply_with_opacity 覆盖——同 α 全覆盖）。
fn content(ui: &mut Ui, text: &str, alpha: f32) {
    ui.set_opacity(alpha);
    ui.set_max_width(TOOLTIP_MAX_WIDTH);
    let p = palette(ui.ctx().theme());
    let label: WidgetText = WidgetText::from(text)
        .size(FONT_SIZE_SMALL)
        .color(p.text_primary);
    ui.add(egui::Label::new(label).wrap());
}

/// owner temp 的 key：进程稳定源 + **viewport 分桶**（M1——`ctx.data`
/// 是 Context 级共享而 `cumulative_pass_nr` 按 viewport 计数，不分会
/// 主窗记账压制副窗键盘 tooltip；`ViewportId` 无 Debug 不满足
/// `AsIdSalt`，取其内字段 `Id` 作 salt）。
fn owner_key(ctx: &Context) -> Id {
    Id::unique(OWNER_KEY_SOURCE).with(ctx.viewport_id().0)
}

/// focus 分支让位判据：他属 tooltip 在开（本帧或上一帧写过 owner 且
/// 非自身）。
fn other_tooltip_open(ctx: &Context, self_id: Id) -> bool {
    let pass = ctx.cumulative_pass_nr();
    // key 须在 data 闭包外求值——闭包持 Context 锁期间再调
    // viewport_id()（同样取锁）会同线程重入死锁（M1 实测踩坑：
    // epaint RwLock 10s DEBUG PANIC）
    let key = owner_key(ctx);
    ctx.data(|d| d.get_temp::<(Id, u64)>(key))
        .is_some_and(|(id, p)| id != self_id && p + 1 >= pass)
}

/// show 成功后记账 owner（focus 分支让位判据的数据源）。
fn remember_owner(ctx: &Context, id: Id) {
    let pass = ctx.cumulative_pass_nr();
    // key 提到 data_mut 写锁外求值（同 other_tooltip_open——闭包内调
    // viewport_id() 死锁）
    let key = owner_key(ctx);
    ctx.data_mut(|d| d.insert_temp(key, (id, pass)));
}

/// 淡入 alpha：出生时间戳手法（egui animate_value_with_time 新 id 首帧
/// 直达目标值，不能驱动从 0 起的淡入）。首次显帧记账 `ctx.time`，
/// α=((t-birth)/FADE).clamp(0,1)；α<1 时 request_repaint 推进至收敛。
fn fade_alpha(ctx: &Context, resp: &Response) -> f32 {
    let now = ctx.input(|i| i.time);
    let birth_id = resp.id.with(FADE_BIRTH_SALT);
    let birth = if Tooltip::was_tooltip_open_last_frame(ctx, resp.id) {
        ctx.data(|d| d.get_temp::<f64>(birth_id)).unwrap_or(now)
    } else {
        ctx.data_mut(|d| d.insert_temp(birth_id, now));
        now
    };
    let alpha = ((now - birth) / TOOLTIP_FADE_SECS as f64).clamp(0.0, 1.0) as f32;
    if alpha < 1.0 {
        ctx.request_repaint();
    }
    alpha
}

/// a11y 显式保全（P2 定稿）：describe_for_accessibility 私有、
/// on_hover_text 会双弹层——accesskit_node_builder +
/// has_accesskit_node 写链逐条件复刻其函数体（幂等）。
fn preserve_accessibility(resp: &Response, text: &str) {
    if resp.ctx.has_accesskit_node(resp.id) {
        resp.ctx.accesskit_node_builder(resp.id, |node| {
            if node.description().is_none() {
                node.set_description(text);
            }
            // Label 以值具名、labelled_by 具名件已有名——都不覆写
            if node.role() != Role::Label
                && node.labelled_by().is_empty()
                && node.label().is_none_or(str::is_empty)
            {
                node.set_label(text);
            }
        });
    }
}
