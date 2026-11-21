//! state_tool_tip——「状态进行中」浮层（qfw StateToolTip 直译；规格：
//! 迭代 change 20-state-tool-tip.md 权威，正典回写归
//! docs/dev/components/state-tool-tip.md 文档阶段）。
//!
//! **非官方形态**：qfw 纯自研无官方背书（官方明文状态提示不归
//! TeachingTip）——使用方有需求按方法论 opt-in 提供（独立函数，不涉
//! 默认行为路径）；结构/状态机忠实 qfw、视觉收敛家族档（圆角 8 / layer
//! 系底 / text 系字——qfw 自家 7 / ThemeColorDark1 / 白黑字，差异申报）。
//!
//! 状态机四相位单向（qfw 直译）：加载（构造即入，spinner 步进旋转）→
//! 完成（对勾驻留 1s）→ 淡出（200ms）→ 自毁；✕ 手动关无淡出直隐。
//! 相位迁移 = `ctx.time` 纯函数（kittest 钉 `RawInput.time` 可测——
//! progress.rs 钉 time 管线先例）。
//!
//! 坑注（设计 review 裁定 + 实现期申报，随实现留档）：
//!
//! - **Id 源 = 进程级计数器**（r2 M-14）：egui `Id::unique(source)` 是
//!   固定种子哈希，同 source 同 Id——字面量源多实例必撞；串行计数器
//!   派生保证多实例 Id 不相撞（多实例避让不做——qfw getSuitablePos
//!   辅助非强制，定位直给同构）
//! - **坐标口径**：pos 为屏幕坐标（egui 全局系，`Area::fixed_pos` 直挂）；
//!   qfw move() 为父窗坐标——qfw demo parent 即主窗语义等价，差异申报
//! - **字号收敛**（r1 M-6）：标题 14=Body 档、内容 13→12=Small 档——
//!   qfw 13 无官方 ramp 档且本库 13=FONT_SIZE_MONO 等宽档不得占用
//! - **出场无动画**（r1 M-12 勘误后口径）：qfw 构造即常驻无淡入，非降级
//! - **Qt update() 重绘打断 spinner 是 Qt 特性**——egui 纯函数旋转无此
//!   问题（直译注）
//! - **spinner 通道**：progress.rs 弧线 painter（`stroke_arc`，同批提权
//!   pub(crate)）+ `ctx.time` 纯函数；角度函数钉死
//!   `angle(t) = (20 × floor((t − t₀) / 0.05)) mod 360`（r1 M-13——
//!   qfw 起步 rotateAngle=0 每拍 +20 直译；M-32 断言钉 t₀=0 规避 f64
//!   减法残差）
//! - **spinner 形态**：qfw 原件是 SYNC 字形整枚旋转；本库收敛 progress
//!   环族弧线（270° 缺口弧、描边随 16px 缩放=3/32 比例 1.5px、中线半径
//!   (16−1.5)/2=7.25——progress.rs 环规格同构），色 accent（progress 族
//!   语义色）

use std::sync::atomic::{AtomicU64, Ordering};

use egui::{
    Area, CornerRadius, Id, Order, Pos2, Rect, Response, Role, Sense, TextStyle, TextWrapMode, Ui,
    Vec2, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::icons;
use crate::palette::palette;
use crate::spec::{CORNER_WINDOW, FONT_SIZE_BODY, FONT_SIZE_SMALL};

use super::progress::stroke_arc;

// ---- 常量（§0.3 state_tool_tip 段 16 项——数值源 20 分文档）----

/// 尺寸公式右项：宽 = max(标题宽, max(内容宽, 200)) + 56（qfw 固定留白
/// 直译——左列 32 让位 + 右缘 24）
pub const STATE_TIP_WIDTH_EXTRA: f32 = 56.0;

/// 气泡高 51（qfw setFixedSize 直译）
pub const STATE_TIP_HEIGHT: f32 = 51.0;

/// 内容宽地板 200（qfw contentLabel setMinimumWidth 直译——短文案下气泡
/// 宽 256 起）
pub const STATE_TIP_CONTENT_MIN_WIDTH: f32 = 200.0;

/// spinner 步进间隔 50ms（qfw rotateTimer 直译）
pub const SPINNER_STEP_SECS: f64 = 0.05;

/// spinner 每拍步进角 20°（qfw deltaAngle 直译）
pub const SPINNER_STEP_DEG: f64 = 20.0;

/// spinner 一圈 900ms（18 拍具名——qfw 周期口径）
pub const SPINNER_CYCLE_SECS: f64 = 0.9;

/// 完成态对勾驻留 1s（qfw singleShot(1000) aging 直译）
pub const DONE_DWELL_SECS: f64 = 1.0;

/// 淡出时长 200ms（qfw QPropertyAnimation 直译）
pub const FADE_OUT_SECS: f64 = 0.2;

/// spinner 尺寸 16×16（qfw render QRect 直译）
pub const SPINNER_SIZE: f32 = 16.0;

/// spinner 圆心（相对气泡左上——qfw translate(19,18) 直译）
pub const SPINNER_CENTER: (f32, f32) = (19.0, 18.0);

/// 完成对勾尺寸 16×16（qfw render QRect 直译）
pub const CHECKMARK_SIZE: f32 = 16.0;

/// 完成对勾左上（相对气泡左上——qfw render QRect(11,10) 直译）
pub const CHECKMARK_POS: (f32, f32) = (11.0, 10.0);

/// 关闭钮尺寸 12×12（qfw QToolButton 直译）
pub const CLOSE_SIZE: f32 = 12.0;

/// 关闭钮右缘距 12（qfw move(width−24) 直译——12 自宽 + 12 边距）
pub const CLOSE_RIGHT_MARGIN: f32 = 12.0;

/// 标题行位置（相对气泡左上——qfw move(32,9) 直译；x=32 = spinner 槽
/// 让位）
pub const TITLE_POS: (f32, f32) = (32.0, 9.0);

/// 内容行位置（相对气泡左上——qfw move(12,27) 直译；spinner 下方）
pub const CONTENT_POS: (f32, f32) = (12.0, 27.0);

/// spinner 描边宽：progress 环描边比例 3/32 随 16px 缩放的收敛值
///（16 × 3/32 = 1.5——推导值，比例源 progress.rs
/// PROGRESS_RING_STROKE_RATIO）
const SPINNER_STROKE: f32 = 1.5;

/// spinner 弧缺口感 270°（三缺一——旋转弧视觉惯例；qfw 原件为整枚字形
/// 旋转，弧形态收敛申报见模块坑注）
const SPINNER_SWEEP: f32 = core::f32::consts::TAU * 0.75;

// ---- 状态机 ----

/// 相位（私有——单向状态机；终态判别经 [`StateTipState::finished`] /
/// [`StateTipState::closed`] 两布尔公开面）
#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    /// 加载（构造即入）——spinner 步进旋转
    Loading,
    /// 完成——对勾驻留；entered = 进入时刻（qfw setState(True) 直译）
    Done { entered: f64 },
    /// 淡出——200ms alpha 1→0；fade_at = 淡出起点
    Fading { fade_at: f64 },
    /// 淡出毕自毁（状态机单向终点——调用方可停挂）
    Gone,
    /// ✕ 手动关直隐（qfw closedSignal 直译）
    Closed,
}

/// state_tool_tip 状态（调用方持——立即式惯例）：相位 + 加载进入时刻 +
/// 内建唯一 Id。
///
/// 终态判别矩阵：`finished()==true && closed()==false` ⇒ 淡出自毁路径；
/// `finished()==true && closed()==true` ⇒ 手动关路径（无淡出直隐）。
pub struct StateTipState {
    phase: Phase,
    /// 加载态进入时刻（spinner 角度基准 t₀——M-32 断言钉 new(0.0)）
    t0: f64,
    /// 内建唯一 Id（构造时生成一次、状态生命周期内恒定；源 = 进程级
    /// AtomicU64 计数器派生——r2 M-14）
    id: Id,
}

/// 进程级串号计数器（Id 源派生——r2 M-14）
fn next_serial() -> u64 {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    COUNTER.fetch_add(1, Ordering::Relaxed)
}

impl StateTipState {
    /// 构造即入加载态（qfw 构造直译；now = 当前 `ctx.time`——kittest 钉
    /// `RawInput.time` 同源）
    pub fn new(now: f64) -> Self {
        Self {
            phase: Phase::Loading,
            t0: now,
            id: Id::unique(next_serial()),
        }
    }

    /// 切完成态（qfw setState(True) 直译）：对勾驻留 [`DONE_DWELL_SECS`]
    /// 后进淡出。加载态外调用忽略（单向状态机）。
    pub fn set_done(&mut self, now: f64) {
        if matches!(self.phase, Phase::Loading) {
            self.phase = Phase::Done { entered: now };
        }
    }

    /// 终态判定：淡出完成**或手动关**均 true（调用方可据此停挂——r1 I-8
    /// 定案）
    pub fn finished(&self) -> bool {
        matches!(self.phase, Phase::Gone | Phase::Closed)
    }

    /// 手动关信号：✕ 点击直隐后 true（qfw closedSignal 直译——r1 I-8）
    pub fn closed(&self) -> bool {
        matches!(self.phase, Phase::Closed)
    }
}

/// spinner 角度纯函数（r1 M-13 钉死）：`angle(t) = (20 × floor((t − t₀) /
/// 0.05)) mod 360`——t₀ = 加载态进入时刻（qfw 起步 rotateAngle=0 每拍
/// +20 直译；t=0 角 0°、首拍 50ms 后 20°、0.9s 整圈回 0°）。
///
/// f64 残差注（r5 M-32）：断言钉 t₀=0 时 `(t − t₀)` 全取整值可精确表示；
/// 任意 t₀ 的减法残差可落在整数拍边界之下（`1.55 − 1.1` → floor 少一拍
/// 假红族）——调用侧传 `(now − t0)` 前先做同源减法，测试钉 t₀=0。
fn spinner_angle_deg(t_since_load: f64) -> f32 {
    ((SPINNER_STEP_DEG * (t_since_load / SPINNER_STEP_SECS).floor()) % 360.0) as f32
}

/// 「状态进行中」浮层：pos = 屏幕坐标（气泡左上角，`Area::fixed_pos`
/// 直挂——不代定位不避让）；state 调用方持（每帧传入直到
/// [`StateTipState::finished`]）；返回 = 气泡体命中（**不含 ✕**——✕ 点击
/// 走 `state.closed()`，r1 I-8 契约定案）。
///
/// 出场无动画（qfw 构造即常驻——r1 M-12 勘误后口径）；终态后调用是
/// no-op（返回零尺寸命中、不建 Area 节点）。
pub fn state_tool_tip(
    ui: &mut Ui,
    pos: Pos2,
    state: &mut StateTipState,
    title: impl Into<WidgetText>,
    content: impl Into<WidgetText>,
) -> Response {
    let ctx = ui.ctx().clone();
    let now = ctx.input(|i| i.time);

    // 相位推进（ctx.time 纯函数——单向状态机；终态后 no-op 不建 Area）
    match state.phase {
        Phase::Done { entered } if now >= entered + DONE_DWELL_SECS => {
            state.phase = Phase::Fading {
                fade_at: entered + DONE_DWELL_SECS,
            };
        }
        Phase::Fading { fade_at } if now >= fade_at + FADE_OUT_SECS => {
            state.phase = Phase::Gone;
        }
        _ => {}
    }
    let phase = state.phase;
    if matches!(phase, Phase::Gone | Phase::Closed) {
        return ui.allocate_exact_size(Vec2::ZERO, Sense::hover()).1;
    }
    let alpha = match phase {
        Phase::Fading { fade_at } => {
            (1.0 - ((now - fade_at) / FADE_OUT_SECS) as f32).clamp(0.0, 1.0)
        }
        _ => 1.0,
    };

    let t0 = state.t0;
    let state_id = state.id;
    let close_clicked = std::cell::Cell::new(false);

    let inner = Area::new(state_id)
        .order(Order::Foreground) // 浮窗语义（qfw 右上角常驻对位）
        .fixed_pos(pos)
        .show(&ctx, |ui| {
            // 淡出透明度全乘（toast_body 同手法——set_opacity 覆盖全部
            // painter 输出）
            ui.set_opacity(alpha);
            let p = palette(ui.ctx().theme());
            // 文本自然宽（单行 Extend——qfw QLabel 直译；标题 14=Body、
            // 内容 12=Small——字号收敛申报见模块坑注）
            let title_gal = title.into().size(FONT_SIZE_BODY).into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            let content_gal = content.into().size(FONT_SIZE_SMALL).into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            // 尺寸公式：max(标题宽, max(内容宽, 200)) + 56 × 51
            let width = title_gal
                .size()
                .x
                .max(content_gal.size().x.max(STATE_TIP_CONTENT_MIN_WIDTH))
                + STATE_TIP_WIDTH_EXTRA;

            let (body_rect, body_resp) =
                ui.allocate_exact_size(vec2(width, STATE_TIP_HEIGHT), Sense::hover());
            // 气泡底（layer_bg——qfw ThemeColorDark1 收敛 TT-5）+ 圆角
            // CORNER_WINDOW 8（qfw 7 收敛 TT-5）
            ui.painter()
                .rect_filled(body_rect, CornerRadius::same(CORNER_WINDOW), p.layer_bg);
            let origin = body_rect.left_top();
            // 标题行 @ (32,9) / 内容行 @ (12,27)（qfw move 直译）
            ui.painter().galley(
                pos2(origin.x + TITLE_POS.0, origin.y + TITLE_POS.1),
                title_gal,
                p.text_primary,
            );
            ui.painter().galley(
                pos2(origin.x + CONTENT_POS.0, origin.y + CONTENT_POS.1),
                content_gal,
                p.text_primary,
            );
            // 左列：加载 spinner（步进旋转弧）/ 完成对勾（qfw paintEvent
            // isDone 分支直译）
            match phase {
                Phase::Loading => {
                    let center = pos2(origin.x + SPINNER_CENTER.0, origin.y + SPINNER_CENTER.1);
                    let radius = (SPINNER_SIZE - SPINNER_STROKE) / 2.0;
                    let start = spinner_angle_deg(now - t0).to_radians();
                    stroke_arc(
                        ui.painter(),
                        center,
                        radius,
                        SPINNER_STROKE,
                        start,
                        SPINNER_SWEEP,
                        p.accent,
                    );
                    // 步进动画驱动（ Forever 口径——progress 环同款）
                    ctx.request_repaint();
                }
                Phase::Done { .. } | Phase::Fading { .. } => {
                    let glyph = WidgetText::from(
                        crate::icon_text(icons::icon::CHECKMARK, CHECKMARK_SIZE)
                            .color(p.text_primary),
                    )
                    .into_galley(
                        ui,
                        Some(TextWrapMode::Extend),
                        f32::INFINITY,
                        TextStyle::Body,
                    );
                    ui.painter().galley(
                        pos2(origin.x + CHECKMARK_POS.0, origin.y + CHECKMARK_POS.1),
                        glyph,
                        p.text_primary,
                    );
                }
                Phase::Gone | Phase::Closed => unreachable!("终态已提前返回"),
            }
            // 关闭钮 12×12 @ (width−24, 19)（qfw move 直译——右缘距 12）
            let close_rect = Rect::from_min_size(
                pos2(
                    origin.x + width - CLOSE_SIZE - CLOSE_RIGHT_MARGIN,
                    origin.y + 19.0,
                ),
                Vec2::splat(CLOSE_SIZE),
            );
            let close_resp = ui.allocate_rect(close_rect, Sense::click());
            close_resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, "关闭".to_owned()));
            if ui.is_rect_visible(close_rect) {
                if close_resp.hovered() {
                    // hover 微亮（qfw hover opacity 0.8 家族收敛——hover_bg
                    // 档直引）
                    ui.painter()
                        .rect_filled(close_rect, CornerRadius::same(2), p.hover_bg);
                }
                let glyph = WidgetText::from(
                    crate::icon_text(icons::icon::CLOSE, 10.0).color(p.text_primary),
                )
                .into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextStyle::Body,
                );
                ui.painter().galley(
                    pos2(
                        close_rect.center().x - glyph.size().x / 2.0,
                        close_rect.center().y - glyph.size().y / 2.0,
                    ),
                    glyph,
                    p.text_primary,
                );
            }
            if close_resp.clicked() {
                close_clicked.set(true);
            }
            // 完成驻留的相位推进需要定时唤醒（生产帧持续驱动）
            if let Phase::Done { entered } = phase {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(f64::max(
                    0.0,
                    entered + DONE_DWELL_SECS - now,
                )));
            }
            if matches!(phase, Phase::Fading { .. }) {
                ctx.request_repaint();
            }
            body_resp
        });
    // ✕ 点击 → 手动关直隐（qfw L141-144 直译——无淡出）
    if close_clicked.get() {
        state.phase = Phase::Closed;
    }
    inner.inner
}

// ---- 单元测试（纯函数 + 状态机——M-32 钉 t₀=0；行为面在 tests/
//      state_tool_tip.rs 钉 time 管线）----

#[cfg(test)]
mod tests {
    use super::*;

    /// M-32（r5 钉值）：t₀=0 全取整值——t=0 角 0°、首拍 20°、0.45→180°、
    /// 0.90 整圈回 0°（f64 实测 0.45/0.05→恰 9.0、0.9/0.05→恰 18.0）
    #[test]
    fn spinner_angle_pin_t0_zero() {
        assert_eq!(spinner_angle_deg(0.0), 0.0);
        assert_eq!(spinner_angle_deg(0.05), 20.0);
        assert_eq!(spinner_angle_deg(0.45), 180.0);
        assert_eq!(spinner_angle_deg(0.90), 0.0);
    }

    /// 拍间时刻（floor 3.4=3 避拍边界——M-32 同款纪律外延）+ 越圈取模
    #[test]
    fn spinner_angle_between_ticks_and_wrap() {
        assert_eq!(spinner_angle_deg(0.17), 60.0);
        assert_eq!(spinner_angle_deg(0.85), 340.0);
        // 1.0/0.05=20 拍 → 400° % 360 = 40°
        assert_eq!(spinner_angle_deg(1.0), 40.0);
    }

    /// 四相位单向 + set_done 重复调用忽略 + 终态判别矩阵
    #[test]
    fn state_machine_one_way_and_terminal_matrix() {
        let mut s = StateTipState::new(0.0);
        assert!(!s.finished());
        assert!(!s.closed());
        s.set_done(1.0);
        assert_eq!(s.phase, Phase::Done { entered: 1.0 });
        // 重复 set_done 忽略（单向——entered 不动）
        s.set_done(2.0);
        assert_eq!(s.phase, Phase::Done { entered: 1.0 });
        // 淡出自毁路径：finished true、closed false
        s.phase = Phase::Gone;
        assert!(s.finished());
        assert!(!s.closed());
        // 手动关路径：finished true、closed true
        s.phase = Phase::Closed;
        assert!(s.finished());
        assert!(s.closed());
    }

    /// 多实例 Id 不相撞（进程级计数器派生——r2 M-14）
    #[test]
    fn ids_unique_per_instance() {
        let a = StateTipState::new(0.0);
        let b = StateTipState::new(0.0);
        assert_ne!(a.id, b.id);
    }
}
