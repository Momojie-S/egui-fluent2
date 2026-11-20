//! Fluent InfoBar toast 形态——屏幕方位浮层 toast（qfw 公开源 InfoBar 浮层
//! 宿主机制直译：`position ≠ NONE` 进 InfoBarManager 的形态对位；规格见
//! docs/dev/components/info-bar-toast.md）。
//!
//! **两段式 API**（TB-2）：[`info_bar_toast`] 命令式入队（写 ctx Memory
//! 队列，不渲染）+ [`info_bar_toast_layer`] 渲染入口（调用方在根 ui 每帧
//! 挂一次）。队列组件自持（TB-3）：入队创建 → 活跃（计时累计/手动关闭可
//! 提前）→ Closing（退场淡出）→ 移除（content_dialog 退场状态机先例：
//! Closing 相期 + 完成清态）。四档 severity 视觉全套复用 info_bar 现役
//! （TB-8，零新增 token）。
//!
//! # 接线说明
//!
//! ```text
//! // setup/根 ui：每帧一次渲染入口（忘挂 = toast 永不显示——v1 不做
//! // 帧标记探测，仅 doc 声明，TB-15）
//! info_bar_toast_layer(ui);
//! // 任意事件处：命令式入队（返回 ()——基建函数非控件函数，无 Response
//! // 面；最迟下帧显示，见下「显示时序」）
//! info_bar_toast(ctx, InfoBarSeverity::Success, "已保存", "文件已写入。", 3.0, ToastPosition::TopRight);
//! ```
//!
//! # 坑注（设计裁定 TB-1~15 与实现期核实的机制结论，随实现留档）
//!
//! - **显示时序契约（TB-14）**：入队后**最迟下帧**显示——同帧 layer 已跑
//!   过（调用序在入队之前）则次帧；「当帧」非绝对承诺（入队先于 layer
//!   时当帧即见，更早不算违约）
//! - **忘挂 layer = 不显示**：帧标记可探测（layer 每帧标记活跃）但 v1 不
//!   做探测仅 doc 声明（TB-15 理由如实申报）；队列按 (position, viewport)
//!   分桶、**viewport 关闭后桶不再被遍历**——残留至同 id viewport 重建
//!   （泄漏边界：单 viewport 应用无影响）
//! - **队列载体**：`IdTypeMap` **temp 存区**（`get_temp_mut_or_insert_with`
//!   ——egui 0.37 实名开工核对在档；非 persisted 不进序列化面——toast 短
//!   生命周期无持久语义）；序号自增器 u64 住 IdTypeMap，Area id =
//!   `Id::new(("info_bar_toast", viewport, position, seq))`、退场/动画状态
//!   键同源派生 `("info_bar_toast_state", seq)`——多例并存零撞号（TB-13；
//!   info_bar 五枚 ID_SALT 教训对位）。seq 溢出（u64 不现实）不设防。
//!   **实现期核实**：egui 0.37 `Id::new` 已 deprecated——按同 salt 语义
//!   换 `Id::unique(salt).with(...)` 等价派生（tooltip owner_key 先例
//!   同手法），派生链结构不变
//! - **锁纪律（TB-15）**：渲染在 `data_mut` 闭包**外**——layer 开头一次
//!   只读 data 克隆全部条目出锁、逐枚渲染（渲染期状态变化改本地副本）、
//!   渲染后一次 `data_mut` 按 seq 批量写回——data 闭包内重入 data_mut
//!   同线程死锁坑（tooltip 坑注先例同域：epaint RwLock DEBUG PANIC）；
//!   key（viewport_id）求值同样在 data 闭包外（同坑）
//! - **滑移手法（钉死）**：`Area::anchor(Align2, offset)` 的 **offset 逐帧
//!   动画**（`Area::current_pos` 是 setter 且与 anchor 互斥——不可用，
//!   TB-15）；滑移 16px 自方位缘外滑入（qfw :484-486/:587-589 直译——TOP
//!   自上方、BOTTOM 自下方、四角自左右缘外）
//! - **动效档（TB-7 预授权实现期定案）**：入场 = Direct Entrance 167ms
//!   （官方 Motion 表 Position 档，cubic-bezier(0,0,0,1)——content_dialog
//!   入场缩放同曲线先例）滑移 + Bare Minimum 83ms Linear 淡入（官方
//!   Opacity 专用档）；退场 = 83ms Linear 淡出（Bare Minimum——官方表格
//!   Opacity 唯一指定档；qfw fade out 200ms 无官方锚不直译）；完成后清
//!   队列态。**摘除重排直跳**：剩余条目逐帧重算位置白得；qfw drop 动画
//!   （200ms 重排下落）不做——坑注申报差异
//! - **duration 语义（TB-6）**：秒制浮点、`<= 0` 常驻（qfw `< 0` 永不消失
//!   直译 + 本库 `<= 0` 统一口径——qfw `== 0` 立即消失语义不适用浮点秒
//!   制，差异申报）；**NaN 归常驻**（全比较 false → 永不入 Closing =
//!   常驻且可手动关）、负零 `-0.0 <= 0.0` 归常驻；常用档建议 3.0s（doc
//!   非硬默认——Toolkit 示例 2000ms / qfw 默认 1000ms 体感极短均不直取）
//! - **Closing 相期防御（TB-15）**：退场中重复关/手动关忽略（状态机单向
//!   迁移——活跃态才接受关闭）；手动关 = 立即入 Closing 不等计时
//! - **关闭来源不分辨（TB-12）**：qfw closedSignal 单信号直译——命令式
//!   API 无返回面载体
//! - **层序（TB-15）**：`Order::Foreground` 与 Modal 同层；同层叠放顺序
//!   由 Area 创建序定（doc 申报）
//! - **宽度（TB-4/TB-15）**：`min(viewport 可用宽 − 2×MARGIN,
//!   TOAST_MAX_WIDTH)`；上限 320 对照 [`TOOLTIP_MAX_WIDTH`] = 320 现役
//!   先例定值（toast 无官方宽度规范——对照源申报）；窗口 resize 立即式
//!   逐帧重算白得（viewport_rect 每帧求值）
//! - **换向布局不适用**：info_bar 宽度不足整组换向纵排——toast 浮层固定
//!   横排三列（图标 | 文本列 | 关闭钮），文本列内 Title/Message 各自 wrap
//!   （info_bar 纵排 wrap 宽预算语义直引：wrap 宽 = 本体宽 − 文本缩进 −
//!   右收进）；多行高度由堆叠逐枚累加天然承接（TB-4）
//! - **本体 a11y（TB-11 重裁）**：`Role::Dialog`（info_bar 现役一致）+
//!   **Area 级单节点** label = title 文本——Title/Message 纯绘制不建独立
//!   节点（段级节点与本体同名必双匹配 panic，r1-C1 根因）；多例并存时
//!   调用方保证 title 区分度（get_by_label 单匹配前提）；**关闭钮固定
//!   label「关闭」**多例下双匹配不可用（单例无碍）——多例测试定位关闭钮
//!   走树遍历/序位通道（kittest 双匹配坑注）
//! - **Pro Toast 件族不立项（TB-10）**：Toast/ProgressToast/
//!   IndeterminateProgressToast/SimpleToastView/ProgressInfoBar 是 qfw
//!   Pro 闭源件（audit :420「Pro 不进基线」既定）——本件只做公开源
//!   InfoBar 浮层宿主形态；**桌面级宿主不做（TB-9）**：qfw
//!   DesktopInfoBarView 应用外屏幕通知——egui 多 viewport 成本大、超
//!   应用内控件边界；两缺口坑注申报
//! - **Pro Toast 左缘指示条不做**（TB-8）：Pro 特有视觉（公开源 InfoBar
//!   无）；本件视觉 = info_bar 四档底/盘/字形/关闭钮现役规格直引
//! - **首帧尺寸安定**：Area sizing pass 首帧以内容最小尺寸出图、次帧起
//!   落定（content_dialog 坑注先例同域）——首帧入场淡入 α≈0，位置跳动
//!   不可见；堆叠前枚高度首帧同样未定，随次帧收敛

use std::time::Duration;

use egui::{
    Align, Align2, Area, Context, CornerRadius, Id, Layout, Order, Rect, Role, Sense, Shape,
    Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, UiBuilder, Vec2, ViewportId, WidgetInfo,
    WidgetText, pos2, vec2,
};

use super::info_bar::{
    INFOBAR_CLOSE_BUTTON_LABEL, INFOBAR_CLOSE_BUTTON_MARGIN, INFOBAR_CLOSE_BUTTON_SIZE,
    INFOBAR_CLOSE_GLYPH_SIZE, INFOBAR_CONTENT_LEFT_PADDING, INFOBAR_ICON_MARGIN, INFOBAR_ICON_SIZE,
    INFOBAR_MIN_HEIGHT, INFOBAR_PANEL_RIGHT_MARGIN, INFOBAR_VERTICAL_MARGIN_BOTTOM,
    INFOBAR_VERTICAL_MESSAGE_GAP, INFOBAR_VERTICAL_PADDING_TOP, InfoBarSeverity,
};
use super::progress::key_spline;
use crate::icons;
use crate::palette::palette;
use crate::spec::CORNER_CONTROL;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 屏幕边距（qfw InfoBarManager `margin = 24` :333 直译）
pub const TOAST_MARGIN: f32 = 24.0;
/// 同角堆叠间距（qfw InfoBarManager `spacing = 16` :332 直译）
pub const TOAST_SPACING: f32 = 16.0;
/// 宽度上限（toast 无官方宽度规范——对照 [`TOOLTIP_MAX_WIDTH`] = 320 现役
/// 先例定值，TB-15 对照源申报）
pub const TOAST_MAX_WIDTH: f32 = 320.0;
/// 入场滑移时长（官方 Motion 表 Direct Entrance 167ms——Position 档）
pub const TOAST_ENTER_SECS: f32 = 0.167;
/// 淡入/淡出时长（官方 Motion 表 Bare Minimum 83ms——Opacity 专用档；
/// 退场只有淡出，官方 Direct Exit「ALWAYS combine with fade out」的
/// Opacity 分量即此档）
pub const TOAST_FADE_SECS: f32 = 0.083;
/// 入场滑移距离（qfw 六方位 manager 滑入起点 16px :484-486/:587-589 直译）
pub const TOAST_SLIDE_DISTANCE: f32 = 16.0;

/// 入场滑移缓动（官方 Motion Direct Entrance cubic-bezier(0,0,0,1)——
/// content_dialog 入场缩放同曲线先例，勘误在案：照抄数值勿照抄名字）
const KEY_SPLINE_FAST_IN: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 1.0);

/// 六浮层方位（qfw InfoBarPosition 六浮层成员直译——`NONE` 内嵌形态不在
/// 枚举：内嵌用 [`info_bar`](super::info_bar::info_bar) 本体，本件只做
/// 浮层，TB-5）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToastPosition {
    /// 顶部居中（自上向下堆叠，自上方 16px 外滑入）
    Top,
    /// 底部居中（自下向上堆叠，自下方 16px 外滑入）
    Bottom,
    /// 左上角（自上向下堆叠，自左缘外滑入）
    TopLeft,
    /// 右上角（自上向下堆叠，自右缘外滑入）
    TopRight,
    /// 左下角（自下向上堆叠，自左缘外滑入）
    BottomLeft,
    /// 右下角（自下向上堆叠，自右缘外滑入）
    BottomRight,
}

/// 全部方位（layer 渲染固定遍历序——分桶键枚举全集）
const TOAST_POSITIONS: [ToastPosition; 6] = [
    ToastPosition::Top,
    ToastPosition::Bottom,
    ToastPosition::TopLeft,
    ToastPosition::TopRight,
    ToastPosition::BottomLeft,
    ToastPosition::BottomRight,
];

// ---- 存区 salt（TB-13 id 派生链——多例并存零撞号）----

/// 队列桶键 salt（桶 = (viewport, position) 分键——TB-4）
const QUEUE_SALT: &str = "info_bar_toast_queue";
/// 序号自增器键 salt（u64 计数器，全局单键——TB-13）
const SEQ_SALT: &str = "info_bar_toast_seq";
/// Area id salt（TB-13 原文：`("info_bar_toast", viewport, position, seq)`）
const AREA_SALT: &str = "info_bar_toast";
/// 本体/关闭钮/状态键 salt（状态键 TB-13 原文
/// `("info_bar_toast_state", seq)`；本体/关闭钮同源派生防撞号）
const STATE_SALT: &str = "info_bar_toast_state";
const BODY_SALT: &str = "info_bar_toast_body";
const CLOSE_SALT: &str = "info_bar_toast_close";

// ---- 队列数据（TB-3 组件自持；ToastData 全字段 Clone——锁纪律出锁克隆）----

/// 单枚 toast 的队列条目（渲染输入；Clone 全字段——layer 渲染前整桶克隆
/// 出 data 锁，TB-15）。方位不进条目：桶键已含 position（条目与桶一一
/// 对应），渲染期由桶遍历侧传入
#[derive(Clone)]
struct ToastData {
    /// 实例序号（入队时自增分配——id 派生链根）
    seq: u64,
    severity: InfoBarSeverity,
    title: WidgetText,
    message: WidgetText,
    /// 秒；`<= 0`（含 NaN/负零）常驻——TB-6
    duration: f32,
    /// 计时基准（入队帧 `ctx.time`——SubmenuTiming 先例）
    start: f64,
}

/// 渲染帧参数包（layer 遍历侧算好、render_toast 消费——参数数上限打包）
struct ToastFrame {
    position: ToastPosition,
    /// 本体宽（viewport 可用宽 − 2×边距 与上限取 min——逐帧重算）
    width: f32,
    /// 前序完成高累计（堆叠逐枚累加——TB-4）
    stacked: f32,
    alpha: f32,
    slide: f32,
}

/// 单桶快照（layer 出锁克隆的条目形态——(条目, 上帧动画态) 对）
type Bucket = (ToastPosition, Vec<(ToastData, Option<ToastAnim>)>);

/// 退场状态机（TB-3 content_dialog 先例：相期单向迁移 + 完成清态）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// 入场动画期（滑移 + 淡入）与稳定活跃期的合并相位——动画值 clamp 到
    /// 1 即稳态；到期/手动关迁出
    Entering,
    /// 退场淡出期（83ms 走完移除；单向终态——重复关/手动关忽略）
    Closing,
}

/// 动画相位记录（状态键按 seq 派生；None = 尚未首帧渲染——首帧写入场
/// 起点，出生时间戳手法：egui animate_* 新 id 首帧直达目标值不能驱动
/// 从 0 起的淡入，tooltip 坑注先例）
#[derive(Debug, Clone, Copy)]
struct ToastAnim {
    phase: Phase,
    /// 本段动画起点（`ctx.time` 锚——入 Closing 时改写）
    anim_start: f64,
}

/// 队列桶键：`("info_bar_toast_queue", viewport, position)`（TB-4 分桶）
fn bucket_key(viewport: ViewportId, position: ToastPosition) -> Id {
    Id::unique(QUEUE_SALT).with((viewport, position))
}

/// 序号自增器键（全局单键——seq 全域唯一，Area id 含 viewport/position
/// 不依赖 seq 分桶）
fn seq_key() -> Id {
    Id::unique(SEQ_SALT)
}

/// 动画状态键：`("info_bar_toast_state", seq)`（TB-13 原文）
fn state_key(seq: u64) -> Id {
    Id::unique(STATE_SALT).with(seq)
}

/// 入队一枚 toast（命令式——写 ctx Memory 队列，不渲染、不占布局；
/// 返回 `()`：基建函数非控件函数，与控件返回 Response 的惯例差异 doc
/// 申报——TB-2）。
///
/// 收 `&Context`（content_dialog 先例——入队不占布局不渲染）；`duration`
/// 秒制，`<= 0`（含 NaN/负零）常驻——唯一退出通道为关闭钮；常用档建议
/// 3.0。`position` 六浮层方位见 [`ToastPosition`]。
///
/// **显示时序契约**：入队后**最迟下帧**显示（同帧 layer 已跑过——调用序
/// 在入队之前——则次帧；入队先于 layer 时当帧即见）。**忘挂
/// [`info_bar_toast_layer`] = 永不显示**（v1 不做探测，doc 声明——TB-15）。
pub fn info_bar_toast(
    ctx: &Context,
    severity: InfoBarSeverity,
    title: impl Into<WidgetText>,
    message: impl Into<WidgetText>,
    duration: f32,
    position: ToastPosition,
) {
    // viewport 与 time 在 data 闭包外求值——闭包持 data 锁期间重入
    // ctx 方法同线程死锁（tooltip 坑注先例同域）
    let viewport = ctx.viewport_id();
    let now = ctx.input(|i| i.time);
    let title = title.into();
    let message = message.into();
    ctx.data_mut(|d| {
        // 序号自增器（TB-13：u64 计数器住 IdTypeMap；借用先行结束后再 push）
        let seq = {
            let counter = d.get_temp_mut_or_insert_with::<u64>(seq_key(), Default::default);
            *counter += 1;
            *counter
        };
        d.get_temp_mut_or_insert_with::<Vec<ToastData>>(bucket_key(viewport, position), Vec::new)
            .push(ToastData {
                seq,
                severity,
                title,
                message,
                duration,
                start: now,
            });
    });
}

/// 渲染入口——调用方在根 ui 每帧挂一次（浮层不占布局）；渲染全部活跃
/// toast（计时 / 堆叠排布 / 入退场动效）。忘挂 = toast 永不显示。
///
/// 帧内流程（TB-15 锁纪律）：① 一次只读 data 克隆全部桶条目出锁 →
/// ② 无锁逐枚渲染（Area + anchor offset 动画；关闭点击/到期改本地副本）
/// → ③ 一次 `data_mut` 按 seq 批量写回（相期迁移 + 完成移除清态）。
pub fn info_bar_toast_layer(ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let viewport = ctx.viewport_id(); // data 闭包外求值（死锁坑，同入队）
    let now = ctx.input(|i| i.time);

    // ---- ① 出锁克隆（只读）----
    let buckets: Vec<Bucket> = ctx.data(|d| {
        TOAST_POSITIONS
            .iter()
            .map(|&position| {
                let toasts = d
                    .get_temp::<Vec<ToastData>>(bucket_key(viewport, position))
                    .unwrap_or_default();
                let entries = toasts
                    .into_iter()
                    .map(|toast| {
                        let anim = d.get_temp::<ToastAnim>(state_key(toast.seq));
                        (toast, anim)
                    })
                    .collect();
                (position, entries)
            })
            .collect()
    });

    // ---- ② 无锁渲染 ----
    let mut writes: Vec<(u64, ToastAnim)> = Vec::new();
    let mut removals: Vec<(ToastPosition, u64)> = Vec::new();
    let mut animating = false;
    // 宽度逐帧重算（resize 白得——TB-4）：可用宽 − 2×边距，与上限取 min
    let avail_w = (ctx.viewport_rect().width() - 2.0 * TOAST_MARGIN).max(0.0);
    let width = avail_w.min(TOAST_MAX_WIDTH);

    for (position, entries) in &buckets {
        // 堆叠：渲染序即堆叠序（先入先排靠边角）——前枚完成高 + 间距逐枚
        // 累加（TB-4；多行高度天然承接）
        let mut stacked = 0.0_f32;
        for (toast, prev) in entries {
            // 相位定案：首次渲染帧 = 入场起点（出生时间戳手法）；到期入
            // Closing（活跃态才接受——Closing 相期防御）
            let mut anim = prev.unwrap_or(ToastAnim {
                phase: Phase::Entering,
                anim_start: now,
            });
            let is_new = prev.is_none();
            if anim.phase == Phase::Entering {
                // duration <= 0 常驻跳过计时；NaN 落不进任何分支同归常驻
                // （`> 0.0` false、到期式比较 false——TB-6 防御口径）
                if toast.duration > 0.0 && (now - toast.start) as f32 >= toast.duration {
                    anim = ToastAnim {
                        phase: Phase::Closing,
                        anim_start: now,
                    };
                    writes.push((toast.seq, anim));
                } else if is_new {
                    writes.push((toast.seq, anim));
                }
            }

            // 动画值（Direct Entrance 167ms 滑移 + Bare Minimum 83ms 淡入；
            // Closing 滑移已归零只淡出）
            let (alpha, slide) = match anim.phase {
                Phase::Entering => {
                    let a = ((now - anim.anim_start) as f32 / TOAST_FADE_SECS).clamp(0.0, 1.0);
                    let u = ((now - anim.anim_start) as f32 / TOAST_ENTER_SECS).clamp(0.0, 1.0);
                    if a < 1.0 || u < 1.0 {
                        animating = true;
                    }
                    (a, key_spline(u, KEY_SPLINE_FAST_IN))
                }
                Phase::Closing => {
                    let a =
                        1.0 - ((now - anim.anim_start) as f32 / TOAST_FADE_SECS).clamp(0.0, 1.0);
                    if a > 0.0 {
                        animating = true;
                    }
                    (a, 1.0)
                }
            };

            // 退场完成：标记移除（渲染后清桶 + 清态——③）
            if anim.phase == Phase::Closing && (now - anim.anim_start) as f32 >= TOAST_FADE_SECS {
                removals.push((*position, toast.seq));
                continue;
            }

            let (height, close_clicked) = render_toast(
                &ctx,
                viewport,
                toast,
                &ToastFrame {
                    position: *position,
                    width,
                    stacked,
                    alpha,
                    slide,
                },
            );
            // 手动关闭：活跃态才接受（Closing 中重复关忽略——状态机单向）
            if close_clicked && anim.phase == Phase::Entering {
                writes.push((
                    toast.seq,
                    ToastAnim {
                        phase: Phase::Closing,
                        anim_start: now,
                    },
                ));
            }
            stacked += height + TOAST_SPACING;
        }
    }

    // 动画未收敛帧请求重绘推进（tooltip fade_alpha 手法）
    if animating {
        ctx.request_repaint_after(Duration::from_secs_f64(1.0 / 60.0));
    }

    // ---- ③ 一次写回（渲染后按 seq 批量写——锁纪律单点出锁）----
    if writes.is_empty() && removals.is_empty() {
        return;
    }
    ctx.data_mut(|d| {
        for (seq, anim) in writes {
            d.insert_temp(state_key(seq), anim);
        }
        for (position, seq) in removals {
            let key = bucket_key(viewport, position);
            let kept: Vec<ToastData> = d
                .get_temp::<Vec<ToastData>>(key)
                .unwrap_or_default()
                .into_iter()
                .filter(|t| t.seq != seq)
                .collect();
            d.insert_temp(key, kept);
            d.remove::<ToastAnim>(state_key(seq)); // 完成清态（content_dialog 先例）
        }
    });
}

/// 六方位 → (锚点, 基础 offset, 堆叠方向, 滑移方向)。堆叠：TOP 系自上向下
/// （首枚最靠缘）、BOTTOM 系自下向上；滑移：顶系自上方 16px 外、底系自下
/// 方、四角自左右缘外（qfw :484-486/:587-589/:505-527/:546-567 直译）。
fn geometry(position: ToastPosition) -> (Align2, Vec2, f32, Vec2) {
    let m = TOAST_MARGIN;
    let d = TOAST_SLIDE_DISTANCE;
    match position {
        ToastPosition::Top => (Align2::CENTER_TOP, vec2(0.0, m), 1.0, vec2(0.0, -d)),
        ToastPosition::Bottom => (Align2::CENTER_BOTTOM, vec2(0.0, -m), -1.0, vec2(0.0, d)),
        ToastPosition::TopLeft => (Align2::LEFT_TOP, vec2(m, m), 1.0, vec2(-d, 0.0)),
        ToastPosition::TopRight => (Align2::RIGHT_TOP, vec2(-m, m), 1.0, vec2(d, 0.0)),
        ToastPosition::BottomLeft => (Align2::LEFT_BOTTOM, vec2(m, -m), -1.0, vec2(-d, 0.0)),
        ToastPosition::BottomRight => (Align2::RIGHT_BOTTOM, vec2(-m, -m), -1.0, vec2(d, 0.0)),
    }
}

/// 单枚 toast 渲染：Area + anchor offset 逐帧动画（滑移载体——钉死手法，
/// `current_pos` 与 anchor 互斥不可用）；返回 (本体完成高, 关闭钮是否
/// 本帧点击)。
fn render_toast(
    ctx: &Context,
    viewport: ViewportId,
    toast: &ToastData,
    frame: &ToastFrame,
) -> (f32, bool) {
    let ToastFrame {
        position,
        width,
        stacked,
        alpha,
        slide,
    } = *frame;
    // id 派生链（TB-13 原文）：Area id 含 viewport/position/seq，状态键按
    // seq——多例并存零撞号
    let area_id = Id::unique(AREA_SALT).with((viewport, position, toast.seq));
    let body_id = Id::unique(BODY_SALT).with(toast.seq);
    let close_id = Id::unique(CLOSE_SALT).with(toast.seq);
    let (align, base, stack_sign, slide_dir) = geometry(position);
    let offset = base + stack_sign * vec2(0.0, stacked) + slide_dir * (1.0 - slide);
    let inner = Area::new(area_id)
        .order(Order::Foreground) // 与 Modal 同层（TB-15；叠放序由创建序定）
        .anchor(align, offset)
        .show(ctx, |ui| {
            toast_body(ui, toast, width, alpha, body_id, close_id)
        });
    inner.inner
}

/// toast 本体：info_bar 现役视觉全套直引（四档底/盘/字形/关闭钮规格——
/// TB-8）；排布 = 固定横排三列（图标 | 文本列 | 关闭钮），文本列照 info_bar
/// 纵排结构、其间距常量子集（顶位 14 独立定值，未叠加 info_bar
/// TITLE_GAP——Title/Message 各自 wrap）。Title/Message 纯绘制不建
/// 独立节点（TB-11 重裁——本体 Area 级单节点承载全部 a11y）。返回
/// (本体高, 关闭钮点击)。
fn toast_body(
    ui: &mut Ui,
    toast: &ToastData,
    width: f32,
    alpha: f32,
    body_id: Id,
    close_id: Id,
) -> (f32, bool) {
    // 内容全量统一乘透明度（入场淡入/退场淡出——set_opacity 作用于该 ui
    // 全部 painter 输出：底/盘/描边/文本/钮同 α 全覆盖，tooltip 分支 C
    // 手法的 painter 版）
    ui.set_opacity(alpha);
    let p = palette(ui.ctx().theme());
    // 四档色面（severity → 底/盘/字形——info_bar 同一映射直引，资源名错位
    // 坑注同源：按枚举名映射勿按官方资源名对号）
    let (bg, disc, glyph_code) = match toast.severity {
        InfoBarSeverity::Informational => (p.info_bg, p.accent, icons::icon::INFO),
        InfoBarSeverity::Success => (p.success_bg, p.success, icons::icon::CHECKMARK),
        InfoBarSeverity::Warning => (p.warning_bg, p.warning, icons::icon::WARNING),
        InfoBarSeverity::Error => (p.error_bg, p.danger, icons::icon::ERROR),
    };

    // 背景/描边占位（Shape::Noop 占插入序，Frame::show 同手法——info_bar
    // 纵排先例：内容流渲染完按实际范围回填，本体高度由文本列自然决定）
    let bg_idx = ui.painter().add(Shape::Noop);
    let border_idx = ui.painter().add(Shape::Noop);

    // 文本列几何（info_bar 纵排公式直引）：文本列 x = 左距 16 + 图标区 30
    // = 46；右收进 = 关闭钮区 48 + 右距 16 = 64
    let text_indent = INFOBAR_CONTENT_LEFT_PADDING.left as f32
        + INFOBAR_ICON_MARGIN.left as f32
        + INFOBAR_ICON_SIZE
        + INFOBAR_ICON_MARGIN.right as f32;
    let close_area = INFOBAR_CLOSE_BUTTON_SIZE
        + INFOBAR_CLOSE_BUTTON_MARGIN.left as f32
        + INFOBAR_CLOSE_BUTTON_MARGIN.right as f32;
    let right_inset = close_area + INFOBAR_PANEL_RIGHT_MARGIN;
    let wrap_width = width - text_indent - right_inset;

    let title_text: WidgetText = toast.title.clone();
    let message_text: WidgetText = toast.message.clone();
    let title_label = title_text.text().to_string();
    let has_title = !title_label.is_empty();
    // wrap galley（info_bar 纵排同款——默认 wrap 语义，官方 WrapWholeWords
    // 对位；r2-I-r2-2 折行裁定：宽度上限不约束文本，长文本折多行）
    let title_galley = title_text.into_galley(ui, None, wrap_width, TextStyle::Body);
    let message_galley = message_text.into_galley(ui, None, wrap_width, TextStyle::Body);

    // 文本列流（info_bar 纵排间距常量子集直引：padding top 14 → Title →
    // 段距 4 → Message → padding bottom 18；无 Title 时 Message 直落
    // padding）。顶位 14 为独立定值——未叠加 info_bar 的
    // INFOBAR_VERTICAL_TITLE_GAP（info_bar 有 Title 行时顶位合计 28），
    // 数值恰使单行 toast（14 + 16 + 18）满足 INFOBAR_MIN_HEIGHT 48
    let flow = ui.scope_builder(
        UiBuilder::new().layout(Layout::top_down(Align::LEFT)),
        |ui| {
            // 流内行距全由规格间距组精确承担（info_bar 纵排先例同款）
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.add_space(INFOBAR_VERTICAL_PADDING_TOP);
            if has_title {
                let (row, _) =
                    ui.allocate_exact_size(vec2(wrap_width, title_galley.size().y), Sense::hover());
                ui.painter().galley(
                    pos2(row.left() + text_indent, row.top()),
                    title_galley.clone(),
                    p.text_primary,
                );
                ui.add_space(INFOBAR_VERTICAL_MESSAGE_GAP);
            }
            let (row, _) =
                ui.allocate_exact_size(vec2(wrap_width, message_galley.size().y), Sense::hover());
            ui.painter().galley(
                pos2(row.left() + text_indent, row.top()),
                message_galley.clone(),
                p.text_primary,
            );
            ui.add_space(INFOBAR_VERTICAL_MARGIN_BOTTOM);
        },
    );
    let flow_rect = flow.response.rect;
    // 本体矩形：宽 = toast 宽 × 高 = max(文本列流高, INFOBAR_MIN_HEIGHT)
    let bar_rect = Rect::from_min_size(
        flow_rect.min,
        vec2(width, flow_rect.height().max(INFOBAR_MIN_HEIGHT)),
    );
    // Area 尺寸锚定本体：interact 不扩展 min_rect（hit-test 注册语义），
    // 缺此步 Area 按文本列流宽锚定 → 本体宽出锚点（TopRight 档整条出窗、
    // 关闭钮落窗外点击失效——首跑红灯实证）；显式扩到本体 rect 保 Area
    // rect == bar_rect
    ui.expand_to_include_rect(bar_rect);

    // 本体 a11y：Area 级单节点（TB-11 重裁——`Role::Dialog` label = title；
    // Title/Message 纯绘制不建段节点，无双匹配面）
    ui.interact(bar_rect, body_id, Sense::hover())
        .widget_info(|| WidgetInfo::labeled(Role::Dialog, true, title_label.clone()));

    // 底色 + 描边回填（先于内容插入序——内容画在底色之上）
    let painter = ui.painter();
    painter.set(
        bg_idx,
        Shape::rect_filled(bar_rect, CornerRadius::same(CORNER_CONTROL), bg),
    );
    painter.set(
        border_idx,
        Shape::rect_stroke(
            bar_rect,
            CornerRadius::same(CORNER_CONTROL),
            Stroke::new(1.0, p.border_default),
            StrokeKind::Inside,
        ),
    );

    // 图标盘：实心盘 + 反色字形同位叠绘（info_bar 同款；盘心 = 本体竖向
    // 中线——margin 上 16/下 16 对称恒等式 48 = 32 + 16）
    let icon_center = pos2(
        bar_rect.left()
            + INFOBAR_CONTENT_LEFT_PADDING.left as f32
            + INFOBAR_ICON_MARGIN.left as f32
            + INFOBAR_ICON_SIZE * 0.5,
        bar_rect.center().y,
    );
    painter.circle_filled(icon_center, INFOBAR_ICON_SIZE * 0.5, disc);
    let glyph: WidgetText = icons::icon_text(glyph_code, INFOBAR_ICON_SIZE).into();
    let glyph_galley = glyph.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    painter.galley(
        pos2(
            icon_center.x - glyph_galley.size().x * 0.5,
            icon_center.y - glyph_galley.size().y * 0.5,
        ),
        glyph_galley,
        p.text_inverse,
    );

    // 关闭钮（右上角贴边 38×38 margin 5——info_bar 同规格；独立 click
    // 节点，固定 label「关闭」）
    let close_rect = Rect::from_min_size(
        pos2(
            bar_rect.right() - INFOBAR_CLOSE_BUTTON_MARGIN.right as f32 - INFOBAR_CLOSE_BUTTON_SIZE,
            bar_rect.top() + INFOBAR_CLOSE_BUTTON_MARGIN.top as f32,
        ),
        vec2(INFOBAR_CLOSE_BUTTON_SIZE, INFOBAR_CLOSE_BUTTON_SIZE),
    );
    let close = ui.interact(close_rect, close_id, Sense::click());
    close.widget_info(|| WidgetInfo::labeled(Role::Button, true, INFOBAR_CLOSE_BUTTON_LABEL));
    // 底色档序 pressed→hovered；Rest 透明不涂底（info_bar 同款）；无红色档
    let pressed = close.is_pointer_button_down_on();
    if pressed {
        painter.rect_filled(close_rect, CornerRadius::same(CORNER_CONTROL), p.pressed_bg);
    } else if close.hovered() {
        painter.rect_filled(close_rect, CornerRadius::same(CORNER_CONTROL), p.hover_bg);
    }
    // glyph CLOSE（E711 与官方 Cancel 同码位）居中；pressed 前景退档
    let glyph: WidgetText = icons::icon_text(icons::icon::CLOSE, INFOBAR_CLOSE_GLYPH_SIZE).into();
    let glyph_galley = glyph.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    painter.galley(
        pos2(
            close_rect.center().x - glyph_galley.size().x * 0.5,
            close_rect.center().y - glyph_galley.size().y * 0.5,
        ),
        glyph_galley,
        if pressed {
            p.text_secondary
        } else {
            p.text_primary
        },
    );
    // 焦点环（家族化——官方 UseSystemFocusVisuals 口径）
    if close.has_focus() {
        crate::paint_focus_ring(ui, &close, close_rect, CORNER_CONTROL);
    }

    (bar_rect.height(), close.clicked())
}
