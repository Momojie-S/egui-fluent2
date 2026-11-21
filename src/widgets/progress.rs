//! Fluent 进度指示族（progress_bar / progress_ring；规格：迭代 change
//! 10-ui.md 权威表，正典回写归 docs/dev/components/progress.md 文档阶段）。
//!
//! WinUI ProgressBar/ProgressRing：填充条 3px + 背轨 1px 的超细不对称结构、
//! 不确定态两胶囊 2s 循环横移；环默认 32px 双弧 Trim 动画（旋转+伸缩）。
//! egui 内建 ProgressBar（20px 高、呼吸色）/ Spinner（240° 摆弧）几何与状态
//! 语言均非 Fluent，本模块全自绘（slider 先例）。
//!
//! 坑注（三轮设计 review + 实现期 archive 逐行核对的机制结论，随实现留档）：
//!
//! - **不对称结构勿改**（r1 核对项）：填充条 3px 全高、背轨 1px 垂直居中是
//!   WinUI 3 辨识特征（`ProgressBarMinHeight=3` / `ProgressBarTrackHeight=1`
//!   + 模板 `VerticalAlignment=Center`）——勿按「轨道同高」直觉改
//! - **动画期背轨隐去**（官方 ProgressBar.xaml:98 口径）：indeterminate 态
//!   背轨 Opacity=0、两胶囊独占画面——实现保留背轨即偏离官方
//! - **环描边是 Lottie 比例，非主题资源**：`ProgressRingStrokeThickness=4`
//!   是模板/代码零引用的遗留值；实际粗细来自 Lottie 内部 1.5×5=7.5 画布
//!   单位 @80 → 3px@32，本库按 [`PROGRESS_RING_STROKE_RATIO`]（3/32）随
//!   size 缩放
//! - **环最小尺寸双出处**（r1-M3）：官方文档「最小 20×20epx」与模板
//!   `MinWidth/MinHeight=16` 不一致——取模板值 [`PROGRESS_RING_MIN_SIZE`]，
//!   越界**静默钳制**（模板 MinWidth 口径；与 slider_stepped step<=0 panic
//!   的区分：step<=0 无任何有效语义=编程错误，size<16 有官方下限语义）
//! - **f=0 无圆头**（官方 `Maximum==Minimum→宽 0` 口径）：确定性 f=0 不画
//!   填充（无最小圆头）——egui 内建 ProgressBar 有最小圆头（宽度下限
//!   2×corner_radius），勿混淆
//! - **环弧起点 12 点钟、顺时针**（实现期实锤链，官方无文字出处）：WinUI
//!   环 Lottie 经 LottieGen（LottieToWinComp）生成——其 Shapes.rs 对矩形
//!   trim 做了 Lottie/WinComp 起点差补偿（TrimOffset），对椭圆传 0（零
//!   补偿）＝两边起点同位；Lottie 椭圆路径起点为顶点、默认方向顺时针
//!   （lottie-web ShapeProperty.convertEllToPath 参考渲染器实锤：
//!   v[0]=(cx, cy−r)，d≠3 时下一顶点=右）。且 LottieToWinComp 将 Lottie
//!   Trim Start/End **直映** Composition TrimStart/TrimEnd（可见段=[Start,
//!   End]），determinate 的 TrimEnd 逐帧≈progress——弧自 12 点钟顺时针
//!   扫 f×360°。determinate 档案的静态半圆弧（Ellipse_7_1）绑 alpha×0 刷子
//!   =生成器残留不可见，勿照抄画半圆
//! - **环不确定动画三要素 + 双弧实为硬切换**（r1-C2 修正 + 实现期复核）：
//!   官方两弧各带 Trim 动画 + 容器整体旋转 0→450→900°（2s 关键帧、bezier
//!   缓动）+ 两刷子 Opacity 反向动画。**Opacity 切换是单帧跳变非渐变**
//!   （StepEasingFunction IsFinalStepSingleFrame，LottieGen HoldThenStep）
//!   ——任意相位恰一弧可见（且切换瞬间两弧形态相同，无缝），本实现两弧
//!   各带 alpha、0 透明跳过绘制，逐相位渲染与官方一致；感知上等效「单弧
//!   伸缩+旋转」（r1-C2 修复建议认可的等效口径）
//! - **端帽自补圆盘**（r1-M1 实锤）：epaint 无线帽 API（`PathStroke` 仅
//!   width/color/kind，无 cap/join 字段）——环弧两端以 `circle_filled`
//!   （半径=线宽/2）补 Round 帽；条不受影响（胶囊=圆角矩形，3px 高内即
//!   满圆头）。disabled 态框架 `multiply_opacity` 逐形状乘 alpha，端帽
//!   圆盘与描边重叠区（≤半径 1.5px 的半盘）有轻微双重混色——官方 disabled
//!   同为半透明，读图验收按此注记判
//! - **环描边中线半径**（r1-M8 留档）：取 `r = (size − stroke) / 2`（描边
//!   外缘贴齐分配矩形=自洽缩放，kittest rect=size² 断言有意义）；官方
//!   Lottie 中线 ≈0.4375×size（32 时 14.0，留 0.5px 边距）——本库 14.5@32，
//!   有意偏离
//! - **缓动纯函数**（r1-M2 约束）：[`key_spline`] 无内部状态无时钟（快照
//!   确定性前提）；条用官方 KeySpline(0.4,0,0.6,1)，环用官方
//!   CubicBezier(1/6,1/6,5/6,5/6)（archive 实值 0.166999996/0.833000004）
//! - **快照钉 time 管线**（r1-C1 实锤）：动画位置 = ctx.time 纯函数 +
//!   常驻 `request_repaint`（官方 Forever 口径）；测试经 kittest
//!   `input_mut()` 钉 `RawInput.time` → 单帧 `step()` → `snapshot()`，
//!   **含 indeterminate 的 harness 禁 `run()`**（settle 永不退出必 panic）；
//!   公开 API 面零污染

use std::f32::consts::TAU;

use egui::{
    Color32, CornerRadius, Painter, Pos2, Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo,
    lerp, pos2, vec2,
};

use crate::palette::palette;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 填充条高 3px（官方 `ProgressBarMinHeight`）
const PROGRESS_BAR_HEIGHT: f32 = 3.0;
/// 背轨高 1px、垂直居中（官方 `ProgressBarTrackHeight`；与填充条的不对称
/// 结构见模块坑注）
const PROGRESS_TRACK_HEIGHT: f32 = 1.0;
/// 填充条圆角 1.5（官方控件 `CornerRadius`；3px 高内经 u8 取整+epaint 钳制
/// 净值即 1.5=满圆头，见 [`corner_radius`]）
const PROGRESS_BAR_CORNER: f32 = 1.5;
/// 背轨圆角 0.5（官方 `ProgressBarTrackCornerRadius`，同上口径）
const PROGRESS_TRACK_CORNER: f32 = 0.5;
/// 环描边比率：stroke = size × 3/32（官方 Lottie 7.5/80 画布比例，坑注见
/// 模块文档头）
const PROGRESS_RING_STROKE_RATIO: f32 = 3.0 / 32.0;
/// 环最小直径 16px（官方模板 `MinWidth/MinHeight`；与文档 20×20epx 不一致
/// 取模板值，坑注双出处见模块文档头）
const PROGRESS_RING_MIN_SIZE: f32 = 16.0;
/// 不确定条胶囊 1 宽 = 容器宽 × 0.4（官方 40%，ProgressBar.cpp:174）
const PROGRESS_CAPSULE_SHORT: f32 = 0.4;
/// 不确定条胶囊 2 宽 = 容器宽 × 0.6（官方 60%，ProgressBar.cpp:185）
const PROGRESS_CAPSULE_LONG: f32 = 0.6;
/// 动画周期 2s（条/环官方同为 2s：ProgressBar `RepeatBehavior=Forever` +
/// 2s 关键帧；ProgressRing `c_durationTicks=20000000`）
const PROGRESS_CYCLE_SECS: f64 = 2.0;

/// 官方条缓动 KeySpline(0.4,0,0.6,1)（ProgressBar.xaml:103,109）
const KEY_SPLINE_BAR: (f32, f32, f32, f32) = (0.4, 0.0, 0.6, 1.0);
/// 官方环缓动 CubicBezier(1/6,1/6,5/6,5/6)（archive 实值
/// 0.166999996/0.833000004，ProgressRingIndeterminate.cpp:254）
const KEY_SPLINE_RING: (f32, f32, f32, f32) = (1.0 / 6.0, 1.0 / 6.0, 5.0 / 6.0, 5.0 / 6.0);

/// Fluent 进度条（只读）：填充条 3px + 背轨 1px 超细不对称结构。
/// `Some(f)` 确定性（f∈0.0..=1.0，越界 clamp，f=0 无填充）；`None` 不确定态
/// （官方两胶囊 2s 循环横移动画、背轨隐去）。
pub fn progress_bar(ui: &mut Ui, progress: Option<f32>) -> Response {
    let p = palette(ui.ctx().theme());

    // 宽度随可用宽（下限 96 同 egui 内建口径）；容器高即填充条高
    let width = ui.available_width().max(96.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, PROGRESS_BAR_HEIGHT), Sense::hover());

    let fraction = progress.map(|f| f.clamp(0.0, 1.0));
    response.widget_info(|| progress_info(fraction.map(|f| (f as f64 * 100.0).floor())));

    if ui.is_rect_visible(rect) {
        match fraction {
            Some(f) => {
                // 确定性：背轨全宽 1px 垂直居中 + 填充条左起 f×宽（f=0 不画，
                // 无最小圆头——坑注见模块文档头）
                let painter = ui.painter();
                let track =
                    Rect::from_center_size(rect.center(), vec2(width, PROGRESS_TRACK_HEIGHT));
                painter.rect_filled(track, corner_radius(PROGRESS_TRACK_CORNER), p.border_strong);
                if f > 0.0 {
                    let fill =
                        Rect::from_min_size(rect.left_top(), vec2(width * f, PROGRESS_BAR_HEIGHT));
                    painter.rect_filled(fill, corner_radius(PROGRESS_BAR_CORNER), p.accent);
                }
            }
            None => {
                // 不确定：背轨隐去（官方 Opacity=0）+ 两胶囊 2s 循环横移，
                // 裁剪于容器内（官方 ClipRect 口径）
                ui.request_repaint();

                let phase = cycle_phase(ui);
                let w1 = width * PROGRESS_CAPSULE_SHORT;
                let w2 = width * PROGRESS_CAPSULE_LONG;
                let ease = |x: f32| key_spline(x, KEY_SPLINE_BAR);

                // 胶囊 1（40% 宽）：0→1.5s（相位 0→0.75）自 −1×宽 移到 3×宽
                //（KeySpline 缓动），随后停住（官方 xaml:102-104）
                let x1 = if phase < 0.75 {
                    lerp(-w1..=3.0 * w1, ease(phase / 0.75))
                } else {
                    3.0 * w1
                };
                // 胶囊 2（60% 宽）：0→0.75s（相位 0→0.375）停在 −1.5×宽，
                // 其后自 −1.5×宽 移到 1.66×宽（官方 xaml:107-109）
                let x2 = if phase < 0.375 {
                    -1.5 * w2
                } else {
                    lerp(-1.5 * w2..=1.66 * w2, ease((phase - 0.375) / 0.625))
                };

                let painter = ui.painter().with_clip_rect(rect);
                for (x, w) in [(x1, w1), (x2, w2)] {
                    let capsule = Rect::from_min_size(
                        pos2(rect.left() + x, rect.top()),
                        vec2(w, PROGRESS_BAR_HEIGHT),
                    );
                    painter.rect_filled(capsule, corner_radius(PROGRESS_BAR_CORNER), p.accent);
                }
            }
        }
    }

    response
}

/// Fluent 进度环（只读）：默认 32px、描边 3px@32（随 size 按 3/32 缩放）、
/// 无背环（官方默认透明）。`Some(f)` 确定性弧：12 点钟起顺时针，弧长 =
/// f×整圆（f=0 无弧）；`None` 不确定态（两弧 Trim 伸缩 + 整体旋转
/// 0→450→900° 2s 关键帧 + 中点硬切换，官方同构）。size 为直径（下限 16，
/// 越界静默钳制——模板 MinWidth/MinHeight 口径）。
pub fn progress_ring(ui: &mut Ui, progress: Option<f32>, size: f32) -> Response {
    let p = palette(ui.ctx().theme());

    let size = size.max(PROGRESS_RING_MIN_SIZE);
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::hover());

    let fraction = progress.map(|f| f.clamp(0.0, 1.0));
    response.widget_info(|| progress_info(fraction.map(|f| (f as f64 * 100.0).floor())));

    if ui.is_rect_visible(rect) {
        let stroke = size * PROGRESS_RING_STROKE_RATIO;
        let radius = (size - stroke) * 0.5;
        let center = rect.center();
        let painter = ui.painter();

        match fraction {
            Some(f) => {
                if f > 0.0 {
                    // 确定性：12 点钟起顺时针扫 f×整圆（起点/方向实锤链见
                    // 模块坑注）
                    let sweep = f * TAU;
                    stroke_arc(
                        painter,
                        center,
                        radius,
                        stroke,
                        -TAU * 0.25, // 12 点钟（egui 角 0=3 点钟、顺时针增）
                        sweep,
                        p.accent,
                    );
                }
            }
            None => {
                // 不确定：两弧 Trim 伸缩 + 容器整体旋转 0→450→900°（2s，
                // bezier 缓动）+ 中点硬切换（官方三要素，坑注见模块文档头）
                ui.request_repaint();

                let phase = cycle_phase(ui);
                let ease = |x: f32| key_spline(x, KEY_SPLINE_RING);
                // 整体旋转：前半程 0→450°、后半程 450°→900°（各段独立 bezier，
                // 官方 RotationAngleInDegreesScalarAnimation_0_to_900）
                let rotation_deg = if phase < 0.5 {
                    450.0 * ease(phase * 2.0)
                } else {
                    450.0 + 450.0 * ease((phase - 0.5) * 2.0)
                };
                let base_angle = -TAU * 0.25 + rotation_deg.to_radians();

                // 弧 B（官方 Ellipse_7_2）：前半程可见，TrimEnd 1e-4→0.5
                //（自 12 点钟方向逐段伸长，锚点=弧头）
                if phase < 0.5 {
                    let trim_end = 1e-4 + (0.5 - 1e-4) * ease(phase * 2.0);
                    stroke_arc(
                        painter,
                        center,
                        radius,
                        stroke,
                        base_angle,
                        trim_end * TAU,
                        p.accent,
                    );
                }
                // 弧 A（官方 Ellipse_7_1）：后半程可见，TrimStart 0→0.5
                //（锚点=路径中点，弧尾追弧头缩至无）
                if phase >= 0.5 {
                    let trim_start = 0.5 * ease((phase - 0.5) * 2.0);
                    stroke_arc(
                        painter,
                        center,
                        radius,
                        stroke,
                        base_angle + trim_start * TAU,
                        (0.5 - trim_start) * TAU,
                        p.accent,
                    );
                }
            }
        }
    }

    response
}

// ---- 实现辅助（模块内私有为主；corner_radius / key_spline 放宽 pub(crate)
//      供 combo_box 共享——50-plan 钉死手段，禁复制两份违背实现真源单一）----

/// AccessKit 信息：Role::ProgressIndicator；确定性 value=floor(f×100)、
/// 不确定无 value（egui 内建 ProgressBar 同口径）
fn progress_info(value: Option<f64>) -> WidgetInfo {
    let mut info = WidgetInfo::new(Role::ProgressIndicator);
    info.value = value;
    info
}

/// 圆角名义值 → `CornerRadius`（u8 槽位）：名义 1.5/0.5 为半高（满圆头），
/// 取整放大（1.5→2、0.5→1）后 epaint 按矩形半尺寸钳制回落——净值=名义值。
/// 禁止直接 `as u8` 截断（1.5→1、0.5→0 会丢圆头）
pub(crate) fn corner_radius(radius: f32) -> CornerRadius {
    CornerRadius::same(radius.round() as u8)
}

/// 动画归一化相位：ctx.time（快照经 kittest 钉 `RawInput.time`——坑注见
/// 模块文档头）对周期取模，∈ [0, 1)
pub(crate) fn cycle_phase(ui: &Ui) -> f32 {
    let t = ui.input(|input| input.time);
    ((t / PROGRESS_CYCLE_SECS).rem_euclid(1.0)) as f32
}

/// 画一段弧（含 Round 端帽）：折线近似 + 两端自补圆盘（epaint 无线帽 API，
/// 坑注见模块文档头）；整圆（sweep≥TAU）只在接缝处补一盘
pub(crate) fn stroke_arc(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    stroke_width: f32,
    start_angle: f32,
    sweep: f32,
    color: Color32,
) {
    // 采样密度：整圆 64 段（32px 环下视觉连续），短弧按比例下限 8 段
    let segments = ((sweep.abs() / TAU) * 64.0).ceil().clamp(8.0, 64.0) as usize;
    let points: Vec<Pos2> = (0..=segments)
        .map(|i| {
            let angle = start_angle + sweep * (i as f32) / (segments as f32);
            pos2(
                center.x + angle.cos() * radius,
                center.y + angle.sin() * radius,
            )
        })
        .collect();
    painter.line(points.clone(), Stroke::new(stroke_width, color));
    // 端帽：描边是平头——两端补半宽圆盘成 Round（整圆首尾同点，补一盘即可）
    let cap_radius = stroke_width * 0.5;
    painter.circle_filled(points[0], cap_radius, color);
    if sweep.abs() < TAU
        && let Some(last) = points.last()
    {
        painter.circle_filled(*last, cap_radius, color);
    }
}

/// CSS 风格 cubic-bezier 缓动解算（纯函数，r1-M2 约束：无内部状态无时钟）。
/// 控制点 `(x1,y1)/(x2,y2)`，输入时间进度 u∈[0,1]，输出缓动后进度。
/// 贝塞尔 x(t)=3(1-t)²t·x1+3(1-t)t²·x2+t³（y 同构），牛顿迭代解 x(t)=u，
/// 不收敛时二分兜底——同参数同输入恒同输出（快照 byte 级确定性前提）。
pub(crate) fn key_spline(u: f32, (x1, y1, x2, y2): (f32, f32, f32, f32)) -> f32 {
    if u <= 0.0 {
        return 0.0;
    }
    if u >= 1.0 {
        return 1.0;
    }
    let channel = |t: f32, a: f32, b: f32| {
        let omt = 1.0 - t;
        3.0 * omt * omt * t * a + 3.0 * omt * t * t * b + t * t * t
    };
    // dx/dt（WebKit UnitBezier 标准形式）
    let d_channel = |t: f32, a: f32, b: f32| {
        let omt = 1.0 - t;
        3.0 * omt * omt * a + 6.0 * omt * t * (b - a) + 3.0 * t * t * (1.0 - b)
    };

    let mut t = u;
    for _ in 0..8 {
        let err = channel(t, x1, x2) - u;
        if err.abs() < 1e-6 {
            break;
        }
        let slope = d_channel(t, x1, x2);
        if slope.abs() < 1e-6 {
            break;
        }
        t = (t - err / slope).clamp(0.0, 1.0);
    }
    if (channel(t, x1, x2) - u).abs() > 1e-4 {
        // 牛顿不收敛（罕见）：二分兜底（x 通道单调递增，bisection 恒成立）
        let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
        for _ in 0..32 {
            let mid = (lo + hi) * 0.5;
            if channel(mid, x1, x2) < u {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        t = (lo + hi) * 0.5;
    }
    channel(t, y1, y2)
}
