//! Fluent 数字输入框（WinUI 3 NumberBox 直译；规格：迭代 change 10-ui.md
//! 权威表，正典回写归 docs/dev/components/number-box.md 文档阶段）。
//!
//! 数值字段的键入与步进，框本体与 [`super::text_edit`] 同源收敛档（32 高、
//! 1px `border_default`、聚焦 accent 2px 底边下划线、案 B 手势锁存清除钮）。
//! 值模型 **`Option<f64>` 单权威源**：`Some(v)` 有值、`None` = 官方 NaN
//! 「无值」语义直译（文本空、步进无效、清除即 None）。文本缓冲控件内
//! 自持（id 状态通道跨帧），value 是唯一权威；外部改 value 以 last-seen
//! 比对判定（同值重写不触发缓冲重写——每帧同值安全，改值宜在无焦点时
//! 进行，见 [`NumberBox::show`] 契约）。数显格式 `format!` 直出（Rust 浮点
//! shortest-roundtrip；解析无区域逗号通道）。
//!
//! stage2 起 Hidden / Inline 双档全语义在档：Hidden = 值模型 + 键盘步进 +
//! 清除钮；Inline 双钮见模块 doc「Inline 双钮」块与坑注。
//!
//! 坑注（迭代 review 实锤的机制结论，随实现留档；正典 30-spec §1 同源）：
//!
//! - **键盘步进预消费（探针 P1 定稿）**：TextEdit 读键走
//!   `input.filtered_events(&event_filter)`（egui builder.rs:1228）——
//!   与 `input.events` 同源。实现于 `ui.add` 前按帧首焦点预读
//!   （`mem.has_focus(id)`）经 `count_and_consume_key(Modifiers::NONE, key)`
//!   预消费 ↑↓/PageUp/PageDown（retain 删事件，input_state/mod.rs:712）
//!   ——TextEdit 看不到被消费的键（拦截不移动光标），步进量取返回计数。
//!   匹配走 `matches_logically`（modifiers.rs:211——NONE 图案不作 shift/alt
//!   否决，Shift+↑ 也步进），与官方 PreviewKeyDown 按裸键拦截不查修饰键
//!   同构。egui 内建方向键焦点导航不劫持（TextEdit 默认 event_filter 已含
//!   vertical_arrows——builder.rs:148，焦点豁免分支 memory/mod.rs:575）
//! - **GotFocus 全选（探针 P2 定稿）**：`response.gained_focus()` 上升沿
//!   `TextEditState::load` → `cursor.set_char_range(select_all_str)` →
//!   `store`——TextEdit 自存于 add 内（builder.rs:1085），我们的后存覆盖；
//!   下帧 TextEdit 载入时已聚焦（`owns_ime_events == has_focus`，memory/
//!   mod.rs:1069）跳过非聚焦选区坍缩分支（builder.rs:619-621）——全选渲染
//!   存活
//! - **Esc 丢焦豁免（探针 P3）**：egui 全局 Esc 交焦点清在 begin_pass
//!   （memory/mod.rs:598）——按下帧 `lost_focus()` 与
//!   `key_pressed(Escape)` 同帧恒真，豁免裁决式
//!   `lost_focus() && !key_pressed(Escape)`（egui DragValue 同款，
//!   drag_value.rs:532/579）同帧生效；缓冲回退写在豁免判定同帧——
//!   不豁免会把已回退的缓冲再提交回去
//! - **Enter 提交不保焦点**：egui singleline Enter 即 surrender_focus
//!   （builder.rs:1333「End input with enter」实锤）——提交语义经
//!   lost_focus 路径达成；官方 Enter 提交且焦点留框内，焦点行为偏离
//!   官方（框架差异申报）
//! - **官方加载期补解析无对应态**：官方 OnApplyTemplate「Text 已设、
//!   Value 未设本地值 → UpdateValueToText」（NB.cpp §225-230）是 XAML
//!   属性系统初始化态语义——本库 `Option<f64>` 无「未设」态、缓冲自持
//!   首帧即空，无一致触发面，不设提交点
//! - **解析不认 NaN/inf 字面量**：`f64::from_str` 接受 "nan"/"inf"——
//!   Some(NaN) 会滞死 None 联动与步进；非有限（`is_finite()` 闸）视同
//!   解析失败走回退（官方 NumberFormatter.ParseDouble 不认，语义对齐）
//! - **ValidationMode 二档砍为恒 clamp**：官方 Disabled 档（控件不干预）
//!   不做——解析成功恒 clamp 提交；min > max 是调用方契约（debug_assert，
//!   官方互夹是属性状态机语义、egui 即时参数无状态可夹）
//! - **清除钮宽 30 非官方 NumberBox 40**：官方同仓两代并存（NumberBox
//!   内嵌模板 MinWidth 40、标准 TextBox Width 30）——跟现役 text_edit
//!   30 口径（家族收敛）
//! - **清除钮可见判定以权威值为准**：本库「聚焦 + value 为 Some」，与
//!   text_edit 的「聚焦 + 缓冲非空」不同源（官方按 text 判）——边缘：
//!   全选删除未失焦时缓冲已空而 value 仍 Some，清除钮仍可见（点击照
//!   置 None，语义无害）
//! - **SpinButton role 经 WidgetInfo 覆写（探针 P4 定稿）**：egui 0.37
//!   WidgetInfo 持 accesskit Role 原值（data/output.rs:574 pub role）——
//!   裸 `WidgetInfo::new(Role::SpinButton)` 会丢 value/placeholder 通道；
//!   须 `WidgetInfo::text_edit(...)` 构造后直改 role 字段，三通道保全
//!   （response.rs:1016 set_role 映射经 `Response::widget_info` 注册，
//!   后到覆盖 TextEdit 自报 builder.rs:1088）。kittest a11y 名检查对
//!   SpinButton 生效（egui accessibility::is_input 含 SpinButton）——
//!   placeholder 在场即过（has_name = label 或 placeholder）
//! - **官方 Text 公开属性不暴露**：官方 Value/Text 双公开属性双向传播；
//!   本库缓冲自持（id 状态通道）、value 唯一权威——egui 惯例调用方持
//!   权威状态，双源同步内部化
//! - **Home/End 无步进绑定**：官方 NumberBox 层无分支（research 全文件
//!   核实）——文本域光标移动是 TextBox 基础面，保留 egui 内建
//! - **滚轮步进不做**：官方焦点内滚轮 ±SmallChange；egui 无「焦点+悬停」
//!   双条件原生滚轮语义、拦截与页面滚动冲突，留档不做
//! - **表达式解析不做**：官方 AcceptsExpression（默认 false）非默认态
//!   功能，机制留档 research
//!
//! Inline 双钮（`spin_button_placement(Inline)`，stage2 落地）：
//!
//! - **布局**：上钮左、下钮右常驻框右缘（官方模板直译——非常见上下竖排）；
//!   双钮命中格 32×32 全高、恒定锚定框右缘（官方 SpinButtonsColumn 列保留
//!   语义——清除出现不横移）：up=[R−72,R−40]、down=[R−36,R−4]，框右缘到
//!   上钮左缘 = 让位 72（= 68+4）；清除钮滑入双钮左侧专位 [上钮左缘−30,
//!   上钮左缘]（右缘紧贴上钮左缘，清除可见让位 102 = 30+72——官方 Delete
//!   列同构；官方 Up Margin 4 四向 / Down 0,4,4,4 在格模型内归一，视高
//!   均 24 = 32−上下 4）；字形 [`icons::icon::CHEVRON_UP`]/
//!   [`icons::icon::CHEVRON_DOWN`] 12 号居中、圆角 4、无边框；框最小宽
//!   [`INLINE_MIN_WIDTH`]
//! - **色档**：rest 底透明前景 `text_secondary`；hover 底 `hover_bg` 前景
//!   不变色（官方 hover 前景不变色）；pressed 底 `pressed_bg` 前景
//!   `text_muted`（官方 Tertiary「更弱」档语义收敛）；disabled 框级走
//!   Ui::disable painter alpha、None 态双钮 disabled（前景 text_muted，
//!   per-widget 无框架 alpha 通道——手绘弱化）
//! - **长按自动重复**：按住重复步进（官方 RepeatButton 内建系统节奏，数值
//!   非控件档内——本库自定 [`SPIN_REPEAT_DELAY`](0.4s) +
//!   [`SPIN_REPEAT_RATE`](0.06s)，坑注申报自定）；快速点击步进一次由
//!   clicked() 承接，按住超 click 阈值释放不重复计步
//! - **步进写入共用路径**：双钮与键盘同走 [`apply_steps`]（步进前置提交 →
//!   value 非 None 才步 → wrap 判定 → 步后缓冲归一 + 光标移到文本末尾
//!   ——官方 MoveCaretToTextEnd）；None 态双钮 disabled 无交互
//! - **不进 Tab 序**（手绘命中区非 focusable widget——官方 IsTabStop False
//!   直译）；点击双钮先经 egui SurrenderFocusOn::Clicks 令框失焦（未提交
//!   缓冲经 blur commit 落值不丢），步进本帧即作用于权威值
//!
//! stage2 相关坑注补充：
//!
//! - **None 态双钮弱化无框架 alpha 通道**：`Ui::disable` 的 painter 整体
//!   弱化只作用于框级禁用（add_enabled_ui）；None 态是 per-widget 不可用，
//!   egui 无 per-widget alpha 通道——手绘前景 text_muted 承担弱化语义
//! - **点击双钮的两帧语义**：命中帧 clicked() 步进（作用在失焦提交前的
//!   权威值上——若框聚焦且有未提交缓冲，前置提交在 apply_steps 内先行），
//!   框失焦发生在命中帧末（surrender 注册），blur commit 次帧到——两次
//!   解析幂等（缓冲已归一），数值面单步
//! - **双钮按压框体获焦（TextEdit drag 通道抢收）**：双钮 Sense::CLICK
//!   常量非 focusable（不进 Tab 序——r1-I4 同款），但 hit_test 的 drag
//!   顶物是框本体（双钮不感 drag）——按压经 TextEdit 的 did_interact
//!   路径 request_focus 入框（builder.rs:878 实锤）。方向良性（焦点入框
//!   可续键盘步进）；GotFocus 全选照触发（设计无例外子句）——按钮起步
//!   后键入为替换语义（官方钮点击不夺焦、键入无处落），up-pressed 快照
//!   的「选中高亮+下划线」复合态属预期（基准已按实况钉住）

use std::ops::RangeInclusive;

use egui::text::{CCursor, CCursorRange};
use egui::widgets::text_edit::TextEditState;
use egui::{
    Align2, CornerRadius, Frame, Key, Margin, Modifiers, Rect, Response, Role, Sense, Stroke,
    TextStyle, TextWrapMode, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use super::text_edit::{
    CLEAR_BUTTON_GLYPH_SIZE, CLEAR_BUTTON_INSET_Y, CLEAR_BUTTON_WIDTH, FOCUS_UNDERLINE_HEIGHT,
    TEXT_BOX_HEIGHT, TEXT_BOX_MARGIN_X, TEXT_BOX_MARGIN_Y, clear_button_rect, inner_margin,
};
use crate::icons;
use crate::palette::{Palette, palette};
use crate::spec::CORNER_CONTROL;

// ---- 组件专有常量（pub + 两级 re-export——20-api 常量节）----

/// Inline 双钮命中格宽（官方 tpl §185 MinWidth 32；stage2 落地）
pub const SPIN_BUTTON_MIN_WIDTH: f32 = 32.0;
/// Inline 双钮字形字号（官方 tpl §189 FontSize 12；stage2 落地）
pub const SPIN_BUTTON_GLYPH_SIZE: f32 = 12.0;
/// Inline 上钮四向边距（官方 Up Margin 4 直译；stage2 落地）
pub const SPIN_BUTTON_MARGIN: f32 = 4.0;
/// Inline 长按重复首延迟（自定——官方系统节奏非档内值，坑注；stage2 落地）
pub const SPIN_REPEAT_DELAY: f32 = 0.4;
/// Inline 长按重复间隔（自定，同上；stage2 落地）
pub const SPIN_REPEAT_RATE: f32 = 0.06;
/// Inline 档框最小宽（官方 res §34 NumberBoxMinWidth 直译；stage2 落地）
pub const INLINE_MIN_WIDTH: f32 = 120.0;

// ---- 模块私有 ----

/// 值模型状态子 id salt（由 TextEdit 的 auto id 派生，禁全局常量 id——
/// text_edit r1-M5 同纪律）
const STATE_SALT: &str = "fluent2_number_box_state";
/// 清除按钮无障碍 label（同 text_edit「清除」语义；per-module label 常量
/// 先例——info_bar INFOBAR_CLOSE_BUTTON_LABEL）
const CLEAR_BUTTON_LABEL: &str = "清除";
/// 清除按钮子节点 id salt（由 TextEdit 的 auto id 派生）
const CLEAR_BUTTON_ID_SALT: &str = "fluent2_nb_clear_button";
/// 清除按钮分流 gate 锁存子 id salt（案 B 手势锁存——语义见 text_edit
/// 模块坑注「案 B」条）
const CLEAR_BUTTON_LATCH_ID_SALT: &str = "fluent2_nb_clear_button_latch";
/// Inline 上钮无障碍 label（30-spec a11y 条定稿）
const SPIN_UP_BUTTON_LABEL: &str = "增大";
/// Inline 下钮无障碍 label（同上）
const SPIN_DOWN_BUTTON_LABEL: &str = "减小";
/// Inline 上钮子节点 id salt（由 TextEdit 的 auto id 派生）
const SPIN_UP_ID_SALT: &str = "fluent2_nb_spin_up";
/// Inline 下钮子节点 id salt（由 TextEdit 的 auto id 派生）
const SPIN_DOWN_ID_SALT: &str = "fluent2_nb_spin_down";

/// Inline 长按重复计时锚：`start` = 按下帧时刻（首延迟基准），`last_step`
/// = 上次重复步进时刻（速率基准）。
#[derive(Clone, Copy)]
struct SpinHold {
    start: f64,
    last_step: f64,
}

/// 值模型状态（id 状态通道跨帧持久）：文本缓冲自持 + 上次所见外部值
/// （last-seen 比对判「外部改」——同值重写不触发缓冲重写）+ 双钮长按
/// 计时锚（stage2）。
#[derive(Clone, Default)]
struct NumberBoxState {
    buffer: String,
    last_seen: Option<f64>,
    hold_up: Option<SpinHold>,
    hold_down: Option<SpinHold>,
}

/// 缓冲解析三分（10-ui 解析规则）：trim 后空串 → 无值；非空 →
/// `f64::from_str` 且须 `is_finite()`（NaN/±inf 字面量视同解析失败——
/// 坑注）；其余 → 解析失败。
enum Parsed {
    Empty,
    Finite(f64),
    Invalid,
}

fn parse(text: &str) -> Parsed {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        Parsed::Empty
    } else if let Ok(v) = trimmed.parse::<f64>() {
        if v.is_finite() {
            Parsed::Finite(v)
        } else {
            Parsed::Invalid
        }
    } else {
        Parsed::Invalid
    }
}

/// 数显格式：`format!` 直出（Rust 浮点 shortest-roundtrip 无尾差）。
fn format_value(v: f64) -> String {
    format!("{v}")
}

/// 单步进：wrap 开时环绕跳端点（官方实装跳端点非模差——勘误 7），
/// 关时恒 clamp。
fn step_value(v: f64, delta: f64, min: f64, max: f64, wrap: bool) -> f64 {
    let next = v + delta;
    if wrap {
        if next > max {
            min
        } else if next < min {
            max
        } else {
            next
        }
    } else {
        next.clamp(min, max)
    }
}

/// 步进请求四向计数（键盘预消费 / Inline 双钮点击与长按重复共用格式）。
#[derive(Default)]
struct Steps {
    small_up: usize,
    small_down: usize,
    large_up: usize,
    large_down: usize,
}

impl Steps {
    fn total(&self) -> usize {
        self.small_up + self.small_down + self.large_up + self.large_down
    }
}

/// 步进配置（builder 面打包——apply_steps 参数收敛）。
struct StepConfig {
    min: f64,
    max: f64,
    wrap: bool,
    small_change: f64,
    large_change: f64,
}

/// 步进前置共用路径（官方 StepValue 语义）：先解析缓冲提交（两提交点之二
/// ——ValidateInput 直译），再基于权威值步进（value 非 None 才步进——None
/// 态无操作）；步后缓冲归一。键盘（add 前——归一缓冲本帧即显示）与
/// Inline 双钮（add 后——命中区几何依赖 response.rect，次帧显示）共用。
fn apply_steps(
    steps: &Steps,
    cfg: &StepConfig,
    text: &mut String,
    value: &mut Option<f64>,
    last_seen: &mut Option<f64>,
    value_changed: &mut bool,
) {
    let StepConfig {
        min,
        max,
        wrap,
        small_change,
        large_change,
    } = *cfg;
    match parse(text) {
        Parsed::Empty => {
            if value.is_some() {
                *value_changed = true;
            }
            *value = None;
            *last_seen = None;
        }
        Parsed::Finite(v) => {
            let clamped = v.clamp(min, max);
            if *value != Some(clamped) {
                *value_changed = true;
            }
            *value = Some(clamped);
            *last_seen = Some(clamped);
            // 解析成功恒归一（官方「1+2→3」归一语义的表达式砍除版）
            *text = format_value(clamped);
        }
        Parsed::Invalid => {
            // 不写 value，缓冲回退为当前 value 格式化文本
            // （InvalidInputOverwritten 口径）；步进随后基于权威值
            *text = (*last_seen).map_or_else(String::new, format_value);
        }
    }
    if let Some(current) = *value {
        let mut v = current;
        for _ in 0..steps.small_up {
            v = step_value(v, small_change, min, max, wrap);
        }
        for _ in 0..steps.large_up {
            v = step_value(v, large_change, min, max, wrap);
        }
        for _ in 0..steps.small_down {
            v = step_value(v, -small_change, min, max, wrap);
        }
        for _ in 0..steps.large_down {
            v = step_value(v, -large_change, min, max, wrap);
        }
        if (v - current).abs() > f64::EPSILON {
            *value = Some(v);
            *last_seen = Some(v);
            *value_changed = true;
            *text = format_value(v);
        }
    }
}

/// Inline 右缘总让位（frame 右缘 → 文本内容缘）：不可见 82 = 10 文本间距 +
/// 72 钮带（[上 32][4][下 32][4 尾]——「让位 72 = 68+4」）；清除可见
/// 112 = 82 + 30（清除钮滑入双钮左侧专位 [上钮左缘−30, 上钮左缘]——官方
/// Delete 列同构；双钮框右缘锚定恒定不动）。Hidden 档走
/// [`super::text_edit::inner_margin`]。
fn inline_right_margin(clear_visible: bool) -> f32 {
    TEXT_BOX_MARGIN_X
        + SPIN_BUTTON_MIN_WIDTH
        + SPIN_BUTTON_MARGIN
        + SPIN_BUTTON_MIN_WIDTH
        + if clear_visible {
            CLEAR_BUTTON_WIDTH + CLEAR_BUTTON_INSET_Y
        } else {
            SPIN_BUTTON_MARGIN
        }
}

/// Inline 文本区内边距（左右同 [`TEXT_BOX_MARGIN_X`]，右缘总让位见
/// [`inline_right_margin`]）。
fn inline_margin(clear_visible: bool) -> Margin {
    Margin {
        left: TEXT_BOX_MARGIN_X as i8,
        right: inline_right_margin(clear_visible) as i8,
        top: TEXT_BOX_MARGIN_Y as i8,
        bottom: TEXT_BOX_MARGIN_Y as i8,
    }
}

/// 长按重复计时（按下沿记录锚 → 跨 [`SPIN_REPEAT_DELAY`] 后按
/// [`SPIN_REPEAT_RATE`] 每帧至多一发；释放沿清锚——快速点击的步进由
/// clicked() 承接，按住时长超 click 阈值不触发单击）。计时推进依赖帧
/// 循环，按住期间请求重绘（真实窗口手感载体；kittest step() 直驱不受此限）。
fn spin_hold_step(
    ui: &Ui,
    now: f64,
    hold: Option<SpinHold>,
    pointer_down: bool,
    steps: &mut usize,
) -> Option<SpinHold> {
    if !pointer_down {
        return None;
    }
    let mut h = hold.unwrap_or(SpinHold {
        start: now,
        last_step: now,
    });
    if now - h.start >= f64::from(SPIN_REPEAT_DELAY)
        && now - h.last_step >= f64::from(SPIN_REPEAT_RATE)
    {
        *steps += 1;
        h.last_step = now;
    }
    let next_in = if now - h.start < f64::from(SPIN_REPEAT_DELAY) {
        f64::from(SPIN_REPEAT_DELAY) - (now - h.start)
    } else {
        f64::from(SPIN_REPEAT_RATE) - (now - h.last_step)
    };
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_secs_f64(next_in.max(0.001)));
    Some(h)
}

/// Inline 双钮视觉（命中格 32×32 全高；hover/pressed 底 32×24 居中——视高
/// = 32−上下 4，margin 模型归一；None 态/框禁用呈 disabled 弱化：透明底 +
/// 前景 text_muted；框级禁用叠加 Ui::disable painter alpha——框架弱化家族
/// 口径，slider 同源）。
fn paint_spin_button(
    ui: &Ui,
    p: &Palette,
    cell: Rect,
    resp: &Response,
    available: bool,
    glyph: char,
) {
    if !ui.is_rect_visible(cell) {
        return;
    }
    let pressed = available && resp.is_pointer_button_down_on();
    let visual = Rect::from_min_max(
        pos2(cell.left(), cell.top() + SPIN_BUTTON_MARGIN),
        pos2(cell.right(), cell.bottom() - SPIN_BUTTON_MARGIN),
    );
    if pressed {
        ui.painter()
            .rect_filled(visual, CornerRadius::same(CORNER_CONTROL), p.pressed_bg);
    } else if available && resp.hovered() {
        ui.painter()
            .rect_filled(visual, CornerRadius::same(CORNER_CONTROL), p.hover_bg);
    }
    // 前景：pressed → text_muted（官方 Tertiary「更弱」档语义收敛）；None
    // 态/框禁用（!available，无框架 alpha 通道）→ text_muted 弱化；其余
    // text_secondary（官方 hover 前景不变色）。字形 12 居中（快照内置字体
    // 链为替换形，判位置不判字形）
    let color = if pressed || !available {
        p.text_muted
    } else {
        p.text_secondary
    };
    let glyph_text: WidgetText = icons::icon_text(glyph, SPIN_BUTTON_GLYPH_SIZE).into();
    let galley = glyph_text.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    ui.painter().galley(
        pos2(
            cell.center().x - galley.size().x * 0.5,
            cell.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
}

/// 步进钮档（官方 SpinButtonPlacement 直译收敛二档）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberBoxSpinButtonPlacement {
    /// 默认：无步进钮（官方 Hidden）
    #[default]
    Hidden,
    /// 双钮常驻框右缘（官方 Inline；上左下右、长按重复——stage2 落地）
    Inline,
}

/// 数字输入框 builder（官方属性面收敛后的可配置形态）；[`number_box`]
/// 快捷函数 = 全默认 [`NumberBox::show`] 同一实现路径。
///
/// - `range` 默认 `f64::MIN..=f64::MAX`（官方 ±max double 直译）；
///   min > max 是调用方契约（debug_assert）
/// - `small_change` 默认 1.0、`large_change` 默认 10.0（官方 idl 默认直译）
/// - `spin_button_placement` 默认 [`NumberBoxSpinButtonPlacement::Hidden`]
/// - `wrap` 默认 false（步进环绕跳端点；键入超界仍恒 clamp）
pub struct NumberBox {
    range: RangeInclusive<f64>,
    small_change: f64,
    large_change: f64,
    placement: NumberBoxSpinButtonPlacement,
    wrap: bool,
}

impl Default for NumberBox {
    fn default() -> Self {
        Self {
            range: f64::MIN..=f64::MAX,
            small_change: 1.0,
            large_change: 10.0,
            placement: NumberBoxSpinButtonPlacement::Hidden,
            wrap: false,
        }
    }
}

impl NumberBox {
    /// 全默认配置（默认值见类型 doc）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 数值范围（解析成功恒 clamp 到此区间；步进 wrap 时环绕跳端点）。
    pub fn range(mut self, range: RangeInclusive<f64>) -> Self {
        self.range = range;
        self
    }

    /// ↑/↓ 步长（默认 1.0）。
    pub fn small_change(mut self, step: f64) -> Self {
        self.small_change = step;
        self
    }

    /// PageUp/PageDown 步长（默认 10.0）。
    pub fn large_change(mut self, step: f64) -> Self {
        self.large_change = step;
        self
    }

    /// 步进钮档（默认 Hidden；Inline 双钮 stage2 落地）。
    pub fn spin_button_placement(mut self, mode: NumberBoxSpinButtonPlacement) -> Self {
        self.placement = mode;
        self
    }

    /// 步进环绕开关（默认 false）：开时步进跳端点（max→min / min→max），
    /// 键入超界仍恒 clamp 不环绕。
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// 渲染本框。
    ///
    /// # value 写入契约（调用方）
    ///
    /// 控件以 last-seen 比对判定「外部改」：每帧重写同值安全（不触发
    /// 缓冲重写）；每帧**改值**与用户键入冲突（键入中途缓冲会被重写
    /// 吞入）——程序化改值宜在控件无焦点时进行；`Some(NaN)` 未定义
    /// （NaN≠NaN 致 last-seen 恒不等、每帧缓冲重写——`None` 才是无值
    /// 语义，内部解析有 is_finite 闸不产 NaN）。
    ///
    /// 返回内层 TextEdit `Response`（信号全透传）；控件内数值变化点
    /// （失焦提交 / 步进前置写入 / 清除置 None）均 `mark_changed()`。
    pub fn show(
        self,
        ui: &mut Ui,
        value: &mut Option<f64>,
        hint: impl Into<WidgetText>,
    ) -> Response {
        let NumberBox {
            range,
            small_change,
            large_change,
            placement,
            wrap,
        } = self;
        let (min, max) = (*range.start(), *range.end());
        debug_assert!(
            min <= max,
            "number_box: range min > max 是调用方契约（官方互夹是属性状态机 \
             语义，egui 即时参数无状态可夹——坑注）"
        );
        let hint: WidgetText = hint.into();
        let hint_str = hint.text().to_owned();

        let enabled = ui.is_enabled();
        let p = palette(ui.ctx().theme());

        // id 预查：builder 不设显式 id 时 show() 内部取 ui.next_auto_id()
        // （text_edit 同法——帧首聚焦预查与各子 id 派生同一锚）
        let id = ui.next_auto_id();
        let state_id = id.with(STATE_SALT);

        // ---- 帧首：状态载入 + 外部 value 同步（last-seen 比对）----
        // 首帧默认 last_seen=None：value 有值即触发重写（缓冲初始化），
        // value=None 时缓冲本就空、同值安全
        let mut st = ui
            .ctx()
            .memory(|mem| mem.data.get_temp::<NumberBoxState>(state_id))
            .unwrap_or_default();
        if st.last_seen != *value {
            st.last_seen = *value;
            st.buffer = st.last_seen.map_or_else(String::new, format_value);
        }

        // ---- 键盘步进预消费（探针 P1 定稿——模块坑注首条）----
        // 帧首聚焦预读 gate：非聚焦不消费（方向键/Page 语义还给 egui）；
        // 预消费删事件 → TextEdit 看不到（拦截不移动光标），步进量取计数
        let mut kb_steps = Steps::default();
        if enabled && ui.ctx().memory(|mem| mem.has_focus(id)) {
            ui.ctx().input_mut(|input| {
                kb_steps.small_up = input.count_and_consume_key(Modifiers::NONE, Key::ArrowUp);
                kb_steps.small_down = input.count_and_consume_key(Modifiers::NONE, Key::ArrowDown);
                kb_steps.large_up = input.count_and_consume_key(Modifiers::NONE, Key::PageUp);
                kb_steps.large_down = input.count_and_consume_key(Modifiers::NONE, Key::PageDown);
            });
        }

        // 缓冲取出为工作副本：提交/步进/清除的变更都落在这份上，函数尾
        // 统一回存状态通道
        let mut text = std::mem::take(&mut st.buffer);
        let mut value_changed = false;
        let mut stepped = false;

        // ---- 步进前置提交 + 步进（键盘路径 add 前完成——归一缓冲本帧即
        //      显示；共用路径 apply_steps，双钮路径 add 后走同一函数）----
        let cfg = StepConfig {
            min,
            max,
            wrap,
            small_change,
            large_change,
        };
        if kb_steps.total() > 0 {
            apply_steps(
                &kb_steps,
                &cfg,
                &mut text,
                value,
                &mut st.last_seen,
                &mut value_changed,
            );
            stepped = true;
        }
        let spin_inline = placement == NumberBoxSpinButtonPlacement::Inline;

        // ---- 清除按钮可见性（帧首预查——权威值判定，坑注）与分流锁存 ----
        let clear_visible = enabled && value.is_some() && ui.ctx().memory(|mem| mem.has_focus(id));
        let latch_id = id.with(CLEAR_BUTTON_LATCH_ID_SALT);
        let clear_latched = ui
            .ctx()
            .memory(|mem| mem.data.get_temp::<bool>(latch_id))
            .unwrap_or(false);

        // builder.frame 整只换框（text_edit 同源收敛档——模块 doc）；文本区
        // 让位分档：Hidden = text_edit::inner_margin（10 / 10+30），Inline =
        // inline_margin（10+72 / 10+102——margin 模型见函数 doc）
        let frame = Frame {
            fill: p.input_bg,
            inner_margin: if spin_inline {
                inline_margin(clear_visible)
            } else {
                inner_margin(clear_visible)
            },
            corner_radius: CornerRadius::same(CORNER_CONTROL),
            stroke: Stroke::new(1.0, p.border_default),
            ..Frame::default()
        };

        let mut edit = egui::TextEdit::singleline(&mut text)
            .hint_text(hint.clone())
            .frame(frame)
            // 垂直居中（单行家族底座同款——官方无居中档、贴顶 + padding
            // 补偿观感，标准 32 高下显式居中对齐官方观感；坑注归组件页。
            // 单构造同服务 Hidden/Inline 双档，一处加双档白得）
            .align(Align2::LEFT_CENTER)
            // 官方高 32；宽度沿用 egui text_edit_width(280) 默认，随可用宽
            // 收缩；Inline 框最小宽 INLINE_MIN_WIDTH（官方 NumberBoxMinWidth
            // ——min_size 只能抬不能压）
            .min_size(vec2(
                if spin_inline { INLINE_MIN_WIDTH } else { 0.0 },
                TEXT_BOX_HEIGHT,
            ));
        if !enabled {
            // disabled 键入文字 text_muted（text_edit 同口径）
            edit = edit.text_color(p.text_muted);
        }

        let mut response = ui.add(edit);

        // ---- 几何：Inline 双钮命中格（32×32 全高）恒定锚定框右缘（官方
        //      SpinButtonsColumn 列保留语义——清除出现不横移）：up=[R−72,
        //      R−40]、down=[R−36, R−4]；清除钮分档矩形——Inline+可见 =
        //      [up.left−30, up.left]（清除左位专位，右缘紧贴上钮左缘），
        //      Hidden = text_edit 同位（右缘内缩 4）----
        let frame_rect = response.rect;
        let (up_cell, down_cell) = if spin_inline {
            let band_right = frame_rect.right() - SPIN_BUTTON_MARGIN;
            let down = Rect::from_min_max(
                pos2(band_right - SPIN_BUTTON_MIN_WIDTH, frame_rect.top()),
                pos2(band_right, frame_rect.bottom()),
            );
            let up = Rect::from_min_max(
                pos2(
                    down.left() - SPIN_BUTTON_MARGIN - SPIN_BUTTON_MIN_WIDTH,
                    frame_rect.top(),
                ),
                pos2(down.left() - SPIN_BUTTON_MARGIN, frame_rect.bottom()),
            );
            (up, down)
        } else {
            (Rect::NOTHING, Rect::NOTHING)
        };
        let button_rect = if spin_inline {
            Rect::from_min_max(
                pos2(
                    up_cell.left() - CLEAR_BUTTON_WIDTH,
                    frame_rect.top() + CLEAR_BUTTON_INSET_Y,
                ),
                pos2(up_cell.left(), frame_rect.bottom() - CLEAR_BUTTON_INSET_Y),
            )
        } else {
            clear_button_rect(frame_rect)
        };

        // ---- GotFocus 全选（探针 P2 定稿——模块坑注）----
        if response.gained_focus() {
            let mut tstate = TextEditState::load(ui.ctx(), response.id).unwrap_or_default();
            tstate
                .cursor
                .set_char_range(Some(CCursorRange::select_all_str(&text)));
            tstate.store(ui.ctx(), response.id);
        }

        // ---- 清除按钮点击分流（案 B 复用：锁存 gate + 点击命中区分流）----
        if clear_latched
            && response.clicked()
            && response
                .interact_pointer_pos()
                .is_some_and(|pos| button_rect.contains(pos))
        {
            if value.is_some() {
                value_changed = true;
            }
            *value = None;
            st.last_seen = None;
            text.clear();
        }

        // ---- 失焦提交（两提交点之一；Esc 豁免——探针 P3 定稿）----
        if response.lost_focus() {
            let esc_pressed = ui.input(|input| input.key_pressed(Key::Escape));
            if esc_pressed {
                // 豁免提交：缓冲回退为当前 value 格式化文本，不改 value
                // （不豁免会把已回退的缓冲再提交回去——坑注）
                text = st.last_seen.map_or_else(String::new, format_value);
            } else {
                match parse(&text) {
                    Parsed::Empty => {
                        if value.is_some() {
                            value_changed = true;
                        }
                        *value = None;
                        st.last_seen = None;
                    }
                    Parsed::Finite(v) => {
                        let clamped = v.clamp(min, max);
                        if *value != Some(clamped) {
                            value_changed = true;
                        }
                        *value = Some(clamped);
                        st.last_seen = Some(clamped);
                        text = format_value(clamped);
                    }
                    Parsed::Invalid => {
                        // 不写 value；缓冲回退（InvalidInputOverwritten）
                        text = st.last_seen.map_or_else(String::new, format_value);
                    }
                }
            }
        }

        // ---- 聚焦底边 accent 2px 下划线（text_edit 同源收敛档）----
        if response.has_focus() {
            let rect = response.rect;
            let underline = Rect::from_min_max(
                pos2(rect.left() + 1.0, rect.bottom() - FOCUS_UNDERLINE_HEIGHT),
                pos2(rect.right() - 1.0, rect.bottom()),
            );
            ui.painter()
                .rect_filled(underline, CornerRadius::same(CORNER_CONTROL), p.accent);
        }

        // ---- 清除按钮 hover 感知子节点 + 视觉（案 B 同款）----
        if clear_visible {
            let button = ui.interact(button_rect, id.with(CLEAR_BUTTON_ID_SALT), Sense::hover());
            button.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, CLEAR_BUTTON_LABEL));

            if ui.is_rect_visible(button_rect) {
                if button.hovered() {
                    ui.painter().rect_filled(
                        button_rect,
                        CornerRadius::same(CORNER_CONTROL),
                        p.hover_bg,
                    );
                }
                // 字形 U+E894 Clear 居中（text_edit 同款：快照内置字体链为
                // 替换形，判位置不判字形）
                let glyph: WidgetText =
                    icons::icon_text(icons::icon::CLEAR, CLEAR_BUTTON_GLYPH_SIZE).into();
                let galley = glyph.into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextStyle::Body,
                );
                ui.painter().galley(
                    pos2(
                        button_rect.center().x - galley.size().x * 0.5,
                        button_rect.center().y - galley.size().y * 0.5,
                    ),
                    galley,
                    p.text_secondary,
                );
            }
        }

        // ---- Inline 双钮（stage2）：交互 + 长按重复 + 视觉 ----
        // 手绘命中区 allocate_rect Sense::CLICK 非 focusable（官方 IsTabStop
        // False 直译——不进 Tab 序）；None 态/框禁用 → Sense::hover 只报位
        // （disabled 呈现：透明底 + text_muted，无交互）。点击双钮先经 egui
        // SurrenderFocusOn::Clicks 令框失焦（次帧 blur commit——键入未提交
        // 缓冲不丢），步进本帧即作用于权威值
        if spin_inline {
            let now = ui.ctx().input(|input| input.time);
            let mut spin_steps = Steps::default();
            let up_available = enabled && value.is_some();
            let down_available = up_available;

            let up_resp = ui.interact(
                up_cell,
                id.with(SPIN_UP_ID_SALT),
                if up_available {
                    Sense::CLICK
                } else {
                    Sense::hover()
                },
            );
            up_resp.widget_info(|| {
                WidgetInfo::labeled(Role::Button, up_available, SPIN_UP_BUTTON_LABEL)
            });
            let down_resp = ui.interact(
                down_cell,
                id.with(SPIN_DOWN_ID_SALT),
                if down_available {
                    Sense::CLICK
                } else {
                    Sense::hover()
                },
            );
            down_resp.widget_info(|| {
                WidgetInfo::labeled(Role::Button, down_available, SPIN_DOWN_BUTTON_LABEL)
            });

            if up_available {
                if up_resp.clicked() {
                    spin_steps.small_up += 1;
                }
                st.hold_up = spin_hold_step(
                    ui,
                    now,
                    st.hold_up,
                    up_resp.is_pointer_button_down_on(),
                    &mut spin_steps.small_up,
                );
            } else {
                st.hold_up = None;
            }
            if down_available {
                if down_resp.clicked() {
                    spin_steps.small_down += 1;
                }
                st.hold_down = spin_hold_step(
                    ui,
                    now,
                    st.hold_down,
                    down_resp.is_pointer_button_down_on(),
                    &mut spin_steps.small_down,
                );
            } else {
                st.hold_down = None;
            }

            if spin_steps.total() > 0 {
                apply_steps(
                    &spin_steps,
                    &cfg,
                    &mut text,
                    value,
                    &mut st.last_seen,
                    &mut value_changed,
                );
                stepped = true;
            }

            paint_spin_button(
                ui,
                p,
                up_cell,
                &up_resp,
                up_available,
                icons::icon::CHEVRON_UP,
            );
            paint_spin_button(
                ui,
                p,
                down_cell,
                &down_resp,
                down_available,
                icons::icon::CHEVRON_DOWN,
            );
        } else {
            // Hidden 档无双钮：hold 遗留清空（状态通道按 id 持久，切档后
            // 旧 hold 不应残留计时）
            st.hold_up = None;
            st.hold_down = None;
        }

        // ---- 步后光标移到文本末尾（官方 MoveCaretToTextEnd——键盘与双钮
        //      共用；add 后写 TextEditState，下帧生效）----
        if stepped {
            let mut tstate = TextEditState::load(ui.ctx(), response.id).unwrap_or_default();
            tstate
                .cursor
                .set_char_range(Some(CCursorRange::one(CCursor::end_of_str(&text))));
            tstate.store(ui.ctx(), response.id);
        }

        // ---- 锁存写入（渲染收尾；按住本框期间冻结——案 B 手势锁存）----
        if !response.is_pointer_button_down_on() {
            ui.ctx()
                .memory_mut(|mem| mem.data.insert_temp(latch_id, clear_visible));
        }

        // ---- a11y role 覆写（探针 P4 定稿——模块坑注）：SpinButton 三通道
        //      保全（value=缓冲、placeholder=hint；后到覆盖 TextEdit 自报）----
        let mut info = WidgetInfo::text_edit(enabled, &text, &text, &hint_str);
        info.role = Role::SpinButton;
        response.widget_info(|| info.clone());

        // ---- 状态回存（缓冲工作副本 + last-seen）----
        st.buffer = text;
        ui.ctx()
            .memory_mut(|mem| mem.data.insert_temp(state_id, st));

        // ---- 数值变化点信号（20-api Response 契约）----
        if value_changed {
            response.mark_changed();
        }

        response
    }
}

/// 数字输入框快捷函数（Hidden 档默认形态）：数值字段最小消费面。
///
/// `None` = 无值（官方 NaN 语义直译）——文本空、步进无效、清除即 None。
/// range/步长/步进钮档/环绕开关走 [`NumberBox`] builder。
///
/// 返回内层 TextEdit `Response`（信号全透传，契约见 [`NumberBox::show`]）。
pub fn number_box(ui: &mut Ui, value: &mut Option<f64>, hint: impl Into<WidgetText>) -> Response {
    NumberBox::new().show(ui, value, hint)
}
