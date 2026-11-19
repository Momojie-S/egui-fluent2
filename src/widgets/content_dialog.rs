//! Fluent 内容对话框（WinUI ContentDialog 直译）：模态浮层——烟层（30% 黑
//! 全屏拦截、**点烟层不关**）+ 居中对话框（Min 320×184 / Max 548×756、圆角
//! 8、内边距 24）+ 标题（20 SemiBold→Bold 槽映射）+ 内容闭包 + 命令钮行
//! （Primary/Secondary/Close 等分 8px 间距、可选默认钮 accent 档）。
//!
//! 出入场动画 250/167/83ms（缩放 1.05 + 淡入淡出，KeySpline "0,0,0,1"
//! 解析式 y(x)=3x^(2/3)−2x）——**Result 在退场动画完成后发出**（官方
//! Closed 时序直译）。
//!
//! 状态机（Memory temp 自持，`Opening → Open → Closing`）；**程序关闭**
//! （调用方写 `open=false`）立即消失、状态机清、不发 Result。
//!
//! # 坑注（实现期探针实证，10-ui 实现期核实项节同源）
//!
//! - **Tab 围栏 = egui 原生**（探针 P2）：modal 层注册门（`interested_in_focus`
//!   对 allows_interaction=false 的层不注册）使 Tab/Shift+Tab 只走对话框内
//!   可聚焦控件并自动环绕——零围栏代码。方向键空间导航不分层，可逃逸
//!   （Tab 规格外，官方不逃逸——已知偏离，申报）。
//! - **点烟层不关**（官方纯模态无 light dismiss）：禁用 `Modal::should_close`
//!   的 backdrop 分支——自组关闭判定（Esc 自接管走关钮链）。
//! - **Result 双面**：点击/Esc/Enter 帧返回值即发（免闭包便利面），
//!   `on_result` 在退场动画完成后回调（正典面）。
//! - **内容区滚动封顶**（探针 P1C）：超高内容经 ScrollArea 纵向封顶滚动
//!   ——官方无 FullSizeDesired 时是截断，滚动为 egui 化偏离（申报）；
//!   FullSizeDesired 档内容区拉伸 + 底部钮钉底（官方 VerticalAlignment=
//!   Stretch 直译）。
//! - **首帧尺寸安定**（探针 P1A/B）：Area sizing pass 首帧以 Min 下限出图
//!   （320×184），次帧起内容需宽高落定——首帧淡入 alpha≈0 跳动不可见；
//!   FullSizeDesired 档高度 = 窗高 min(756) 自首帧即精确（set_min_size
//!   首帧生效，探针 P1B）。
//! - **默认钮 accent 让位焦点**（官方 GotFocus 重算直译）：焦点进命令区
//!   后 accent 只落焦点所在钮；焦点判定/accent hover/pressed/修正段一律
//!   用上一帧捕获的真实钮 Id（egui Button 自分配 `next_auto_id`，预派 Id
//!   不可对表——r1 修复实证）。默认钮底色 hover/pressed 档 = panel_bg 向
//!   accent 插值 0.9/0.8（官方 opacity 阶梯直译，ACCENT_*_OPACITY 单源），
//!   再叠 0.083s 插值过渡（官方 BackgroundTransition 直译；未收敛帧请求
//!   repaint 驱动）。公式底统一传 panel_bg（迭代㉑决策 #4——dialog 底内
//!   截断实算偏差 hover dark 1/light 2 LSB、pressed dark 1/light 3 LSB、
//!   disabled dark 2/light 10 LSB，不可感知/无同屏对照面，坑注申报）。
//! - **标题 20 SemiBold→Bold 槽映射**：TextStyle 枚举无 20 档，直配
//!   `FontId::new(20, BOLD_FAMILY)`（Heading 先例同手法）；egui 无
//!   semibold 字族，SemiBold 以 Bold 代替（申报）。
//! - **单实例**：控件自持 Memory temp 记活跃对话框 Id（探针 P4——
//!   `top_modal_layer()`「上一帧」语义不足判定）；冲突请求写回
//!   `open=false` + debug_assert。
//! - **对话框级键读先行**（探针 P3）：Esc/Enter 读取放渲染前，content
//!   内 text_edit 持焦不吞 Enter（输入层事件不被消费）。
//! - **a11y**：容器 `Role::Dialog` + label=title（无 Title 时空串——官方
//!   纯文本截断退化行为不做，申报）；默认钮 IsDefault 语义 accesskit 无
//!   槽丢失（申报）；三钮 Role::Button + enabled 透传（egui Button 自带）。
//! - **整行提亮底滞后一帧**：提亮底 = 对话框内宽整行矩形（官方 TopOverlay
//!   铺满 Row0 直译），但最终宽度在钮行排出后才可知——先画（z 序在内容
//!   之下）用上一帧终值，帧末回写本帧终值，滞后一帧收敛（稳定态逐帧精
//!   确；首帧 alpha≈0 跳动不可见）。

use std::time::Duration;

use egui::{
    Color32, Context, CornerRadius, FontFamily, FontId, Frame, Id, Key, LayerId, Order, Popup,
    Rect, ScrollArea, Sense, Shadow, Stroke, Ui, Vec2, WidgetInfo, WidgetText, accesskit::Role,
    emath::TSTransform, pos2,
};

use super::progress::key_spline;
use crate::fonts::BOLD_FAMILY;
use crate::palette::{mix_colors, palette};
use crate::spec::{CORNER_WINDOW, FONT_SIZE_BODY, FONT_SIZE_SUBTITLE};
use crate::widgets::indicator::{ACCENT_HOVER_OPACITY, ACCENT_PRESSED_OPACITY};

// ===== 控件专有常量（十一枚 pub——20-api 正典清单） =====

/// 官方 ContentDialog MinWidth（research A.3 逐字）
pub const CONTENT_DIALOG_MIN_WIDTH: f32 = 320.0;
/// 官方 ContentDialog MaxWidth（research A.3 逐字）
pub const CONTENT_DIALOG_MAX_WIDTH: f32 = 548.0;
/// 官方 ContentDialog MinHeight（research A.3 逐字）
pub const CONTENT_DIALOG_MIN_HEIGHT: f32 = 184.0;
/// 官方 ContentDialog MaxHeight（research A.3 逐字）
pub const CONTENT_DIALOG_MAX_HEIGHT: f32 = 756.0;
/// 官方模板内边距（research A.3 逐字——内容区与命令区共用）
pub const CONTENT_DIALOG_PADDING: f32 = 24.0;
/// 标题下距（v2 模板 Title→Content 间距直译）
pub const CONTENT_DIALOG_TITLE_SPACE_BELOW: f32 = 12.0;
/// 命令钮间距（官方系统间距直译）
pub const CONTENT_DIALOG_BUTTON_SPACING: f32 = 8.0;
/// 烟层色（SmokeFillColorDefault `#4D000000` 30% 黑，两主题同值）
pub const CONTENT_DIALOG_SMOKE: Color32 = Color32::from_black_alpha(0x4D);
/// 入场缩放时长（Trans.h 直译）
pub const CONTENT_DIALOG_OPEN_SCALE_SECS: f32 = 0.250;
/// 退场缩放时长（Trans.h 直译）
pub const CONTENT_DIALOG_CLOSE_SCALE_SECS: f32 = 0.167;
/// 出入场淡入淡出时长（Trans.h 直译）
pub const CONTENT_DIALOG_FADE_SECS: f32 = 0.083;

// ===== 内部 salt / 估算（不进公开面——20-api 计数外） =====

/// 单实例活跃对话框 stamp（全局 key——探针 P4 结论：自持 temp 判定）
const ACTIVE_SALT: &str = "fluent2_cd_active";
/// 对话框阴影近似（非官方 token——官方 ApplyElevationEffect elevation 128
/// 的 egui 化近似，读图层把关）
const DIALOG_SHADOW: Shadow = Shadow {
    offset: [0, 4],
    blur: 32,
    spread: 0,
    color: Color32::from_black_alpha(80),
};

// ===== 枚举（20-api 正典） =====

/// 对话框命令钮选择（官方 ContentDialogButton 四成员直译——仅用于
/// DefaultButton 档；与 ContentDialogResult 三成员勿混）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentDialogButton {
    /// 未设默认钮（官方默认值）
    None,
    Primary,
    Secondary,
    Close,
}

/// 对话框处置结果（官方 ContentDialogResult 三成员直译——**无 Close
/// 成员**：关钮点击 / Esc 两路归 `None`，官方语义「非命令关闭」同值；
/// **程序关闭不产生 Result**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentDialogResult {
    None,
    Primary,
    Secondary,
}

// ===== 参数集 builder（20-api 正典） =====

/// 内容对话框参数集（官方 ContentDialog 属性面直译——官方类本身即
/// 属性容器，builder 结构体家族第二例）。
///
/// pub 字段直接构造 + 构造器链（tab_view::TabItem 家族口径）。
#[derive(Clone)]
pub struct ContentDialog {
    /// 标题（官方 Title 直译；20 SemiBold MaxLines 2；空串 = 标题行收起）
    pub title: WidgetText,
    /// Primary 钮文本（官方 PrimaryButtonText 直译；None = 不显示）
    pub primary: Option<WidgetText>,
    /// Secondary 钮文本（官方 SecondaryButtonText 直译；None = 不显示）
    pub secondary: Option<WidgetText>,
    /// Close 钮文本（官方 CloseButtonText 直译；None = 不显示；
    /// **无 enabled 面**——官方无 IsCloseButtonEnabled，关闭钮恒可用）
    pub close: Option<WidgetText>,
    /// Primary 钮可用（官方 IsPrimaryButtonEnabled 直译）
    pub primary_enabled: bool,
    /// Secondary 钮可用（官方 IsSecondaryButtonEnabled 直译）
    pub secondary_enabled: bool,
    /// 默认钮档（官方 DefaultButton 直译；None = 未设——Enter 无操作、
    /// 无 accent 默认钮视觉）
    pub default_button: ContentDialogButton,
    /// 全尺寸档（官方 FullSizeDesired 直译——高度拉满窗口，仍受 MaxHeight
    /// 夹、宽度不受影响）
    pub full_size_desired: bool,
}

impl ContentDialog {
    pub fn new(title: impl Into<WidgetText>) -> Self {
        Self {
            title: title.into(),
            primary: None,
            secondary: None,
            close: None,
            primary_enabled: true,
            secondary_enabled: true,
            default_button: ContentDialogButton::None,
            full_size_desired: false,
        }
    }

    pub fn primary(mut self, text: impl Into<WidgetText>) -> Self {
        self.primary = Some(text.into());
        self
    }

    pub fn secondary(mut self, text: impl Into<WidgetText>) -> Self {
        self.secondary = Some(text.into());
        self
    }

    pub fn close(mut self, text: impl Into<WidgetText>) -> Self {
        self.close = Some(text.into());
        self
    }

    pub fn primary_enabled(mut self, enabled: bool) -> Self {
        self.primary_enabled = enabled;
        self
    }

    pub fn secondary_enabled(mut self, enabled: bool) -> Self {
        self.secondary_enabled = enabled;
        self
    }

    pub fn default_button(mut self, button: ContentDialogButton) -> Self {
        self.default_button = button;
        self
    }

    pub fn full_size_desired(mut self, full_size: bool) -> Self {
        self.full_size_desired = full_size;
        self
    }
}

// ===== 状态机（私有——Memory temp 自持） =====

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// 入场动画期（缩放 1.05→1.0 + 淡入）
    Opening,
    /// 稳定期
    Open,
    /// 退场动画期（缩放 1.0→1.05 + 淡出；钮与 content 不可命中——官方
    /// §608-614 直译，门控实现：点击/Esc/Enter 只在 Opening/Open 生效）
    Closing,
}

#[derive(Clone, Copy)]
struct AnimState {
    phase: Phase,
    /// 本段动画起点（ctx.time 锚——Opening/Closing 复用）
    anim_start: f64,
    /// 退场完成后随 on_result 发出的处置结果
    pending: Option<ContentDialogResult>,
    /// 打开前焦点 id（关闭写回恢复——官方 §584-596 直译）
    prev_focus: Option<Id>,
    /// 焦点链已触发（gate 生效帧一次性 move_focus(Next)——探针 P5）
    chain_started: bool,
    /// 默认钮修正段已完成（次帧判定——探针 P5）
    chain_corrected: bool,
    /// 焦点链触发时刻（修正段的次帧判定锚）
    chain_at: f64,
    /// 整行提亮底尺寸（上一帧终值——先画整行矩形用，滞后一帧收敛）
    band_size: Vec2,
    /// 命令钮真实 Id（上一帧渲染捕获——egui Button 用 `ui.next_auto_id()`，
    /// 预派 Id 不可对表；焦点判定/accent hover/pressed/修正段均以真实 Id
    /// 为准，首帧 None——首帧淡入 alpha≈0 且焦点不可能已在钮上）
    btn_ids: [Option<Id>; 3],
}

fn anim_state(ctx: &Context, id: Id) -> Option<AnimState> {
    ctx.memory(|m| m.data.get_temp(id))
}

fn set_anim_state(ctx: &Context, id: Id, st: AnimState) {
    ctx.memory_mut(|m| m.data.insert_temp(id, st));
}

fn clear_anim_state(ctx: &Context, id: Id) {
    ctx.memory_mut(|m| m.data.remove::<AnimState>(id));
}

/// 单实例活跃 stamp（探针 P4：自持 temp——`top_modal_layer()` 上一帧
/// 语义不足判定）
fn active_dialog(ctx: &Context) -> Option<Id> {
    ctx.data(|d| d.get_temp(Id::NULL.with(ACTIVE_SALT)))
}

fn set_active_dialog(ctx: &Context, active: Option<Id>) {
    ctx.data_mut(|d| {
        if let Some(active) = active {
            d.insert_temp(Id::NULL.with(ACTIVE_SALT), active);
        } else {
            d.remove::<Id>(Id::NULL.with(ACTIVE_SALT));
        }
    });
}

/// 出入场缩放缓动（官方 ControlFastOutSlowInKeySpline "0,0,0,1" 数值
/// 直译——勘误在案：照抄数值勿照抄名字；combo/toggle/expander 同值
/// 元组三处先例）。原解析闭式 y = 3x^(2/3) − 2x 与 cubic-bezier
/// (0,0,0,1) 数学恒等，换通用牛顿解算器 `progress::key_spline` 消重
/// （最大偏差 Δy ≈ 8e-4 亚像素零漂——归一迭代 overview 决策 #3 论证）。
const KEY_SPLINE_0_0_0_1: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 1.0);

/// 默认钮底色 0.083s 插值过渡（官方 BackgroundTransition 直译——显示色
/// 逐帧追赶目标色，步长 = stable_dt/0.083；未收敛帧请求 repaint 驱动下一
/// 帧——toggle_switch 动画驱动同款；步长过小无进展时直接落到目标防振荡）
fn animate_bg(ctx: &Context, anim_id: Id, target: Color32, dt: f32) -> Color32 {
    let t = if dt <= 0.0 {
        1.0
    } else {
        (dt / CONTENT_DIALOG_FADE_SECS).clamp(0.0, 1.0)
    };
    let next = ctx
        .memory(|m| m.data.get_temp::<Color32>(anim_id))
        .map_or(target, |current| {
            let stepped = mix_colors(current, target, t);
            if stepped == current { target } else { stepped }
        });
    ctx.memory_mut(|m| m.data.insert_temp(anim_id, next));
    if next != target {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(
            (CONTENT_DIALOG_FADE_SECS - dt).max(1.0 / 60.0).into(),
        ));
    }
    next
}

/// 命令钮可见性 + 可用性面（一次算清，Enter 判定与渲染共用）
struct CommandSpec {
    primary: Option<WidgetText>,
    secondary: Option<WidgetText>,
    close: Option<WidgetText>,
    primary_enabled: bool,
    secondary_enabled: bool,
}

impl CommandSpec {
    fn from_dialog(dialog: &ContentDialog) -> Self {
        Self {
            primary: dialog.primary.clone(),
            secondary: dialog.secondary.clone(),
            close: dialog.close.clone(),
            primary_enabled: dialog.primary_enabled,
            secondary_enabled: dialog.secondary_enabled,
        }
    }

    fn any(&self) -> bool {
        self.primary.is_some() || self.secondary.is_some() || self.close.is_some()
    }

    /// 默认钮判定（官方「已设且可用」直译——default 指向可见且可用钮；
    /// disabled 钮跳过）
    fn default_target(&self, default: ContentDialogButton) -> Option<ContentDialogButton> {
        match default {
            ContentDialogButton::None => None,
            ContentDialogButton::Primary => {
                (self.primary.is_some() && self.primary_enabled).then_some(default)
            }
            ContentDialogButton::Secondary => {
                (self.secondary.is_some() && self.secondary_enabled).then_some(default)
            }
            ContentDialogButton::Close => self.close.is_some().then_some(default),
        }
    }

    /// 官方四路同归 None——关钮/Esc（系统返回/GamepadB 无基建）
    fn result_of(button: ContentDialogButton) -> ContentDialogResult {
        match button {
            ContentDialogButton::None | ContentDialogButton::Close => ContentDialogResult::None,
            ContentDialogButton::Primary => ContentDialogResult::Primary,
            ContentDialogButton::Secondary => ContentDialogResult::Secondary,
        }
    }
}

/// 命令钮槽位（AnimState.btn_ids 索引——真实 Id 上一帧捕获表的定址）
fn kind_slot(button: ContentDialogButton) -> usize {
    match button {
        ContentDialogButton::Primary => 0,
        ContentDialogButton::Secondary => 1,
        ContentDialogButton::Close | ContentDialogButton::None => 2,
    }
}

fn restore_focus(ctx: &Context, prev: Option<Id>) {
    if let Some(prev) = prev {
        // 目标已消失时 egui 死人开关自动清（end_pass dead-mans-switch）
        ctx.memory_mut(|m| m.request_focus(prev));
    }
}

/// 合成关闭：记 pending Result + 转 Closing（退场完成后发——官方 Closed
/// 时序直译）
fn request_close(st: &mut AnimState, now: f64, result: ContentDialogResult) {
    st.pending = Some(result);
    st.phase = Phase::Closing;
    st.anim_start = now;
}

/// 内容对话框（模态浮层）。
///
/// `open` 由调用方持（官方 ShowAsync/Hide() 的每帧立即式化——true 请求
/// 打开；点钮/Esc 关闭由控件在退场完成后写回 false）。**调用方主动写
/// `open=false` = 程序关闭**：立即消失、无退场动画、不发 Result（每帧
/// 立即式口径；官方 Hide() 走退场转场 + Closed(None)——偏离坑注申报）。
/// 焦点恢复对程序关闭同样生效（打开前原位写回）。`content` 为内容区
/// 闭包。`on_result` 在退场完成后回调一次（官方 Closed 直译——含 None
/// 路径：关钮/Esc 同回调）；返回值 = 本帧产生的 Result（供简单场景免
/// 闭包；无 Result 产生帧返回 None——Opening/Open 稳定期与退场期为
/// None，Result 面以 on_result 回调为准）。
///
/// Esc 走关钮链（有关钮 → 同点击链；无关钮 → 直关 None——官方
/// ExecuteCloseAction 直译）；Enter 走默认钮（default_button 已设且对应
/// 钮可用时；未设 = Enter 无操作）；Tab 围栏与焦点链见模块坑注。
/// 单实例：打开请求时已有对话框在 modal 层 → 忽略新开（open 写回
/// false）+ debug_assert（官方多开异常的 egui 化）。
pub fn content_dialog(
    ctx: &Context,
    id: impl Into<Id>,
    open: &mut bool,
    dialog: &ContentDialog,
    content: impl FnOnce(&mut Ui),
    on_result: Option<impl FnOnce(ContentDialogResult)>,
) -> Option<ContentDialogResult> {
    let id = id.into();
    let now = ctx.input(|i| i.time);
    let layer_id = LayerId::new(Order::Foreground, id);
    let mut st = anim_state(ctx, id);

    // ---------- 单实例检查（打开请求帧——官方多开异常 egui 化） ----------
    // 写回 open=false 先行（release 语义），debug 断言随后（调用方编程错误
    // 的显式标记；debug 构建下断言即 panic——测试以 should_panic 验证）
    let mut conflict = false;
    if *open && st.is_none() {
        conflict = active_dialog(ctx).is_some_and(|other| other != id);
        if conflict {
            *open = false;
        }
    }
    if conflict {
        debug_assert!(
            false,
            "ContentDialog 单实例：已有对话框在 modal 层，忽略新打开请求"
        );
        return None;
    }

    // ---------- 程序关闭分支（Opening/Open 检测调用方 open=false） ----------
    // 立即消失：无退场动画、不发 Result、状态机清、焦点恢复
    if let Some(prev) = st
        && !*open
        && prev.phase != Phase::Closing
    {
        restore_focus(ctx, prev.prev_focus);
        set_active_dialog(ctx, None);
        clear_anim_state(ctx, id);
        return None;
    }

    // ---------- 退场完成：写回 open=false + 发 Result + 焦点恢复 ----------
    if let Some(prev) = st
        && prev.phase == Phase::Closing
        && (now - prev.anim_start) as f32 >= CONTENT_DIALOG_CLOSE_SCALE_SECS
    {
        *open = false;
        if let Some(cb) = on_result {
            cb(prev.pending.unwrap_or(ContentDialogResult::None));
        }
        restore_focus(ctx, prev.prev_focus);
        set_active_dialog(ctx, None);
        clear_anim_state(ctx, id);
        return None;
    }

    // ---------- 打开请求（Hidden → Opening） ----------
    if *open && st.is_none() {
        let prev_focus = ctx.memory(|m| m.focused());
        set_anim_state(
            ctx,
            id,
            AnimState {
                phase: Phase::Opening,
                anim_start: now,
                pending: None,
                prev_focus,
                chain_started: false,
                chain_corrected: false,
                chain_at: 0.0,
                band_size: Vec2::ZERO,
                btn_ids: [None; 3],
            },
        );
        set_active_dialog(ctx, Some(id));
        st = anim_state(ctx, id);
    }

    let mut st = st?;

    // Opening → Open 相位推进（缩放全长走完）
    if st.phase == Phase::Opening && (now - st.anim_start) as f32 >= CONTENT_DIALOG_OPEN_SCALE_SECS
    {
        st.phase = Phase::Open;
    }

    // ---------- 键盘预读（渲染前——探针 P3：对话框级键读先行） ----------
    let interactive = st.phase != Phase::Closing;
    let esc = interactive
        && ctx.input(|i| i.key_pressed(Key::Escape))
        // popup 开着时 Esc 归 popup（combo_box 等内容内弹层优先）
        && !Popup::is_any_open(ctx);
    let enter = interactive && ctx.input(|i| i.key_pressed(Key::Enter));

    let cmd = CommandSpec::from_dialog(dialog);
    let default_target = cmd.default_target(dialog.default_button);

    // ---------- 合成点击分流（Esc 关钮链 / Enter 默认钮） ----------
    let mut request: Option<ContentDialogResult> = None;
    if esc {
        // 关钮链直译：结果恒 None（有关钮 = 合成关钮点击链，无关钮 = 直关）
        request_close(&mut st, now, ContentDialogResult::None);
        request = Some(ContentDialogResult::None);
    } else if enter && let Some(target) = default_target {
        let result = CommandSpec::result_of(target);
        request_close(&mut st, now, result);
        request = Some(result);
    }

    // ---------- 动效参数（缩放 + 淡入淡出） ----------
    let fade = match st.phase {
        Phase::Opening => ((now - st.anim_start) as f32 / CONTENT_DIALOG_FADE_SECS).clamp(0.0, 1.0),
        Phase::Open => 1.0,
        Phase::Closing => {
            1.0 - ((now - st.anim_start) as f32 / CONTENT_DIALOG_FADE_SECS).clamp(0.0, 1.0)
        }
    };
    let progress = match st.phase {
        Phase::Opening => key_spline(
            ((now - st.anim_start) as f32 / CONTENT_DIALOG_OPEN_SCALE_SECS).clamp(0.0, 1.0),
            KEY_SPLINE_0_0_0_1,
        ),
        Phase::Closing => key_spline(
            ((now - st.anim_start) as f32 / CONTENT_DIALOG_CLOSE_SCALE_SECS).clamp(0.0, 1.0),
            KEY_SPLINE_0_0_0_1,
        ),
        Phase::Open => 1.0,
    };
    let scale = match st.phase {
        Phase::Opening => 1.05 - 0.05 * progress,
        Phase::Closing => 1.0 + 0.05 * progress,
        Phase::Open => 1.0,
    };

    // ---------- 焦点链（探针 P5：gate 生效帧一次性 move_focus(Next)） ----------
    if !st.chain_started
        && st.phase != Phase::Closing
        && ctx.memory(|m| m.top_modal_layer()) == Some(layer_id)
    {
        st.chain_started = true;
        st.chain_at = now;
        ctx.memory_mut(|mem| {
            // 防御性让位（框架同帧已自动清层下焦点——探针 P2B before=None）
            if let Some(focused) = mem.focused() {
                mem.surrender_focus(focused);
            }
            mem.move_focus(egui::FocusDirection::Next);
        });
    }
    // 默认钮修正段（次帧判定：content 无可聚焦时 move_focus 落命令区首钮，
    // 官方三段链第二段要求落 DefaultButton——探针 P5 修正段；钮 Id 取上一
    // 帧渲染捕获的真实 Id——预派 Id 与 egui Button 自分配 Id 不可对表）
    if st.chain_started && !st.chain_corrected && now > st.chain_at {
        st.chain_corrected = true;
        let focused = ctx.memory(|m| m.focused());
        if let Some(target) = default_target {
            let default_id = st.btn_ids[kind_slot(target)];
            let in_command = focused.is_some_and(|f| st.btn_ids.contains(&Some(f)));
            if let Some(default_id) = default_id
                && in_command
                && focused != Some(default_id)
            {
                ctx.memory_mut(|mem| mem.request_focus(default_id));
            }
        }
    }

    // ---------- Modal 渲染 ----------
    // 烟层随动效淡入淡出（底色 alpha 直调；点烟层不关——坑注）
    let smoke = Color32::from_black_alpha((CONTENT_DIALOG_SMOKE.a() as f32 * fade) as u8);
    let frame = Frame::NONE
        .fill(palette(ctx.theme()).dialog_bg)
        .stroke(Stroke::new(1.0, palette(ctx.theme()).dialog_border))
        .corner_radius(CornerRadius::same(CORNER_WINDOW))
        .shadow(DIALOG_SHADOW);
    let modal = egui::Modal::new(id).backdrop_color(smoke).frame(frame);
    let mut content = Some(content);
    let resp = modal.show(ctx, |ui| {
        // 全体内容淡入淡出（Ui::set_opacity 传播子 ui——探针手法）
        ui.set_opacity(fade);
        let window_h = ctx.viewport_rect().height();
        show_dialog_ui(
            ui,
            ctx,
            &mut st,
            dialog,
            &cmd,
            window_h,
            &mut request,
            content.take().expect("content 闭包只消费一次"),
        );
    });
    // a11y 容器：Role::Dialog + label = title（20-api 正典；无 Title 时空串）
    let title_label = dialog.title.text().to_string();
    resp.response
        .widget_info(|| WidgetInfo::labeled(Role::Dialog, true, title_label.clone()));

    // 缩放：本帧层图元已齐，图元后变换（官方缩放 origin 中心——平移补偿
    // 保持中心不动；Open 稳定态 scale==1.0 跳过 = IDENTITY）
    if (scale - 1.0).abs() > f32::EPSILON {
        let center = resp.response.rect.center();
        ctx.transform_layer_shapes_after_rounding(
            layer_id,
            TSTransform {
                scaling: scale,
                translation: center - center * scale,
            },
        );
    }

    // 动画期驱动重绘（实机动画帧推进；退场完成后下帧走退场完成分支）
    if st.phase != Phase::Open {
        let total = match st.phase {
            Phase::Opening => CONTENT_DIALOG_OPEN_SCALE_SECS,
            Phase::Closing => CONTENT_DIALOG_CLOSE_SCALE_SECS,
            Phase::Open => 0.0,
        } as f64;
        let remaining = total - (now - st.anim_start);
        if remaining > 0.0 {
            ctx.request_repaint_after(Duration::from_secs_f64(remaining.min(0.034)));
        }
    }

    set_anim_state(ctx, id, st);
    request
}

/// Modal 内容闭包本体：标题 + 内容区（提亮底/滚动封顶）+ 分隔线 + 命令区。
/// `request` 带回本帧钮点击结果。
#[allow(clippy::too_many_arguments)]
fn show_dialog_ui(
    ui: &mut Ui,
    ctx: &Context,
    st: &mut AnimState,
    dialog: &ContentDialog,
    cmd: &CommandSpec,
    window_h: f32,
    request: &mut Option<ContentDialogResult>,
    content: impl FnOnce(&mut Ui),
) {
    let p = palette(ctx.theme());
    let border_w = 1.0;
    let pad = CONTENT_DIALOG_PADDING;
    let full_size = dialog.full_size_desired;
    // 全尺寸档：高度 = 窗高 min(MaxHeight)（自首帧精确——探针 P1B）
    let full_inner_h = if full_size {
        (window_h.min(CONTENT_DIALOG_MAX_HEIGHT) - 2.0 * border_w).max(1.0)
    } else {
        0.0
    };
    // 尺寸下限预留（探针 P1B：set_min_size 从光标位起保留，必须在内容前调；
    // 自然档 Min 320×184 / 全尺寸档 = 窗高 min 756 自首帧精确；上限由
    // ScrollArea 封顶保证——探针 P1C）
    ui.set_min_size(Vec2::new(
        CONTENT_DIALOG_MIN_WIDTH - 2.0 * border_w,
        if full_size {
            full_inner_h
        } else {
            CONTENT_DIALOG_MIN_HEIGHT - 2.0 * border_w
        },
    ));
    let content_w_max = CONTENT_DIALOG_MAX_WIDTH - 2.0 * border_w - 2.0 * pad;
    let title_raw = dialog.title.text().to_string();
    let title_present = !title_raw.is_empty();

    // 命令钮实高预算（egui Button 同式：字高 + 2×钮 padding，at_least
    // interact_size——真实值入夹制预算，总高精确 ≤ MaxHeight）
    let any_button = cmd.any();
    let btn_h = if any_button {
        let probe = ui.painter().layout_no_wrap(
            "X".to_string(),
            FontId::proportional(FONT_SIZE_BODY),
            p.text_primary,
        );
        (probe.size().y + 2.0 * ui.spacing().button_padding.y).max(ui.spacing().interact_size.y)
    } else {
        0.0
    };
    let btn_block = if any_button {
        1.0 + 2.0 * pad + btn_h
    } else {
        0.0
    };
    let title_h = if title_present {
        let font_id = FontId::new(FONT_SIZE_SUBTITLE, FontFamily::Name(BOLD_FAMILY.into()));
        let galley = ui
            .painter()
            .layout(title_raw.clone(), font_id, p.text_primary, content_w_max);
        galley
            .rows
            .get(1)
            .map_or(galley.size().y, |second| second.rect().bottom())
    } else {
        0.0
    };
    let title_gap = if title_present {
        CONTENT_DIALOG_TITLE_SPACE_BELOW
    } else {
        0.0
    };

    // ScrollArea 高预算：绝对 = MaxHeight 余量（总高精确 ≤ 756）；窗高内 =
    // 避免对话框超出窗；全尺寸档 = 内容区占满余量（官方 Stretch 直译）
    // vgap = 纵向布局隐式 item_spacing × 3 处（区→分隔线、分隔线→命令区、
    // 命令区上下 reserve——8px 网格节奏）
    let vgap = ui.spacing().item_spacing.y * 3.0;
    // 全尺寸档差项：标题→滚动区隐式 item_spacing 1 处（8px）实测并入 cap，
    // 少计 1 处——否则命令行沉底后高 8px（探针实测校准）
    let vgap_full = ui.spacing().item_spacing.y * 2.0;
    let chrome = 2.0 * border_w + 2.0 * pad + title_h + title_gap + btn_block + vgap;
    let scroll_cap = if full_size {
        (full_inner_h - 2.0 * pad - title_h - title_gap - btn_block - vgap_full).max(40.0)
    } else {
        (CONTENT_DIALOG_MAX_HEIGHT - chrome)
            .max(40.0)
            .min((window_h - chrome).max(40.0))
    };

    // ---------- 内容区（整行提亮底 + padding 24；标题入区——官方 Row0 同区） ----------
    // 提亮底 = 整行矩形（官方 TopOverlay 铺满 DialogSpace 列宽直译），先画入
    // 同层（z 序在标题/内容之下）；宽高取上一帧终值（滞后一帧收敛——稳定态
    // 逐帧精确；首帧 alpha≈0 跳动不可见）
    let painter = ui.painter().clone();
    let band_origin = ui.cursor().left_top();
    let band_w_lag = if st.band_size.x >= 1.0 {
        st.band_size.x
    } else {
        CONTENT_DIALOG_MIN_WIDTH - 2.0 * border_w
    };
    let band_h_lag = if st.band_size.y >= 1.0 {
        st.band_size.y
    } else if full_size {
        (full_inner_h - btn_block).max(40.0)
    } else {
        80.0
    };
    painter.rect_filled(
        Rect::from_min_size(band_origin, Vec2::new(band_w_lag, band_h_lag)),
        0.0,
        p.dialog_content_bg,
    );
    Frame::NONE.inner_margin(pad).show(ui, |band| {
        if title_present {
            let font_id = FontId::new(FONT_SIZE_SUBTITLE, FontFamily::Name(BOLD_FAMILY.into()));
            let galley = painter.layout(title_raw.clone(), font_id, p.text_primary, content_w_max);
            let title_w = galley.size().x;
            let (rect, _) = band.allocate_exact_size(Vec2::new(title_w, title_h), Sense::hover());
            let title_painter = painter.with_clip_rect(rect);
            title_painter.galley(rect.left_top(), galley, p.text_primary);
            band.add_space(CONTENT_DIALOG_TITLE_SPACE_BELOW);
        }
        // 横向收缩（自然宽档随内容）；全尺寸档纵向撑满余量（viewport =
        // min(可用高, scroll_cap)）——命令区被推到对话框底缘（官方 Stretch
        // + Row1 钉底直译）
        ScrollArea::vertical()
            .auto_shrink([true, !full_size])
            .max_width(content_w_max)
            .max_height(scroll_cap)
            .show(band, |scroll| {
                content(scroll);
            });
    });

    // 提亮底实际下缘（本帧终值，回写供下一帧先画用）：有钮 = 分隔线上缘
    // （含 band→分隔线间距——提亮底直抵分隔线）；无钮 = min_rect 底缘
    //（含 Min 高度 reserve——内容区直落对话框底）
    let band_h_now = if any_button {
        (ui.cursor().top() - band_origin.y).max(1.0)
    } else {
        (ui.min_rect().bottom() - band_origin.y).max(1.0)
    };

    // ---------- 分隔线 + 命令区（无钮 = 整区不画——官方 CommandSpace Collapsed） ----------
    if any_button {
        // 分隔线 1px 全内宽（border_default 复用——info_bar/menu 实算收敛先例）
        let sep_left = ui.min_rect().left();
        let sep_top = ui.cursor().top();
        ui.painter().rect_filled(
            Rect::from_min_size(
                pos2(sep_left, sep_top),
                Vec2::new(ui.min_rect().width(), 1.0),
            ),
            0.0,
            p.border_default,
        );
        ui.add_space(1.0);

        // 命令区 padding 24 四向（research A.3 直译）
        ui.add_space(pad);
        let inner_w = ui.min_rect().width().clamp(
            CONTENT_DIALOG_MIN_WIDTH - 2.0 * border_w,
            CONTENT_DIALOG_MAX_WIDTH - 2.0 * border_w,
        );
        let row_w = inner_w - 2.0 * pad;
        // 焦点判定用上一帧捕获的真实钮 Id（预派 Id 与 egui Button 自分配
        // Id 不可对表——探针实证 btn_id ≠ real_id）
        let focused = ctx.memory(|m| m.focused());
        let focus_is = |kind: ContentDialogButton| focused == st.btn_ids[kind_slot(kind)];
        // accent 让位焦点（官方 GotFocus 重算直译）：焦点进命令区 → accent
        // 移到焦点所在钮（不论是否默认钮）；焦点不在命令区 → accent 按属性值
        // 落默认钮
        let accent_kind = match dialog.default_button {
            ContentDialogButton::None => None,
            default => {
                let focused_kind = [
                    ContentDialogButton::Primary,
                    ContentDialogButton::Secondary,
                    ContentDialogButton::Close,
                ]
                .into_iter()
                .find(|&kind| focus_is(kind));
                focused_kind.or(Some(default))
            }
        };

        ui.horizontal(|row| {
            row.spacing_mut().item_spacing.x = CONTENT_DIALOG_BUTTON_SPACING;
            row.add_space(pad);
            let defs = [
                (
                    cmd.primary.clone(),
                    ContentDialogButton::Primary,
                    cmd.primary_enabled,
                ),
                (
                    cmd.secondary.clone(),
                    ContentDialogButton::Secondary,
                    cmd.secondary_enabled,
                ),
                (cmd.close.clone(), ContentDialogButton::Close, true),
            ];
            let count = defs.iter().filter(|(t, _, _)| t.is_some()).count() as f32;
            // 列宽均分 `*` 列；单钮态 = 右半列宽——vendor v2.xaml CloseVisible
            // 仅 Collapsed 另两钮、列宽不动，Close 保持列 4（`*` 列）= 右对齐半宽
            let cell_w = if count == 1.0 {
                ((row_w - CONTENT_DIALOG_BUTTON_SPACING) / 2.0).max(1.0)
            } else {
                ((row_w - CONTENT_DIALOG_BUTTON_SPACING * (count - 1.0)) / count).max(1.0)
            };
            // 单钮：行首让位 = 左半列宽 + 列间距（钮左缘 = 行中点 + SPACING/2）
            if count == 1.0 {
                row.add_space(cell_w + CONTENT_DIALOG_BUTTON_SPACING);
            }
            let dt = ctx.input(|i| i.stable_dt);
            for (text, kind, enabled) in defs {
                let Some(mut text) = text else { continue };
                let label = text.text().to_string();
                let btn_id = st.btn_ids[kind_slot(kind)];
                let is_accent = accent_kind == Some(kind);
                if is_accent {
                    // accent 档文字反白（官方 TextOnAccentFillColorPrimary 直译）
                    text = text.color(p.accent_fg);
                }
                let mut button = egui::Button::new(text).min_size(Vec2::new(cell_w, 0.0));
                if is_accent && !enabled {
                    // disabled accent 档：底 = 官方静态灰 accent_disabled_bg
                    // 直填（迭代㉑换轨——与 filled_button disabled 档同源；
                    // dialog 底收敛理想 #434343/#BFBFBF vs 直填常量偏差
                    // dark 2/light 10 LSB——单常量裁定，见模块坑注/overview
                    // 决策 #4）；disabled 无 hover/pressed 档——不进插值链
                    //（官方 disabled 无 BackgroundTransition）
                    button = button.fill(p.accent_disabled_bg);
                } else if is_accent {
                    // accent 档：底色状态档 + 0.083s 插值过渡（官方直译；
                    // hover/pressed 档取上一帧 response（真实 Id 捕获表）——
                    // 1 帧延迟由过渡抹平）
                    let hovered =
                        btn_id.is_some_and(|b| ctx.read_response(b).is_some_and(|r| r.hovered()));
                    let pressed = btn_id.is_some_and(|b| {
                        ctx.read_response(b)
                            .is_some_and(|r| r.is_pointer_button_down_on())
                    });
                    // 官方 opacity 阶梯（panel_bg 向 accent 插值 0.9/0.8，t
                    // 是 accent 权重——底统一传 panel_bg，dialog 底内截断实
                    // 算偏差 hover dark 1/light 2 LSB、pressed dark 1/light
                    // 3 LSB，模块坑注申报）
                    let target = if pressed {
                        mix_colors(p.panel_bg, p.accent, ACCENT_PRESSED_OPACITY)
                    } else if hovered {
                        mix_colors(p.panel_bg, p.accent, ACCENT_HOVER_OPACITY)
                    } else {
                        p.accent
                    };
                    let anim_id =
                        btn_id.map_or_else(|| Id::NULL.with("bg_anim"), |b| b.with("bg_anim"));
                    button = button.fill(animate_bg(ctx, anim_id, target, dt));
                }
                let resp = row.add_enabled(enabled, button);
                // 真实钮 Id 入捕获表（次帧焦点判定/accent 状态档用）
                st.btn_ids[kind_slot(kind)] = Some(resp.id);
                // Role::Button + label 由 egui Button 自带；此处补 disabled
                // 语义透传（accesskit enabled 已随 add_enabled 落位）
                resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label.clone()));
                if resp.clicked() && st.phase != Phase::Closing {
                    let result = CommandSpec::result_of(kind);
                    request_close(st, ctx.input(|i| i.time), result);
                    *request = Some(result);
                }
            }
        });
        // 钮行下缘补差：行 widget 尾随隐式 item_spacing 已占 8px，实补
        // pad−8 → 钮下缘到底缘 = 官方 padding 24（add_space 不重复计间距）
        ui.add_space(pad - ui.spacing().item_spacing.y);
    }

    // 整行提亮底尺寸回写：宽度 = 本帧终宽（夹制后内宽）——下一帧据此铺满整行
    let band_w_now = ui.min_rect().width().clamp(
        CONTENT_DIALOG_MIN_WIDTH - 2.0 * border_w,
        CONTENT_DIALOG_MAX_WIDTH - 2.0 * border_w,
    );
    st.band_size = Vec2::new(band_w_now, band_h_now);
}
