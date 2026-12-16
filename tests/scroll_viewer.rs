//! scroll_viewer 断言先行（迭代㊵ T1——阶段一静态域，50-plan §4 T1 任务书）。
//!
//! 面构成（40 §五分工表 T1 行「21 条」的集成/模块内/既有三分工）：
//! - **集成 + 值域 13 条**（本文件）：B1-B3（3——50-plan §3 值前置块
//!   逐字）+ A6-A8（3）+ C1（1）+ E1-E3（3——档位全静态）+ F3（1）+
//!   F4（1——disabled 采样，静态载体；判据随 overall-r1 I2 改为「禁用后
//!   thumb 列全透明」，见 F4 测试 doc）+ G1（1）——载体 = 封装面
//!   T2 才存在（pips「红随钮补」同构：T1 写入卡 T2 全绿阶段门，r1-I4'
//!   反例教训吸收）；红 = 编译缺失级 + 集成载体缺失级（见文件尾「预期
//!   红形态」注）；
//! - **模块内 7 条**（`src/widgets/scroll_viewer.rs` 内 `#[cfg(test)]`，
//!   随 T2 模块骨架落位直锁，T1 不占红绿对——B4 式，pips t1-r1 M2
//!   先例：探针纯函数 pub(crate) 集成层物理不可达，T1 时点红 = 常量与
//!   签名编译缺失级）：A1-A5 几何探针 5 条 + B5/B6 箭头色档探针 2 条。
//!   具值锚（50-plan §3 值前置块逐字，模块内单测消费）：
//!   - `thumb_geometry`（A1 三锚——viewport=300、content=900、
//!     track=276、max_offset=600）：(0.0,600.0,300.0,900.0,276.0) →
//!     (92.0, 0.0)；(300.0,…) → (92.0, 92.0)；(600.0,…) → (92.0, 184.0)；
//!   - 最小长 / 满长防御分支（A2/A3）：(20.0,20.0,300.0,320.0,276.0) →
//!     (258.75, 17.25)；(*, ≤0.0, 300.0, 300.0, 276.0) → (276.0, 0.0)
//!     满长贴头；
//!   - `small_change`（A4 双锚）：300.0 → 37.5；4.0 → 1.0（下限
//!     max(1,…)——[SBC] L127 直译）；
//!   - key_spline 复用锚（A5 四点——`progress::key_spline(t,
//!     (0.0,0.0,0.0,1.0))`，KeySpline "0,0,0,1" 直译，解析式
//!     y=3t^(2/3)−2t，src/widgets/progress.rs:322 pub(crate) 复用不另
//!     立）：0.0→0.0 / 0.25→0.6906 / 0.5→0.8899 / 1.0→1.0（±1e-3——
//!     牛顿迭代数值容差；0/1 早退分支精确）；
//!   - `arrow_glyph_color`（B5 四格——dark 具值锁定，判定序
//!     disabled → pressed → hovered → rest 家族总则）：
//!     (F,F,F)→scrollbar_fg(#98999A) / (F,F,T)→_fg_active(#CBCCCC) /
//!     (F,T,*)→_fg_active / (T,*,*)→_fg_disabled(#545658)；
//!   - `arrow_bg_color`（B6 四格——Option<Color32>，light 具值归 T7
//!     复跑）：(F,F,F)→None / (F,F,T)→_button_hover_bg(#383838) /
//!     (F,T,*)→scrollbar_fg(#98999A) / (T,*,*)→None；
//! - **B4**（ANIM_FADE_SECS 0.083 在役锚——复用核）：spec.rs 既有单测
//!   承载（`t_constants_match_foundations`），非新增不占红绿对；
//! - **T4 行为域 17 条**（C2-C7 / D1-D8 / F1-F2 / G2）——**T4 已落**
//!   （G1 与快照节之间的「T4 行为域断言」节）：预期红 14（延迟不存在
//!   即展开 / 收回延迟缺失 / 2s 全隐缺失 / 写回通道缺失 / 悬停按压无
//!   色档——红形态注见 T4 节尾）+ 预期绿 3（C5/D8 白得 + G2 静态恒真
//!   ，判别力推演见各测试 doc）。红随行为补（50-plan §1：行为缺失级红
//!   在 T4 跑，阶段一绿不被打破）。
//!
//! 快照面 S1/S7 2 张（40 §二，T3 已落——文件尾快照节）+ 行为域 S2-S6
//! 5 张（T6 已落——快照节后半）+ light S8/S9 2 张（T7 已落——快照节
//! 尾）：静态载体 `build_snapshot` 与断言夹具 `build_sv` 同构、差异恰
//! 两项 = 快照管线换装 `common::snapshot_opts` + context_setup 走
//! `common::context_setup`（pips T3 先例同构；基线兜底内置字体链入库
//! tests/snapshots）。T7 另落 light 断言复跑 3 条（C1/E2 light 载体 +
//! B2 light 五槽 harness 载体——0 新断言行，复跑执行面见 T7 节头申报）。
//!
//! B5/B6 探针 light 具值复跑申报（模块内 doc 注「light 具值归 T7」的
//! 处置）：探针函数已 `&Palette` 参数化——槽引用对任意 palette 恒等
//! （`arrow_glyph_color(p, …)` 返回 `p.scrollbar_fg_active` 等同源引用，
//! 分派逻辑与 palette 值解耦），模块内重跑 LIGHT 即重复常量断言（B2
//! 十值已含 LIGHT 五值）；且模块内测试在 src/ 侧，T7 diff 面 = tests/
//! 零 src/ 约束下不动——light 具值面由本文件 B2 light harness 载体
//! （可达三槽采样）+ S8/S9 快照承接，箭头前景两槽归读图（见 B2 函数
//! doc 不可达申报）。
//!
//! H 组默认路径视口 3 条（文件尾「H 组」节——t8-r1 C1 修复批）：组件
//! 默认路径（builder 不调 `auto_shrink`，走 egui 缺省收缩）的视口 =
//! egui `end()` 按 `auto_shrink` 重算的收缩后矩形。现役夹具全部
//! `.auto_shrink(false)` 钉满（钉满轴：滚动轴 = 申请矩形、非滚动轴 =
//! max(申请矩形, 内容)——夹具内容不超申请矩形，收缩前后恒等），默认
//! 路径零覆盖——评审三症状（默认横向错位 / 默认纵向窄内容命中带 /
//! 默认 + Visible 短内容条长）各一条断言补位。
//!
//! H 组独立参照 1 条（同节尾——t8-r2 N4）：组件视口与 egui 实际排版矩形
//! 钉在一起（show 后宿主 ui 读回的独立参照，不经组件输出——十配置
//! rect 四边 ±0.5）。H1~H3 与 a9 比对的常量与组件算式同出四分支表，
//! 没有这道锁时 egui 升版改收缩规则会静默偏离。
//!
//! overall-r1 修复批新增 7 条（各组节头注带红形态）：K1/K2 帧调度 2 条
//! （动画在飞逐帧请求立即重画、稳态零请求——I1）；F5 禁用时间序列 1 条
//! （禁用视同指针离带——I2；F4 判据随同改为「禁用后 thumb 列全透明」）；
//! C8 离带重锚 1 条（复核 2）；J1~J3 双向角部 3 条（复核 4：角格悬停不
//! 展开 / 角部让位几何与端部箭头 / 按压压制另一条）。帧调度读数通道是
//! 公开的 `harness.output().viewport_output[ROOT].repaint_delay`——反应式
//! 宿主只按请求出帧；kittest `step()` 恒出一帧，不看重画请求，所以此
//! 前的帧步测试测不出调度缺失。
//!
//! overall-r2 收口小单新增 3 条（各组节头注带红形态）：F6 禁用取消在飞
//! 按压 1 条（N2）；J4 角格吸收指针输入 1 条（N4——点击不落到下层内容、
//! 条全隐后同样吸收（overall-r3 Q1 贴官方反转 ③ 段）；内缘点悬停不响应
//! 即 N3）；J5 命中带交叠归纵条 + 对称向按压压制 1 条（N5——行为已在，
//! 判别力红档由临时变异产生）。overall-r3 Q5 补 J6 角格命中件不注册 a11y
//! 节点 1 条（写入即红——修复前命中件的感知可聚焦，树里有 role Unknown
//! 节点；减去可聚焦位后转绿）。
//!
//! 条带 Tab 链修（overall-r4 前——overall-r3 合并修单实测申报的出入，主控
//! 裁定修）新增 1 条：G3 条带不进 Tab 焦点链（文件尾 G3 节——写入即红：
//! 修复前条带的感知可聚焦，Tab / Shift+Tab 都会把焦点落到条带上、a11y
//! 节点带 Focus 动作；减去可聚焦位后转绿，Role::ScrollBar 节点经
//! `widget_info` 注册保留）。
//!
//! 断言值前置（50-plan §3 块逐字——值是决策，数字面量照抄）；行为驱动
//! （kittest 悬停 / 帧步推进 / 像素直读 / 树遍历）写法后置现写（AGENTS
//! §4.3 分级：新基建 + 新公开接口 → 断言先行）。
//!
//! 夹具守则（40 §0，pips_pager T2 实测教训全盘继承）：
//! - **合成光标关停**：`.with_render_cursor(false)`（kittest 默认合成
//!   白三角画在指针位——盖住 hover 采样点，button.rs:454 家规）；
//! - **透明底还原**：`style_mut_of(Dark, panel_fill = TRANSPARENT)`——
//!   kittest build_ui 闭包实际包在 CentralPanel（outer_margin 8 + fill
//!   = panel_fill）内；清零后渲染底回落 `LoadOp::Clear(TRANSPARENT)`
//!   （「全透明」扫描语义前提——S3 hidden 张与 E3 扫描共用）；
//! - **帧步钉死**：`.with_step_dt(1.0/60.0)`——三计时器阈值帧可构造
//!   （0.4s=24 帧 / 0.5s=30 帧 / 2.0s=120 帧）；T1 静态面只用 run 2 帧
//!   定形（C1/E 组），帧界序列归 T4；
//! - **outer_margin 8 锚**：kittest 0.38 夹具常数（pips 同款）——本件
//!   采样坐标不经窗口常数硬编码，全由输出面 `inner_rect`（视口屏幕
//!   rect——条落位基准，20-api §1）读回推导，8.0 锚作为坐标语义留存
//!   （窗口 (8,8) 起排；随版重锚时 inner_rect 通道零波及）；
//! - **采样点表**（40 §0）：thumb 列 = 视口右缘 R−7（thin [R−11,R−3]
//!   与 expanded [R−13,R−1] 的公共中列——两态同列可采样；采样行 = 视口
//!   纵向中部，内容块右缘留白 20px 防文本像素撞采样）；expanded 判别列
//!   = R−12（thin 宽 8 不达）；箭头判别区 = 条带顶端 12×12 中心带；
//!   箭头底色采样点 = 箭头 rect 左缘内 1px、纵向居中（字形横向恒占
//!   [2,10]、x=1 避字形——底色实色区）；hidden 判别 = thumb 列 + 判别
//!   列 + 箭头区全透明扫描（RgbaImage 像素直读——pips 区域扫描先例）；
//! - **像素列直读约定**（40 §0，r2-I4）：「列 c」= 像素索引 c
//!   （`img.get_pixel(c as u32, y)` 直读——pips `as u32` floor 先例）；
//!   列 c 覆盖连续区间 [c, c+1)、采样中心 c+0.5；epaint feather 半像素
//!   模型（feathering 1.0——内圈全色顶点缩 0.5px、外圈 α=0 顶点扩
//!   0.5px）下几何区间 [a, b] 的全色列索引严格 = [a, b−1]——端点断言
//!   一律按索引语言落笔（A8 的列名即按此写）；
//! - **RENDER_LOCK**：wgpu 头less 设备并行创建驱动级崩溃家规——render()
//!   引入处同持锁（content_dialog 家规）。
//!
//! 滚动活动构造（40 §0）：内容闭包含触发行（首行 "J" 钮
//! `scroll_to_rect_animation(末行 rect, None, none())`——egui 原生通
//! 道，点击即产生 Δoffset；T1 面 E3 消费「滚动通道保留」，C4 全隐锚
//! 序列归 T4）。内容行右缘留白 20px（`SV_CONTENT_RIGHT_INSET`）。
//!
//! disabled 载体 = `ui.disable()` 框架通道（breadcrumb/pivot 先例——
//! painter multiply_opacity(disabled_alpha=0.5) 单重弱化）。
//!
//! F3 处置留痕（判据勘正已落——主控裁定方向 A）：40 §一 F3 原判据
//! 「底采样点透明」与 10-ui §2 轨道几何（「轨道视觉区 y = [top, bottom]
//! 全条带高」+ §10「轨道端部贴箭头外缘不缩短」）矛盾——expanded 态箭头
//! 底采样点（x=R−12、y=top+6；距轨道左上圆角圆心 (R−7, top+6) 距离
//! √(4.5²+0.5²)≈4.53 < 圆角 6 内圈 5.5）落在轨道全色区内，照原判据
//! 正确实现必假红。判据已勘正为「底采样点色 == scrollbar_track_bg
//! ±1」（rest 底色块缺席 → 轨道露出的可观察形态；与 F1 hover 底
//! #383838 / F2 pressed 底 #98999A 三档恒互异）——勘正回写 40 §一
//! F3 行 + §0 勘正注（pips I4 实测锚定回写同法），轨道几何不动。

mod common;

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use egui::accesskit::{Action, Role};
use egui::style::ScrollAnimation;
use egui::{
    Color32, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Rect, Sense, Theme, TouchPhase,
    Vec2, ViewportId, pos2, vec2,
};
use egui_kittest::kittest::{By, NodeT, Queryable};

use egui_fluent2::{ScrollViewer, ScrollViewerScrollBarVisibility, install_styles, scroll_viewer};

/// wgpu 头less 设备并行创建在本机会触发驱动级崩溃（RDP 会话对并发 GPU
/// 实例敏感）——渲染经此锁全局串行；像素断言的 `render()` 也是渲染，
/// 引入处同持本锁（content_dialog 家规）。
static RENDER_LOCK: Mutex<()> = Mutex::new(());

/// 内容块右缘留白（40 §0 采样点表——内容行右缘 20px 留白防文本/色块
/// 像素撞条带采样列）。
const SV_CONTENT_RIGHT_INSET: f32 = 20.0;

/// 内容占位块底色（深蓝——与条带中性灰族、轨道、箭头色档恒异色，
/// 撞色零歧义；只作内容可见性占位，断言不读它）。
const SV_CONTENT_COLOR: Color32 = Color32::from_rgb(0x12, 0x34, 0x56);

/// 状态袋（构造参数 + 输出面读回——每帧覆写）。`vbar` / `state` /
/// `inner_rect` 直读通道 = 20-api §1 输出面（40 §0 定位通道：state 是
/// offset 断言第一通道；vbar 是 a11y 节点有无的第一通道）。
///
/// Default 手写——egui 0.38 `Rect` 不实现 `Default`（首跑 E0277 假红
/// 勘误——夹具侧缺陷先修测试），零 rect 态用 `Rect::NOTHING`。
struct SvState {
    /// 内容总高（900 = 溢出载体 / 100 = 短内容载体）。
    content_height: f32,
    /// 可见性档（None = 默认 Auto——builder 不调 `scroll_bar_visibility`）。
    visibility: Option<ScrollViewerScrollBarVisibility>,
    /// 容器 disabled 构造旗标（F4 载体）。
    disabled: bool,
    /// 输出面读回：纵向条带命中响应有无。
    vbar_present: bool,
    /// 输出面读回：clamped_offset().y（写回锚直读）。
    offset_y: f32,
    /// 输出面读回：视口屏幕 rect（条落位基准——采样坐标全由它推导）。
    inner_rect: Rect,
}

impl Default for SvState {
    fn default() -> Self {
        Self {
            content_height: 0.0,
            visibility: None,
            disabled: false,
            vbar_present: false,
            offset_y: 0.0,
            inner_rect: Rect::NOTHING,
        }
    }
}

/// 内容闭包（J 触发行 + 右缘留白占位块——40 §0 滚动活动构造）。
///
/// 夹具几何勘误（T2 转绿首跑实测订正——假红先修测试，断言零改动）：
/// ①占位块**分配**全可用宽（= 视口宽 344——内容闭包内 `ui.clip_rect()`
/// 是全窗 rect 360 而非视口，旧写法以 clip 推块宽致块右缘达 R−4、盖住
/// 采样列带；全宽分配同时使 auto_shrink 缺省载体的内容宽 = 视口宽，
/// 视口不随内容回流收缩）；**绘制**时右缘内缩 20px（40 §0 采样点表
/// 「内容行右缘留白 20px」的落地——采样列带 R−20..R 恒无内容像素）；
/// ②块高扣去触发行实际占用（钮高 + 项距 36——旧写法内容总高 =
/// content_height + 36 致视口中部采样行落到 thumb 下缘外），内容总高 =
/// content_height，与 SvState doc「内容总高」语义对齐。
fn render_contents(ui: &mut egui::Ui, content_height: f32) {
    // 触发行：点击 J → scroll_to 末行（滚动通道保留的构造源——E3 消费）
    let j = ui.button("J");
    if j.clicked() {
        ui.scroll_to_rect_animation(
            Rect::from_min_size(pos2(0.0, content_height - 60.0), Vec2::new(120.0, 40.0)),
            None,
            ScrollAnimation::none(),
        );
    }
    // 占位块：分配全可用宽（视口宽）× 内容高（扣触发行占用——内容总高
    // = content_height）
    let used_above = j.rect.height() + ui.spacing().item_spacing.y;
    let block_h = (content_height - used_above).max(0.0);
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), block_h), Sense::hover());
    // 绘制右缘内缩 20px（40 §0 采样点表——内容行右缘留白防撞采样列）
    let paint = Rect::from_min_max(
        rect.left_top(),
        pos2(rect.right() - SV_CONTENT_RIGHT_INSET, rect.bottom()),
    );
    ui.painter().rect_filled(paint, 0.0, SV_CONTENT_COLOR);
}

/// builder 载体（溢出 / 显式档 / disabled——`ScrollViewer::new()` +
/// `auto_shrink(false)` 钉满视口；可见性非 None 时显式换档）。
fn build_sv(
    content_height: f32,
    visibility: Option<ScrollViewerScrollBarVisibility>,
    disabled: bool,
) -> egui_kittest::Harness<'static, SvState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规）
        .with_step_dt(1.0 / 60.0) // 帧步钉死（40 §0——三计时器阈值帧可构造）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(360.0, 480.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原（40 §0——「全透明」扫描语义前提，见文件头）
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut SvState| {
                // 容器 disabled 走框架通道（ui.disable() → painter
                // multiply_opacity(disabled_alpha) 单重弱化）
                if state.disabled {
                    ui.disable();
                }
                let content_height = state.content_height;
                let draw = |ui: &mut egui::Ui| render_contents(ui, content_height);
                let out = match state.visibility {
                    None => ScrollViewer::new().auto_shrink(false).show(ui, draw),
                    Some(v) => ScrollViewer::new()
                        .auto_shrink(false)
                        .scroll_bar_visibility(v)
                        .show(ui, draw),
                };
                state.vbar_present = out.vbar.is_some();
                state.offset_y = out.state.clamped_offset().y;
                state.inner_rect = out.inner_rect;
            },
            SvState {
                content_height,
                visibility,
                disabled,
                ..Default::default()
            },
        )
}

/// 薄函数载体（`scroll_viewer` 默认形态便捷入口——E1 Auto 无溢出零面
/// 断言的构造源；20-api §1 默认档）。
fn build_thin_fn(content_height: f32) -> egui_kittest::Harness<'static, SvState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false)
        .with_step_dt(1.0 / 60.0)
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(360.0, 480.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut SvState| {
                let content_height = state.content_height;
                let out = scroll_viewer(ui, |ui| render_contents(ui, content_height));
                state.vbar_present = out.vbar.is_some();
                state.offset_y = out.state.clamped_offset().y;
                state.inner_rect = out.inner_rect;
            },
            SvState {
                content_height,
                ..Default::default()
            },
        )
}

/// 溢出载体 run 2 帧（thin 初始常备构造——C1 时序语义：溢出即现，无
/// 滚动活动锚、无指针入带）。
fn build_overflow_thin() -> egui_kittest::Harness<'static, SvState> {
    let mut harness = build_sv(900.0, None, false);
    harness.step();
    harness.step();
    harness
}

/// expanded settled 构造：溢出载体入带悬停（指针落 thumb 列中部——
/// 不在箭头上，箭头 rest）→ 足步至 settled（40 帧 ≥ 36 帧 =
/// 0.4s 延迟 + 0.167s 宽度动画收敛；阶段一为简化展开触发——指针
/// 在带即 expanded，足步只是定形保险）。
fn build_expanded_settled() -> egui_kittest::Harness<'static, SvState> {
    let mut harness = build_overflow_thin();
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.right() - 7.0, r.center().y));
    for _ in 0..40 {
        harness.step();
    }
    harness
}

/// 像素直读（40 §0 像素列直读约定：「列 c」= 像素索引 c——`as u32`
/// floor 先例；采样中心 c+0.5）。
fn pixel_at(img: &image::RgbaImage, x: f32, y: f32) -> [u8; 4] {
    img.get_pixel(x as u32, y as u32).0
}

/// 列扫描最大 α（列 c 在行索引区间 [y0, y1] 逐像素直读——「非透明」
/// 判据 = max α > 0；「全透明」判据 = max α == 0）。
fn column_max_alpha(img: &image::RgbaImage, x: f32, y0: f32, y1: f32) -> u8 {
    let x = x as u32;
    (y0 as u32..=y1 as u32)
        .map(|y| img.get_pixel(x, y).0[3])
        .max()
        .unwrap_or(0)
}

/// 行扫描最大 α（行 y 在列索引区间 [x0, x1] 逐像素直读——A8 公共钳制
/// 「R−14 以左无条像素」的行扫描通道）。
fn row_max_alpha(img: &image::RgbaImage, y: f32, x0: f32, x1: f32) -> u8 {
    let y = y as u32;
    (x0 as u32..=x1 as u32)
        .map(|x| img.get_pixel(x, y).0[3])
        .max()
        .unwrap_or(0)
}

/// 反预乘还原（pips I4 同式——整数 round-half-up：de(c) = (c×255 +
/// a/2) / a；α=0 恒返 0 防除零）。
fn unpremultiply(px: [u8; 4]) -> [u8; 3] {
    let a = px[3] as u32;
    if a == 0 {
        return [0; 3];
    }
    [
        ((px[0] as u32 * 255 + a / 2) / a) as u8,
        ((px[1] as u32 * 255 + a / 2) / a) as u8,
        ((px[2] as u32 * 255 + a / 2) / a) as u8,
    ]
}

/// 断言像素 RGB 逐通道 = expected ±1 且非透明（40 §0 采样值比对口径
/// ——全色列内部 α 稳定 255，±1 容差覆盖半像素浮点路径）。
fn assert_color_close(px: [u8; 4], expected: Color32, what: &str) {
    assert!(
        px[3] > 0,
        "{what}：预期非透明像素，实测 α = {}（全透明）",
        px[3]
    );
    let channels = [
        ('R', px[0], expected.r()),
        ('G', px[1], expected.g()),
        ('B', px[2], expected.b()),
    ];
    for (name, got, want) in channels {
        assert!(
            (i16::from(got) - i16::from(want)).abs() <= 1,
            "{what}：{name} 通道实测 {got}，预期 {} ±1",
            want
        );
    }
}

/// 断言半透明像素反预乘后 RGB 逐通道 = expected ±1（框架 disabled_alpha 弱化
/// 像素的槽值比对——F5 禁用轨道；α 必须非零）。
fn assert_unpremultiplied_close(px: [u8; 4], expected: Color32, what: &str) {
    assert!(px[3] > 0, "{what}：预期非透明像素，实测 α = 0（全透明）");
    let de = unpremultiply(px);
    for (name, got, want) in [
        ('R', de[0], expected.r()),
        ('G', de[1], expected.g()),
        ('B', de[2], expected.b()),
    ] {
        assert!(
            (i16::from(got) - i16::from(want)).abs() <= 1,
            "{what}：反预乘 {name} 通道实测 {got}，预期 {} ±1",
            want
        );
    }
}

// ---------------------------------------------------------------------------
// B 组：常量与色槽（值前置——50-plan §3 块逐字照抄；T2 落地前编译缺失级红）
// ---------------------------------------------------------------------------

/// B1 17 常量逐字（50-plan §3 值前置块照抄——T2 落地前「常量不存在级」
/// 红：E0425 not found in `egui_fluent2`）。
#[test]
fn b1_seventeen_scroll_constants() {
    assert_eq!(egui_fluent2::SCROLL_BAR_SIZE, 12.0);
    assert_eq!(egui_fluent2::SCROLL_BAR_THIN_WIDTH, 8.0);
    assert_eq!(egui_fluent2::SCROLL_BAR_THUMB_OFFSET, 2.0);
    assert_eq!(egui_fluent2::SCROLL_BAR_THUMB_MIN_LENGTH, 30.0);
    assert_eq!(egui_fluent2::SCROLL_BAR_CORNER_RADIUS, 3);
    assert_eq!(egui_fluent2::SCROLL_BAR_MARGIN, 1.0);
    assert_eq!(egui_fluent2::SCROLL_BAR_HIT_BAND, 16.0);
    assert_eq!(egui_fluent2::SCROLL_ARROW_SIZE, 12.0);
    assert_eq!(egui_fluent2::SCROLL_ARROW_GLYPH_SIZE, 8.0);
    assert_eq!(egui_fluent2::SCROLL_ARROW_PRESSED_SCALE, 0.875);
    assert_eq!(egui_fluent2::SCROLL_ARROW_GLYPH_MARGIN, 4.0);
    assert_eq!(egui_fluent2::SCROLL_EXPAND_DELAY_SECS, 0.40);
    assert_eq!(egui_fluent2::SCROLL_CONTRACT_DELAY_SECS, 0.50);
    assert_eq!(egui_fluent2::SCROLL_HIDE_DELAY_SECS, 2.0);
    assert_eq!(egui_fluent2::SCROLL_WIDTH_ANIM_SECS, 0.167);
    assert_eq!(egui_fluent2::SCROLL_REPEAT_SECS, 0.05);
    assert_eq!(egui_fluent2::SCROLL_SMALL_CHANGE_DIVISOR, 8.0);
}

/// B2 五槽十值逐字（palette.rs——T2 落地前「字段不存在级」红：E0609
/// no field `scrollbar_*`）。
#[test]
fn b2_palette_five_slots_ten_values() {
    assert_eq!(
        egui_fluent2::DARK.scrollbar_fg,
        Color32::from_rgb(0x98, 0x99, 0x9A),
    );
    assert_eq!(
        egui_fluent2::DARK.scrollbar_fg_active,
        Color32::from_rgb(0xCB, 0xCC, 0xCC),
    );
    assert_eq!(
        egui_fluent2::DARK.scrollbar_fg_disabled,
        Color32::from_rgb(0x54, 0x56, 0x58),
    );
    assert_eq!(
        egui_fluent2::DARK.scrollbar_track_bg,
        Color32::from_rgb(0x2C, 0x2C, 0x2C),
    );
    assert_eq!(
        egui_fluent2::DARK.scrollbar_button_hover_bg,
        Color32::from_rgb(0x38, 0x38, 0x38),
    );
    assert_eq!(
        egui_fluent2::LIGHT.scrollbar_fg,
        Color32::from_rgb(0x8D, 0x8D, 0x8D),
    );
    assert_eq!(
        egui_fluent2::LIGHT.scrollbar_fg_active,
        Color32::from_rgb(0x61, 0x61, 0x61),
    );
    assert_eq!(
        egui_fluent2::LIGHT.scrollbar_fg_disabled,
        Color32::from_rgb(0xAE, 0xAE, 0xAE),
    );
    assert_eq!(
        egui_fluent2::LIGHT.scrollbar_track_bg,
        Color32::from_rgb(0xF9, 0xF9, 0xF9),
    );
    assert_eq!(
        egui_fluent2::LIGHT.scrollbar_button_hover_bg,
        Color32::from_rgb(0xF0, 0xF0, 0xF0),
    );
}

/// B3 icons 4 码位（icons.rs——T2 落地前「常量不存在级」红：E0425）。
/// 横向两枚码位迭代㊻ 勘正：官方 ScrollBar 模板 Decrease = EDD9（L301）、
/// Increase = EDDA（L258），TabView 左 / 右滚动钮同码位。
#[test]
fn b3_scroll_arrow_four_codepoints() {
    assert_eq!(egui_fluent2::icon::SCROLL_ARROW_UP as u32, 0xEDDB);
    assert_eq!(egui_fluent2::icon::SCROLL_ARROW_DOWN as u32, 0xEDDC);
    assert_eq!(egui_fluent2::icon::SCROLL_ARROW_LEFT as u32, 0xEDD9);
    assert_eq!(egui_fluent2::icon::SCROLL_ARROW_RIGHT as u32, 0xEDDA);
}

// ---------------------------------------------------------------------------
// A 组：几何集成锚（A1-A5 探针随 T2 模块内落位——见文件头申报；
// A6-A8 集成采样载体 = 封装面，T1 红 = 编译缺失级）
// ---------------------------------------------------------------------------

/// A6 条带落位集成锚：溢出载体 thin 态——thumb 列采样（R−7，视口纵向
/// 中部）非透明且色 = `scrollbar_fg` ±1（thin 形在）；R−12 列透明
/// （thin 宽 8 不达——thin 全色列 [R−11, R−4]，列 R−12 中心 R−11.5
/// 恰外圈缘 α=0）。
#[test]
fn a6_thin_bar_placement() {
    let mut harness = build_overflow_thin();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let r = harness.state().inner_rect;
    let px = pixel_at(&img, r.right() - 7.0, r.center().y);
    assert_color_close(px, egui_fluent2::DARK.scrollbar_fg, "thin thumb 列（R−7）");
    assert_eq!(
        column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()),
        0,
        "thin 态 R−12 列全透明（宽 8 不达）"
    );
}

/// A7 展开集成锚：expanded settled——R−12 列非透明（宽 12 在——
/// expanded 全色列 [R−13, R−2]，列 R−12 中心 R−11.5 在内圈内）；箭头
/// 区非透明（条带顶端 12×12 中心带扫描——expanded 态轨道满条带高 +
/// 箭头形在）。
#[test]
fn a7_expanded_bar_placement() {
    let mut harness = build_expanded_settled();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let r = harness.state().inner_rect;
    assert!(
        column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()) > 0,
        "expanded 态 R−12 列非透明（宽 12 在）"
    );
    // 箭头判别区 = 条带顶端 12×12（几何区间 [R−13, R−1] × [top, top+12]
    // ——「存在非透明像素」扫描，含 feather 带）
    assert!(
        (r.top() as u32..(r.top() + 12.0) as u32).any(|y| {
            ((r.right() - 13.0) as u32..(r.right() - 1.0) as u32)
                .any(|x| img.get_pixel(x, y).0[3] > 0)
        }),
        "expanded 态箭头判别区非透明（箭头形在）"
    );
}

/// A8 条带 margin 锚（两态分句——r1-M10；端点列按 40 §0 像素列直读
/// 约定——几何区间 [a, b] 的全色列索引 = [a, b−1]，右端 b 作列名照写
/// 必落空 1 列）：
/// - expanded 态——R−2 列有条像素 ∧ R−1/R 列透明（视觉条带几何
///   [R−13, R−1] → 全色列右端 R−2，margin 1 直译）；
/// - thin 态——thumb 带 [R−11, R−3]（几何）→ 全色列 [R−11, R−4]：
///   R−4 列非透明 ∧ R−3/R−2/R−1 列透明（margin 1 + thumb offset 2
///   合成右隙 3——透明列恰 R−3/R−2/R−1 三列）；
/// - 公共钳制：R−14 以左非 thumb 带区无条像素（采样行行扫描
///   [R−20, R−14]——内容块右缘 R−20 以左，feather 外圈缘列 R−14 中心
///   R−13.5 恰 α=0，r3 逐列复核边界恰准）。
#[test]
fn a8_bar_margin_columns() {
    // —— expanded 态分句（悬停 settled 构造）——
    let mut expanded = build_expanded_settled();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = expanded.render().expect("渲染成功");
    let r = expanded.state().inner_rect;
    let y_mid = r.center().y;
    assert!(
        column_max_alpha(&img, r.right() - 2.0, r.top(), r.bottom()) > 0,
        "expanded：R−2 列有条像素（全色列右端——margin 1 直译）"
    );
    assert_eq!(
        column_max_alpha(&img, r.right() - 1.0, r.top(), r.bottom()),
        0,
        "expanded：R−1 列透明（列 R−1 中心 R−0.5 恰外圈缘 α=0）"
    );
    assert_eq!(
        column_max_alpha(&img, r.right(), r.top(), r.bottom()),
        0,
        "expanded：R 列透明（视口右缘列在条带几何外）"
    );
    // M5 增测（t1-r1 移交——expanded 左缘公共钳制补直接断言）：行扫
    // [R−20, R−14] 全透明 + R−13 列非透明（expanded 全色列 [R−13, R−2]
    // 左端——左缘错位类 bug 补红）
    assert_eq!(
        row_max_alpha(&img, y_mid, r.right() - 20.0, r.right() - 14.0),
        0,
        "expanded 公共钳制：R−20..=R−14 采样行全透明（feather 外圈缘列 R−14 恰 α=0）"
    );
    assert!(
        column_max_alpha(&img, r.right() - 13.0, r.top(), r.bottom()) > 0,
        "expanded：R−13 列非透明（视觉条带左缘全色列首列）"
    );
    // —— thin 态分句（重建 harness：无指针入带，thin 初始）——
    let mut thin = build_overflow_thin();
    let img = thin.render().expect("渲染成功");
    let r = thin.state().inner_rect;
    assert!(
        column_max_alpha(&img, r.right() - 4.0, r.top(), r.bottom()) > 0,
        "thin：R−4 列非透明（thumb 全色列 [R−11, R−4] 右端）"
    );
    for (col, what) in [
        (
            3.0,
            "R−3（thin 几何右端 R−3 → 全色列 [.., R−4]，列 R−3 恰外圈缘）",
        ),
        (2.0, "R−2"),
        (1.0, "R−1"),
    ] {
        assert_eq!(
            column_max_alpha(&img, r.right() - col, r.top(), r.bottom()),
            0,
            "thin：{what} 列透明（margin 1 + thumb offset 2 合成右隙 3）"
        );
    }
    // —— 公共钳制（thin 态载体上同断——expanded 外圈左缘 R−13.5 同点
    //    α=0，两态恒真；行扫描采样行中部 [R−20, R−14] 全透明）——
    assert_eq!(
        row_max_alpha(&img, y_mid, r.right() - 20.0, r.right() - 14.0),
        0,
        "公共钳制：R−20..=R−14 采样行全透明（R−14 以左非 thumb 带区无条像素）"
    );
}

// ---------------------------------------------------------------------------
// C 组：三态显隐状态机（C1 初始 thin——T1 面；C2-C7 帧界序列归 T4）
// ---------------------------------------------------------------------------

/// C1 初始 thin 常备：溢出载体 run 2 帧（无滚动活动、无指针入带）→
/// thumb 列采样在（溢出即现——初始态 thin 常备，last_scroll_at 无锚
/// 不触发 2s 全隐）。
#[test]
fn c1_initial_thin_without_activity() {
    let mut harness = build_overflow_thin();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let r = harness.state().inner_rect;
    let px = pixel_at(&img, r.right() - 7.0, r.center().y);
    assert_color_close(px, egui_fluent2::DARK.scrollbar_fg, "C1 thin thumb 列");
}

// ---------------------------------------------------------------------------
// E 组：可见性档（ScrollViewerScrollBarVisibility——档位全静态，T1 面）
// ---------------------------------------------------------------------------

/// E1 Auto 无溢出零面：短内容（薄函数默认档载体）→ `vbar == None` ∧
/// thumb 列透明 ∧ a11y 无 ScrollBar 节点（Auto 无溢出恒 hidden——零
/// 交互面零 a11y 节点，10-ui §8）。
#[test]
fn e1_auto_no_overflow_zero_bar() {
    let mut harness = build_thin_fn(100.0);
    harness.step();
    harness.step();
    assert!(!harness.state().vbar_present, "Auto 无溢出 → vbar == None");
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let r = harness.state().inner_rect;
    assert_eq!(
        column_max_alpha(&img, r.right() - 7.0, r.top(), r.bottom()),
        0,
        "Auto 无溢出 → thumb 列全透明"
    );
    assert_eq!(
        // 零计数通道 = query_all_by_role（不 panic——get_all_by_role 空集
        // 即 panic，kittest 0.5 query.rs get_all 断言；breadcrumb 零计数
        // 先例同通道。T2 转绿首跑勘误——假红先修测试，断言语义零改动）
        harness.query_all_by_role(Role::ScrollBar).count(),
        0,
        "Auto 无溢出 → a11y 无 ScrollBar 节点"
    );
}

/// E2 Visible 无溢出恒现：短内容 + `Visible` → `vbar == Some` ∧ thumb
/// 列采样在（满长 thin）；且满长锚 = thumb 采样列（R−7）从视口顶部
/// +12 到底部 −12 连续非透明（列扫描——thumb 满长 = track 全长，几何
/// [top+12, bottom−12] → 全色行索引 [top+12, bottom−13]，右端按像素
/// 列直读约定转写）。
#[test]
fn e2_visible_no_overflow_full_length() {
    let mut harness = build_sv(100.0, Some(ScrollViewerScrollBarVisibility::Visible), false);
    harness.step();
    harness.step();
    assert!(
        harness.state().vbar_present,
        "Visible 无溢出 → vbar == Some"
    );
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let r = harness.state().inner_rect;
    let mid_px = pixel_at(&img, r.right() - 7.0, r.center().y);
    assert!(
        mid_px[3] > 0,
        "Visible 无溢出 → thumb 列（R−7 中部）采样在（满长 thin）"
    );
    // M4 增测（t1-r1 移交——Visible 态 thumb 色错档 bug 补红）：中部
    // 采样锁 `scrollbar_fg` ±1 色锚（值已前置，零成本）
    assert_color_close(
        mid_px,
        egui_fluent2::DARK.scrollbar_fg,
        "M4 Visible 满长 thin thumb 中部色锚",
    );
    let y0 = r.top() + 12.0;
    let y1 = r.bottom() - 12.0 - 1.0; // 全色行索引右端 = b−1（40 §0 约定）
    let all_solid =
        (y0 as u32..=y1 as u32).all(|y| img.get_pixel((r.right() - 7.0) as u32, y).0[3] > 0);
    assert!(
        all_solid,
        "Visible 满长锚：R−7 列 [top+12, bottom−13] 全色行连续非透明"
    );
}

/// E3 Hidden 不现可滚：溢出内容 + `Hidden` → `vbar == None` ∧ 全透明
/// （thumb 列 + 判别列 + 箭头区三点扫描）；点击 J → offset_y > 0
/// （滚动通道保留）∧ 仍全透明。
#[test]
fn e3_hidden_overflow_scrollable_but_invisible() {
    let mut harness = build_sv(900.0, Some(ScrollViewerScrollBarVisibility::Hidden), false);
    harness.step();
    harness.step();
    assert!(!harness.state().vbar_present, "Hidden → vbar == None");
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert_hidden_fully_transparent(&img, harness.state().inner_rect);
    }
    // 点击 J 触发行（hidden 态命中带不注册——点击穿透到内容）→ 足步
    // ≥22 帧（0.366s > 0.3s 动画上限——40 §0 settled 判据）
    harness.get_by_label("J").click();
    for _ in 0..24 {
        harness.step();
    }
    assert!(
        harness.state().offset_y > 0.0,
        "Hidden 档点击 J → 滚动通道保留（offset_y = {} > 0）",
        harness.state().offset_y
    );
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    assert_hidden_fully_transparent(&img, harness.state().inner_rect);
}

/// hidden 判别（40 §0 采样点表）：thumb 列 R−7 + 判别列 R−12 + 箭头
/// 判别区（条带顶端 12×12）全透明扫描。
fn assert_hidden_fully_transparent(img: &image::RgbaImage, r: Rect) {
    for (col, what) in [(7.0, "thumb 列 R−7"), (12.0, "判别列 R−12")] {
        assert_eq!(
            column_max_alpha(img, r.right() - col, r.top(), r.bottom()),
            0,
            "hidden：{what}全透明"
        );
    }
    assert!(
        (r.top() as u32..(r.top() + 12.0) as u32).all(|y| {
            ((r.right() - 13.0) as u32..(r.right() - 1.0) as u32)
                .all(|x| img.get_pixel(x, y).0[3] == 0)
        }),
        "hidden：箭头判别区（条带顶端 12×12）全透明"
    );
}

// ---------------------------------------------------------------------------
// F 组：箭头视觉（F3 rest 无底——T1 面；F1/F2 hover/pressed 色档归 T4；
// 探针四格 B5/B6 随 T2 模块内落位——见文件头申报）
// ---------------------------------------------------------------------------

/// F3 箭头 rest 无底色块：expanded settled（指针落 thumb 列中部——不在
/// 箭头上）→ 底采样点（箭头 rect 左缘内 1px、纵向居中）色 ==
/// `scrollbar_track_bg` ±1（rest 底色块缺席 → 轨道露出的可观察形态；
/// 与 F1 hover 底 / F2 pressed 底三档恒互异）。
///
/// 判据勘正已回写 40 §一 F3 行 + §0 勘正注（采样点几何落在轨道全色区
/// 内，原「透明」判据与轨道正典几何矛盾——文件头「F3 处置留痕」）。
#[test]
fn f3_arrow_rest_no_bg() {
    let mut harness = build_expanded_settled();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let r = harness.state().inner_rect;
    // 箭头底色采样点 = Decrease 箭头 rect 左缘内 1px（x = R−12）、
    // 纵向居中（y = top+6）——字形横向恒占 [2,10]、x=1 避字形
    let px = pixel_at(&img, r.right() - 12.0, r.top() + 6.0);
    assert_color_close(
        px,
        egui_fluent2::DARK.scrollbar_track_bg,
        "F3 rest 底采样点（轨道露出形态）",
    );
}

/// F4 禁用不画 thumb（40 §一 F4 行——判据随 overall-r1 I2 改，主控裁定贴官方
/// B 案）：官方 thumb 模板自带 Disabled 状态，把 thumb 淡到完全不可见
/// （[SB-R] L394-426；mux Thumb_Partial.cpp 禁用即进 Disabled 态）——本件
/// 禁用时不画 thumb。框架 disabled_alpha 0.5 仍作用于轨道与箭头，但 thin 态
/// 只画 thumb，所以「thin + 禁用」整条不可见：容器 disabled（`ui.disable()`
/// 框架通道）溢出载体 run 2 帧 → hidden 三通道全透明（thumb 列 + 判别列
/// R−12 + 顶箭头区）。
///
/// 判据变更留痕：原判据「thumb 列 α ≈ 128 ∧ 反预乘 == `scrollbar_fg` ±1」锁的
/// 是「整条 ×0.5、thumb 半透明可见」形态——与官方不符（决策 SV-disabled 翻案
/// 🔁）。红形态（改判据后、实现前，`red-i2-r1.log`）：thumb 列 α = 128。
#[test]
fn f4_disabled_thumb_not_painted() {
    let mut harness = build_sv(900.0, None, true);
    harness.step();
    harness.step();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let r = harness.state().inner_rect;
    assert_eq!(
        column_max_alpha(&img, r.right() - 7.0, r.top(), r.bottom()),
        0,
        "F4：禁用后 thumb 列全透明（官方 thumb 模板 Disabled 态把 thumb 淡到不可见——本件不画 thumb）"
    );
}

/// F5 禁用视同指针离带——走 0.5s 收回通道、稳态整条不可见（40 §一 F5 行——
/// overall-r1 I2 / 主控裁定 B 案）：官方禁用时 ScrollBar 清指针悬停并恒走
/// Collapsed（mux ScrollBar_Partial.cpp L507-525、L746-778）——禁用后不保持
/// 展开，0.5s 后收回成细条；细条只画 thumb 而 thumb 禁用不画 → 稳态整条
/// 不可见。
///
/// 载体：溢出载体入带展开 settled → 禁用（指针**留在带内**）→ 时间序列四锚：
/// - ① 禁用后 2 帧内：thumb 不画（原 thumb 处像素 == 轨道像素——反预乘 ==
///   `scrollbar_track_bg` ±1，框架 0.5 弱化 α = 128）；箭头仍在（顶箭头区
///   最大 α 高于轨道——字形叠在轨道上）；
/// - ② 禁用帧后第 29 步（t≈0.483 < 0.5）：轨道仍在（收回延迟未满）；
/// - ③ 第 30 步起轨道淡出：采样 α 有 ≥2 个严格介于 0 与 128 之间的中间值；
/// - ④ 第 43 步 settled：整条不可见（hidden 三通道全透明），且稳态零请求。
///
/// 红形态（实现前，`red-i2-r1.log`）：① 即红——thumb 仍以半透明画出（原
/// thumb 处 (87,88,88,192) ≠ 轨道 (22,22,22,128)）；③④ 另由「禁用后指针
/// 留带恒展开」红（探针 `probe-unfixed.log` 5b：禁用后 100 帧轨道 α 恒 128）。
#[test]
fn f5_disabled_goes_through_contract_channel() {
    let mut harness = build_overflow_thin();
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.right() - 7.0, r.center().y));
    harness.step();
    for _ in 0..36 {
        harness.step();
    } // expanded settled（指针在带）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let track = egui_fluent2::DARK.scrollbar_track_bg;
    // (原 thumb 处像素, 轨道像素〔R−12 列、视口底 −20 行，thumb 之外〕, 顶箭头区最大 α)
    let sample = |harness: &mut egui_kittest::Harness<'static, SvState>| {
        let img = harness.render().expect("渲染成功");
        (
            pixel_at(&img, r.right() - 7.0, r.top() + 40.0),
            pixel_at(&img, r.right() - 12.0, r.bottom() - 20.0),
            arrow_area_max_alpha(&img, r),
        )
    };
    // 前置：启用态展开——thumb 在、轨道在、箭头在
    {
        let (thumb, tr, arrow) = sample(&mut harness);
        assert_color_close(
            thumb,
            egui_fluent2::DARK.scrollbar_fg,
            "F5 前置：启用态 thumb 在",
        );
        assert_color_close(tr, track, "F5 前置：启用态轨道在");
        assert_eq!(arrow, 255, "F5 前置：启用态箭头在");
    }
    // 禁用（指针留在带内）
    harness.state_mut().disabled = true;
    harness.step(); // 禁用帧（= T4 离带锚——禁用视同指针离带）
    harness.step();
    {
        let (thumb, tr, arrow) = sample(&mut harness);
        assert_eq!(
            thumb, tr,
            "F5① 禁用后 thumb 不画：原 thumb 处应露出轨道（与轨道像素相同），实测 thumb 处 {thumb:?} / 轨道 {tr:?}"
        );
        assert_unpremultiplied_close(tr, track, "F5① 轨道仍在（框架 0.5 弱化）");
        assert_eq!(tr[3], 128, "F5① 轨道 α = 128（disabled_alpha 0.5）");
        assert!(
            arrow > 128,
            "F5① 箭头仍在（顶箭头区最大 α 应高于轨道 128），实测 {arrow}"
        );
    }
    for _ in 0..27 {
        harness.step();
    } // 禁用帧后第 29 步
    {
        let (_, tr, arrow) = sample(&mut harness);
        assert_eq!(
            tr[3], 128,
            "F5② 禁用帧后第 29 步（t≈0.483）：轨道仍在——0.5s 收回延迟未满"
        );
        assert!(arrow > 128, "F5② 第 29 步箭头仍在，实测 {arrow}");
    }
    // ③ 第 30 步起 13 帧：轨道淡出的中间态
    let mut alphas = Vec::new();
    for _ in 0..13 {
        harness.step();
        alphas.push(sample(&mut harness).1[3]);
    }
    let intermediates: std::collections::HashSet<u8> = alphas
        .iter()
        .copied()
        .filter(|a| *a > 0 && *a < 128)
        .collect();
    assert!(
        intermediates.len() >= 2,
        "F5③ 禁用收回应走 0.5s 延迟后的淡出通道（轨道 α 有 ≥2 个中间值），实测逐帧 {alphas:?}"
    );
    // ④ settled：整条不可见，稳态零请求
    {
        let img = harness.render().expect("渲染成功");
        assert_hidden_fully_transparent(&img, r);
    }
    for _ in 0..10 {
        harness.step();
        assert_eq!(
            root_repaint_delay(&harness),
            Duration::MAX,
            "F5④ 禁用细条稳态不应请求重画"
        );
    }
}

// ---------------------------------------------------------------------------
// F6：禁用取消在飞的按压（overall-r2 N2）。
//
// 缺陷：拖 thumb 或按住箭头的中途容器被禁用，按压不中断——继续拖内容照滚、
// 按住重复照步进。官方禁用时立即结束拖动（mux Thumb_Partial.cpp L106-130
// `OnIsEnabledChanged`：置 IsPointerOver=FALSE，正在拖动则置 IsDragging=FALSE
// 并 RaiseDragCompleted；RepeatButton 禁用后同样不再收指针事件）。根因：
// `route_press` 的按压判定只看 egui 的按压归属（`is_pointer_button_down_on`
// ——按下时登记、松开才清，不随禁用清除），不看条带是否仍可交互。
//
// 修复：按压判定并入启用项（`is_pointer_button_down_on() && enabled()`）——
// 禁用帧按「已松开」处理，清拖动与按住重复；箭头按压标记同口径（字形缩放
// 回 rest）。已知形态：禁用后不松手直接重新启用，egui 的按压归属仍在，按
// 新按下处理（egui 不提供「这次按下始于禁用期」的判别）。
//
// 红形态（修复前，`red-n2-r2.log`——三段读数一次收集后统一断言）：① 拖动
// 中途禁用后继续拖，offset 436 ≠ 禁用时刻读数；② 按住箭头中途禁用，重复
// 步进照走到 436 ≠ 58；③ 箭头字形仍是按压缩放（与未按压的禁用帧像素不同）。
// ---------------------------------------------------------------------------

/// F6 禁用取消在飞的按压（40 §一 F6 行）：
/// - ① 拖 thumb 中途禁用（按键不松）→ 继续拖，offset 停在禁用时刻的读数
///   （拖动取消，内容不再跟手）；
/// - ② 按住 Increase 箭头中途禁用（按键不松）→ 足步 0.7s（滑行收敛、重复
///   tick 若在会走满）→ offset == 58 ±0.5（只有禁用前的首发一跳
///   `small_change(464)`）；
/// - ③ 展开态按住 Increase 箭头时禁用 → 箭头区像素与「只悬停未按压即
///   禁用」的同帧渲染逐像素相同（按压标记随禁用清除，字形缩放回 rest）。
#[test]
fn f6_disabled_cancels_press_in_flight() {
    let mut problems = Vec::new();
    // ① 拖 thumb 中途禁用
    let mut harness = build_overflow_thin();
    let r = harness.state().inner_rect;
    let top = r.top();
    harness.drag_at(pos2(r.right() - 7.0, top + 40.0)); // 按住 thumb（offset 0 → thumb 占旅行区顶起约 227px）
    harness.step();
    harness.hover_at(pos2(r.right() - 7.0, top + 120.0)); // 下拖
    for _ in 0..3 {
        harness.step();
    }
    let at_disable = harness.state().offset_y;
    assert!(
        at_disable > 0.0,
        "F6 前置：禁用前拖动已生效（offset_y > 0），实测 {at_disable}"
    );
    harness.state_mut().disabled = true;
    harness.step(); // 禁用帧
    harness.hover_at(pos2(r.right() - 7.0, top + 400.0)); // 继续下拖（按键仍按着）
    for _ in 0..3 {
        harness.step();
    }
    let after = harness.state().offset_y;
    if (after - at_disable).abs() > 0.5 {
        problems.push(format!(
            "① 拖 thumb 中途禁用后继续拖，内容照滚：offset_y 实测 {after}，应停在禁用时刻的 {at_disable}"
        ));
    }
    // ② 按住 Increase 箭头中途禁用
    let mut harness = build_overflow_thin();
    let r = harness.state().inner_rect;
    let inc = pos2(r.right() - 7.0, r.bottom() - 6.0); // Increase 箭头中心（thin 态不可见但可点）
    harness.drag_at(inc); // F0 按下——首发 +58
    harness.step();
    harness.state_mut().disabled = true;
    harness.step(); // 禁用帧（按住第 2 帧）
    for _ in 0..40 {
        harness.step();
    } // 按住不放共 42 帧（0.7s——首发滑行 0.3s 上限已过）
    let after = harness.state().offset_y;
    if (after - 58.0).abs() > 0.5 {
        problems.push(format!(
            "② 按住箭头中途禁用后重复步进照走：offset_y 实测 {after}，应只有禁用前的首发一跳 58"
        ));
    }
    // ③ 按压标记随禁用清除——禁用帧的箭头区与「未按压即禁用」逐像素相同
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let arrow_region = |press: bool| -> Vec<[u8; 4]> {
        let mut harness = build_expanded_settled();
        let r = harness.state().inner_rect;
        let inc = pos2(r.right() - 7.0, r.bottom() - 6.0);
        if press {
            harness.drag_at(inc); // 按住 Increase（不释放）
        } else {
            harness.hover_at(inc); // 只悬停
        }
        harness.step();
        harness.state_mut().disabled = true;
        harness.step(); // 禁用帧
        harness.step();
        let img = harness.render().expect("渲染成功");
        // Increase 箭头 12×12（视觉条带底端）
        ((r.bottom() - 12.0) as u32..r.bottom() as u32)
            .flat_map(|y| {
                ((r.right() - 13.0) as u32..(r.right() - 1.0) as u32).map(move |x| (x, y))
            })
            .map(|(x, y)| img.get_pixel(x, y).0)
            .collect()
    };
    let pressed = arrow_region(true);
    let unpressed = arrow_region(false);
    let diff = pressed
        .iter()
        .zip(&unpressed)
        .filter(|(a, b)| a != b)
        .count();
    if diff > 0 {
        problems.push(format!(
            "③ 禁用帧箭头区仍是按压形态：与未按压的禁用帧相比有 {diff}/144 个像素不同（字形缩放未回 rest）"
        ));
    }
    drop(_guard);
    assert!(
        problems.is_empty(),
        "F6 禁用应取消在飞的按压：\n{}",
        problems.join("\n")
    );
}

// ---------------------------------------------------------------------------
// G 组：a11y（G1 条带单节点——T1 面；G2 子节点缺位归 T4）
// ---------------------------------------------------------------------------

/// G1 条带单节点：溢出 + Auto → accesskit 树恰 1 个 Role::ScrollBar
/// 节点（本件面内——薄封装单条带；内容节点不计）。
#[test]
fn g1_single_scrollbar_node() {
    let harness = build_overflow_thin();
    assert_eq!(
        harness.get_all_by_role(Role::ScrollBar).count(),
        1,
        "溢出 + Auto → 恰 1 个 Role::ScrollBar 节点"
    );
}

// ---------------------------------------------------------------------------
// T4 行为域断言（40 §一 C2-C7 / D1-D8 / F1-F2 / G2——50-plan §4 T4：断言
// 先行跑红存证，T5 实现后转绿）。
//
// 预期红 = 行为缺失级五类（14 条）：
// - 延迟不存在即展开（C2——悬停 0.4s 帧界；阶段一简化展开触发 = 指针在
//   带即 expanded，第 1 帧即展开）；
// - 收回延迟缺失（C3——离带 0.5s 帧界；简化触发离带帧即 thin）；
// - 2s 全隐缺失（C4 直接红；C6/C7 的 hidden settled 前置不可达——前置锚
//   先行红，root 同为全隐行为缺失）；
// - 写回通道缺失（D1-D3 拖动无写回 / D4、D6 点击无写回 / D5、D7 按住不
//   重复——条带 interact 现 hover-only：无 click|drag 命中分流、无
//   pending 写回，offset 恒交互前值）；
// - 悬停/按压无色档（F1/F2——箭头集成态恒 rest 档：paint_arrow 的
//   pressed/hovered 实参恒 false，hover 底 #383838 / pressed 底 #98999A
//   缺席。F1 红形态 = rest 档轨道露出 #2C2C2C ≠ hover 底；F2 红形态 =
//   按压期 hover 孤立（egui interaction.rs「while clicking or dragging,
//   nothing else is hovered」——按压穿透 hover-only 条带落到背景交互件，
//   条带 hovered() 失 → expanded 回落 thin）→ 采样点 α=0；root 均为条带
//   interact 未升级 click|drag / pressed 路由未接线——T5 面）。
//
// 预期绿 = 3 条（白得 / 静态恒真——判别力在 T5 落地后激活，逐条推演见
// 各测试 doc）：
// - C5 带内驻留不隐（白得——现役无 2s 全隐，「不隐」恒真）；
// - D8 端部精确钳制（白得——现役无写回，offset 置值后恒 600）；
// - G2 子节点缺位（静态恒真——箭头/thumb 不注册 a11y 子节点 T2 已然）。
//
// 帧界换算（40 §0 帧步钉死 step_dt 1/60——锚 = step 数 × 1/60；kittest
// step 逐事件一帧，click() 含 3 事件 = 3 帧、drop_at() 含 2 事件 = 2 帧，
// 帧数锚含事件帧）：0.4s = 24 帧 / 0.5s = 30 帧 / 2.0s = 120 帧（
// `now − t0 ≥ 阈值` 语义）；C2 入带 23 帧（t≈0.383 < 0.4 未展开）/ 36 帧
// （t≈0.6 > 0.4+0.167=0.567 收敛）；C3 离带 29 帧（t≈0.483 < 0.5 仍展开）
// / 41 帧（t≈0.683 > 0.5+0.167=0.667 收敛）；C4 点击后 119 帧（t≈1.983
// < 2.0 仍 thin）/ 132 帧（t≈2.2 > 2.0+0.083=2.083 全隐收敛）；C7 多一次
// 空步——点击后 120 帧 / 133 帧（计时锚落点击释放帧：距锚 117 / 130 帧）。帧记账 ±1
// 事件帧容差下各锚双侧仍安全（0.383<0.4 / 0.683>0.667 / 2.2>2.083；f32
// 步进累积系统性偏高——50-plan §6 风险 #2，仅利好「已收敛」侧锚；C3 第
// 41 帧恰界情形按进度 99.8% 收敛像素已呈 thin 形——R−12 列透明成立）。
//
// D 组载体 = 300 视口钉死夹具（build_d_sv——builder `max_height(300)`）：
// 40 §一 D 组数值的抽象几何（viewport 300 / content 900 / max_offset 600
// / track 276 / thumb_len 92 / travel 184 / small_change 300/8 = 37.5 /
// LargeChange = viewport 300）在此逐字落地——与 A1-A4 探针同参、与 40 §二
// S1「900/300」同类抽象载体（t3-r1 M2 口径）。初始 offset 经 wheel_scroll
// 程序置值（D3/D6 +300、D8 +600）——置值通道与条带写回解耦（不依赖 T5
// 面）。wheel 注入精确性（egui 0.38 源码实勘）：Start 事件建 InTouch 态 +
// Move 事件走 smooth 全额通道（wheel_state.rs is_smooth），Wheel 源无
// kinetic（scroll_physics.rs `AxisPhysics::wheel` else 分支
// `offset = clamp(offset + delta)` 单帧精确、vel 不触）——负 delta = 内容
// 上移 = offset 增（Event doc「positive Y = content moved down」+ scroll_area
// `delta: -scroll_delta` 反号）；消费门控 = 指针在 outer_rect 内（wheel
// 帧前 hover 内容点）∧ wheel_scroll_multiplier 默认 1.0。
//
// 出入申报（驱动适配三处——40 §一条目语义零改动）：
// ① C5「仍 thin 可见」操作化为「thumb 列采样在（不进全隐）」——指针驻留
//    > 0.4s 按转移表 T2 为 expanded（thin→expanded），本条核心 = T7 门禁
//    可见性非宽档，R−7 列 thin/expanded 双态均覆盖；
// ② C7 首次全隐构造的活动源用 wheel +10（条目未指定首次活动源）——J 经
//    scroll_to 后滚出视口（offset 416 = min(rect 底 880 − 视口底 472 + 项距
//    8, rect 顶 840 − 视口顶 8 − 项距 8)——egui `scroll_area.rs:1238-1239`
//    对齐缺省分支，实测量；> J 行高 36），二次「点击 J」不可达
//    （interact_rect 被视口 clip 截空——egui 命中测试语义）；wheel 小置值
//    保持 J 在视口内（offset 10 < 行高 36），条目指定的「点击 J」复活 +
//    重锚验真照字面执行；
// ③ D3 初始 offset = 300（非零——初值 0 时「拖至 thumb 顶对齐旅行区顶」
//    为零行程恒真，grab 判别力需非零初值；条目未规定初值）。
// ---------------------------------------------------------------------------

/// D 组状态袋（300 视口钉死载体——与 SvState 分离，现役夹具零触碰）。
struct SvDState {
    /// 内容总高（D 组恒 900）。
    content_height: f32,
    /// 视口高钉死值（D 组恒 300——builder `max_height` 透传）。
    viewport_h: f32,
    /// 输出面读回：clamped_offset().y（写回锚直读——40 §0 定位通道）。
    offset_y: f32,
    /// 输出面读回：视口屏幕 rect（采样/点击坐标推导基准）。
    inner_rect: Rect,
}

/// D 组载体（`max_height(300)` 钉视口高——窗口 360×480 − margin 8 可用高
/// 464，cap 后视口 344×300；夹具钉死面与 build_sv 同源：合成光标关停 /
/// 透明底还原 / 帧步 1/60 / Dark）。内容闭包复用 render_contents 字节
/// 同源（J 触发行 + 右缘留白占位块——快照基线零波及：本载体不拍快照）。
fn build_d_sv(content_height: f32, viewport_h: f32) -> egui_kittest::Harness<'static, SvDState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规）
        .with_step_dt(1.0 / 60.0) // 帧步钉死（40 §0——与断言夹具同源）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(360.0, 480.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut SvDState| {
                let content_height = state.content_height;
                let out = ScrollViewer::new()
                    .auto_shrink(false)
                    .max_height(state.viewport_h)
                    .show(ui, |ui| render_contents(ui, content_height));
                state.offset_y = out.state.clamped_offset().y;
                state.inner_rect = out.inner_rect;
            },
            SvDState {
                content_height,
                viewport_h,
                offset_y: 0.0,
                inner_rect: Rect::NOTHING,
            },
        )
}

/// D 组 300 视口载体建树 2 帧（thin 初始——与 build_overflow_thin 帧序同
/// 源；inner_rect 读回有效、后续采样/点击坐标由此推导）。
fn build_d_thin() -> egui_kittest::Harness<'static, SvDState> {
    let mut harness = build_d_sv(900.0, 300.0);
    harness.step();
    harness.step();
    harness
}

/// wheel 程序置值（D 组初始 offset / C7 首活动锚）：hover 内容点（消费
/// 门控——指针在 outer_rect 内）+ `Event::MouseWheel` Start（建 InTouch 态
/// ）+ Move（delta = (0, −dy)——负 = offset 增）注入；单 step 消费 3 事件
/// = 3 帧，offset 在第 3 帧精确 += dy（精确性机理见 T4 节头注——Wheel 源
/// 无 kinetic、无 smooth 残留）。置值通道与条带写回解耦（T5 面无关）。
fn wheel_scroll<S>(harness: &mut egui_kittest::Harness<'static, S>, dy: f32) {
    harness.hover_at(pos2(40.0, 100.0)); // 内容区左带（命中带外——不影响条形态）
    for (phase, delta) in [
        (TouchPhase::Start, Vec2::ZERO),
        (TouchPhase::Move, vec2(0.0, -dy)),
    ] {
        harness.event(egui::Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta,
            phase,
            source: MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        });
    }
    harness.step(); // 3 事件 = 3 帧（hover / Start / Move——offset 第 3 帧 += dy）
}

/// 箭头判别区最大 α（条带顶端 12×12——C2/C3 帧界扫描通道；A7/E3 内联
/// 扫描的公共化读取，现役断言体不动）。
fn arrow_area_max_alpha(img: &image::RgbaImage, r: Rect) -> u8 {
    let x0 = (r.right() - 13.0) as u32;
    let x1 = (r.right() - 1.0) as u32;
    (r.top() as u32..(r.top() + 12.0) as u32)
        .flat_map(move |y| (x0..x1).map(move |x| img.get_pixel(x, y).0[3]))
        .max()
        .unwrap_or(0)
}

/// C2 展开延迟帧界（40 §一 C2）：入带悬停 → 第 23 帧（t≈0.383 < 0.4）
/// 箭头判别区仍透明 ∧ R−12 列透明（未展开——展开延迟未满）；足步至第 36
/// 帧（t=0.6 > 0.4+0.167=0.567 收敛）→ A7 双锚在（展开动画完成）。
/// 红类型 = 延迟不存在即展开（阶段一简化触发：指针在带第 1 帧即
/// expanded——第 23 帧锚 R−12 列已非透明）。
#[test]
fn c2_expand_delay_frame_boundary() {
    let mut harness = build_overflow_thin();
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.right() - 7.0, r.center().y)); // 入带（thumb 列中部）
    harness.step(); // 入带帧（t0 = 展开延迟锚）
    for _ in 0..22 {
        harness.step();
    } // 共 23 帧（t≈0.383 < 0.4）
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert_eq!(
            column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()),
            0,
            "第 23 帧（t≈0.383 < 0.4s）：R−12 列仍透明（展开延迟未满——0.4s 前不展开）"
        );
        assert_eq!(
            arrow_area_max_alpha(&img, r),
            0,
            "第 23 帧：箭头判别区仍透明（展开延迟未满）"
        );
    }
    for _ in 0..13 {
        harness.step();
    } // 共 36 帧（t≈0.6 > 0.567 收敛）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    assert!(
        column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()) > 0,
        "第 36 帧：R−12 列非透明（展开动画完成——A7 双锚在）"
    );
    assert!(
        arrow_area_max_alpha(&img, r) > 0,
        "第 36 帧：箭头判别区非透明（展开完成——A7 双锚在）"
    );
}

/// C3 收回延迟帧界（40 §一 C3）：expanded settled → 指针移出带 → 第 29
/// 帧（t≈0.483 < 0.5）仍 expanded（A7 在）；足步至离带后 41 帧（t≈0.683 >
/// 0.5+0.167=0.667 收敛）→ thin（A7 失 ∧ A6 在）。红类型 = 收回延迟缺失
/// （简化触发离带帧即 thin——第 29 帧锚 A7 已失）。
#[test]
fn c3_contract_delay_frame_boundary() {
    let mut harness = build_expanded_settled();
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.left() + 40.0, r.center().y)); // 指针移出带（内容区左带）
    harness.step(); // 离带帧（t0 = 收回延迟锚）
    for _ in 0..28 {
        harness.step();
    } // 共 29 帧（t≈0.483 < 0.5）
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert!(
            column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()) > 0,
            "第 29 帧（t≈0.483 < 0.5s）：R−12 列非透明（仍 expanded——收回延迟未满）"
        );
        assert!(
            arrow_area_max_alpha(&img, r) > 0,
            "第 29 帧：箭头判别区非透明（仍 expanded——0.5s 内离带保持）"
        );
    }
    for _ in 0..12 {
        harness.step();
    } // 共 41 帧（t≈0.683 > 0.667 收敛）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    assert_eq!(
        column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()),
        0,
        "第 41 帧：R−12 列透明（收回完成——A7 失）"
    );
    let px = pixel_at(&img, r.right() - 7.0, r.center().y);
    assert_color_close(
        px,
        egui_fluent2::DARK.scrollbar_fg,
        "第 41 帧：thin thumb 在（A6 在）",
    );
}

/// C4 全隐延迟帧界（40 §一 C4）：点击 J（活动锚 t0——scroll_to none() 同
/// 帧 Δoffset，指针落 J 中心在带外）→ 第 119 帧（t≈1.983 < 2.0）仍 thin；
/// 足步至第 132 帧（t≈2.2 > 2.0+0.083）→ hidden（thumb 列 + 箭头区全透明
/// 扫描）。红类型 = 2s 全隐缺失（现役无全隐路径——第 132 帧锚仍 thin）。
#[test]
fn c4_hide_delay_frame_boundary() {
    let mut harness = build_overflow_thin();
    let r = harness.state().inner_rect;
    harness.get_by_label("J").click(); // 活动锚（队列 hover/press/release）
    harness.step(); // 点击 3 帧——Δoffset 落释放帧（t0）
    for _ in 0..116 {
        harness.step();
    } // 共 119 帧（t≈1.983 < 2.0）
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert!(
            column_max_alpha(&img, r.right() - 7.0, r.top(), r.bottom()) > 0,
            "第 119 帧：thumb 列采样在（仍 thin——2s 全隐延迟未满）"
        );
        assert_eq!(
            column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()),
            0,
            "第 119 帧：R−12 列透明（thin 形——指针不在带不展开）"
        );
    }
    for _ in 0..13 {
        harness.step();
    } // 共 132 帧（t≈2.2 > 2.083 收敛）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    assert_hidden_fully_transparent(&img, r);
}

/// C5 带内驻留不隐（40 §一 C5）：活动锚后指针入带驻留 → 足步 150 帧
/// （2.5s > 2.0）→ 仍可见（T7 门禁——悬停中不进全隐，与官方一致：指示条
/// 显示动画完成后光标停在任一条上官方就不自动隐藏，ScrollView.cpp
/// L766-781 / ScrollViewer_Partial.cpp L14722-14737）。
///
/// **T4 预期绿注记（白得）**：现役无 2s 全隐路径，「不隐」恒真——本条
/// 写入即绿；判别力随 T5 激活：三态机若漏 T7 指针门禁（悬停中照走全隐
/// ），150 帧后 thumb 列透明 → 红。可见形态注（出入申报①）：指针驻留
/// 超过 0.4s 按转移表 T2 为 expanded（thin→expanded），本条核心 = 可见
/// 性（不进全隐）非宽档——R−7 列 thin/expanded 双态均覆盖（thin
/// [R−11,R−3] 与 expanded [R−13,R−1] 公共列）。
#[test]
fn c5_dwell_in_band_not_hidden() {
    let mut harness = build_overflow_thin();
    harness.get_by_label("J").click(); // 活动锚（2s 计时起）
    harness.step();
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.right() - 7.0, r.center().y)); // 入带驻留
    harness.step();
    for _ in 0..150 {
        harness.step();
    } // 2.5s > 2.0
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    assert!(
        column_max_alpha(&img, r.right() - 7.0, r.top(), r.bottom()) > 0,
        "带内驻留 2.5s（> 2s）：thumb 列仍可见（T7 门禁——悬停中不进全隐）"
    );
}

/// C6 隐后指针复活（40 §一 C6）：hidden settled → 指针入带 → run 2 帧 →
/// thin 采样在（瞬现无淡入——T1）。前置 = C4 式全隐构造。红类型 = 2s 全
/// 隐缺失（hidden 态不可达——前置锚先行红，root 同 C4；T5 落地后前置过
/// 、复活锚转正）。
#[test]
fn c6_revive_pointer_after_hidden() {
    let mut harness = build_overflow_thin();
    let r = harness.state().inner_rect;
    harness.get_by_label("J").click();
    harness.step();
    for _ in 0..129 {
        harness.step();
    } // 共 132 帧——hidden settled（含 0.083 淡出）
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert_hidden_fully_transparent(&img, r); // ← 红：现役 hidden 不可达（2s 全隐缺失）
    }
    harness.hover_at(pos2(r.right() - 7.0, r.center().y)); // 指针入带（复活通道）
    harness.step();
    harness.step(); // 入带 2 帧
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    assert!(
        column_max_alpha(&img, r.right() - 7.0, r.top(), r.bottom()) > 0,
        "hidden 后指针入带 2 帧：thin 采样在（瞬现无淡入——T1 复活）"
    );
}

/// C7 隐后滚动复活 + 2s 计时重锚（40 §一 C7）：hidden settled → 点击 J →
/// run 2 帧 → thin 采样在；且 2s 计时重锚（C4 式帧步再验一次全隐时刻
/// 重启——复活点击后 120 帧仍可见 / 133 帧 hidden）。
///
/// 驱动适配申报（出入申报②）：首次全隐构造的活动源用 wheel +10（条目未
/// 指定首次活动源）——J 经 scroll_to 后滚出视口（offset 416 = min(rect 底
/// 880 − 视口底 472 + 项距 8, rect 顶 840 − 视口顶 8 − 项距 8)——egui
/// `scroll_area.rs:1238-1239` 对齐缺省分支，实测量；> J 行高 36），二次点击
/// 不可达（interact_rect 被视口 clip 截空）；wheel 小置值保持 J 在视口内
/// （offset 10 < 行高 36，J 中心 y≈12 ∈ 可见区 [8,26]），
/// 条目指定的「点击 J」复活 + 重锚验真照字面执行。前置红形态与 C6 同源
/// （hidden 不可达）。
#[test]
fn c7_revive_scroll_after_hidden_reanchor() {
    let mut harness = build_overflow_thin();
    let r = harness.state().inner_rect;
    wheel_scroll(&mut harness, 10.0); // 首活动锚（offset 10——J 仍可点）
    for _ in 0..132 {
        harness.step();
    } // 2.2s——hidden settled
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert_hidden_fully_transparent(&img, r); // ← 红：现役 hidden 不可达（2s 全隐缺失）
    }
    harness.get_by_label("J").click(); // 复活点击（滚动活动——T1 通道）
    harness.step(); // 点击 3 帧（≥ run 2 帧）
    harness.step();
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert!(
            column_max_alpha(&img, r.right() - 7.0, r.top(), r.bottom()) > 0,
            "hidden 后点击 J：thin 采样在（滚动复活——瞬现）"
        );
    }
    for _ in 0..116 {
        harness.step();
    } // 距复活点击共 120 帧（计时锚落点击释放帧，距锚 117 帧 ≈ 1.95s < 2.0——重锚计时中）
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert!(
            column_max_alpha(&img, r.right() - 7.0, r.top(), r.bottom()) > 0,
            "复活点击后 120 帧：仍可见（2s 计时重锚——未到点）"
        );
    }
    for _ in 0..13 {
        harness.step();
    } // 距复活点击共 133 帧（距锚 130 帧 ≈ 2.17s > 2.083——重锚到点）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    assert_hidden_fully_transparent(&img, r);
}

/// D1 拖动写回精确（40 §一 D1）：300 视口载体按住 thumb 中心向下拖 92px
/// （travel 184 ↔ offset 600——grab 居中：grab = 46）→ 写回帧起 2 步内
/// `clamped_offset().y` == 300 ±0.5（new_pos = 92 → 92/184×600 = 300）。
/// 红类型 = 拖动无写回（条带 interact 现 hover-only——按下/拖动不产生
/// pending 写回，offset 恒 0）。
#[test]
fn d1_drag_writeback_precise() {
    let mut harness = build_d_thin();
    let r = harness.state().inner_rect;
    let top = r.top();
    // offset 0 → thumb_pos 0 → thumb 占旅行区 [top+12, top+104]，中心
    // travel_y 46（abs top+58）；x = R−7（thin/expanded 公共列）
    harness.drag_at(pos2(r.right() - 7.0, top + 58.0)); // 按下（grab = 46）
    harness.step(); // 按下帧
    harness.hover_at(pos2(r.right() - 7.0, top + 150.0)); // 下拖 92px（travel_y 46→138）
    harness.step(); // 移动帧（T5：命中分流 → pending(target 300)）
    harness.step(); // 写回帧（闭包尾 scroll_to_rect_animation none()）
    harness.step(); // 次帧（「写回帧起 2 步内」读数）
    let off = harness.state().offset_y;
    assert!(
        (off - 300.0).abs() <= 0.5,
        "拖动写回精确：thumb 中心下拖 92px → offset 300 ±0.5（grab 居中 remap），实测 {off}"
    );
}

/// D2 拖动直动无插值尾（40 §一 D2）：D1 写回帧的次帧 offset 即 == 300
/// ±0.5（`ScrollAnimation::none()` 无动画收敛期——直动；前提 = 无在飞
/// 点击滑行动画，D1 序列无前置点击不触发）。红类型 = 拖动无写回（同
/// D1——次帧锚即红）。T5 判别差分：若写回误用 default() 滑行，次帧值在
/// 插值中途 ≠ 300 ±0.5 → 红（直动判别面）。
#[test]
fn d2_drag_direct_next_frame() {
    let mut harness = build_d_thin();
    let r = harness.state().inner_rect;
    let top = r.top();
    harness.drag_at(pos2(r.right() - 7.0, top + 58.0)); // 按下（grab = 46）
    harness.step();
    harness.hover_at(pos2(r.right() - 7.0, top + 150.0)); // 下拖 92px
    harness.step(); // 移动帧
    harness.step(); // 写回帧
    harness.step(); // 写回次帧（直动锚——none() 次帧已到位）
    let off = harness.state().offset_y;
    assert!(
        (off - 300.0).abs() <= 0.5,
        "拖动直动：写回次帧 offset 即 == 300 ±0.5（none() 无插值尾），实测 {off}"
    );
    harness.step(); // 再 1 帧——直动维持（无收敛尾漂移）
    let off2 = harness.state().offset_y;
    assert!(
        (off2 - 300.0).abs() <= 0.5,
        "拖动直动维持：次帧+1 仍 == 300 ±0.5（无收敛尾），实测 {off2}"
    );
}

/// D3 拖动 grab 保形（40 §一 D3）：按住 thumb 顶下 10px 处（grab = 10）
/// 拖至 thumb 顶对齐旅行区顶 → offset == 0 ±0.5（grab 偏移参与换算——
/// 无 grab 直映射时 pointer travel_y 10 → offset ≈ 32.6 ≠ 0）。载体初值
/// offset 300（wheel 程序置值——出入申报③：初值 0 时本条为恒真零行程，
/// grab 判别力需非零初值；条目未规定初值）。红类型 = 拖动无写回（同
/// D1——offset 恒 300）。
#[test]
fn d3_drag_grab_offset_preserved() {
    let mut harness = build_d_thin();
    wheel_scroll(&mut harness, 300.0); // 初值 offset 300 → thumb 占旅行区 [92, 184]
    let r = harness.state().inner_rect;
    let top = r.top();
    // 按 thumb 顶下 10px：travel_y 102（abs top+114）→ grab = 102 − 92 = 10
    harness.drag_at(pos2(r.right() - 7.0, top + 114.0));
    harness.step(); // 按下帧
    // 拖至 thumb 顶对齐旅行区顶：new_pos = pointer_travel_y − grab = 0
    // → pointer travel_y = grab = 10（abs top+22）——上拖 92px
    harness.hover_at(pos2(r.right() - 7.0, top + 22.0));
    harness.step(); // 移动帧
    harness.step(); // 写回帧
    harness.step(); // 次帧
    let off = harness.state().offset_y;
    assert!(
        (off - 0.0).abs() <= 0.5,
        "grab 保形：pointer 至 travel_y=grab 处 → thumb 顶贴旅行区顶 → offset 0 ±0.5，实测 {off}"
    );
}

/// D4 轨道 Large ±page（40 §一 D4）：offset=0 点击 thumb 下轨道 → settled
/// 300 ±0.5（+viewport）；再点 → 600（clamp = max_offset）；点击 thumb 上
/// 轨道 → settled 300（−viewport）。点击位取旅行区极限外的恒上/恒下带区
/// （thumb 旅行区 [top+12, top+196]、恒上带 [top+12, top+104] 中点 58 /
/// 恒下带 [top+196, top+288] 中点 242——本序列三次点击时点击位都在 thumb
/// 外：offset 0 / 300 点下方、offset 600 点上方，无拖动歧义）。红类型 =
/// 点击无写回（hover-only
/// 无命中分流——offset 恒 0，首锚即红）。
#[test]
fn d4_track_click_large_page() {
    let mut harness = build_d_thin();
    let r = harness.state().inner_rect;
    let top = r.top();
    let below = pos2(r.right() - 7.0, top + 242.0); // 恒下带区中点（thumb 下方）
    let above = pos2(r.right() - 7.0, top + 58.0); // 恒上带区中点（thumb 上方）
    harness.drag_at(below);
    harness.step(); // 按下帧（T5：Large + → target 300）
    harness.drop_at(below);
    harness.step(); // 释放帧
    for _ in 0..24 {
        harness.step();
    } // settled（≥22 帧——40 §0 点击判据；default() 滑行 0.3s 上限内收敛）
    let off = harness.state().offset_y;
    assert!(
        (off - 300.0).abs() <= 0.5,
        "轨道 Large +：offset 0 点击 thumb 下轨道 → settled 300 ±0.5（+viewport），实测 {off}"
    );
    harness.drag_at(below);
    harness.step();
    harness.drop_at(below);
    harness.step();
    for _ in 0..24 {
        harness.step();
    }
    let off2 = harness.state().offset_y;
    assert!(
        (off2 - 600.0).abs() <= 0.5,
        "轨道 Large + 再点：offset 300 → settled 600 ±0.5（clamp = max_offset），实测 {off2}"
    );
    harness.drag_at(above);
    harness.step();
    harness.drop_at(above);
    harness.step();
    for _ in 0..24 {
        harness.step();
    }
    let off3 = harness.state().offset_y;
    assert!(
        (off3 - 300.0).abs() <= 0.5,
        "轨道 Large −：offset 600 点击 thumb 上轨道 → settled 300 ±0.5（−viewport），实测 {off3}"
    );
}

/// D5 轨道按住重复（40 §一 D5）：按住 thumb 下轨道 11 帧（按下帧 F0 首发
/// 即时 + 0.05/0.10/0.15 三 tick 落 F3/F6/F9——tick 时序锚 50ms = 3 帧）
/// → 释放后足步 ≥22 帧 settled → offset == 600 ±0.5（首发 + 3 tick 累进
/// 末跳钳 max）。释放帧 default() 滑行未收敛——值断言后置 settled（
/// r1-I2 同源教训）。红类型 = 按住不重复（无写回——offset 恒 0）。
#[test]
fn d5_track_hold_repeat() {
    let mut harness = build_d_thin();
    let r = harness.state().inner_rect;
    let below = pos2(r.right() - 7.0, r.top() + 242.0);
    harness.drag_at(below); // F0 按下（首发即时 +300）
    harness.step();
    for _ in 0..10 {
        harness.step();
    } // F1..F10——按住共 11 帧（tick @ F3/F6/F9）
    harness.drop_at(below); // F11 释放
    harness.step();
    for _ in 0..24 {
        harness.step();
    } // settled ≥22 帧（释放帧滑行收敛）
    let off = harness.state().offset_y;
    assert!(
        (off - 600.0).abs() <= 0.5,
        "轨道按住重复：按住 11 帧（首发 + 3×50ms tick）→ 累进钳 max 600 ±0.5（settled），实测 {off}"
    );
}

/// D6 箭头 Small（40 §一 D6）：offset=300 点击 Decrease 箭头 → settled
/// 262.5 ±0.5（300 − max(1, 300/8) = 300 − 37.5）；offset=0 点击 → 0
/// （钳 0 无越界）。红类型 = 点击无写回（首锚红——offset 恒 300）。
#[test]
fn d6_arrow_click_small_change() {
    let mut harness = build_d_thin();
    wheel_scroll(&mut harness, 300.0); // 初值 offset 300
    let r = harness.state().inner_rect;
    let dec = pos2(r.right() - 7.0, r.top() + 6.0); // Decrease 箭头 12×12 中心
    harness.drag_at(dec);
    harness.step();
    harness.drop_at(dec);
    harness.step();
    for _ in 0..24 {
        harness.step();
    } // settled
    let off = harness.state().offset_y;
    assert!(
        (off - 262.5).abs() <= 0.5,
        "箭头 Small −：offset 300 点击 Decrease → settled 262.5 ±0.5（300 − 37.5），实测 {off}"
    );
    // offset=0 点击 → 钳 0 无越界（fresh 载体——不复用 D6 前半终态）
    let mut h0 = build_d_thin();
    let r0 = h0.state().inner_rect;
    let dec0 = pos2(r0.right() - 7.0, r0.top() + 6.0);
    h0.drag_at(dec0);
    h0.step();
    h0.drop_at(dec0);
    h0.step();
    for _ in 0..24 {
        h0.step();
    }
    let off0 = h0.state().offset_y;
    assert!(
        (off0 - 0.0).abs() <= 0.5,
        "箭头 Small 钳 0：offset 0 点击 Decrease → 0（clamp 无越界），实测 {off0}"
    );
}

/// D7 箭头按住重复（40 §一 D7）：按住 Increase 箭头 11 帧（首发 + 3×50ms
/// tick——D5 同帧数锚）→ 释放后足步 ≥22 帧 settled → offset == 150 ±0.5
/// （4×37.5 = 首发 + 3 tick 累进；释放帧不断值——同 D5，r1-I2）。红类型
/// = 按住不重复（无写回——offset 恒 0）。
#[test]
fn d7_arrow_hold_repeat() {
    let mut harness = build_d_thin();
    let r = harness.state().inner_rect;
    let inc = pos2(r.right() - 7.0, r.top() + 294.0); // Increase 箭头中心（bottom−6 = top+294）
    harness.drag_at(inc); // F0 按下（首发 +37.5）
    harness.step();
    for _ in 0..10 {
        harness.step();
    } // 按住共 11 帧（tick @ F3/F6/F9）
    harness.drop_at(inc);
    harness.step();
    for _ in 0..24 {
        harness.step();
    } // settled
    let off = harness.state().offset_y;
    assert!(
        (off - 150.0).abs() <= 0.5,
        "箭头按住重复：按住 11 帧 → 4×37.5 = 150 ±0.5（settled），实测 {off}"
    );
}

/// D8 端部精确钳制（40 §一 D8）：offset=600 再点 Increase / 下轨道 → 恒
/// 600（目标制端部钳）。
///
/// **判别力注记**：写回端部目标回绕小值（settled < 600）→ 红。写端漏钳
/// 一种 bug 本断言不红——egui 读端 `clamped_offset` 钳回边界 + rubber-band
/// 弹簧回边，漏钳目标的 settled 读值恒 600。第二段点击位 top+242 在
/// offset 600 时落在 thumb rect [top+196, top+288] 内，实际走的是「按在
/// thumb 上不移动」通道（同值 600 断言两条路由都过）；下轨道在最大端的
/// 语义未在此真实执行（对向由 D4 第三段、端部 Increase 由本条第一段承载）。
#[test]
fn d8_end_clamp_precise() {
    let mut harness = build_d_thin();
    wheel_scroll(&mut harness, 600.0); // 置值 max_offset 600（Wheel 源单帧精确）
    let off0 = harness.state().offset_y;
    assert!(
        (off0 - 600.0).abs() <= 0.5,
        "前置：wheel 置值 offset = max 600 ±0.5，实测 {off0}"
    );
    let r = harness.state().inner_rect;
    let inc = pos2(r.right() - 7.0, r.top() + 294.0);
    harness.drag_at(inc);
    harness.step();
    harness.drop_at(inc);
    harness.step();
    for _ in 0..24 {
        harness.step();
    }
    let off = harness.state().offset_y;
    assert!(
        (off - 600.0).abs() <= 0.5,
        "端部钳制：offset 600 点 Increase → 恒 600 ±0.5（无越界回摆），实测 {off}"
    );
    let below = pos2(r.right() - 7.0, r.top() + 242.0);
    harness.drag_at(below);
    harness.step();
    harness.drop_at(below);
    harness.step();
    for _ in 0..24 {
        harness.step();
    }
    let off2 = harness.state().offset_y;
    assert!(
        (off2 - 600.0).abs() <= 0.5,
        "端部钳制：offset 600 点下轨道 → 恒 600 ±0.5，实测 {off2}"
    );
}

/// F1 箭头 hover 底（40 §一 F1）：expanded 态 hover Increase 箭头 → 箭头
/// 底采样点 = `scrollbar_button_hover_bg` ±1（采样点 = 箭头 rect 左缘内
/// 1px、纵向居中——§0 采样点表，x=1 避字形）。红类型 = 悬停无色档（箭头
/// 集成态恒 rest 档——hovered/pressed 色档 T5 接线后才有；rest 底 = 轨道
/// 露出 #2C2C2C ≠ hover 底 #383838）。
#[test]
fn f1_arrow_hover_bg() {
    let mut harness = build_expanded_settled();
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.right() - 7.0, r.bottom() - 6.0)); // Increase 箭头中心
    for _ in 0..4 {
        harness.step();
    } // hover 落定
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let px = pixel_at(&img, r.right() - 12.0, r.bottom() - 6.0);
    assert_color_close(
        px,
        egui_fluent2::DARK.scrollbar_button_hover_bg,
        "F1 hover 底采样点（Increase 箭头）",
    );
}

/// F2 箭头 pressed 底（40 §一 F2）：按住 Increase 箭头 → 底采样点 =
/// `scrollbar_fg` ±1（pressed 底 = fg 槽直填）。红类型 = 按压无色档（恒
/// rest 档——rest 底 #2C2C2C ≠ pressed 底 #98999A）。按住不释放
/// （drag_at 无 drop——pressed 保持，10-ui §9 按住保持语义）。
#[test]
fn f2_arrow_pressed_bg() {
    let mut harness = build_expanded_settled();
    let r = harness.state().inner_rect;
    harness.drag_at(pos2(r.right() - 7.0, r.bottom() - 6.0)); // 按住 Increase（不释放）
    for _ in 0..4 {
        harness.step();
    } // pressed 落定
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let px = pixel_at(&img, r.right() - 12.0, r.bottom() - 6.0);
    assert_color_close(
        px,
        egui_fluent2::DARK.scrollbar_fg,
        "F2 pressed 底采样点（Increase 箭头——fg 槽直填）",
    );
}

/// G2 子节点缺位（40 §一 G2）：同 G1 载体（溢出 + Auto）树内条带 rect
/// 范围无 Role::Button 节点（箭头/thumb 不注册——官方 Raw 直译；判别面 =
/// 命中带 [R−16, R] × 视口全高与 Button 节点 rect 相交滤空）。
///
/// **T4 预期绿注记（静态恒真——50-plan §4 T4 预判）**：箭头渲染面 T2 已
/// 在但不注册 a11y 子节点——本条写入即绿；T5 落地后复核判别力不破：箭头
/// 交互接线若误注册 Role::Button 子节点（「可点击即注册」家族惯例的官方
/// 反例——官方箭头不进 Tab 链不注册），band 相交滤非空 → 红。
#[test]
fn g2_no_button_nodes_in_band() {
    let harness = build_overflow_thin();
    let r = harness.state().inner_rect;
    let band = Rect::from_min_max(
        pos2(r.right() - 16.0, r.top()), // 命中带 [R−16, R] × 视口全高
        pos2(r.right(), r.bottom()),
    );
    let buttons_in_band = harness
        .query_all_by_role(Role::Button)
        .filter(|n| n.rect().intersects(band))
        .count();
    assert_eq!(
        buttons_in_band, 0,
        "条带 rect 范围无 Role::Button 节点（箭头/thumb 不注册子节点——官方 Raw 直译）"
    );
}

// ---------------------------------------------------------------------------
// 红形态注（T4 存证口径——50-plan §3「红的验证」，实测 red-t4.log 归类：
// 32 测试 = 15 现役 + 17 新增；18 passed / 14 failed——14 红全数预期、
// 3 预期绿（c5/d8/g2）+ 15 现役逐名绿，编译期零错、零假红（无夹具/
// 编译级红），失败全数运行时断言锚）：
// - 帧界缺失 2（c2/c3）：c2 红 = 第 23 帧锚 R−12 列 α 255 ≠ 0（悬停即
//   展开——0.4s 延迟缺失）；c3 红 = 第 29 帧锚 R−12 列 α 0（离带即收——
//   0.5s 延迟缺失）；
// - 全隐缺失 3（c4/c6/c7）：三红同锚 = hidden 判别首列（thumb 列 R−7）
//   α 255 ≠ 0——c4 直接红（2s 到点仍 thin）；c6/c7 前置锚红（hidden 态
//   不可达，root 同为 2s 全隐缺失）；
// - 写回通道缺失 7（d1-d7）：d1/d2 实测 0 ≠ 300（拖动无写回）；d3 实测
//   300 ≠ 0（同上——初值 300 置值通道工作正常反证 wheel 精确性）；d4/d5/
//   d7 实测 0（点击/按住无写回）；d6 实测 300 ≠ 262.5（点击无写回）；
// - 色档缺失 2（f1/f2）：f1 红 = hover 底采样点 R 通道 44（#2C2C2C rest
//   轨道）≠ 56（#383838 hover 底）；f2 红 = 采样点 α=0（按压期 hover 孤
//   立致 expanded 回落 thin——机制见节头注，root = 条带 interact 未升级
//   click|drag）。
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 快照矩阵（40 §二——T3 静态域 2 张：S1/S7 已落；S2-S6 行为域 5 张 T6
// 已落（本节后半）；S8/S9 light 归 T7，命名 sv-{theme}-{构造}）。多快照
// RENDER_LOCK 串行家规
// （wgpu 头less 设备并行创建驱动级崩溃——同上锁，pips 快照节同款）；
// 基线兜底内置字体链入库 tests/snapshots（默认模式——快照字体纪律；
// 基线路由经 common::snapshot_opts 唯一取数点，行为断言 harness 不换
// 装、不取数——10-mechanics §6，快照载体故独立建）。内置字体链下箭头
// 字形为替换形——快照判位置与占位不判字形形状（40 §二注；
// allow_missing_glyphs 沿现役纪律）。
// ---------------------------------------------------------------------------

/// 快照载体（S1/S7 基座——40 §二表行：纵向 900 溢出载体 + disabled
/// 参数承载 S7 容器停用通道，与断言夹具 build_sv 逐项同构——全参
/// builder + disabled 分支 + 合成光标关停 + 透明底还原 + 帧步钉死 +
/// 内容闭包同源 render_contents，差异恰两项（pips T3 先例口径）=
/// 快照管线换装 `with_options(common::snapshot_opts())` + context_setup
/// 走 `common::context_setup`：兜底模式 context_setup 即 install_styles
/// 同义——像素与断言夹具零差；系统模式装系统字体比本地基线——基线
/// 跟实际装载的字体源走，两套基线永不混比）。theme 参数承载 S8/S9
/// light 换装——T7 起参数化，dark 调用点显式传 `Theme::Dark`（pips
/// build_snapshot(theme, …) 先例同法；基线兜底内置字体链与主题无涉）。
fn build_snapshot(
    theme: Theme,
    content_height: f32,
    visibility: Option<ScrollViewerScrollBarVisibility>,
    disabled: bool,
) -> egui_kittest::Harness<'static, SvState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规——白三角不入图）
        .with_step_dt(1.0 / 60.0) // 帧步钉死（40 §0——与断言夹具同源）
        .with_theme(theme)
        .with_size(Vec2::new(360.0, 480.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(move |ctx| {
            common::context_setup(ctx);
            // 透明底还原（40 §0——渲染底回落 LoadOp::Clear(TRANSPARENT)，
            // S 系快照透明底夹具自洽；light 档同法——pips build_snapshot）
            ctx.style_mut_of(theme, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut SvState| {
                // 容器 disabled 走框架通道（ui.disable() → painter
                // multiply_opacity(disabled_alpha) 单重弱化——与 F4
                // 载体同源）
                if state.disabled {
                    ui.disable();
                }
                let content_height = state.content_height;
                let draw = |ui: &mut egui::Ui| render_contents(ui, content_height);
                let out = match state.visibility {
                    None => ScrollViewer::new().auto_shrink(false).show(ui, draw),
                    Some(v) => ScrollViewer::new()
                        .auto_shrink(false)
                        .scroll_bar_visibility(v)
                        .show(ui, draw),
                };
                state.vbar_present = out.vbar.is_some();
                state.offset_y = out.state.clamped_offset().y;
                state.inner_rect = out.inner_rect;
            },
            SvState {
                content_height,
                visibility,
                disabled,
                ..Default::default()
            },
        )
}

/// S1 `sv-dark-v-thin`（40 §二表逐字）：纵向 900/300 载体 run 2 帧
/// （初始 thin）直拍。覆盖面：thin 8px 形态 / 无轨道无箭头 / thumb
/// 圆角 3（读图 R1 细形态、R4 对比可辨、R5 中性色面——像素面归本
/// 快照回归）。帧序操作化 = step ×2（与断言夹具 build_overflow_thin
/// 同源——C1 时序语义：溢出即现，无滚动活动锚、无指针入带）。
#[test]
fn snapshot_sv_dark_v_thin() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(Theme::Dark, 900.0, None, false);
    harness.step();
    harness.step();
    harness.snapshot("sv-dark-v-thin");
}

/// S7 `sv-dark-v-disabled`（40 §二表构造列逐字——溢出载体容器 disabled
/// 直拍；帧序操作化 = run 2 帧，F4 同源载体）。覆盖面：禁用零条像素——
/// thin 态 thumb 禁用不画（官方 thumb 模板 Disabled 态把 thumb 淡到不可
/// 见；判据随 overall-r1 I2 改，主控裁定贴官方），本张是「禁用稳态整条
/// 不可见」的回归面（像素漂移归快照回归）。
///
/// 「禁用 + 展开」的过渡形态（轨道与箭头半透明 + 箭头 disabled 槽）只在
/// 禁用后 0.5s 收回序列内存在，静态域构造不出 steady 帧——时间序列归 F5
/// 行为断言（展开 settled 后禁用 → 轨道 α=128 → 中间态 → 全隐）；箭头
/// disabled 前景槽色值由 B5 探针四格锁定（判定序 (T,\*,\*) → `_fg_disabled`
/// #545658）。
#[test]
fn snapshot_sv_dark_v_disabled() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(Theme::Dark, 900.0, None, true);
    harness.step();
    harness.step();
    harness.snapshot("sv-dark-v-disabled");
}

// ---------------------------------------------------------------------------
// 行为域快照 5 张（40 §二 S2-S6——T6）。构造与足步/settled 手法照 T4
// 断言先例（帧界换算核录表 review-code/t4-r1 §2——悬停 settled = 入带
// 帧 + 36 帧锚、全隐 settled = 活动锚 + 132 帧锚、写回直动 = 移动帧 +
// 2 步锚），快照管线换装照 T3 build_snapshot 先例（恰两项差异）。基线
// 兜底内置字体链入库 tests/snapshots；RENDER_LOCK 全程持锁（生成与裸跑
// 同规）；内置字体链下箭头字形为替换形——判位置与占位不判字形形状
// （40 §二注）。
// ---------------------------------------------------------------------------

/// 定尺寸内容闭包（S5/S6 横向/双向载体——`render_contents` 同构：J 触发
/// 行 + 留白占位块；差异 = 块按传入尺寸分配（不取 `available_width`——
/// 横向滚动区内建通道宽度无界，取回值不可依赖）。
/// 留白锚定（S6 首跑红勘误——块缘内缩对双向载体失效：块尺寸超视口时
/// 内缩边落在可见区外，防撞形同虚设）：绘制 = 块 ∩ 可见区（`protect` =
/// 视口尺寸——offset 0 载体内容原点即视口原点）后右、下缘各内缩 20px
/// （`SV_CONTENT_RIGHT_INSET` 语义延展为「20px 留白」——纵条采样列与
/// 横条采样行双向防内容像素撞扫）。J 触发行与 `render_contents` 同源
/// 保留（S5/S6 序列不消费点击——载体结构一致性）。
fn render_contents_sized(
    ui: &mut egui::Ui,
    content_width: f32,
    content_height: f32,
    protect: Vec2,
) {
    let origin = ui.min_rect().min; // 内容原点（offset 0 载体 = 视口原点）
    let j = ui.button("J");
    if j.clicked() {
        ui.scroll_to_rect_animation(
            Rect::from_min_size(pos2(0.0, content_height - 60.0), Vec2::new(120.0, 40.0)),
            None,
            ScrollAnimation::none(),
        );
    }
    let used_above = j.rect.height() + ui.spacing().item_spacing.y;
    let block_h = (content_height - used_above).max(0.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(content_width, block_h), Sense::hover());
    let visible = Rect::from_min_max(origin, origin + protect);
    let paint = rect.intersect(visible);
    let paint = Rect::from_min_max(
        paint.left_top(),
        pos2(
            paint.right() - SV_CONTENT_RIGHT_INSET,
            paint.bottom() - SV_CONTENT_RIGHT_INSET,
        ),
    );
    ui.painter().rect_filled(paint, 0.0, SV_CONTENT_COLOR);
}

/// 快照载体方向（S4/S5/S6——`ScrollViewer` 换向三档）。
#[derive(Clone, Copy)]
enum SvDir {
    /// 纵向（构造默认档）。
    Vertical,
    /// 横向（`ScrollViewer::horizontal`——条带画视口下缘）。
    Horizontal,
    /// 双向（`ScrollViewer::both`——双条各自直绘、在角部互相让位）。
    Both,
}

/// 定尺寸载体的可见区尺寸（窗 360×480 − outer_margin 8×2 = 344×464——
/// `auto_shrink(false)` 钉满视口；`render_contents_sized` 的 `protect`
/// 实参：S5/S6 均默认视口——S4 的 300 钉高载体走 `render_contents` 纵向
/// 通道不经本值）。
const SV_SIZED_VIEWPORT: Vec2 = Vec2::new(344.0, 464.0);

/// 行为域快照载体（S4/S5/S6 基座——与 T3 `build_snapshot` 逐项同构：
/// 钉死面全同（合成光标关停 / 透明底还原 / 帧步 1/60 / Dark / 360×480 /
/// allow_missing_glyphs）+ 换装恰两项差异（`snapshot_opts` +
/// `common::context_setup`）+ 输出面读回同源。扩展三参数：①`dir`——
/// 换向（`horizontal()` / `both()`）；②`content_width`——> 0 走定尺寸
/// 内容 `render_contents_sized`（横向/双向载体），0 = 纵向载体复用
/// `render_contents`；③`max_height`——Some 钉视口高（S4 取 D 组同参 300，
/// 「拖至中部」精确到 D1 探针几何）。参数闭包捕获（全 Copy——`SvState`
/// 只作输出面读回，零新字段；S1/S7 调用面零波及）。
fn build_snapshot_sv(
    dir: SvDir,
    content_width: f32,
    content_height: f32,
    max_height: Option<f32>,
) -> egui_kittest::Harness<'static, SvState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规——白三角不入图）
        .with_step_dt(1.0 / 60.0) // 帧步钉死（40 §0——与断言夹具同源）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(360.0, 480.0))
        .with_options(common::snapshot_opts().clone())
        .with_context_setup(|ctx| {
            common::context_setup(ctx);
            // 透明底还原（40 §0——渲染底回落 LoadOp::Clear(TRANSPARENT)，
            // 与 S 系快照透明底夹具自洽）
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            move |ui, state: &mut SvState| {
                let sized = content_width > 0.0;
                let draw = move |ui: &mut egui::Ui| {
                    if sized {
                        render_contents_sized(ui, content_width, content_height, SV_SIZED_VIEWPORT);
                    } else {
                        render_contents(ui, content_height);
                    }
                };
                let mut sv = ScrollViewer::new().auto_shrink(false);
                sv = match dir {
                    SvDir::Vertical => sv,
                    SvDir::Horizontal => sv.horizontal(),
                    SvDir::Both => sv.both(),
                };
                if let Some(h) = max_height {
                    sv = sv.max_height(h);
                }
                let out = sv.show(ui, draw);
                state.vbar_present = out.vbar.is_some();
                state.offset_y = out.state.clamped_offset().y;
                state.inner_rect = out.inner_rect;
            },
            SvState::default(),
        )
}

/// 横向条箭头判别区最大 α（条带左端 12×12——`arrow_area_max_alpha` 的
/// 轴互换镜像：S5 settled 判据的横条箭头扫描通道；现役断言体不动）。
fn harrow_area_max_alpha(img: &image::RgbaImage, r: Rect) -> u8 {
    let y0 = (r.bottom() - 13.0) as u32;
    let y1 = (r.bottom() - 1.0) as u32;
    (r.left() as u32..(r.left() + 12.0) as u32)
        .flat_map(move |x| (y0..y1).map(move |y| img.get_pixel(x, y).0[3]))
        .max()
        .unwrap_or(0)
}

/// S2 `sv-dark-v-expanded`（40 §二表逐字）：S1 同载体（纵向 900 溢出）入带
/// 悬停足步 settled 直拍。覆盖面：expanded 12px + 轨道 + 双箭头 / EDDB/
/// EDDC 朝向（读图 R1 展开形态、R2 轨道分层、R3 纵向朝向——像素面归本
/// 快照回归）。
/// 足步操作化（40 §0 悬停构造——c2 第 36 帧锚，t4-r1 帧界核录表 c2 收敛
/// 行同参）：建树 2 帧 → hover_at 入带（thumb 列中部 R−7——不在箭头上，
/// 箭头 rest）→ 36 帧（t0 起算 0.5833s ≥ 0.567s = 0.4s dwell + 0.167s
/// 宽插值收敛）→ settled 判据 = A7 双锚（R−12 列 + 顶箭头区非透明）后
/// 直拍。
#[test]
fn snapshot_sv_dark_v_expanded() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(Theme::Dark, 900.0, None, false);
    harness.step();
    harness.step(); // 建树 2 帧（thin 初始——S1 同基座）
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.right() - 7.0, r.center().y)); // 入带（t0 = 0.4s 驻留锚）
    for _ in 0..36 {
        harness.step();
    } // 36 帧（t0 起算 0.5833 ≥ 0.567 收敛——c2 第 36 帧锚）
    {
        let img = harness.render().expect("渲染成功");
        assert!(
            column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()) > 0,
            "settled 判据：R−12 列非透明（expanded 宽 12 在——A7）"
        );
        assert!(
            arrow_area_max_alpha(&img, r) > 0,
            "settled 判据：箭头判别区非透明（双箭头在——A7）"
        );
    }
    harness.snapshot("sv-dark-v-expanded");
}

/// S3 `sv-dark-v-hidden`（40 §二表逐字）：S1 同载体活动锚后足步至 hidden
/// settled 直拍。覆盖面：全隐零条 / 透明底回归面（「全透明」语义由
/// settled 判据 `assert_hidden_fully_transparent` 钉死——thumb 列 + 判别
/// 列 + 箭头区三通道）。
/// 足步操作化（c6 同锚，t4-r1 帧界核录表 c4 hidden 行同参）：建树 2 帧 →
/// 点击 J 触发行（活动锚 t0 = 释放帧——Δoffset 同帧落，指针落点在带外）
/// → 共 132 帧（t ≈ 2.2s > 2.0s + 0.083s——2s 全隐触发 + fade 收敛至零）
/// → hidden settled 直拍。
#[test]
fn snapshot_sv_dark_v_hidden() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(Theme::Dark, 900.0, None, false);
    harness.step();
    harness.step(); // 建树 2 帧（inner_rect 读回有效——S1 同基座）
    let r = harness.state().inner_rect;
    harness.get_by_label("J").click(); // 活动锚（点击 3 事件——Δoffset 落释放帧 t0）
    harness.step(); // 点击 3 帧
    for _ in 0..129 {
        harness.step();
    } // 共 132 帧（t ≈ 2.2 > 2.083——hidden settled，c6 同锚）
    {
        let img = harness.render().expect("渲染成功");
        assert_hidden_fully_transparent(&img, r); // settled 判据（全透明三通道）
    }
    harness.snapshot("sv-dark-v-hidden");
}

/// S4 `sv-dark-v-drag`（40 §二表逐字）：按住 thumb 拖至中部直拍。覆盖面：
/// 拖动态 thumb 位置与拖距方向一致（读图 R4）/ 拖动中条保持显示（T7
/// 门禁在图）/ grab 保形 + `none()` 直动（写回通道的视觉面——D1/D2 断言
/// 的同通道快照）。
/// 载体与拖距操作化（申报：表行未指定视口高——取 D 组同参 `max_height(
/// 300)` 钉视口 344×300，「中部」= offset 300 = max_offset 600 之半精确
/// 落位；grab 算术照 D1 同参：按 thumb 中心 travel 46（grab = 46）→ 下
/// 拖 92px → travel 138 → new_pos 92 → offset = 92/184×600 = 300）。
/// 直拍时机（申报）：移动帧 + 写回 + 次帧后直拍（按下帧起共 4 帧 < 24 帧
/// dwell 界——官方 T8「thin 态按下即拖不立即展开」过渡形态直译，指针按
/// 住不释放（无 drop_at）——grab 保形与 T7 拖动保显在图。
#[test]
fn snapshot_sv_dark_v_drag() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot_sv(SvDir::Vertical, 0.0, 900.0, Some(300.0));
    harness.step();
    harness.step(); // 建树 2 帧（thin 初始）
    let r = harness.state().inner_rect;
    let top = r.top();
    harness.drag_at(pos2(r.right() - 7.0, top + 58.0)); // 按下 thumb 中心（grab = 46——D1 同参）
    harness.step(); // 按下帧
    harness.hover_at(pos2(r.right() - 7.0, top + 150.0)); // 下拖 92px（travel 46→138）
    harness.step(); // 移动帧（命中分流 thumb 拖动 → pending target 300）
    harness.step(); // 写回帧（闭包尾 scroll_to none()）
    harness.step(); // 次帧（直动到位——D2 同锚）
    let off = harness.state().offset_y;
    assert!(
        (off - 300.0).abs() <= 0.5,
        "settled 判据：拖至中部 offset == 300 ±0.5（grab 居中 remap + none() 直动），实测 {off}"
    );
    harness.snapshot("sv-dark-v-drag"); // 按住中直拍（grab 保形 + T7 保显在图）
}

/// S5 `sv-dark-h-expanded`（40 §二表逐字）：横向载体（宽内容）入带悬停
/// settled 直拍。覆盖面：横向几何 / EDD9（左）/ EDDA（右）朝向 / 下缘
/// 条带（读图 R3 横向朝向 / R4）。
/// 载体申报：表行未指定内容尺寸——取 900×300（宽 900 > 视口 344 溢出
/// → max_offset_x 556；高 300 < 视口高 464 纵向零溢出零条——横向单轴
/// 形态纯净）。
/// 足步操作化（c2 第 36 帧锚同参）：建树 2 帧 → hover_at 入横带（下缘
/// 条带中部 B−7 行、视口横向中点——不在左右箭头上，rest）→ 36 帧 settled
/// → 判据 = A7 轴互换镜像（B−12 行 + 左箭头区非透明）后直拍。
#[test]
fn snapshot_sv_dark_h_expanded() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot_sv(SvDir::Horizontal, 900.0, 300.0, None);
    harness.step();
    harness.step(); // 建树 2 帧（thin 初始）
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.center().x, r.bottom() - 7.0)); // 入横带（t0 = 0.4s 驻留锚）
    for _ in 0..36 {
        harness.step();
    } // 36 帧 settled（c2 第 36 帧锚同参）
    {
        let img = harness.render().expect("渲染成功");
        assert!(
            row_max_alpha(&img, r.bottom() - 12.0, r.left(), r.right()) > 0,
            "settled 判据：B−12 行非透明（横向 expanded 轨道在——A7 镜像）"
        );
        assert!(
            harrow_area_max_alpha(&img, r) > 0,
            "settled 判据：左箭头判别区非透明（EDD9 位在——A7 镜像）"
        );
    }
    harness.snapshot("sv-dark-h-expanded");
}

/// S6 `sv-dark-both-expanded`（40 §二表逐字）：双向载体双带同悬停（悬停
/// 纵带）settled 直拍——M4 per-bar 裁定落地张：纵 expanded 横 thin（官方
/// 两 ScrollBar 独立 VisualState 形态首证；读图 R8 角部让位形态——两条
/// 在角部各被另一条的占位带截短，角格零像素；让位几何断言归 J2）。
/// 载体申报：表行未指定载体尺寸——取 900×900（视口 344×464 双轴溢出，
/// 双条共存；无活动锚——last_scroll_at 无锚 2s 计时不起，双条恒可见）。
/// 足步操作化（c2 第 36 帧锚同参）：建树 2 帧 → hover_at 单轴入纵带
/// （R−7 列、视口纵向中点——横带 y 区 [B−16, B] 外，横条零驻留锚）→
/// 36 帧 settled → 判据四锚：纵 R−12 列 + 顶箭头区非透明（纵 expanded）
/// ∧ 横 B−12 行（x ≤ R−16——采样止于纵条列之前）透明（横未 expanded）∧
/// 横 B−7 行 thumb 段非透明（横 thin 在——双条独立态同图）→ 直拍。
#[test]
fn snapshot_sv_dark_both_expanded() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot_sv(SvDir::Both, 900.0, 900.0, None);
    harness.step();
    harness.step(); // 建树 2 帧（双 thin 初始）
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.right() - 7.0, r.center().y)); // 单轴悬停纵带（横带 y 区外）
    for _ in 0..36 {
        harness.step();
    } // 36 帧 settled（纵 expanded——横无驻留锚保持 thin）
    {
        let img = harness.render().expect("渲染成功");
        assert!(
            column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()) > 0,
            "settled 判据：纵 R−12 列非透明（纵 expanded——per-bar 独立态）"
        );
        assert!(
            arrow_area_max_alpha(&img, r) > 0,
            "settled 判据：纵顶箭头区非透明（EDDB 位在）"
        );
        assert_eq!(
            row_max_alpha(&img, r.bottom() - 12.0, r.left(), r.right() - 16.0),
            0,
            "settled 判据：横 B−12 行透明（横未 expanded——thin 无轨道；采样止于 R−16 纵条列之前）"
        );
        assert!(
            row_max_alpha(&img, r.bottom() - 7.0, r.left(), r.left() + 30.0) > 0,
            "settled 判据：横 B−7 行 thumb 段非透明（横 thin 在——双条共存）"
        );
    }
    harness.snapshot("sv-dark-both-expanded");
}

// ---------------------------------------------------------------------------
// 红形态注（T1 存证口径——50-plan §3「红的验证」，实测 red-t1.log 归类：
// 35 编译错，warning 0，全部功能缺失级，零假红零行为级）：
// - E0432 ×1：use 行 `ScrollViewer` / `ScrollViewerScrollBarVisibility`
//   / `scroll_viewer` 三公开名 unresolved imports（公开函数与类型不存在
//   级——集成载体缺失随此吸收：ScrollViewer::new()/show() 调用面、
//   SvState.visibility 字段类型在错误恢复中并入同源，不重复计数）；
// - E0425 ×21：B1 17 常量 + B3 4 码位 not found（常量不存在级）；
// - E0609 ×13：B2 五槽十值（10）+ A6/C1/F4 采样比对源 DARK.scrollbar_fg
//   （3——字段不存在级，探针比对源同缺）；
// - 首跑 E0277 ×1（egui::Rect 不实现 Default——SvState derive 撞夹具
//   缺陷）已按「编译错在非新件面 = 假红先修测试」勘误：手写 Default +
//   Rect::NOTHING，重跑后归零（勘误过程见 SvState doc 注）；
// - 编译失败使 scroll_viewer 测试 target 全红（与 pips T1「19 编译级
//   红」同型——集成断言体在编译期不可达，T2 落地后随 target 转绿逐一
//   兑现）；现役 47 targets 保持绿（红随载体补的 pips 同构验证点）。

// ---------------------------------------------------------------------------
// T7 light 快照与断言（50-plan §4 T7——阶段三收口域）：S8/S9 快照 2 张
// + light 断言复跑 3 条（C1/E2 light 载体复跑 + B2 light 五槽 harness
// 载体）。
//
// **0 新断言行申报**（40 §五分工表第 1 层行——T7 不在承载列，前任核结
// 论照录）：40 §一 B2/C1/E2 三行均已 T1 承载（十值常量锚 + dark 载体
// 采样面），T7 落的 3 条函数是**既有条目的 light 面执行**——pips I5
// 「复跑非新功能」同语义（pips 的 I5 行本身写明 light harness 复跑，
// T7 时点落地；本件 40 §一无 light 专行，复跑面由 50-plan §0 阶段三
// 「light harness 断言复跑——有执行面」承载）。值前置来源 = 40 §一 B2
// 行 LIGHT 列逐字 == src/palette.rs LIGHT 五槽（#8D8D8D / #616161 /
// #AEAEAE / #F9F9F9 / #F0F0F0）。
//
// 落法（pips T7 先例同型）：①快照面 = build_snapshot 起参数化 theme
// （dark 调用点 4 处机械改写显式传 `Theme::Dark`——零语义变化）；②行
// 为断言 harness 「不换装、不取数」家规照旧 → 新增 light 专属夹具
// build_sv_light（与 build_sv 逐行同构仅 theme 换装——pips
// build_thin_light 同法），不扩 build_sv 参数（现役 37 条调用面零波及）。
// ---------------------------------------------------------------------------

/// light 行为夹具（C1/E2/B2 light 复跑载体——与 build_sv 逐行同构仅
/// theme 换装：`Theme::Light` + `style_mut_of(Theme::Light, …)` 透明底
/// 还原；行为断言 harness 不换装、不取数——无 with_options，setup 即
/// install_styles，pips build_thin_light 同法）。
fn build_sv_light(
    content_height: f32,
    visibility: Option<ScrollViewerScrollBarVisibility>,
    disabled: bool,
) -> egui_kittest::Harness<'static, SvState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规）
        .with_step_dt(1.0 / 60.0) // 帧步钉死（40 §0）
        .with_theme(Theme::Light)
        .with_size(Vec2::new(360.0, 480.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原（40 §0——「全透明」扫描语义前提；light 档
            // style_mut_of(Theme::Light, …)——pips 同法）
            ctx.style_mut_of(Theme::Light, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut SvState| {
                // 容器 disabled 走框架通道（ui.disable() → painter
                // multiply_opacity(disabled_alpha) 单重弱化）
                if state.disabled {
                    ui.disable();
                }
                let content_height = state.content_height;
                let draw = |ui: &mut egui::Ui| render_contents(ui, content_height);
                let out = match state.visibility {
                    None => ScrollViewer::new().auto_shrink(false).show(ui, draw),
                    Some(v) => ScrollViewer::new()
                        .auto_shrink(false)
                        .scroll_bar_visibility(v)
                        .show(ui, draw),
                };
                state.vbar_present = out.vbar.is_some();
                state.offset_y = out.state.clamped_offset().y;
                state.inner_rect = out.inner_rect;
            },
            SvState {
                content_height,
                visibility,
                disabled,
                ..Default::default()
            },
        )
}

/// C1 light 载体复跑（40 §一 C1 行——「初始 thin 常备」light 半边；
/// 0 新断言行，见 T7 节头申报）：溢出载体 run 2 帧（无滚动活动、无指针
/// 入带）→ thumb 列采样 = `LIGHT.scrollbar_fg` #8D8D8D ±1。构造与采样
/// 点同 C1 dark 面（R−7 列、视口纵向中部）——仅 theme 换装（pips I5
/// 「通道同 I1/I2，仅 theme 换装」同口径）。
#[test]
fn c1_light_initial_thin_without_activity() {
    let mut harness = build_sv_light(900.0, None, false);
    harness.step();
    harness.step();
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let r = harness.state().inner_rect;
    let px = pixel_at(&img, r.right() - 7.0, r.center().y);
    assert_color_close(
        px,
        egui_fluent2::LIGHT.scrollbar_fg,
        "C1 light thin thumb 列",
    );
}

/// E2 light 载体复跑（40 §一 E2 行——「Visible 无溢出恒现」light 半边；
/// 0 新断言行，见 T7 节头申报）：短内容 + `Visible` → `vbar == Some` ∧
/// thumb 列中部采样色 = `LIGHT.scrollbar_fg` ±1 ∧ 满长锚 = R−7 列
/// [top+12, bottom−13] 连续非透明（列扫描——全色行索引右端 = b−1，
/// 40 §0 约定，E2 dark 面同式）。
#[test]
fn e2_light_visible_no_overflow_full_length() {
    let mut harness = build_sv_light(100.0, Some(ScrollViewerScrollBarVisibility::Visible), false);
    harness.step();
    harness.step();
    assert!(
        harness.state().vbar_present,
        "light Visible 无溢出 → vbar == Some"
    );
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let r = harness.state().inner_rect;
    let mid_px = pixel_at(&img, r.right() - 7.0, r.center().y);
    assert_color_close(
        mid_px,
        egui_fluent2::LIGHT.scrollbar_fg,
        "E2 light 满长 thin thumb 中部色锚",
    );
    let y0 = r.top() + 12.0;
    let y1 = r.bottom() - 12.0 - 1.0; // 全色行索引右端 = b−1（40 §0 约定）
    let all_solid =
        (y0 as u32..=y1 as u32).all(|y| img.get_pixel((r.right() - 7.0) as u32, y).0[3] > 0);
    assert!(
        all_solid,
        "light Visible 满长锚：R−7 列 [top+12, bottom−13] 全色行连续非透明"
    );
}

/// B2 light 五槽 harness 载体（40 §一 B2 行 LIGHT 五槽——常量面已由
/// `b2_palette_five_slots_ten_values` T1 锁定十值（现值锚不动）；本条
/// 锁**集成渲染面的采样面**——pips I5「常量面已锁、本条锁像素采样面」
/// 同分工；0 新断言行，见 T7 节头申报）。
///
/// 落法：一函数三载体序列锁 harness 可达三槽（采样点全部同位复用现役
/// 断言点——零新采样点发明）：
/// - thin thumb 列（C1 同位 R−7, center）= `scrollbar_fg` #8D8D8D；
/// - expanded settled 轨道（F3 同位 R−12, top+6）= `scrollbar_track_bg`
///   #F9F9F9（rest 底色块缺席 → 轨道露出形态，F3 勘正判据同源）；
/// - hover Increase 箭头底（F1 同位 R−12, bottom−6）=
///   `scrollbar_button_hover_bg` #F0F0F0。
///
/// **不可达申报（五槽之余二槽）**：`scrollbar_fg_active` #616161 只挂
/// 箭头 hover/pressed 前景（`arrow_glyph_color` 探针面）——集成层箭头
/// 字形像素抗锯齿混色不可靠采样（F1/F2 只采底不采前景同因），具值面归
/// B5 探针（`&Palette` 参数化——槽引用对任意 palette 恒等）+ S9 快照 +
/// 读图 R6；`scrollbar_fg_disabled` #AEAEAE 只挂箭头 disabled 前景（F4 判据
/// 随 overall-r1 I2 改为「禁用后 thumb 列全透明」后不再有导出式采样面）——
/// 具值面归 B5 探针四格（dark 具值 + `&Palette` 参数化），T7 不重开
/// F4 light 面（0 新断言行约束——重开即新条目）。两槽申报归快照/读图
/// 层覆盖（40 §二 S9 覆盖列「light 轨道/箭头底/前景槽值」）。
#[test]
fn b2_light_slots_harness_colors() {
    // ① thin thumb = scrollbar_fg（C1 light 同载体同位）
    let mut harness = build_sv_light(900.0, None, false);
    harness.step();
    harness.step();
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        let r = harness.state().inner_rect;
        assert_color_close(
            pixel_at(&img, r.right() - 7.0, r.center().y),
            egui_fluent2::LIGHT.scrollbar_fg,
            "B2 light ① thin thumb = scrollbar_fg #8D8D8D",
        );
    }
    // ② expanded settled 轨道 = scrollbar_track_bg（F3 载体同构 light 版
    // ——入带悬停 thumb 列中部（不在箭头上）+ 36 帧收敛锚）
    let mut expanded = build_sv_light(900.0, None, false);
    expanded.step();
    expanded.step();
    let r = expanded.state().inner_rect;
    expanded.hover_at(pos2(r.right() - 7.0, r.center().y));
    for _ in 0..36 {
        expanded.step();
    }
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = expanded.render().expect("渲染成功");
        assert_color_close(
            pixel_at(&img, r.right() - 12.0, r.top() + 6.0),
            egui_fluent2::LIGHT.scrollbar_track_bg,
            "B2 light ② expanded 轨道 = scrollbar_track_bg #F9F9F9",
        );
    }
    // ③ hover Increase 箭头底 = scrollbar_button_hover_bg（F1 序列同构
    // light 版——hover_at 箭头中心 + 4 帧落定）
    expanded.hover_at(pos2(r.right() - 7.0, r.bottom() - 6.0));
    for _ in 0..4 {
        expanded.step();
    }
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = expanded.render().expect("渲染成功");
    assert_color_close(
        pixel_at(&img, r.right() - 12.0, r.bottom() - 6.0),
        egui_fluent2::LIGHT.scrollbar_button_hover_bg,
        "B2 light ③ hover 箭头底 = scrollbar_button_hover_bg #F0F0F0",
    );
}

/// S8 `sv-light-v-thin`（40 §二表逐字——「S1 构造 light harness」）：
/// 纵向 900/300 载体 run 2 帧（初始 thin）直拍，theme 换装
/// `build_snapshot(Theme::Light, …)`。覆盖面：light thumb 槽值（#8D8D8D
/// 灰黑 thumb 形态——读图 R1 细形态 light 半边、R5 对比可辨）。帧序
/// 操作化 = S1 同源 step ×2。
#[test]
fn snapshot_sv_light_v_thin() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(Theme::Light, 900.0, None, false);
    harness.step();
    harness.step();
    harness.snapshot("sv-light-v-thin");
}

/// S9 `sv-light-v-expanded`（40 §二表逐字——「S2 构造 light harness」）：
/// S1 同载体入带悬停足步 settled 直拍，theme 换装。覆盖面：light 轨道
/// （#F9F9F9）/箭头底/前景槽值（读图 R2 轨道分层 light 半边、R3 朝向）。
/// 足步操作化照 T6 S2 手法同参：建树 2 帧 → hover_at 入带（thumb 列
/// 中部 R−7——不在箭头上）→ 36 帧（t=0.5833 ≥ 0.567 收敛）→ settled
/// 判据 = A7 双锚（R−12 列 + 顶箭头区非透明）后直拍。
#[test]
fn snapshot_sv_light_v_expanded() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_snapshot(Theme::Light, 900.0, None, false);
    harness.step();
    harness.step(); // 建树 2 帧（thin 初始——S1 同基座）
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.right() - 7.0, r.center().y)); // 入带（t0 = 0.4s 驻留锚）
    for _ in 0..36 {
        harness.step();
    } // 36 帧（t0 起算 0.5833 ≥ 0.567 收敛——c2 第 36 帧锚同参）
    {
        let img = harness.render().expect("渲染成功");
        assert!(
            column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()) > 0,
            "settled 判据：R−12 列非透明（expanded 宽 12 在——A7）"
        );
        assert!(
            arrow_area_max_alpha(&img, r) > 0,
            "settled 判据：箭头判别区非透明（双箭头在——A7）"
        );
    }
    harness.snapshot("sv-light-v-expanded");
}

// ---------------------------------------------------------------------------
// H 组：默认路径视口（收缩后矩形——t8-r1 C1 修复批；40 §一 H 行）。
//
// 缺陷（t8-r1 C1 根因）：组件曾把 egui `ScrollAreaOutput::inner_rect`
// 直当视口——那是 `begin()` 的申请矩形（egui-0.38.1 `scroll_area.rs:1143`
// 在 `end()` 之前取走）；egui 实际排版用的是 `end()` 按 `auto_shrink`
// 四分支表重算的收缩后矩形（同文件 :1291-1297）：滚动轴内容不足时
// min(申请, 内容)、非滚动轴随内容收缩。`auto_shrink(false)` 钉满轴：
// 滚动轴 = 申请矩形，非滚动轴 = max(申请矩形, 内容)——内容更宽时扩
// 到容下内容；内容不超申请矩形时两矩形恒等——现役夹具（T1~T7 全部
// 钉满且内容不超申请）恰好绕开；默认路径（auto_shrink
// 走 egui 缺省 `Vec2b::TRUE`）下两矩形不等 → 条带绘制 / 命中带 / 溢出
// 判定整体错位：贴宿主边缘而非载体边缘。
//
// 本组三条 = 评审三症状各一条，全部走默认路径（builder 不调
// `auto_shrink`）。内容 = 定尺寸占位块（`allocate_exact_size`——字体
// 无关，断言值是精确几何数）；宿主 = 窗 360×480 − outer_margin 8×2 →
// 可用 rect [8,352]×[8,472]（344×464——夹具常数，断言经 `host` 读回
// 参照，不硬编码窗口绝对坐标）。
//
// H4（本节尾——t8-r2 N4）在三症状断言之外补独立参照：组件视口 == egui
// 实际排版矩形（show 后宿主 ui 读回，不经组件输出）。H1~H3 与 a9 比对
// 的常量和组件算式同出四分支表——egui 升版若改了收缩规则，这份同表拷贝
// 会静默偏离而 H 组照旧全绿；H4 把这道锁补上（十配置含对照三行——钉满 /
// 不收缩形态下两矩形恒等，正是全钉满夹具测不出 C1 的形态）。
// ---------------------------------------------------------------------------

/// H 组状态袋（默认路径载体输出面读回——每帧覆写；构造参数经闭包捕获
/// 不进袋）。
struct SvHState {
    /// 宿主可用 rect（show 前读回——收缩前申请矩形的独立参照）。
    host: Rect,
    /// 内容尺寸（输出面读回）。
    content_size: Vec2,
    /// 视口屏幕 rect（输出面读回——收缩后矩形，条落位基准）。
    inner_rect: Rect,
    /// 横向条带命中带 rect（`hbar.rect()`；条缺席 = `Rect::NOTHING`）。
    hbar_rect: Rect,
    /// 纵向条带命中带 rect（`vbar.rect()`；条缺席 = `Rect::NOTHING`）。
    vbar_rect: Rect,
    /// clamped_offset（写回锚直读——H1 交互同位断言）。
    offset: Vec2,
}

/// 默认路径载体（H 组基座——钉死面与 build_sv 逐项同构：合成光标关停 /
/// 透明底还原 / 帧步 1/60 / Dark / 360×480 / allow_missing_glyphs）。
/// 差异恰两项：①**不调 `auto_shrink`**（走 egui 缺省 `Vec2b::TRUE`——
/// 现役夹具全部钉满，默认路径由本载体承载）；②内容 = 定尺寸占位块
/// （`content` 实参 `allocate_exact_size` 直分配，色 `SV_CONTENT_COLOR`
/// ——字体无关）。`max_width` / `visibility` 为 None 即 builder 不调
/// （egui 内建默认 / 本件默认 Auto 档）。方向复用快照节 `SvDir`。
fn build_default_h(
    dir: SvDir,
    max_width: Option<f32>,
    content: Vec2,
    visibility: Option<ScrollViewerScrollBarVisibility>,
) -> egui_kittest::Harness<'static, SvHState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规）
        .with_step_dt(1.0 / 60.0) // 帧步钉死（40 §0——与断言夹具同源）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(360.0, 480.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原（40 §0——「全透明」扫描语义前提，见文件头）
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            move |ui, state: &mut SvHState| {
                state.host = ui.available_rect_before_wrap();
                let mut sv = ScrollViewer::new(); // 默认 auto_shrink——不调
                sv = match dir {
                    SvDir::Vertical => sv,
                    SvDir::Horizontal => sv.horizontal(),
                    SvDir::Both => sv.both(),
                };
                if let Some(w) = max_width {
                    sv = sv.max_width(w);
                }
                if let Some(v) = visibility {
                    sv = sv.scroll_bar_visibility(v);
                }
                let out = sv.show(ui, |ui| {
                    let (rect, _) = ui.allocate_exact_size(content, Sense::hover());
                    ui.painter().rect_filled(rect, 0.0, SV_CONTENT_COLOR);
                });
                state.content_size = out.content_size;
                state.inner_rect = out.inner_rect;
                state.hbar_rect = out.hbar.as_ref().map_or(Rect::NOTHING, |r| r.rect);
                state.vbar_rect = out.vbar.as_ref().map_or(Rect::NOTHING, |r| r.rect);
                state.offset = out.state.clamped_offset();
            },
            SvHState {
                host: Rect::NOTHING,
                content_size: Vec2::ZERO,
                inner_rect: Rect::NOTHING,
                hbar_rect: Rect::NOTHING,
                vbar_rect: Rect::NOTHING,
                offset: Vec2::ZERO,
            },
        )
}

/// rect 四边 ±0.5 比对（H 组几何断言——收缩后视口与命中带落位；D 组
/// 「状态精确 ±0.5」同容差，四边同时成立）。
fn assert_rect_close(got: Rect, want: Rect, what: &str) {
    assert!(
        (got.left() - want.left()).abs() <= 0.5
            && (got.top() - want.top()).abs() <= 0.5
            && (got.right() - want.right()).abs() <= 0.5
            && (got.bottom() - want.bottom()).abs() <= 0.5,
        "{what}：实测 [{},{}]–[{},{}]（{}×{}），预期 [{},{}]–[{},{}]（{}×{}）",
        got.left(),
        got.top(),
        got.right(),
        got.bottom(),
        got.width(),
        got.height(),
        want.left(),
        want.top(),
        want.right(),
        want.bottom(),
        want.width(),
        want.height(),
    );
}

/// H1 默认横向视口随内容高（40 §一 H 行——t8-r1 症状 1「默认横向
/// 错位」）：默认横向载体（`max_width(340)`、不调 `auto_shrink`）内容
/// 1200×40——横轴溢出、纵轴远小于宿主可用高（缺陷触发条件）。预期：
/// - ① 视口 = 收缩后矩形 340×40 锚宿主左上（横轴 min(340, 1200) /
///   纵轴随内容 40——非申请矩形 340×464）；
/// - ② 命中带贴载体下缘 [L, B−16]–[R, B]（非宿主底缘）；
/// - ③ 绘制同位：thumb 行（B−7）色 = `scrollbar_fg` ±1；宿主底缘带位
///   （宿主底 −7 行）整行透明（错位细条缺席）；
/// - ④ 交互同位：载体 Increase 箭头区（右端 12px）点击 → settled
///   offset_x == 42.5 ±0.5（`small_change(340)` = 340/8）；宿主底缘同列
///   点击（修复前错位带的 Increase 箭头区）→ offset 不变（宿主底缘零
///   交互面）。
///
/// 红形态 = 视口取申请矩形 340×464（① 即红）。
#[test]
fn h1_default_horizontal_viewport_follows_content_height() {
    let mut harness = build_default_h(SvDir::Horizontal, Some(340.0), vec2(1200.0, 40.0), None);
    harness.step();
    harness.step(); // 建树 2 帧（thin 初始——build_overflow_thin 同序）
    let (host, viewport, content) = {
        let s = harness.state();
        (s.host, s.inner_rect, s.content_size)
    };
    // 夹具前提：内容 = 占位块 1200×40；纵轴远小于宿主可用高（触发条件）
    assert_eq!(
        content,
        vec2(1200.0, 40.0),
        "H1 前提：内容尺寸 = 占位块 1200×40"
    );
    assert!(
        content.y < host.height(),
        "H1 前提：内容高 {} < 宿主可用高 {}（载体下方有富余——缺陷触发条件）",
        content.y,
        host.height()
    );
    // ① 视口 = 收缩后矩形
    assert_rect_close(
        viewport,
        Rect::from_min_size(host.min, vec2(340.0, 40.0)),
        "默认横向视口应为收缩后矩形（egui end() 重算：横轴 min(申请 340, 内容 1200) / 纵轴随内容 40）",
    );
    // ② 命中带贴载体下缘
    assert_rect_close(
        harness.state().hbar_rect,
        Rect::from_min_max(
            pos2(
                viewport.left(),
                viewport.bottom() - egui_fluent2::SCROLL_BAR_HIT_BAND,
            ),
            pos2(viewport.right(), viewport.bottom()),
        ),
        "默认横向命中带应贴载体下缘 16px（非宿主底缘）",
    );
    // ③ 绘制同位（thumb 行在载体内；宿主底缘带位零条像素）
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert_color_close(
            pixel_at(&img, viewport.left() + 60.0, viewport.bottom() - 7.0),
            egui_fluent2::DARK.scrollbar_fg,
            "H1 thumb 行（载体 B−7）",
        );
        assert_eq!(
            row_max_alpha(&img, host.bottom() - 7.0, host.left(), host.right() - 1.0),
            0,
            "H1 宿主底缘带位（宿主底 −7 行）应整行透明（错位细条缺席）",
        );
    }
    // ④ 交互同位：载体 Increase 箭头区（右端 12px 内）点击（D4 同序：
    // drag_at 按下帧 → drop_at 释放帧 → 24 帧 settled）
    let inc = pos2(
        viewport.right() - egui_fluent2::SCROLL_ARROW_SIZE * 0.5,
        viewport.bottom() - 7.0,
    );
    harness.drag_at(inc);
    harness.step(); // 按下帧（Small + → pending target 42.5）
    harness.drop_at(inc);
    harness.step(); // 释放帧
    for _ in 0..24 {
        harness.step();
    } // settled（≥22 帧——40 §0 点击判据）
    let off = harness.state().offset.x;
    assert!(
        (off - 42.5).abs() <= 0.5,
        "H1 载体 Increase 箭头区点击 → settled offset_x == 42.5 ±0.5（small_change(340)），实测 {off}",
    );
    // 宿主底缘同列点击（修复前错位带的 Increase 箭头区）→ 零交互面，
    // offset 不变
    let stray = pos2(inc.x, host.bottom() - 7.0);
    harness.drag_at(stray);
    harness.step();
    harness.drop_at(stray);
    harness.step();
    for _ in 0..24 {
        harness.step();
    }
    let off2 = harness.state().offset.x;
    assert!(
        (off2 - 42.5).abs() <= 0.5,
        "H1 宿主底缘同列点击不应滚动（零交互面）——offset_x 应保持 42.5 ±0.5，实测 {off2}",
    );
}

/// H2 默认纵向窄内容命中带贴内容右缘（40 §一 H 行——t8-r1 症状 2
/// 「默认纵向窄内容命中带位置」）：默认纵向载体（构造默认档、不调
/// `auto_shrink`）内容 36×600——横轴远窄于宿主可用宽、纵轴溢出（Auto
/// 纵条在场的前提）。预期：
/// - ① 视口 = 收缩后矩形 36×464 锚宿主左上（横轴随内容 36 / 纵轴
///   min(464, 600) 溢出不缩——非申请矩形 344×464）；
/// - ② 命中带贴内容右缘 [R−16, R] × [top, bottom]（R = 内容右缘——
///   非宿主右缘）；
/// - ③ 绘制同位：thumb 列（R−7，纵向中部）色 = `scrollbar_fg` ±1；
///   宿主右缘带位（宿主右 −7 列）整列透明（错位条缺席）。
///
/// 红形态 = 视口取申请矩形 344×464（① 即红）。
#[test]
fn h2_default_vertical_narrow_content_band_hugs_content() {
    let mut harness = build_default_h(SvDir::Vertical, None, vec2(36.0, 600.0), None);
    harness.step();
    harness.step(); // 建树 2 帧（thin 初始）
    let (host, viewport, content) = {
        let s = harness.state();
        (s.host, s.inner_rect, s.content_size)
    };
    // 夹具前提：内容 = 占位块 36×600；横轴窄于宿主 ∧ 纵轴溢出
    assert_eq!(
        content,
        vec2(36.0, 600.0),
        "H2 前提：内容尺寸 = 占位块 36×600"
    );
    assert!(
        content.x < host.width() && content.y > host.height(),
        "H2 前提：内容横轴窄于宿主（{} < {}）∧ 纵轴溢出（{} > {}）",
        content.x,
        host.width(),
        content.y,
        host.height()
    );
    // ① 视口 = 收缩后矩形
    assert_rect_close(
        viewport,
        Rect::from_min_size(host.min, vec2(36.0, host.height())),
        "默认纵向视口应为收缩后矩形（egui end() 重算：横轴随内容 36 / 纵轴 min(申请 464, 内容 600)）",
    );
    // ② 命中带贴内容右缘
    assert_rect_close(
        harness.state().vbar_rect,
        Rect::from_min_max(
            pos2(
                viewport.right() - egui_fluent2::SCROLL_BAR_HIT_BAND,
                viewport.top(),
            ),
            pos2(viewport.right(), viewport.bottom()),
        ),
        "默认纵向命中带应贴内容右缘 16px（非宿主右缘）",
    );
    // ③ 绘制同位（thumb 列在内容右缘内；宿主右缘带位零条像素）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    assert_color_close(
        pixel_at(&img, viewport.right() - 7.0, viewport.center().y),
        egui_fluent2::DARK.scrollbar_fg,
        "H2 thumb 列（内容右缘 R−7）",
    );
    assert_eq!(
        column_max_alpha(&img, host.right() - 7.0, host.top(), host.bottom()),
        0,
        "H2 宿主右缘带位（宿主右 −7 列）应整列透明（错位条缺席）",
    );
}

/// H3 默认 + Visible 短内容条长对位（40 §一 H 行——t8-r1 症状 3「默认 +
/// Visible 配短内容：条长 ≈ 宿主高，而载体只占一小角」）：默认纵向
/// 载体（不调 `auto_shrink`）+ `Visible` 档，内容 36×67——双轴均小于
/// 宿主（双轴收缩：视口 = 内容尺寸）。预期：
/// - ① 视口 = 收缩后矩形 36×67 锚宿主左上（双轴随内容——非申请矩形
///   344×464）；
/// - ② 命中带长 = 载体高：[R−16, R] × [top, bottom]（67——非宿主高
///   464）；
/// - ③ thumb 满长对位载体：thumb 列（R−7）旅行区内距首/末 1 行处
///   （top+13 / bottom−14——内缘半像素 feather 带外 1 行，40 §0 像素列
///   约定）色 = `scrollbar_fg` ±1（旅行区全长 67 − 2×12 = 43——无溢出
///   满长）；载体底以下（[bottom, 宿主底] 行段）整列透明；宿主右缘带位
///   （宿主右 −7 列——修复前错位长条所在）整列透明（宿主无残余条像素
///   ——条长对位载体）。
///
/// 红形态 = 视口取申请矩形 344×464（① 即红）。
#[test]
fn h3_default_visible_short_content_bar_length_matches_carrier() {
    let mut harness = build_default_h(
        SvDir::Vertical,
        None,
        vec2(36.0, 67.0),
        Some(ScrollViewerScrollBarVisibility::Visible),
    );
    harness.step();
    harness.step(); // 建树 2 帧（Visible 无溢出——thin 满长恒显）
    let (host, viewport, content) = {
        let s = harness.state();
        (s.host, s.inner_rect, s.content_size)
    };
    // 夹具前提：内容 = 占位块 36×67；双轴均小于宿主
    assert_eq!(
        content,
        vec2(36.0, 67.0),
        "H3 前提：内容尺寸 = 占位块 36×67"
    );
    assert!(
        content.x < host.width() && content.y < host.height(),
        "H3 前提：内容双轴均小于宿主（{}×{} < {}×{}）",
        content.x,
        content.y,
        host.width(),
        host.height()
    );
    // ① 视口 = 收缩后矩形
    assert_rect_close(
        viewport,
        Rect::from_min_size(host.min, vec2(36.0, 67.0)),
        "默认 + Visible 短内容视口应为收缩后矩形（egui end() 重算：双轴随内容 36×67）",
    );
    // ② 命中带长 = 载体高
    assert_rect_close(
        harness.state().vbar_rect,
        Rect::from_min_max(
            pos2(
                viewport.right() - egui_fluent2::SCROLL_BAR_HIT_BAND,
                viewport.top(),
            ),
            pos2(viewport.right(), viewport.bottom()),
        ),
        "Visible 档命中带长应 = 载体高 67（非宿主高 464）",
    );
    // ③ thumb 满长对位载体（旅行区内首末采样在；载体底以下与宿主右缘
    // 零条像素）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    for (y, what) in [
        (viewport.top() + 13.0, "旅行区内首行侧（top+13）"),
        (viewport.bottom() - 14.0, "旅行区内末行侧（bottom−14）"),
    ] {
        assert_color_close(
            pixel_at(&img, viewport.right() - 7.0, y),
            egui_fluent2::DARK.scrollbar_fg,
            &format!("H3 thumb 列 {what}"),
        );
    }
    assert_eq!(
        column_max_alpha(
            &img,
            viewport.right() - 7.0,
            viewport.bottom(),
            host.bottom()
        ),
        0,
        "H3 载体底以下 thumb 列应整列透明（条长对位载体——无残余 thumb 像素）",
    );
    assert_eq!(
        column_max_alpha(&img, host.right() - 7.0, host.top(), host.bottom()),
        0,
        "H3 宿主右缘带位（宿主右 −7 列）应整列透明（错位长条缺席）",
    );
}

// ---------------------------------------------------------------------------
// H4 组件视口 == egui 实际排版矩形（独立参照锚——t8-r2 N4）。
//
// 参照读法（show 之后、宿主 ui 上读回——不经组件任何输出）：
// - 宿主 `min_rect()`：egui `end()` 末尾 `ui.advance_cursor_after_rect(
//   outer_rect)` 把滚动区 outer 矩形并入宿主 min_rect（egui-0.38.1
//   `scroll_area.rs:1402`）；本载体 show 前宿主零分配，min_rect 恰 =
//   outer 矩形 = 收缩后 inner（内建 bar 恒关 → bar 占位 0）——左 / 上 /
//   右三缘由此读；
// - 版面游标：show 之后紧接着分配的零尺寸占位，其顶 − `item_spacing.y`
//   = 滚动区实际占到的下缘（egui `advance_after_rects` 把游标推到
//   widget_rect 底 + 项距——`layout.rs` TopDown 分支）。
//
// 判别力（红形态 = 视口取收缩前申请矩形，即 C1 修复前形态）：七行默认
// 收缩 / 非滚动轴扩宽配置全红——差值 = 组件视口 − egui 实际排版（
// `rect_mismatch` 打印「实测 − 预期」，第 ② 道核对传（组件视口, egui
// 实际排版），数值同 `red-t9-md-r1.log`）：行 1 下 +424 / 行 2 右 +308
// / 行 3 右 +308 下 +397 / 行 5 右 −156 / 行 6 右 +308 / 行 7 右 +308
// 下 +364 / 行 9 右 +244 下 +364；对照三行不红
// ——行 4 / 8 钉满、行 10 默认收缩但双轴内容均不小于申请（取 min 落
// 申请侧），两矩形恒等：这正是 T1~T7 夹具测不出 C1 的形态。现码十行
// 四边差全 0。
// ---------------------------------------------------------------------------

/// H4 配置行（行名 / 方向 / max_width / 内容尺寸 / auto_shrink / 期望
/// 尺寸——期望尺寸 `None` = 宿主该轴长，即申请矩形该轴不缩不扩）。
type H4Case = (
    &'static str,
    SvDir,
    Option<f32>,
    Vec2,
    Option<egui::Vec2b>,
    (Option<f32>, Option<f32>),
);

/// H4 状态袋（egui 实际排版参照 + 组件视口读回——每帧覆写）。
struct SvRefState {
    /// 宿主可用 rect（show 前读回——期望矩形左上角锚与「宿主该轴长」源）。
    host: Rect,
    /// egui 实际排版矩形（独立参照——show 后宿主 ui 读回，两通道合成：
    /// 左 / 上 / 右 = 宿主 `min_rect()`，下 = 零尺寸占位顶 − 项距）。
    egui_rect: Rect,
    /// 组件输出面视口（收缩后矩形）。
    inner_rect: Rect,
    /// 内容尺寸（输出面读回——夹具前提核对）。
    content_size: Vec2,
}

/// H4 载体（钉死面与 build_default_h 逐项同构：合成光标关停 / 透明底
/// 还原 / 帧步 1/60 / Dark / 360×480 / allow_missing_glyphs）。差异三项：
/// ①`auto_shrink` 参数化（None = 默认收缩——不调 builder；Some = 钉满
/// 对照行）；②show 后在宿主 ui 上读 egui 实际排版参照（两通道——节头
/// 注）；③不读条带响应（本条只钉几何，无交互断言、不渲染）。独立建
/// 载体、不扩 build_default_h 参数（现役 H1~H3 调用面零波及——T7
/// build_sv_light 同法）。方向复用 `SvDir`。
fn build_egui_ref_h(
    dir: SvDir,
    max_width: Option<f32>,
    content: Vec2,
    auto_shrink: Option<egui::Vec2b>,
) -> egui_kittest::Harness<'static, SvRefState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规）
        .with_step_dt(1.0 / 60.0) // 帧步钉死（40 §0——与断言夹具同源）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(360.0, 480.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原（40 §0——与 H 组夹具逐项同构；本条不渲染）
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            move |ui, state: &mut SvRefState| {
                state.host = ui.available_rect_before_wrap();
                let mut sv = ScrollViewer::new();
                sv = match dir {
                    SvDir::Vertical => sv,
                    SvDir::Horizontal => sv.horizontal(),
                    SvDir::Both => sv.both(),
                };
                if let Some(w) = max_width {
                    sv = sv.max_width(w);
                }
                if let Some(s) = auto_shrink {
                    sv = sv.auto_shrink(s);
                }
                let out = sv.show(ui, |ui| {
                    let (rect, _) = ui.allocate_exact_size(content, Sense::hover());
                    ui.painter().rect_filled(rect, 0.0, SV_CONTENT_COLOR);
                });
                // egui 实际排版参照——通道一：宿主 min_rect（show 前宿主零
                // 分配 → 恰 = 滚动区 outer 矩形）
                let host_min_rect = ui.min_rect();
                // 通道二：版面游标（零尺寸占位顶 − 项距 = 实际占到的下缘）
                let (_, marker) = ui.allocate_space(Vec2::ZERO);
                let egui_bottom = marker.min.y - ui.spacing().item_spacing.y;
                state.egui_rect =
                    Rect::from_min_max(host_min_rect.min, pos2(host_min_rect.right(), egui_bottom));
                state.inner_rect = out.inner_rect;
                state.content_size = out.content_size;
            },
            SvRefState {
                host: Rect::NOTHING,
                egui_rect: Rect::NOTHING,
                inner_rect: Rect::NOTHING,
                content_size: Vec2::ZERO,
            },
        )
}

/// rect 可读形式（H4 读数打印与不符描述共用——`[左,上]–[右,下]`）。
fn fmt_rect(r: Rect) -> String {
    format!(
        "[{:.2},{:.2}]–[{:.2},{:.2}]",
        r.left(),
        r.top(),
        r.right(),
        r.bottom()
    )
}

/// rect 四边 ±0.5 比对的不符描述（None = 四边全在容差内；容差与
/// `assert_rect_close` 同源——H4 多配置汇总断言用，非 panic 形：不符项
/// 逐行收集，跑完全部配置后一次性报告）。
fn rect_mismatch(got: Rect, want: Rect) -> Option<String> {
    let edges = [
        ("左", got.left(), want.left()),
        ("上", got.top(), want.top()),
        ("右", got.right(), want.right()),
        ("下", got.bottom(), want.bottom()),
    ];
    if edges.iter().all(|(_, g, w)| (g - w).abs() <= 0.5) {
        return None;
    }
    let diffs = edges
        .iter()
        .map(|(name, g, w)| format!("{name}{:+.2}", g - w))
        .collect::<Vec<_>>()
        .join(" ");
    Some(format!(
        "实测 {}，预期 {}（差值：{diffs}）",
        fmt_rect(got),
        fmt_rect(want)
    ))
}

/// H4 组件视口 == egui 实际排版矩形（40 §一 H4 行——t8-r2 N4 独立参照锚）。
/// 十配置逐行两道核对：
/// - ① egui 实际排版（宿主 ui 读回——参照读法见节头注）== 四分支表预期
///   矩形：参照通道自证——读法失效或 egui 升版改了收缩规则即红；
/// - ② 组件输出面 `inner_rect` == egui 实际排版矩形（本条主锁，四边
///   ±0.5）——H1~H3 / a9 比对的常量与组件算式同出一张表，这道锁把组件
///   与 egui 真实排版钉在一起。
///
/// 配置十行（节头注判别力行号）：四分支各至少一行 + `(true,true)` 取
/// min 的两侧（行 1 / 7：内容溢出不缩、内容不足收到内容长）+ 排版矩形
/// 越出宿主（行 5：右缘 508 > 宿主右缘 352，egui 实际占位同到 508）+
/// 对照三行（行 4 / 8 钉满；行 10 默认收缩但双轴内容均不小于申请——
/// 两矩形恒等、不红）。期望尺寸按四分支表逐行给出，锚宿主左上角；
/// `None` = 宿主该轴长。
///
/// 红形态 = 视口取收缩前申请矩形（C1 修复前）：行 1/2/3/5/6/7/9 的 ②
/// 红，对照三行不红（修复批实跑红档 `red-t9-md-r1.log`）。
#[test]
fn h4_viewport_matches_egui_layout_reference() {
    // (行名, 方向, max_width, 内容尺寸, auto_shrink, 期望尺寸 (x, y))
    let cases: [H4Case; 10] = [
        // 行 1：横向默认收缩——滚动轴 min(340, 1200) / 非滚动轴随内容
        (
            "行 1 横向默认收缩 max_width(340)、内容 1200×40",
            SvDir::Horizontal,
            Some(340.0),
            vec2(1200.0, 40.0),
            None,
            (Some(340.0), Some(40.0)),
        ),
        // 行 2：纵向默认收缩——非滚动轴随内容 36 / 滚动轴 min(宿主高, 600)
        (
            "行 2 纵向默认收缩、内容 36×600",
            SvDir::Vertical,
            None,
            vec2(36.0, 600.0),
            None,
            (Some(36.0), None),
        ),
        // 行 3：纵向默认收缩——滚动轴内容不足即收到内容长 67
        (
            "行 3 纵向默认收缩、内容 36×67",
            SvDir::Vertical,
            None,
            vec2(36.0, 67.0),
            None,
            (Some(36.0), Some(67.0)),
        ),
        // 行 4（钉满对照）：纵向全钉满——滚动轴原样 / 非滚动轴 max 不越申请
        (
            "行 4 纵向全钉满、内容 36×600",
            SvDir::Vertical,
            None,
            vec2(36.0, 600.0),
            Some(egui::Vec2b::FALSE),
            (None, None),
        ),
        // 行 5：纵向横轴钉满 + 内容宽 500——非滚动轴 max 扩到容下内容
        (
            "行 5 纵向 [false,true]、内容 500×600",
            SvDir::Vertical,
            None,
            vec2(500.0, 600.0),
            Some(egui::Vec2b::new(false, true)),
            (Some(500.0), None),
        ),
        // 行 6：纵向纵轴钉满 + 内容矮——滚动轴原样（空白留在区内）
        (
            "行 6 纵向 [true,false]、内容 36×100",
            SvDir::Vertical,
            None,
            vec2(36.0, 100.0),
            Some(egui::Vec2b::new(true, false)),
            (Some(36.0), None),
        ),
        // 行 7：纵向默认收缩 + 内容矮——滚动轴内容不足收到内容长 100
        (
            "行 7 纵向默认收缩、内容 36×100",
            SvDir::Vertical,
            None,
            vec2(36.0, 100.0),
            None,
            (Some(36.0), Some(100.0)),
        ),
        // 行 8（钉满对照）：横向全钉满
        (
            "行 8 横向全钉满 max_width(340)、内容 1200×40",
            SvDir::Horizontal,
            Some(340.0),
            vec2(1200.0, 40.0),
            Some(egui::Vec2b::FALSE),
            (Some(340.0), None),
        ),
        // 行 9：双向默认收缩——双轴随内容 / 取 min 到内容
        (
            "行 9 双向默认收缩、内容 100×100",
            SvDir::Both,
            None,
            vec2(100.0, 100.0),
            None,
            (Some(100.0), Some(100.0)),
        ),
        // 行 10（对照：默认收缩但双轴内容均不小于申请——取 min 落申请侧）
        (
            "行 10 双向默认收缩、内容 600×600",
            SvDir::Both,
            None,
            vec2(600.0, 600.0),
            None,
            (None, None),
        ),
    ];
    let mut failures = Vec::new();
    for (name, dir, max_width, content, auto_shrink, want) in cases {
        let mut harness = build_egui_ref_h(dir, max_width, content, auto_shrink);
        harness.step();
        harness.step(); // 建树 2 帧（H 组同序——布局首帧即完成）
        let (host, egui_rect, viewport, got_content) = {
            let s = harness.state();
            (s.host, s.egui_rect, s.inner_rect, s.content_size)
        };
        let want_rect = Rect::from_min_size(
            host.min,
            vec2(
                want.0.unwrap_or(host.width()),
                want.1.unwrap_or(host.height()),
            ),
        );
        println!(
            "H4 {name}：内容=({:.0},{:.0}) 宿主={} egui 实际排版={} 组件视口={} 预期={}",
            content.x,
            content.y,
            fmt_rect(host),
            fmt_rect(egui_rect),
            fmt_rect(viewport),
            fmt_rect(want_rect)
        );
        // 夹具前提：内容 = 占位块定尺寸
        if got_content != content {
            failures.push(format!(
                "{name}：夹具前提不符——内容尺寸实测 ({:.2},{:.2}) ≠ 占位块 ({:.2},{:.2})",
                got_content.x, got_content.y, content.x, content.y
            ));
        }
        // ① 参照通道自证：egui 实际排版 == 四分支表预期
        if let Some(m) = rect_mismatch(egui_rect, want_rect) {
            failures.push(format!("{name}：egui 实际排版 ≠ 四分支表预期——{m}"));
        }
        // ② 主锁：组件视口 == egui 实际排版
        if let Some(m) = rect_mismatch(viewport, egui_rect) {
            failures.push(format!("{name}：组件视口 ≠ egui 实际排版——{m}"));
        }
    }
    assert!(
        failures.is_empty(),
        "H4 组件视口应 == egui 实际排版矩形（十配置逐行核对，{} 处不符）：\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// ---------------------------------------------------------------------------
// K 组：帧调度（overall-r1 I1 修复批——动画在飞时每帧请求立即重画）。
//
// 缺陷（I1 根因）：组件自己的宽度 / 透明度动画只预约「动画结束时刻」那一帧
// （request_repaint_after 取三锚结束时刻的最小值），在飞期间不请求立即重画。
// egui 与 eframe 默认「有输入或被请求才重画」——无输入的宿主里 0.083s 淡入淡出
// 一个中间帧都没有（等于瞬现瞬隐）、宽度动画只有一个中间态，且每次转换的
// 可见变化都比计时器到点晚约 83ms。kittest 是手动推帧、不消费重画请求，所以
// 既有断言全绿测不出；gallery 有不确定态进度条每帧请求重画，把它盖住了。
//
// 修复：动画锚在飞时每帧 `request_repaint()`（toggle_switch / combo_box 等
// 兄弟控件同纪律）；三个计时器继续只预约未来时刻；全隐稳态零请求（t4-r2 I1
// 成果）必须保持。
//
// 读数通道 = egui 公开输出 `ViewportOutput::repaint_delay`（宿主据此决定下一
// 帧何时出：ZERO = 立即重画 / 有限正数 = 计时器预约的未来时刻 / MAX = 无请求）。
// - K1 显式推帧逐帧读延时：触发帧起在飞期间逐帧为零，收敛后回到非零；三个
//   稳态（thin 空闲 / expanded 驻留 / hidden 稳态）恒无请求；
// - K2 反应式宿主黑盒：只按组件请求的延时出帧（模拟无输入的普通应用），断言
//   三次转换各有 ≥2 个中间态。
//
// egui-0.38.1 `context.rs`:141-144 重画记账：`request_repaint()` 置 `outstanding = 1`
// 并把本帧 `repaint_delay` 压到 ZERO；下一帧 begin_pass 消费 outstanding、仍报
// ZERO——所以收敛帧（动画清锚、不再请求）本身还报一次 ZERO，再下一帧才回到
// 非零。断言按此留 3 帧收敛窗。
//
// 红形态（修复前，`red-i1-r1.log`）：K1 展开触发帧延时 83ms ≠ ZERO；K2 反应式
// 宿主里展开转换首尾直接跳变（中间态 0 个）。K1 里三个稳态「无请求」的断言
// 修复前后都成立——它们是守卫（修复若把立即重画带进稳态即红），判别力在修复侧。
// ---------------------------------------------------------------------------

/// 根视口本帧重画延时（egui `ViewportOutput::repaint_delay`——公开输出通道）。
fn root_repaint_delay(harness: &egui_kittest::Harness<'static, SvState>) -> Duration {
    harness
        .output()
        .viewport_output
        .get(&ViewportId::ROOT)
        .map_or(Duration::MAX, |o| o.repaint_delay)
}

/// 反应式宿主步进：按上一帧请求的重画延时推进时钟并出一帧，返回新一帧的延时
/// （None = 上一帧无重画请求，宿主停帧）。ZERO → 走一个显示刷新周期；有限
/// 正数 → 走到预约时刻再多 0.2ms（保证 `now − t0 ≥ 阈值` 成立）。时钟经
/// `input_mut().time` 显式给定。
fn step_reactive(
    harness: &mut egui_kittest::Harness<'static, SvState>,
    t: &mut f64,
) -> Option<Duration> {
    let delay = root_repaint_delay(harness);
    if delay == Duration::MAX {
        return None;
    }
    let dt = if delay == Duration::ZERO {
        1.0 / 60.0
    } else {
        delay.as_secs_f64() + 2e-4
    };
    *t += dt;
    harness.input_mut().time = Some(*t);
    harness.step();
    Some(root_repaint_delay(harness))
}

/// 一帧的条带形态读数（K2 中间态判别）：
/// - `edge`：thumb 行（视口顶 +40）视觉条带左缘列 R−13 的 α——thin 态该列在
///   thumb 之外为 0；expanded 态 thumb 满宽盖住该列为 255；过渡期是 thumb 未
///   及处露出的轨道淡入值（宽度 + 淡入的合成中间态，60Hz 下实测 160 / 212 /
///   238 三档）；
/// - `track`：轨道采样点（R−12 列、视口底 −20 行，thumb 之外）的 α——轨道淡入
///   （thin 0 / expanded 255）；
/// - `thumb`：thumb 列 R−7 全高最大 α——全隐淡出（可见 255 / 全隐 0）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct BarShape {
    edge: u8,
    track: u8,
    thumb: u8,
}

const SHAPE_THIN: BarShape = BarShape {
    edge: 0,
    track: 0,
    thumb: 255,
};
const SHAPE_EXPANDED: BarShape = BarShape {
    edge: 255,
    track: 255,
    thumb: 255,
};

fn bar_shape(img: &image::RgbaImage, r: Rect) -> BarShape {
    BarShape {
        edge: pixel_at(img, r.right() - 13.0, r.top() + 40.0)[3],
        track: pixel_at(img, r.right() - 12.0, r.bottom() - 20.0)[3],
        thumb: column_max_alpha(img, r.right() - 7.0, r.top(), r.bottom()),
    }
}

/// 反应式宿主出帧并逐帧读形态，直到宿主停帧（无重画请求）或满 `max` 帧。
fn run_reactive_shapes(
    harness: &mut egui_kittest::Harness<'static, SvState>,
    t: &mut f64,
    r: Rect,
    max: usize,
) -> Vec<BarShape> {
    let mut shapes = Vec::new();
    for _ in 0..max {
        if step_reactive(harness, t).is_none() {
            break;
        }
        let img = harness.render().expect("渲染成功");
        shapes.push(bar_shape(&img, r));
    }
    shapes
}

/// 序列里 `pick` 取值严格介于首尾两端之间的不同值个数（= 中间态个数）。
fn distinct_intermediates(shapes: &[BarShape], pick: impl Fn(BarShape) -> u8) -> usize {
    let (first, last) = (pick(shapes[0]), pick(shapes[shapes.len() - 1]));
    let (lo, hi) = (first.min(last), first.max(last));
    shapes
        .iter()
        .map(|s| pick(*s))
        .filter(|v| *v > lo && *v < hi)
        .collect::<std::collections::HashSet<u8>>()
        .len()
}

/// 收敛断言：最多 `window` 帧内重画延时回到 `want`，并保持 3 帧。
fn assert_settles_to(
    harness: &mut egui_kittest::Harness<'static, SvState>,
    want: Duration,
    window: usize,
    what: &str,
) {
    let mut settled = false;
    for _ in 0..window {
        harness.step();
        if root_repaint_delay(harness) == want {
            settled = true;
            break;
        }
    }
    assert!(settled, "{what}：{window} 帧内重画延时应回到 {want:?}");
    for _ in 0..3 {
        harness.step();
        assert_eq!(
            root_repaint_delay(harness),
            want,
            "{what}：收敛后应保持 {want:?}（稳态零请求）"
        );
    }
}

/// K1 动画在飞逐帧请求立即重画（40 §一 K1 行）：三次转换的触发帧起、动画在飞
/// 期间逐帧 `repaint_delay == ZERO`，收敛后回到 `Duration::MAX`；三个稳态
/// （thin 空闲 / expanded 驻留 / hidden 稳态）恒 `Duration::MAX`（零请求守卫）。
/// 帧界锚与 C2 / C3 / C4 同源：展开触发 = 入带后第 24 帧、收回触发 = 离带后
/// 第 30 帧、全隐触发 = 活动锚后约 120 帧。
///
/// 红形态 = 只预约结束帧（展开触发帧延时 83ms ≠ ZERO——修复前每个在飞帧都不
/// 请求立即重画）。
#[test]
fn k1_animation_in_flight_requests_immediate_repaint() {
    let mut harness = build_overflow_thin();
    // 稳态① thin 空闲（从未滚动、指针不在带）
    for _ in 0..3 {
        harness.step();
        assert_eq!(
            root_repaint_delay(&harness),
            Duration::MAX,
            "thin 空闲稳态不应请求重画"
        );
    }
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.right() - 7.0, r.center().y));
    harness.step(); // 入带帧（t0 = 展开延迟锚）
    for _ in 0..23 {
        harness.step();
    } // 入带帧后第 23 步（t≈0.383——C2 帧界同锚，驻留计时中）
    let dwell = root_repaint_delay(&harness);
    assert!(
        dwell > Duration::ZERO && dwell < Duration::MAX,
        "入带帧后第 23 步应为驻留计时的有限正延时，实测 {dwell:?}"
    );
    harness.step(); // 入带帧后第 24 步（t = 0.4）= T2 触发帧
    assert_eq!(
        root_repaint_delay(&harness),
        Duration::ZERO,
        "展开触发帧：动画在飞，应请求立即重画"
    );
    for i in 1..=10 {
        harness.step();
        assert_eq!(
            root_repaint_delay(&harness),
            Duration::ZERO,
            "展开动画在飞第 {i} 帧：应请求立即重画"
        );
    }
    assert_settles_to(
        &mut harness,
        Duration::MAX,
        3,
        "展开收敛后（expanded 驻留稳态②）",
    );

    harness.hover_at(pos2(r.left() + 40.0, r.center().y));
    harness.step(); // 离带帧（t0 = 收回延迟锚）
    for _ in 0..29 {
        harness.step();
    } // 离带帧后第 29 步（t≈0.483——C3 帧界同锚，收回计时中）
    let contract = root_repaint_delay(&harness);
    assert!(
        contract > Duration::ZERO && contract < Duration::MAX,
        "离带帧后第 29 步应为收回计时的有限正延时，实测 {contract:?}"
    );
    harness.step(); // 离带帧后第 30 步（t = 0.5）= T5 触发帧
    assert_eq!(
        root_repaint_delay(&harness),
        Duration::ZERO,
        "收回触发帧：动画在飞，应请求立即重画"
    );
    for i in 1..=10 {
        harness.step();
        assert_eq!(
            root_repaint_delay(&harness),
            Duration::ZERO,
            "收回动画在飞第 {i} 帧：应请求立即重画"
        );
    }
    assert_settles_to(
        &mut harness,
        Duration::MAX,
        3,
        "收回收敛后（thin 空闲稳态①）",
    );

    harness.get_by_label("J").click(); // 活动锚（点击 3 事件 = 3 帧）
    harness.step();
    // 点击事件帧之后 egui 自身还报一次零延时（指针事件的重画记账，与组件无关）
    // ——先走到全隐计时的有限正延时出现，再找其后的第一个 ZERO（= T6 触发帧）
    for _ in 0..4 {
        if root_repaint_delay(&harness) > Duration::ZERO {
            break;
        }
        harness.step();
    }
    let countdown = root_repaint_delay(&harness);
    assert!(
        countdown > Duration::ZERO && countdown < Duration::MAX,
        "点击后应进入 2s 全隐计时倒数（有限正延时），实测 {countdown:?}"
    );
    let mut trigger_at = None;
    for i in 0..130 {
        harness.step();
        if root_repaint_delay(&harness) == Duration::ZERO {
            trigger_at = Some(i);
            break;
        }
    }
    let trigger_at =
        trigger_at.expect("停滚 2s 到点帧：动画在飞，应请求立即重画（倒数 130 帧内未见 ZERO）");
    assert!(
        (112..=124).contains(&trigger_at),
        "T6 触发帧应在活动锚后约 120 帧（C4 帧界同源），实测倒数期内第 {trigger_at} 步"
    );
    // thin → hidden 只有整条透明度锚在飞（宽度已是 8 不设锚）：0.083s =
    // 触发帧 + 4 帧
    for i in 1..=4 {
        harness.step();
        assert_eq!(
            root_repaint_delay(&harness),
            Duration::ZERO,
            "全隐动画在飞第 {i} 帧：应请求立即重画"
        );
    }
    assert_settles_to(&mut harness, Duration::MAX, 3, "全隐收敛后（hidden 稳态③）");
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert_hidden_fully_transparent(&img, r);
    }
    for _ in 0..8 {
        harness.step();
        assert_eq!(
            root_repaint_delay(&harness),
            Duration::MAX,
            "hidden 稳态③不应请求重画（t4-r2 I1 成果保持）"
        );
    }
}

/// K2 反应式宿主看到动画中间帧（40 §一 K2 行）：宿主只在组件请求的时刻出帧
/// （模拟无输入的普通应用），三次转换（展开 / 收回 / 全隐淡出）各存在 ≥2 个
/// 中间态，且首尾两端到位。
///
/// 红形态 = 首尾直接跳变（修复前展开转换：细条 → 完整展开，中间态 0 个；探针
/// 读数 `probe-unfixed.log` / `probe-fixed.log` 双档留档）。
#[test]
fn k2_reactive_host_sees_animation_intermediate_frames() {
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut harness = build_overflow_thin();
    let mut t = 1.0; // 显式时钟起点（晚于建树帧的缺省时钟，只向前走）
    let r = harness.state().inner_rect;
    let event_frame = |harness: &mut egui_kittest::Harness<'static, SvState>, t: &mut f64| {
        *t += 1.0 / 60.0;
        harness.input_mut().time = Some(*t);
        harness.step();
    };

    // —— 入带展开：宽度 + 轨道淡入的中间态 ——
    harness.hover_at(pos2(r.right() - 7.0, r.center().y));
    event_frame(&mut harness, &mut t); // 入带事件帧
    let expand = run_reactive_shapes(&mut harness, &mut t, r, 40);
    assert_eq!(
        expand[0], SHAPE_THIN,
        "展开：事件帧之后的首个反应式帧仍是细条"
    );
    assert_eq!(
        expand[expand.len() - 1],
        SHAPE_EXPANDED,
        "展开末帧为完整展开态"
    );
    assert!(
        distinct_intermediates(&expand, |s| s.edge) >= 2,
        "展开：thumb 宽度应有 ≥2 个中间态，实测逐帧 {expand:?}"
    );
    assert!(
        distinct_intermediates(&expand, |s| s.track) >= 2,
        "展开：轨道淡入应有 ≥2 个中间态，实测逐帧 {expand:?}"
    );
    assert!(
        expand.len() >= 12,
        "展开：反应式宿主应连续出 ≥12 帧（触发帧 + 宽度动画在飞帧），实测 {} 帧",
        expand.len()
    );

    // —— 离带收回 ——
    harness.hover_at(pos2(r.left() + 40.0, r.center().y));
    event_frame(&mut harness, &mut t); // 离带事件帧
    let contract = run_reactive_shapes(&mut harness, &mut t, r, 40);
    assert_eq!(
        contract[0], SHAPE_EXPANDED,
        "收回：离带帧之后的首个反应式帧仍是展开态"
    );
    assert_eq!(contract[contract.len() - 1], SHAPE_THIN, "收回末帧为细条");
    assert!(
        distinct_intermediates(&contract, |s| s.edge) >= 2,
        "收回：thumb 宽度应有 ≥2 个中间态，实测逐帧 {contract:?}"
    );
    assert!(
        contract.len() >= 12,
        "收回：反应式宿主应连续出 ≥12 帧，实测 {} 帧",
        contract.len()
    );

    // —— 停滚全隐：整条淡出的中间态 ——
    harness.get_by_label("J").click();
    for _ in 0..3 {
        event_frame(&mut harness, &mut t); // 点击 3 事件帧
    }
    let hide = run_reactive_shapes(&mut harness, &mut t, r, 40);
    assert_eq!(
        hide[0].thumb, 255,
        "全隐：点击帧之后的首个反应式帧 thumb 仍可见"
    );
    assert_eq!(hide[hide.len() - 1].thumb, 0, "全隐末帧 thumb 列全透明");
    assert!(
        distinct_intermediates(&hide, |s| s.thumb) >= 2,
        "全隐：thumb 淡出应有 ≥2 个中间态，实测逐帧 {hide:?}"
    );
    assert!(
        hide.len() >= 6,
        "全隐：反应式宿主应连续出 ≥6 帧（触发帧 + 透明度淡出在飞帧），实测 {} 帧",
        hide.len()
    );
}

// ---------------------------------------------------------------------------
// C8：离带重锚 2s 全隐计时（overall-r1 M2 → 主控裁定贴官方修）。
//
// 缺陷：全隐计时只在滚动活动时重锚。有滚动史且计时已过期的条，被指针入带
// 复活、展开，指针再离开时残钟已到点——直接淡出到全隐，跳过 0.5s 收回。
// 官方：离带恒走 ScrollBar 自己的 Expanded→Collapsed 转换（0.5s 后收回成
// 细条，[SB-R] L530-555）；全隐由容器在「离带那一刻」重新起倒计时（老代
// ScrollViewer_Partial.cpp L5577-5590 → NoIndicator 转换 2 秒；新代
// ScrollView.cpp L2221-2238 → HideIndicatorsAfterDelay）——没有「过期残钟」
// 这个概念。
//
// 修复：离带边沿（上帧在带、本帧不在）重锚 2s 计时，只对「已有计时」的条
// 生效——从未滚动过的条离带后保持细条常备，是既有的初始态裁定，不在本
// 偏差点范围内。
//
// 红形态（修复前，`red-c8-r1.log`）：三种前置（残钟已过期 / 残钟未过期 /
// thin 态入带未满即离）离带后 6 帧内或约 85 步内直接全隐，「第 29 步仍
// 展开」「第 119 步仍可见」两锚红。
// ---------------------------------------------------------------------------

/// 离带序列四锚（离带帧由调用方出，此处从离带帧后第 1 步起数——帧界锚与
/// C3 / C4 同源）：第 29 步仍展开（轨道在）/ 第 41 步收回细条（轨道透明、
/// thumb 在）/ 第 119 步仍可见（2s 计时从离带起算未到点）/ 第 132 步 hidden。
fn assert_leave_then_reanchored_hide(
    harness: &mut egui_kittest::Harness<'static, SvState>,
    r: Rect,
    what: &str,
) {
    let mut done = 0usize;
    for (target, expanded) in [(29usize, true), (41, false), (119, false)] {
        while done < target {
            harness.step();
            done += 1;
        }
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        let track = column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom());
        let thumb = column_max_alpha(&img, r.right() - 7.0, r.top(), r.bottom());
        if expanded {
            assert!(
                track > 0,
                "{what}：离带后第 {target} 步轨道应仍在（0.5s 收回延迟未满），实测 R−12 列 maxα = 0"
            );
        } else {
            assert_eq!(
                track, 0,
                "{what}：离带后第 {target} 步应已收回细条（轨道透明），实测 R−12 列 maxα = {track}"
            );
        }
        assert!(
            thumb > 0,
            "{what}：离带后第 {target} 步 thumb 应仍可见（2s 计时自离带重锚），实测 thumb 列 maxα = 0"
        );
    }
    for _ in 0..13 {
        harness.step();
    } // 共 132 步（t = 2.2s > 离带 + 2.0 + 0.083）
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    assert_hidden_fully_transparent(&img, r);
}

/// C8 离带重锚 2s 全隐计时（40 §一 C8 行）：三种前置各走一遍离带序列——
/// ① 残钟已过期（hidden settled → 指针入带复活并展开 → 离带）；
/// ② 残钟未过期（滚动后约 0.6s 内入带展开 → 离带）；
/// ③ thin 态入带未满 0.4s 即离（hidden settled → 入带 12 步 → 离带）。
#[test]
fn c8_leave_reanchors_hide_clock() {
    // ① 残钟已过期
    let mut harness = build_overflow_thin();
    let r = harness.state().inner_rect;
    harness.get_by_label("J").click();
    harness.step();
    for _ in 0..129 {
        harness.step();
    } // 共 132 帧——hidden settled（C6 同锚）
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert_hidden_fully_transparent(&img, r);
    }
    harness.hover_at(pos2(r.right() - 7.0, r.center().y));
    harness.step();
    for _ in 0..36 {
        harness.step();
    } // 指针复活并展开 settled
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert!(
            column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()) > 0,
            "C8① 前置：指针复活后 36 帧应已展开"
        );
    }
    harness.hover_at(pos2(r.left() + 40.0, r.center().y));
    harness.step(); // 离带帧
    assert_leave_then_reanchored_hide(&mut harness, r, "C8①");

    // ② 残钟未过期：wheel 活动锚后约 0.6s 内入带展开再离带
    let mut harness = build_overflow_thin();
    let r = harness.state().inner_rect;
    wheel_scroll(&mut harness, 10.0);
    harness.hover_at(pos2(r.right() - 7.0, r.center().y));
    harness.step();
    for _ in 0..36 {
        harness.step();
    }
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert!(
            column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()) > 0,
            "C8② 前置：入带 36 帧应已展开"
        );
    }
    harness.hover_at(pos2(r.left() + 40.0, r.center().y));
    harness.step(); // 离带帧
    assert_leave_then_reanchored_hide(&mut harness, r, "C8②");

    // ③ thin 态入带未满 0.4s 即离
    let mut harness = build_overflow_thin();
    let r = harness.state().inner_rect;
    harness.get_by_label("J").click();
    harness.step();
    for _ in 0..129 {
        harness.step();
    } // hidden settled
    harness.hover_at(pos2(r.right() - 7.0, r.center().y));
    harness.step();
    for _ in 0..11 {
        harness.step();
    } // 入带 12 步（< 24 步——不展开，thin 复活）
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert_eq!(
            column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()),
            0,
            "C8③ 前置：入带 12 步仍是细条"
        );
        assert!(
            column_max_alpha(&img, r.right() - 7.0, r.top(), r.bottom()) > 0,
            "C8③ 前置：指针入带已复活细条"
        );
    }
    harness.hover_at(pos2(r.left() + 40.0, r.center().y));
    harness.step(); // 离带帧
    // thin 态离带没有 0.5s 收回——只验「离带后满 2s 才隐」：第 119 步仍可见、
    // 第 132 步 hidden
    for _ in 0..119 {
        harness.step();
    }
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert!(
            column_max_alpha(&img, r.right() - 7.0, r.top(), r.bottom()) > 0,
            "C8③：离带后第 119 步细条应仍可见（2s 计时自离带重锚）"
        );
    }
    for _ in 0..13 {
        harness.step();
    }
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert_hidden_fully_transparent(&img, r);
    }
}

// ---------------------------------------------------------------------------
// J 组：双向载体角部（overall-r1 M1 / 复核 4 → 主控裁定 β：布局贴官方 +
// 按压压制）。
//
// 缺陷（修复前的两条全长重叠布局）：纵、横两条各画满视口全长，在右下角
// 重叠 16×16，角部命中归纵条。后果：指针停在角部两条同时展开；按住一条
// 拖进另一条的区域会把另一条也带展开；横条右端箭头整个落在重叠区里，点它
// 步进的是纵条（真实功能缺陷）。
//
// 官方（ScrollView 模板 2×2 网格——ScrollView.xaml L162-169；老代
// ScrollViewer_themeresources.xaml L210-216）：纵条只占第 0 行、横条只占
// 第 0 列，各自在角部被另一条的厚度截短；角格属 separator（最上层、透明
// 画刷可命中、无事件处理），两条都收不到 PointerEntered。按下即
// CapturePointer（Thumb_Partial.cpp L392 / ScrollBar_Partial.cpp L595），捕获
// 期「only that object receives pointer input events」——另一条收不到事件。
//
// 修复两处：
// - **布局**：双向载体里两条在角部各让出另一条的全部占位带（视觉 12 +
//   视口边距 1 = 13——按本件条带规格推出，官方 14 含每条四周 1px 内衬、
//   本件规格无此内衬）；箭头位置 / thumb 旅行区 / 命中带都从截短后的长度
//   推出；角格空白自然无操作、不触发任一条悬停。两条命中带各比视觉条带宽
//   3px（内容侧命中余量），截短后余量在角内缘交叠 3×3——矩形命中带做不出
//   L 形，这片归纵条（与按压命中同口径：纵条后注册）；
// - **按压压制**：任一条被按住期间（含拖动），另一条的悬停判定按「指针不在
//   带内」处理；被按的那条自己不变。
//
// 红形态（修复前，`red-j-r1.log`）：J1 两条都展开；J2 命中带仍是全长、角格
// 点击步进纵条 (0,58)、纵条 Increase 箭头位点击是翻页 (0,436)、横条
// Increase 箭头位点击是翻页 (344,0)、thumb 拖到底下缘到 B−12；J3 横条被带
// 展开。
// ---------------------------------------------------------------------------

/// 双向角部让位量 = 另一条的全部占位带（视觉 12 + 视口边距 1）。
const SV_BOTH_YIELD: f32 = egui_fluent2::SCROLL_BAR_MARGIN + egui_fluent2::SCROLL_BAR_SIZE;

/// J 组载体（双向 900×900 内容——`auto_shrink(false)` 钉满视口 344×464；
/// 钉死面与 build_sv 逐项同构；内容闭包 = `render_contents_sized`，右、下缘
/// 各留白 20px 使条带采样列 / 行无内容像素；行为断言 harness 不换装）。
fn build_both() -> egui_kittest::Harness<'static, SvHState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规）
        .with_step_dt(1.0 / 60.0) // 帧步钉死（40 §0——与断言夹具同源）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(360.0, 480.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原（40 §0——「全透明」扫描语义前提，见文件头）
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut SvHState| {
                state.host = ui.available_rect_before_wrap();
                let out = ScrollViewer::new()
                    .both()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        render_contents_sized(ui, 900.0, 900.0, SV_SIZED_VIEWPORT)
                    });
                state.content_size = out.content_size;
                state.inner_rect = out.inner_rect;
                state.hbar_rect = out.hbar.as_ref().map_or(Rect::NOTHING, |r| r.rect);
                state.vbar_rect = out.vbar.as_ref().map_or(Rect::NOTHING, |r| r.rect);
                state.offset = out.state.clamped_offset();
            },
            SvHState {
                host: Rect::NOTHING,
                content_size: Vec2::ZERO,
                inner_rect: Rect::NOTHING,
                hbar_rect: Rect::NOTHING,
                vbar_rect: Rect::NOTHING,
                offset: Vec2::ZERO,
            },
        )
}

/// J 组双向载体建树 2 帧（双 thin 初始）。
fn build_both_thin() -> egui_kittest::Harness<'static, SvHState> {
    let mut harness = build_both();
    harness.step();
    harness.step();
    harness
}

/// J1 角格悬停两条都不展开（40 §一 J1 行）：指针停在角格中心 36 帧（≥ 0.4s
/// 驻留 + 0.167s 收敛）→ 纵 R−12 列透明、横 B−12 行透明（两条都未展开）；
/// 两条细条仍在。
///
/// 红形态 = 两条命中带在角部重叠、两条驻留计时同走（修复前两条都展开）。
#[test]
fn j1_corner_hover_expands_neither_bar() {
    let mut harness = build_both_thin();
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.right() - 7.0, r.bottom() - 7.0)); // 角格中心
    for _ in 0..36 {
        harness.step();
    }
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    assert_eq!(
        column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()),
        0,
        "J1：角格悬停 36 帧，纵条不应展开（R−12 列应透明）"
    );
    assert_eq!(
        row_max_alpha(&img, r.bottom() - 12.0, r.left(), r.right()),
        0,
        "J1：角格悬停 36 帧，横条不应展开（B−12 行应透明）"
    );
    assert!(
        column_max_alpha(&img, r.right() - 7.0, r.top(), r.bottom()) > 0,
        "J1：纵条细条仍在"
    );
    assert!(
        row_max_alpha(&img, r.bottom() - 7.0, r.left(), r.left() + 30.0) > 0,
        "J1：横条细条仍在"
    );
}

/// J2 角格让位几何 + 角格点击无操作 + 两枚端部箭头各自可点（40 §一 J2 行）：
/// - ① 命中带：纵条 = [R−16, R] × [top, B−13]、横条 = [left, R−13] ×
///   [B−16, B]（各自让出另一条的占位带 13 = 边距 1 + 条宽 12）；
/// - ② 点击：角格中心点击 → offset 不变 (0, 0)；纵条 Increase 箭头（下端，
///   中心 (R−7, B−19)）→ settled (0, 58)（`small_change(464)` = 464/8）；
///   横条 Increase 箭头（右端，中心 (R−19, B−7)）→ settled (43, 0)
///   （`small_change(344)` = 344/8）——修复前横条右箭头点不到（点它步进纵条）；
/// - ③ thumb 旅行区随条带截短：纵条 thumb 拖到底 → 下缘 = 条带底 − 箭头 12
///   = B−25（全色末行 B−26、B−25 行起无 thumb 像素）；横条 thumb 拖到右端 →
///   右缘 = R−25（全色末列 R−26、R−25 列起无 thumb 像素）。
#[test]
fn j2_corner_yield_click_noop_and_end_arrows() {
    let harness = build_both_thin();
    let r = harness.state().inner_rect;
    let hit_band = egui_fluent2::SCROLL_BAR_HIT_BAND;
    let arrow = egui_fluent2::SCROLL_ARROW_SIZE;
    // ① 命中带几何
    {
        let s = harness.state();
        assert_rect_close(
            s.vbar_rect,
            Rect::from_min_max(
                pos2(r.right() - hit_band, r.top()),
                pos2(r.right(), r.bottom() - SV_BOTH_YIELD),
            ),
            "J2① 纵条命中带应在角部让出横条占位带 13",
        );
        assert_rect_close(
            s.hbar_rect,
            Rect::from_min_max(
                pos2(r.left(), r.bottom() - hit_band),
                pos2(r.right() - SV_BOTH_YIELD, r.bottom()),
            ),
            "J2① 横条命中带应在角部让出纵条占位带 13",
        );
    }
    // ② 点击三分支（各用全新载体——值断言后置 settled：点击写回走 default()
    // 滑行，≥22 帧收敛）
    let corner = pos2(r.right() - 7.0, r.bottom() - 7.0);
    let v_inc = pos2(r.right() - 7.0, r.bottom() - SV_BOTH_YIELD - arrow * 0.5);
    let h_inc = pos2(r.right() - SV_BOTH_YIELD - arrow * 0.5, r.bottom() - 7.0);
    for (what, at, want) in [
        ("角格中心点击（应无操作）", corner, vec2(0.0, 0.0)),
        ("纵条 Increase 箭头点击", v_inc, vec2(0.0, 58.0)),
        ("横条 Increase 箭头点击", h_inc, vec2(43.0, 0.0)),
    ] {
        let mut h = build_both_thin();
        h.drag_at(at);
        h.step();
        h.drop_at(at);
        h.step();
        for _ in 0..24 {
            h.step();
        } // settled
        let o = h.state().offset;
        assert!(
            (o - want).length() <= 0.5,
            "J2② {what} → settled offset 应为 ({}, {})，实测 ({}, {})",
            want.x,
            want.y,
            o.x,
            o.y
        );
    }
    // ③ thumb 旅行区随条带截短——纵条拖到底
    let mut harness = build_both_thin();
    harness.drag_at(pos2(r.right() - 7.0, r.top() + 40.0)); // 按住纵条 thumb
    harness.step();
    harness.hover_at(pos2(r.right() - 7.0, r.bottom() - 40.0)); // 拖到底（按住不放）
    for _ in 0..3 {
        harness.step();
    }
    {
        let o = harness.state().offset;
        assert!(
            (o.y - 436.0).abs() <= 0.5,
            "J2③ 纵条 thumb 拖到底 offset.y 应为 max_offset 436（900 − 464），实测 {}",
            o.y
        );
    }
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    assert_eq!(
        pixel_at(&img, r.right() - 7.0, r.bottom() - 26.0)[3],
        255,
        "J2③ 纵条 thumb 拖到底：全色末行应为 B−26（下缘 = 条带底 B−13 − 箭头 12）"
    );
    assert_eq!(
        pixel_at(&img, r.right() - 7.0, r.bottom() - 25.0)[3],
        0,
        "J2③ 纵条 thumb 拖到底：B−25 行起应无 thumb 像素（该区是 Increase 箭头位）"
    );
    // ③ 横条拖到右端
    let mut harness = build_both_thin();
    harness.drag_at(pos2(r.left() + 40.0, r.bottom() - 7.0)); // 按住横条 thumb
    harness.step();
    harness.hover_at(pos2(r.right() - 40.0, r.bottom() - 7.0)); // 拖到右端（按住不放）
    for _ in 0..3 {
        harness.step();
    }
    {
        let o = harness.state().offset;
        assert!(
            (o.x - 556.0).abs() <= 0.5,
            "J2③ 横条 thumb 拖到右端 offset.x 应为 max_offset 556（900 − 344），实测 {}",
            o.x
        );
    }
    let img = harness.render().expect("渲染成功");
    assert_eq!(
        pixel_at(&img, r.right() - 26.0, r.bottom() - 7.0)[3],
        255,
        "J2③ 横条 thumb 拖到右端：全色末列应为 R−26（右缘 = 条带右 R−13 − 箭头 12）"
    );
    assert_eq!(
        pixel_at(&img, r.right() - 25.0, r.bottom() - 7.0)[3],
        0,
        "J2③ 横条 thumb 拖到右端：R−25 列起应无 thumb 像素（该区是 Increase 箭头位）"
    );
}

/// J3 按压压制——按住一条期间另一条不展开（40 §一 J3 行）：
/// - ① 按住纵条 thumb 拖进横条带本区（角格以左 (R−60, B−7)）停 36 帧 →
///   横条 B−12 行透明（未展开）；
/// - ② 按住纵条 Increase 箭头（非拖动）后指针滑进横条带本区停 36 帧 →
///   横条未展开（官方按下即捕获，不只拖 thumb）。
///
/// 红形态 = 另一条命中带照常计驻留（修复前 36 帧后被带展开）。
#[test]
fn j3_pressing_one_bar_suppresses_the_other() {
    let mut harness = build_both_thin();
    let r = harness.state().inner_rect;
    let into_h_band = pos2(r.right() - 60.0, r.bottom() - 7.0);
    // ① 拖纵条 thumb 进横条带本区
    harness.drag_at(pos2(r.right() - 7.0, r.top() + 40.0));
    harness.step();
    harness.hover_at(into_h_band);
    for _ in 0..36 {
        harness.step();
    }
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert_eq!(
            row_max_alpha(&img, r.bottom() - 12.0, r.left(), r.right() - 20.0),
            0,
            "J3① 按住纵条 thumb 期间，横条不应展开（B−12 行应透明）"
        );
    }
    // ② 按住纵条 Increase 箭头（非拖动）后滑进横条带本区
    let mut harness = build_both_thin();
    let v_inc = pos2(
        r.right() - 7.0,
        r.bottom() - SV_BOTH_YIELD - egui_fluent2::SCROLL_ARROW_SIZE * 0.5,
    );
    harness.drag_at(v_inc);
    harness.step();
    harness.hover_at(into_h_band);
    for _ in 0..36 {
        harness.step();
    }
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert_eq!(
            row_max_alpha(&img, r.bottom() - 12.0, r.left(), r.right() - 20.0),
            0,
            "J3② 按住纵条箭头期间，横条不应展开（B−12 行应透明）"
        );
    }
}

// ---------------------------------------------------------------------------
// J5：命中带交叠归纵条 + 对称向按压压制（overall-r2 N5——「3×3 交叠归纵条」
// 规则此前零断言：把规则去掉，断言全绿）。
//
// 两条命中带（各 16）在角内缘交叠 3×3（[R−16, R−13] × [B−16, B−13]）——
// 矩形命中带做不出 L 形，这片归纵条：指针同时在两条命中矩形内时只算纵条
// （悬停只展开纵条）；按压命中同理（egui 同距取后注册者 = 纵条，点击走
// 纵条通道）。J3 只测「纵压横」一个方向——对称向（按住横条期间纵条不被
// 带开）走同一段压制逻辑，这里补锚。
//
// 判别力留档（`red-n5-m1-r2.log` / `red-n5-m2-r2.log`——行为已在、写入即
// 绿，红档由临时变异产生，跑完字节级还原后转绿 `green-n5-r2.log`）：
// M1 去掉「交叠归纵条」（`!v_contains`）→ ① 红（两条都展开）；M2 去掉
// 按压压制 → ③ 红（纵条被带展开）。
// ---------------------------------------------------------------------------

/// J5 命中带交叠归纵条 + 对称向按压压制（40 §一 J5 行）：
/// - ① 指针停在交叠片内 (R−15, B−15) 36 帧 → 只有纵条展开（R−12 列非
///   透明、横 B−12 行透明）；
/// - ② 交叠片内点击 → settled offset (0, 58)（纵条 Increase 箭头步进
///   `small_change(464)`；横条不动）；
/// - ③ 按住横条 thumb 拖进纵条带本区（角格以上 (R−7, B−60)）停 36 帧 →
///   纵条 R−12 列透明（未展开）。
#[test]
fn j5_hit_band_overlap_goes_to_vertical_bar() {
    // ① 交叠片内悬停 36 帧——只有纵条展开
    let mut harness = build_both_thin();
    let r = harness.state().inner_rect;
    let overlap = pos2(r.right() - 15.0, r.bottom() - 15.0); // 3×3 交叠片内
    harness.hover_at(overlap);
    for _ in 0..36 {
        harness.step();
    }
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert!(
            column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()) > 0,
            "J5① 交叠片悬停 36 帧：纵条应展开（R−12 列非透明——交叠片归纵条）"
        );
        assert_eq!(
            row_max_alpha(&img, r.bottom() - 12.0, r.left(), r.right() - 16.0),
            0,
            "J5① 交叠片悬停 36 帧：横条不应展开（B−12 行应透明——指针不算在横带内）"
        );
    }
    // ② 交叠片内点击——走纵条 Increase 箭头（纵条基矩形底端 12px），横条不动
    //   （全新载体；值断言后置 settled——点击写回走 default() 滑行）
    let mut harness = build_both_thin();
    harness.drag_at(overlap);
    harness.step();
    harness.drop_at(overlap);
    harness.step();
    for _ in 0..24 {
        harness.step();
    } // settled
    let o = harness.state().offset;
    assert!(
        (o - vec2(0.0, 58.0)).length() <= 0.5,
        "J5② 交叠片点击 → settled offset 应为 (0, 58)（纵条 Increase 步进 small_change(464)；横条不动），实测 ({}, {})",
        o.x,
        o.y
    );
    // ③ 对称向按压压制——按住横条 thumb 拖进纵条带本区停 36 帧
    let mut harness = build_both_thin();
    harness.drag_at(pos2(r.left() + 40.0, r.bottom() - 7.0)); // 按住横条 thumb
    harness.step();
    harness.hover_at(pos2(r.right() - 7.0, r.bottom() - 60.0)); // 拖进纵条带本区
    for _ in 0..36 {
        harness.step();
    }
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        assert_eq!(
            column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom()),
            0,
            "J5③ 按住横条 thumb 期间，纵条不应展开（R−12 列应透明）"
        );
    }
}

// ---------------------------------------------------------------------------
// J4：角格吸收指针输入（overall-r2 N4 + N3）。
//
// 官方：ScrollView 模板的角格是 `PART_ScrollBarsSeparator`——Border，背景是
// 透明画刷（ControlFillColorTransparentBrush），Opacity 0，模板里最后一个
// 声明（最上层）——ScrollView.xaml L169；老代 ScrollViewer_themeresources.xaml
// L216 的 ScrollBarSeparator 同构。XAML 里 Border 的背景画刷非空就参与命中
// （透明画刷照常命中，Opacity 不影响命中——learn.microsoft.com 事件路由
// 概览「Hit testing and input events」节：画刷为 null 才不可命中；
// `UIElement.Opacity` 页：「An Opacity value of 0 does not exclude an
// object from hit testing」）：角格上的指针事件落在 separator 上；它是
// ScrollPresenter 的兄弟节点而非祖先，事件不会传到 presenter——下层内容
// 收不到点击与悬停。
//
// 缺陷（修复前）：角格 13×13 不注册任何命中件，点击落到下层内容——把一枚
// 按钮贴在视口右下角，点角格中心按钮被点中。另（N3）：egui 命中外扩半径
// 默认 5，角格内缘贴两条命中带 5 像素以内仍归最近的一条（等距归纵条），
// 角格真正的空操作区只有外侧约 7×7。
//
// 修复：两条都在且未禁用时，角格 [R−13, R] × [B−13, B] 注册一个不绘制的
// 命中件（感知同条带 click|drag，不注册 a11y 节点——J6）——整格不响应任一
// 条的悬停（命中件是指针下的直接命中，优先于 5 像素内的近命中条带），
// 点击与拖动不落到下层内容。条全隐后同样注册（贴官方——overall-r3 Q1
// 裁定路径 B）：官方 ScrollBar 控件自身有最小宽高 12
// （ScrollBar_themeresources.xaml L200-202 `MinWidth` / `MinHeight`），
// 全隐态折叠的只是模板内部的根，控件占位不受影响，角格 separator 恒
// 14×14 可命中，可见性只随两条是否在场（ScrollView.cpp L1709-1713）
// ——静态读档推断，未实机验证。禁用时不注册：点击落到同样禁用的内容，
// 标准控件下效果等价（官方禁用态整棵子树不响应输入）。
//
// 红形态：修复前（`red-n4-r2.log`——三段读数一次收集后统一断言）① 角格
// 中心点击把下层按钮点中（计数 2 ≠ 1）；② 角格内缘点 (R−10, B−10) 悬停
// 36 帧纵条被带展开（R−12 列非透明）。③ 段经 overall-r3 Q1 反转——原断言
// 「条全隐后点角格穿透到按钮（计数 1）」，现断言「仍被吸收（计数 0）」：
// 反转后的断言对反转前的代码跑红（`red-n4-q1-r3.log`：计数 1 ≠ 0），去
// 掉注册条件里的两个 hidden 判定后转绿（`green-n4-q1-r3.log`）。
// ---------------------------------------------------------------------------

/// J4 状态袋（角格命中件载体——输出面读回 + 角落按钮 rect 与点击计数）。
struct SvCornerState {
    /// 视口屏幕 rect（输出面读回——条落位基准）。
    inner_rect: Rect,
    /// clamped_offset（写回锚直读）。
    offset: Vec2,
    /// 两条都在（`vbar` / `hbar` 均 Some——双向溢出载体的前置）。
    both_bars: bool,
    /// 角落按钮 rect（内容闭包内读回）。
    button_rect: Rect,
    /// 角落按钮点击计数。
    clicks: u32,
}

/// 双向载体 + 角落按钮（J4 基座——钉死面与 build_both 逐项同构）。内容 =
/// 900×900 定尺寸占位块（绘制只画视口可见区内缩 20 的留白——
/// `render_contents_sized` 同式，条带采样列 / 行无内容像素）+ 一枚贴视口
/// 右下角的按钮 60×40（内容位 = 视口原点 + 344×464 的右下角）：offset 0
/// 时按钮的右下 13×13 落在角格正下方，左上部分不被任何命中带盖住（对照
/// 点击位 (R−50, B−30)——离纵条命中带 34px、横条命中带 14px）。
fn build_both_corner_button() -> egui_kittest::Harness<'static, SvCornerState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规）
        .with_step_dt(1.0 / 60.0) // 帧步钉死（40 §0——与断言夹具同源）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(360.0, 480.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原（40 §0——「全透明」扫描语义前提，见文件头）
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            |ui, state: &mut SvCornerState| {
                let out = ScrollViewer::new()
                    .both()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(900.0, 900.0), Sense::hover());
                        // 占位块绘制 = 块 ∩ 可见区后右、下缘各内缩 20（offset 0
                        // 载体内容原点 = 视口原点）
                        let visible =
                            rect.intersect(Rect::from_min_size(rect.min, SV_SIZED_VIEWPORT));
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                visible.min,
                                visible.size() - Vec2::splat(SV_CONTENT_RIGHT_INSET),
                            ),
                            0.0,
                            SV_CONTENT_COLOR,
                        );
                        // 角落按钮：贴视口右下角 60×40
                        let button = ui.put(
                            Rect::from_min_max(
                                rect.min + SV_SIZED_VIEWPORT - Vec2::new(60.0, 40.0),
                                rect.min + SV_SIZED_VIEWPORT,
                            ),
                            egui::Button::new("K").min_size(vec2(60.0, 40.0)),
                        );
                        if button.clicked() {
                            state.clicks += 1;
                        }
                        state.button_rect = button.rect;
                    });
                state.inner_rect = out.inner_rect;
                state.offset = out.state.clamped_offset();
                state.both_bars = out.vbar.is_some() && out.hbar.is_some();
            },
            SvCornerState {
                inner_rect: Rect::NOTHING,
                offset: Vec2::ZERO,
                both_bars: false,
                button_rect: Rect::NOTHING,
                clicks: 0,
            },
        )
}

/// J4 角格吸收指针输入（40 §一 J4 行）：
/// - ① 角格中心点击：下层按钮不被点中（计数不变）、offset 不变；对照 =
///   按钮未被条带盖住的部位可点（计数 1）；
/// - ② 角格内缘点 (R−10, B−10)（离两条命中带各 3 像素）悬停 36 帧 → 两条
///   都不展开（R−12 列、B−12 行透明）；
/// - ③ 两条全隐后点角格：点击仍被吸收（计数仍 0）、offset 不变；对照 =
///   全隐后按钮未被角格盖住的部位可点（计数 1）。
#[test]
fn j4_corner_absorbs_pointer_input() {
    let mut problems = Vec::new();
    let click_at = |harness: &mut egui_kittest::Harness<'static, SvCornerState>, at| {
        harness.drag_at(at);
        harness.step(); // 按下帧
        harness.drop_at(at);
        harness.step(); // 释放帧（点击登记）
        harness.step();
    };
    // —— ① 角格中心点击 ——
    let mut harness = build_both_corner_button();
    harness.step();
    harness.step();
    let r = harness.state().inner_rect;
    assert!(harness.state().both_bars, "J4 前置：双向溢出载体两条都在");
    let btn = harness.state().button_rect;
    let want = Rect::from_min_max(pos2(r.right() - 60.0, r.bottom() - 40.0), r.max);
    assert_rect_close(btn, want, "J4 前置：角落按钮贴视口右下角 60×40");
    let corner = pos2(r.right() - 7.0, r.bottom() - 7.0);
    assert!(btn.contains(corner), "J4 前置：角格中心落在按钮内");
    click_at(&mut harness, pos2(r.right() - 50.0, r.bottom() - 30.0)); // 对照位
    assert_eq!(
        harness.state().clicks,
        1,
        "J4 对照：按钮未被条带盖住的部位可点"
    );
    click_at(&mut harness, corner);
    let (clicks, offset) = (harness.state().clicks, harness.state().offset);
    if clicks != 1 {
        problems.push(format!(
            "① 角格中心点击落到下层内容：按钮计数 {clicks}，应仍为 1"
        ));
    }
    if offset.length() > 0.5 {
        problems.push(format!(
            "① 角格点击不应滚动：offset 实测 ({}, {})",
            offset.x, offset.y
        ));
    }
    // —— ② 角格内缘点悬停 36 帧（J1 同载体——角格正下方是无交互的占位内容；
    //    若正下方恰是可交互控件，egui 的直接命中优先于 5 像素内的近命中，
    //    修复前也不会带开条带，所以这里必须用无交互内容才测得出）——
    let mut harness = build_both_thin();
    let r = harness.state().inner_rect;
    harness.hover_at(pos2(r.right() - 10.0, r.bottom() - 10.0));
    for _ in 0..36 {
        harness.step();
    }
    {
        let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let img = harness.render().expect("渲染成功");
        let v = column_max_alpha(&img, r.right() - 12.0, r.top(), r.bottom());
        let h = row_max_alpha(&img, r.bottom() - 12.0, r.left(), r.right());
        if v > 0 || h > 0 {
            problems.push(format!(
                "② 角格内缘点悬停 36 帧有条被带展开：R−12 列 maxα = {v}、B−12 行 maxα = {h}（都应透明）"
            ));
        }
    }
    // —— ③ 两条全隐后点角格——点击仍被角格吸收（不落到下层按钮）——
    let mut harness = build_both_corner_button();
    harness.step();
    harness.step();
    let r = harness.state().inner_rect;
    // 滚动活动锚：滚下 10 再滚回 10（offset 回 0——角落按钮仍在角格正下方）
    wheel_scroll(&mut harness, 10.0);
    wheel_scroll(&mut harness, -10.0);
    for _ in 0..132 {
        harness.step();
    } // hidden settled
    let _guard = RENDER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let img = harness.render().expect("渲染成功");
    let off = harness.state().offset;
    let v = column_max_alpha(&img, r.right() - 7.0, r.top(), r.bottom() - 41.0);
    let h = row_max_alpha(&img, r.bottom() - 7.0, r.left(), r.right() - 61.0);
    if off.length() > 0.5 || v > 0 || h > 0 {
        problems.push(format!(
            "③ 前置不成立：offset {off:?}、纵 thumb 列 maxα {v}、横 thumb 行 maxα {h}（应 offset 0 且两条全隐）"
        ));
    } else {
        click_at(&mut harness, pos2(r.right() - 7.0, r.bottom() - 7.0));
        let (clicks, off) = (harness.state().clicks, harness.state().offset);
        if clicks != 0 {
            problems.push(format!(
                "③ 条全隐后点角格落到下层内容：按钮计数 {clicks}，应仍为 0"
            ));
        }
        if off.length() > 0.5 {
            problems.push(format!(
                "③ 条全隐后点角格不应滚动：offset 实测 ({}, {})",
                off.x, off.y
            ));
        }
        // 对照：条全隐后按钮未被角格盖住的部位仍可点——载体在、点击通道
        // 通，上一步的「不响应」才是角格吸收
        click_at(&mut harness, pos2(r.right() - 50.0, r.bottom() - 30.0));
        let clicks = harness.state().clicks;
        if clicks != 1 {
            problems.push(format!(
                "③ 对照：条全隐后按钮未被角格盖住的部位应可点：按钮计数 {clicks}，应为 1"
            ));
        }
    }
    drop(_guard);
    assert!(
        problems.is_empty(),
        "J4 角格应吸收指针输入：\n{}",
        problems.join("\n")
    );
}

// ---------------------------------------------------------------------------
// J6：角格命中件不注册无障碍节点（overall-r3 Q5——此前只写在文档里、零断言）。
//
// 官方角格 separator 是透明画刷 Border，模板没给它 AutomationProperties，
// 不进无障碍树。本件角格命中件只调 `ui.interact`、不设 `widget_info`——这
// 本身不够：egui 0.38 的 `Sense::click_and_drag()` 自带可聚焦位，可聚焦控件
// 在 `Context::create_widget` 里都会被建无障碍节点并进 Tab 链
// （egui-0.38.1 context.rs:1581「Make sure anything that can receive focus has
// an AccessKit node」）。所以命中件的感知须减去可聚焦位
// （`Sense::click_and_drag() - Sense::focusable_noninteractive()`）才真正
// 不注册节点。
//
// 判别面：树内**任何角色**的节点里，「只占角格这一小块」的节点数 == 0
// ——矩形盖住角格中心 (R−7, B−7)，却不盖两条命中带各自的本区点
// (R−7, B−30)（只在纵带内）与 (R−30, B−7)（只在横带内）。祖先容器节点
// （窗口、面板、滚动视图）与下层按钮节点都同时盖住这三点，纵 / 横条带的
// ScrollBar 节点各只盖住一个本区点，均被排除。载体 = `build_both_corner_button`
// （J4 基座）：角格正下方压着一枚可交互按钮，树里确有与角格相交的真实
// 节点——排除法不是空集上的恒真。
//
// 红形态（`red-j6-writein-r3.log`——写入即红，修复前感知 = 可聚焦的
// `Sense::click_and_drag()`）：角格矩形处 1 个 role Unknown 节点；减去
// 可聚焦位后转绿（`green-j6-r3.log`）。测试侧假红三处先修测试（修后重跑
// 才是功能缺失红）：首跑全节点扫描用 kittest `Node::rect()`，树里有不带
// 矩形的容器节点，`rect()` 的 `expect` 直接 panic
// （`j6-writein-r3-firstrun.log`）；改用谓词后闭包参数缺类型标注编译错、
// `By::predicate` 误当关联函数调用编译错（`j6-writein-r3-compileerr.log`）。
// ---------------------------------------------------------------------------

/// J6 角格命中件不注册无障碍节点（40 §一 J6 行）：双向载体 + 角落按钮，
/// 树内「只占角格这一小块」的节点（任何角色）数 == 0；前置 = 两条
/// Role::ScrollBar 节点在、角落按钮节点在。
#[test]
fn j6_corner_hit_widget_registers_no_a11y_node() {
    let mut harness = build_both_corner_button();
    harness.step();
    harness.step();
    let r = harness.state().inner_rect;
    assert!(harness.state().both_bars, "J6 前置：双向溢出载体两条都在");
    assert_eq!(
        harness.get_all_by_role(Role::ScrollBar).count(),
        2,
        "J6 前置：双向载体两个 Role::ScrollBar 节点在"
    );
    // 角落按钮节点在（树里有与角格相交的真实节点——判别面不是空集）
    let btn = harness.state().button_rect;
    let close =
        |a: Rect, b: Rect| (a.min - b.min).length() <= 0.5 && (a.max - b.max).length() <= 0.5;
    let button_nodes = harness
        .query_all_by_role(Role::Button)
        .filter(|n| close(n.rect(), btn))
        .count();
    assert_eq!(button_nodes, 1, "J6 前置：角落按钮节点在");
    let corner = pos2(r.right() - 7.0, r.bottom() - 7.0);
    let v_only = pos2(r.right() - 7.0, r.bottom() - 30.0);
    let h_only = pos2(r.right() - 30.0, r.bottom() - 7.0);
    // 全节点扫描读 `raw_bounds()`（egui 写入的逻辑坐标矩形）——树里有不带
    // 矩形的容器节点，kittest `Node::rect()` 遇到它们直接 panic，不能用于
    // 全节点遍历；没有矩形的节点不可能占角格
    let confined: Vec<String> = harness
        .query_all(
            By::new().predicate(|n: &egui_kittest::kittest::AccessKitNode<'_>| {
                n.raw_bounds().is_some_and(|b| {
                    let b = Rect::from_min_max(
                        pos2(b.x0 as f32, b.y0 as f32),
                        pos2(b.x1 as f32, b.y1 as f32),
                    );
                    b.contains(corner) && !b.contains(v_only) && !b.contains(h_only)
                })
            }),
        )
        .map(|n| format!("{n:?}"))
        .collect();
    assert!(
        confined.is_empty(),
        "J6 角格命中件不应注册无障碍节点，树内占角格的节点 {} 个：\n{}",
        confined.len(),
        confined.join("\n")
    );
}

// ---------------------------------------------------------------------------
// G3：条带不进 Tab 焦点链（overall-r3 合并修单实测申报的出入——主控裁定修）。
//
// 官方：ScrollBar 的 `DefaultScrollBarStyle` 把 `IsTabStop` 设为 `False`
// （ScrollBar_themeresources.xaml L206，隐式样式 L199 基于它）——滚动条整体
// 不进 Tab 焦点链（10-ui §11 既有表述）。
//
// 缺陷（修复前）：两条命中带的感知是可聚焦的 `Sense::click_and_drag()`
// （CLICK | FOCUSABLE | DRAG）。egui 0.38 的 `Context::create_widget`（context.rs:1536）对可
// 聚焦控件调 `memory.interested_in_focus`（context.rs:1557-1559「Register this widget
// as being interested in getting keyboard focus」）——登记进焦点链：Tab 与
// Shift+Tab 都会把焦点落到条带上，a11y 节点带 Focus 动作（读屏可请求
// 聚焦滚动条）。角格命中件同根因，J6 已修；条带当时只报未修。
//
// 修复：条带感知减去可聚焦位（`Sense::click_and_drag() -
// Sense::focusable_noninteractive()`，与角格命中件同式）。条带的 a11y 节点
// 不靠可聚焦位得来：`Response::widget_info` 内部调
// `Context::accesskit_node_builder`，节点不存在就创建——Role::ScrollBar
// 节点照常注册（hidden / 禁用态的 hover-only 条带本来就是经这一步注册
// 的），节点上只是不再有 Focus 动作。补充变异 M2 实证这一步是注册通道：
// 去掉两处 `widget_info` → 零 ScrollBar 节点，G1 / J6 / G3 前置全红
// （`red-a11y-m2-r4.log`）。
//
// 判别面：夹具 = 文本框 A / 滚动视图 / 文本框 B 自上而下，除条带外只有
// 两枚文本框可聚焦。条带不在焦点环上 ⇔ Tab 四按的轨迹是 [A, B, A, B]
// （第三按回绕到 A——正向、回绕两段都跳过条带）；接着 Shift+Tab 三按是
// [A, B, A]（反向同样跳过）。前置 = 树内 ScrollBar 节点数 == 输出面条带
// 响应数 == 条带数——条带确在、只是不进焦点环（没有这道前置，「条带压根
// 没注册」也能让轨迹成立）。两种载体各跑一遍：纵向溢出（一条纵带）/ 双向
// 溢出（横、纵两条）。
//
// 红形态（`red-g3-writein-r4.log`——写入即红，修复前条带感知可聚焦；前置
// 全过）：① Tab 轨迹实测 [A, 纵条, B, A]（纵向溢出）/ [A, 横条, 纵条, B]
// （双向溢出）；② Shift+Tab 轨迹实测 [B, 纵条, A] / [纵条, 横条, A]；③
// 两个载体的 ScrollBar 节点都带 Focus 动作（1 个 / 2 个）。减去可聚焦位后
// 转绿（`green-g3-r4.log`），判别力由变异佐证（回退为可聚焦 → 三段全红、
// G1 / J6 保持绿——`red-g3-m1-r4.log`）。测试侧假红一处先修测试：读节点
// 动作的 `NodeT` trait 未导入，编译错（`red-g3-writein-r4-compileerr.log`）。
// ---------------------------------------------------------------------------

/// G3 状态袋（Tab 链夹具——文本框 A / 滚动视图 / 文本框 B 自上而下）。
#[derive(Default)]
struct SvTabState {
    /// 文本框 A 的内容（夹具里的可聚焦件）。
    text_a: String,
    /// 文本框 B 的内容（同上）。
    text_b: String,
    /// 输出面读回：条带命中响应条数（`vbar` / `hbar` 各计 1——载体确有
    /// 条带的前置）。
    bars: usize,
}

/// Tab 链夹具（`both` = 双向溢出载体，横、纵两条；否则纵向溢出载体，一条
/// 纵带）：视口 344×150（`auto_shrink(false)` + `max_height(150)`）、内容定
/// 尺寸占位块——纵向溢出载体 300×900（窄于视口，纵带落在视口右缘 336..352；
/// 用 900 宽的话非滚动轴视口会按规则扩到内容宽，纵带落到屏幕外的
/// x = 892..908），双向溢出载体 900×900。两枚单行文本框带可访问名 A / B
/// ——夹具里除条带外仅有的可聚焦件（具名是 kittest 可访问名检查对输入件的
/// 要求）。钉死面同 §0，不渲染、无像素读数。
fn build_tab_chain(both: bool) -> egui_kittest::Harness<'static, SvTabState> {
    egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_render_cursor(false) // 合成光标关停（button.rs:454 家规）
        .with_step_dt(1.0 / 60.0) // 帧步钉死（40 §0——与断言夹具同源）
        .with_theme(Theme::Dark)
        .with_size(Vec2::new(360.0, 480.0))
        .with_context_setup(|ctx| {
            install_styles(ctx);
            // 透明底还原（40 §0——夹具钉死面同源；本条不渲染）
            ctx.style_mut_of(Theme::Dark, |style| {
                style.visuals.panel_fill = Color32::TRANSPARENT
            });
        })
        .build_ui_state(
            move |ui, state: &mut SvTabState| {
                ui.add(egui::TextEdit::singleline(&mut state.text_a))
                    .accessible_name("A");
                let mut sv = ScrollViewer::new().auto_shrink(false).max_height(150.0);
                let content = if both {
                    sv = sv.both();
                    Vec2::new(900.0, 900.0)
                } else {
                    Vec2::new(300.0, 900.0)
                };
                let out = sv.show(ui, |ui| {
                    ui.allocate_exact_size(content, Sense::hover());
                });
                state.bars = out.vbar.iter().chain(out.hbar.iter()).count();
                ui.add(egui::TextEdit::singleline(&mut state.text_b))
                    .accessible_name("B");
            },
            SvTabState::default(),
        )
}

/// 当前焦点落点：文本框报 "A" / "B"，条带按形状报 "纵条"（节点高 > 宽）/
/// "横条"，都不在 = "无"（kittest `is_focused` 读 a11y 树的焦点标记——egui
/// 每帧把 `memory.focused()` 写进树）。
fn focused_who(harness: &egui_kittest::Harness<'static, SvTabState>) -> &'static str {
    for name in ["A", "B"] {
        if harness.get_by_label(name).is_focused() {
            return name;
        }
    }
    for node in harness.get_all_by_role(Role::ScrollBar) {
        if node.is_focused() {
            return if node.rect().height() > node.rect().width() {
                "纵条"
            } else {
                "横条"
            };
        }
    }
    "无"
}

/// 按一次 Tab（`shift` = Shift+Tab 反向）后步进两帧，返回焦点落点。
fn step_tab(harness: &mut egui_kittest::Harness<'static, SvTabState>, shift: bool) -> &'static str {
    if shift {
        harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    } else {
        harness.key_press(Key::Tab);
    }
    harness.step();
    harness.step();
    focused_who(harness)
}

/// G3 条带不进 Tab 焦点链（40 §一 G3 行）：纵向溢出与双向溢出两种载体。
/// 前置 = 树内 Role::ScrollBar 节点数 == 输出面条带响应数 == 条带数（1 /
/// 2）；① Tab 四按的焦点轨迹 == [A, B, A, B]（第三按回绕到 A——条带不在
/// 焦点环任何位置）；② 接着 Shift+Tab 三按 == [A, B, A]（反向同样跳过
/// 条带）；③ ScrollBar 节点不带 Focus 动作。
#[test]
fn g3_bands_stay_out_of_tab_chain() {
    let mut problems = Vec::new();
    for (what, both, want_bars) in [("纵向溢出", false, 1), ("双向溢出", true, 2)] {
        let mut harness = build_tab_chain(both);
        harness.step();
        harness.step();
        // 前置（载体不成立时后面的读数没有意义——直接断）
        assert_eq!(
            harness.get_all_by_role(Role::ScrollBar).count(),
            want_bars,
            "G3 前置（{what}）：树内 Role::ScrollBar 节点数"
        );
        assert_eq!(
            harness.state().bars,
            want_bars,
            "G3 前置（{what}）：输出面条带响应数"
        );
        // ①② 焦点轨迹（三段读数一次收集后统一断言）
        let tab_trail: Vec<&str> = (0..4).map(|_| step_tab(&mut harness, false)).collect();
        let shift_trail: Vec<&str> = (0..3).map(|_| step_tab(&mut harness, true)).collect();
        if tab_trail != ["A", "B", "A", "B"] {
            problems.push(format!(
                "① {what}：Tab 四按的焦点轨迹 {tab_trail:?}，应为 [\"A\", \"B\", \"A\", \"B\"]（条带进了 Tab 焦点链）"
            ));
        }
        if shift_trail != ["A", "B", "A"] {
            problems.push(format!(
                "② {what}：Shift+Tab 三按的焦点轨迹 {shift_trail:?}，应为 [\"A\", \"B\", \"A\"]（条带进了反向焦点链）"
            ));
        }
        // ③ Focus 动作
        let with_focus_action: Vec<String> = harness
            .get_all_by_role(Role::ScrollBar)
            .filter(|n| n.accesskit_node().data().supports_action(Action::Focus))
            .map(|n| format!("{n:?}"))
            .collect();
        if !with_focus_action.is_empty() {
            problems.push(format!(
                "③ {what}：{} 个 ScrollBar 节点带 Focus 动作：\n{}",
                with_focus_action.len(),
                with_focus_action.join("\n")
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "G3 条带不应进 Tab 焦点链：\n{}",
        problems.join("\n")
    );
}
