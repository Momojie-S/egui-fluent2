//! Fluent Pivot（页顶分区切换容器；规格：迭代 change 10-ui.md 权威表，
//! 正典回写归 docs/dev/components/pivot.md 文档阶段）。
//!
//! WinUI Pivot：标题头（大字标题项横排）+ 内容面板一体容器——固定分区
//! （不可关闭不可重排、标题即分区名）、内容区可换页的顶层分区轻导航。
//! `selected: usize` 调用方持（官方 SelectedIndex DP 直译——**恒有选中**
//! ，官方初始第 0 项），控件内每帧 clamp 到 len-1；空项集不渲染不动。
//! 与 `tab_view` 的分工判据 = 官方 static/document 二分：文档型页签用
//! `tab_view`；纯视图切换选择器（无内容面板）用 `segmented`。
//!
//! 坑注（三轮设计 review + 官方源逐字直译的机制结论，随实现留档）：
//!
//! - **官方 Win11 指南层不推荐本控件**（learn 设计指引页与 API 页 Remarks
//!   两处原文在案——建议 SelectorBar / NavigationView / TabView 三替代）；
//!   控件未弃用（模板/行为完整维护、Gallery 在册），本库「官方全集驱动」
//!   定位收录——选型时优先考虑三替代
//! - **选中标题 hover/pressed 前景反而变暗**（100%→80%）是官方形态非 bug
//!   （官方 SelectionStates 逐态 setter 直译）；hover 后选中/未选中两档
//!   前景同值（同为 [`Palette::pivot_header_fg_hover`] 80% 槽）——hover 态
//!   区分选中与否**只靠下划线显隐**，勿以前景深浅判选中
//! - **24px 是 Win10 残留字阶档**（现役 Win11 ramp 九档无 24）——官方模板
//!   setter 逐字值直译，非本库自选；[`PIVOT_HEADER_FONT_SIZE`] 住控件旁
//!   不进共享字阶；SemiLight(300) 无承载（字体栈唯 regular+bold 两面——
//!   egui 无字重选择通道，标题以 regular 渲染，缺失申报）；CharacterSpacing
//!   −25 缺失（egui 无字距原语，24px 下 ≈−0.6px/字轻微收紧，不模拟）
//! - **标题项可聚焦**（egui 键盘入口需要）vs 官方 IsTabStop=False 容器持焦
//!   ——egui 化裁定申报；Tab 逐项停靠偏离同 segmented 坑注口径；焦点环贴
//!   rect（家族口径）vs 官方 FocusFollower composition 跟随特化不复刻；
//!   a11y selected 落 Toggled 非 Selected（egui 0.38 框架 gap——
//!   tab_view/segmented 同口径）
//! - **键盘语义高危点**：本件 ←/→ = **直接换选 + 焦点随迁**（官方
//!   OnHeaderKeyDown MoveTo* 直译）——与 segmented「移焦不换选」语义
//!   **相反**（SingleSelectionFollowsFocus=False），两件各随正源互不套用；
//!   到端停（官方「到端走系统移焦」分支不复刻——焦点锁吞方向键，申报）；
//!   **Ctrl+PageUp/Down 换页触发条件 = 指针悬停容器内或焦点在标题项**
//!   （egui 化裁定——官方「焦点在内容区」不可检测 + 防多实例双响应；
//!   容器 rect = 标题条 ∪ 内容面板）；换页焦点暂收/归还语义无 egui 对位
//!   （单页直绘下旧页聚焦控件随页销毁焦点必丢——缺失申报）；Ctrl+Tab
//!   不做（tab_view 同款显式偏离——egui 事件广播双响应风险）
//! - **enabled 是本库家族扩展**：官方 PivotHeaderItem 无 enabled 交互面
//!   （Disabled 是纯视觉档）——点击不响应/键盘步进跳过/Home·End 直切不跳
//!   的三分语义系本库裁定；**直切落 disabled 项时焦点不随迁**（disabled
//!   项不可聚焦）——焦点留原项的聚焦/选中分离态，官方无此概念，申报
//! - **selected 前景复用 `text_primary`**：官方 AltBaseHigh 纯白/纯黑 vs
//!   本库 dark `#E8EAED`——同位偏离申报（segmented TextFill 先例）；
//!   disabled 前景家族口径 `text_muted` + 框架 disabled_alpha 单重承载
//!   （官方 40% 直译值不作绘制色）；[`Palette::pivot_header_fg_hover`]
//!   dark round 参考 `#D2D2D3` 不取（库内截断口径 `#D1D2D2`——SG-5 I2
//!   同款声明）
//! - **内容面板 12px 侧距通道**：egui 0.38 [`UiBuilder`] 无 margin 字段
//!   ——水平侧距经 child Ui `max_rect` 水平内缩
//!   [`PIVOT_ITEM_PADDING_HORIZONTAL`] 等效实现（设计蓝本「child Ui 加
//!   水平 Margin 12」的达成手法变体，决策值 12 不变）
//! - **换选通知**：官方 SelectionChanged 语义 = `*selected` 写回本身
//!   （不另发回调）——变化边沿由调用方 diff
//! - **FlyIn 平移通道兜底案定案**（核实项 1 实测——s3-r1 I-1 勘正定性：
//!   **成本裁定弃用，非可行性裁定**）。主案「内容独立层 +
//!   `Context::set_transform_layer` 层级 transform」的命中问题：egui
//!   0.38 `rect_contains_pointer` 末段有层遮挡判定（context.rs L3711
//!   `layer_id_at(pos) != Some(layer_id)` 即 false），同 order 新建独立
//!   层不经登记则被 `layer_id_at` 判到父层——contains_pointer/click 命中
//!   全 miss（隔离实验 settled 直拍 hover 实证；归因勘正：`Response::
//!   contains_pointer` 的 flags 实来自 **WidgetHits** 路径（带 to_global
//!   反算），不反算的只有 `container_contains_pointer` / `Ui::
//!   rect_contains_pointer` 的层遮挡判定）。**可行性存在**——官方补救
//!   通道在档：`Memory::areas_mut().set_state(layer, AreaState)`（doc
//!   明言供 UiBuilder::layer_id 无 Area 层登记，每 pass 调用、登记后层
//!   置顶、三路命中全通）。**弃用理由 = 成本不成比例**：①每帧层登记
//!   调用；②内容层置顶后 r3-R3-4 容器悬停门控（容器 rect = 标题条 ∪
//!   内容面板的申报语义）需重构；③set_transform_layer 写 memory 跨帧
//!   持久、transform 一帧滞后。定案 = 兜底案 child Ui rect 平移——命中
//!   语义与官方 RenderTransform 同构（闭包直接跑在偏移 rect 上，指针
//!   命中随内容移动），**布局可用区动画期缩 20px 申报**；内容溢出面板
//!   部分不裁（painter clip = CentralPanel 全域——官方 XAML
//!   ClipToBounds=false 同构申报）
//! - **缓做/不做留档**：内容切换 FlyIn 动画（±20px 滑入 767ms + 淡入
//!   333ms——已实现（兜底案平移 + `multiply_opacity` 淡入，双档共用
//!   迁移锚）；**官方两段式的出画相省略申报**：旧页 ±7px/83ms 淡出 67ms
//!   linear 不实现——数值记档供回补口两页并绘，总时长 850ms→767ms，
//!   勿按「缺出画动画」报 bug；「点击标题整页滚动过去」是 UWP 时代印象
//!   残留 = 现源死分支不可达——非现行官方形态）、IsLocked（回补口
//!   `.locked(bool)`）、LeftHeader/RightHeader/Title、
//!   HeaderTemplate/TitleTemplate（XAML 模板机制无 egui 通道）、
//!   SlideInAnimationGroup（附加属性无编排通道）、PivotItemLoading 系
//!   事件（immediate mode 无加载生命周期）、手势 swipe（egui 无 DManip
//!   ——官方三条 swipe guidance 逐字在案：点标题跳区 / 标题区横滑换区 /
//!   内容区横滑换区；UnselectedLocked 标题态 40px 右移淡出 330ms——
//!   手势拖动锁定期专属，连带不做）、Carousel/滚动/导航钮三件套（恒静态
//!   标题形态、超宽横向裁切；**后果申报**：溢出时被裁的是右侧项，选中项
//!   本身可能在裁外且无任何滚动/轮转手段可寻回——消费方按官方「carousel
//!   模式 ≤5 标题」建议控制项数自担；键盘不回绕是静态形态口径）、
//!   ElementSound/Gamepad（无对应通道）——各条回补口非死档；官方死件
//!   不搬运（FocusPipeFill 死资源 / c_easingExponent /
//!   c_pivotFlickAnimationDuration / animate=TRUE 死分支——四件只记档
//!   不进实现）
//! - **qfw 对照警示**：qfw Pivot 是纯标题条阉割版（无内容面板/无手势/
//!   无翻页动画，指示条 16×3 定值 18px 字非官方形态）——消费方拿 qfw
//!   当预期时勿对照本件报「缺 XX」；qfw squash-stretch 指示动画不取
//!   （几何不同构直译断裂）
//! - **快照字体口径**（归 T3 快照阶段落地）：内置字体链无 CJK 与图标
//!   字形——快照中落替换形（allow_missing_glyphs；24px 大字随字体链
//!   渲染），读图层知晓；字形形状归读图，几何与灰阶由断言钉定
//! - **正源层级**：WinUI 3 框架核心件（非 Toolkit）——实机对照入口 =
//!   WinUI Gallery 应用 Pivot 页

use egui::{
    Align, CornerRadius, Key, Layout, Modifiers, Rect, Response, Role, Sense, TextWrapMode, Ui,
    UiBuilder, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::palette::palette;
use crate::spec::CORNER_CONTROL;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----
// 官方资源名 → 具名常量直译（九枚全 pub——20-api 计数封顶）

/// 标题行高 48px（官方 PivotHeaderItem style Height setter 直译——与内容
/// 字高无关的定值行高，垂直居中由本行高承载）
pub const PIVOT_HEADER_HEIGHT: f32 = 48.0;
/// 标题字号 24px（官方 `PivotHeaderItemFontSize` 直译——Win10 残留字阶档
/// 坑注随组件页）
pub const PIVOT_HEADER_FONT_SIZE: f32 = 24.0;
/// 标题项水平内距 12px（官方 `PivotHeaderItemMargin` 12,0,12,0 水平分量）
pub const PIVOT_HEADER_PADDING_HORIZONTAL: f32 = 12.0;
/// 选中下划线（SelectedPipe）高 2px（官方 Height 直译）
pub const PIVOT_PIPE_HEIGHT: f32 = 2.0;
/// 下划线距项底缘 2px（官方 SelectedPipe Margin 0,0,0,2 底分量直译）
pub const PIVOT_PIPE_BOTTOM_MARGIN: f32 = 2.0;
/// 内容面板水平侧距 12px（官方 `PivotItemMargin` 12,0,12,0 水平分量——
/// **与标题内距同值恰合，两资源两常量分开立**：语义位不同，标题项 vs
/// 内容页，坑注申报）
pub const PIVOT_ITEM_PADDING_HORIZONTAL: f32 = 12.0;
/// 内容切换 FlyIn 滑入时长 767ms（官方 `c_flyInTranslationAnimationDuration`
/// 直译）
pub const PIVOT_FLY_IN_SECS: f32 = 0.767;
/// 内容切换 FlyIn 淡入时长 333ms（官方 `c_flyInOpacityAnimationDuration`
/// 直译）
pub const PIVOT_FADE_IN_SECS: f32 = 0.333;
/// 内容切换 FlyIn 滑入距离 20px（官方 `c_flyInTranslationAnimationDistance`
/// 直译——方向符号运行时定）
pub const PIVOT_FLY_IN_DISTANCE: f32 = 20.0;

/// 节点 id salt（tab_view 先例——裸 next_auto_id 撞号会吞 a11y 节点）：
/// 标题项节点全部由同一基值加盐派生；条区容器沿 allocate 自动 id
const ITEM_ID_SALT: &str = "fluent2_pivot_item";

/// FlyIn 滑入与淡入共用缓动曲线（官方 CreateAnimation KeySpline 逐字——
/// 私有不入公开面，segmented `SLIDE_KEY_SPLINE` 先例）
const KEY_SPLINE_FLY_IN: (f32, f32, f32, f32) = (0.1, 0.9, 0.2, 1.0);
/// 上帧选中 temp id salt（FlyIn 边沿检测——segmented
/// `advance_selection_anchor` 手法直取）
const PREV_SEL_SALT: &str = "fluent2_pivot_prev_sel";
/// FlyIn 迁移锚 temp id salt；temp 类型 = `(i8, f64) = (dir, start_time)`
/// （tests/pivot.rs 状态袋捕获的复刻耦合点——核实项 4 预案，salt 改名时
/// 锚断言红不静默失效）
const SEL_ANIM_SALT: &str = "fluent2_pivot_sel_anim";

/// 项参数集（官方 PivotItem 直译——自有属性面唯 `Header`（Item-API
/// 属性表唯一自有项）；无 icon 概念（官方无此属性，TabItem.icon 扩展
/// 不同物——overview 非目标申报）。
///
/// pub 字段直接构造 + [`PivotItem::new`] 构造器链（TabItem 家族口径）。
#[derive(Clone)]
pub struct PivotItem {
    /// 标题文本（官方 PivotItem.Header 直译——PivotItem 唯一自有属性）
    pub header: WidgetText,
    /// 是否可用（**本库家族扩展**——官方 PivotHeaderItem 无 enabled 交互
    /// 面，Disabled 态是纯视觉档；false 时点击不响应、键盘步进跳过、
    /// 渲染落 disabled 档）
    pub enabled: bool,
}

impl PivotItem {
    /// 构造标题项：enabled 默认 true（家族口径）
    pub fn new(header: impl Into<WidgetText>) -> Self {
        Self {
            header: header.into(),
            enabled: true,
        }
    }

    /// 设置是否可用（false = disabled 项）
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Fluent 页顶分区切换容器（WinUI Pivot 直译；**官方 Win11 指南层不
/// 推荐**——选型指引（SelectorBar/NavigationView/TabView 三替代）见
/// 模块坑注；本库「官方全集驱动」定位收录）。
///
/// 标题头（48px 定值行高 / 24px 大字 / 前景灰化四阶 / 2px accent
/// 下划线横贯项全宽瞬切）+ 内容面板（12px 侧距）一体容器；内容切换 =
/// `content(selected)` 闭包（tab_view 口径——底色/装饰归调用方自绘；
/// 内容切换 FlyIn 动画——兜底案 child rect 平移 + 333ms 淡入，坑注见模块头）。
///
/// `selected` 调用方持（官方 SelectedIndex DP 直译——**恒有选中**，
/// 官方初始第 0 项）：每帧 clamp 到 len-1（保恒有选中不变量——
/// tab_view 家族先例）；空项集不渲染不动 `*selected`、零尺寸占位取
/// Response（content 不执行——无选中项即无内容；segmented 空集
/// 先例）。点击/键盘统一写回（内容动画锚随 T2 点亮后与调用方写回
/// 同通道起动画）。
///
/// 返回标题条容器 `Response`（Sense::hover——项级点击经 `*selected`
/// 写回承载，不另发回调；官方 SelectionChanged 语义 = 写回本身，
/// 变化边沿由调用方 diff——坑注申报）。
pub fn pivot(
    ui: &mut Ui,
    selected: &mut usize,
    items: &[PivotItem],
    content: impl FnOnce(&mut Ui, usize),
) -> Response {
    let ui_enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    // id 预查（peek 不消费——tab_view 先例）：项节点全部由同一基值加盐
    // 派生，杜绝撞号吞 a11y 节点
    let id_base = ui.next_auto_id();
    let item_id = |i: usize| id_base.with(ITEM_ID_SALT).with(i);

    let n = items.len();
    // 空项集：不渲染不动 *selected（不钳不写 0）——零尺寸占位仅取回
    // Response，content 不执行（无选中项即无内容）
    if n == 0 {
        let (_, response) = ui.allocate_exact_size(vec2(0.0, 0.0), Sense::hover());
        return response;
    }
    // 恒有选中钳制（tab_view 形直取）
    *selected = (*selected).min(n - 1);

    // ---- 逐项布局预算（24px 标题字号经 [`WidgetText::size`] 施加——
    //      typography `label_at_size` 现役直排同型通道：size override 进
    //      galley section 的 font_id，TextStyle 只供 family 解析——egui
    //      widget_text.rs into_text_and_format：fallback Body.resolve
    //      (= Proportional 14) 后 `font_id.size = 24`，family 不变；s2-r1
    //      C-1 勘正：本施加不可省，省则落 Body 14px 且同参断言不可检——
    //      独立源对账锚 tests/pivot.rs layout_anchors）；项宽 = 12 + 自然
    //      宽 + 12）----
    let mut galleys = Vec::with_capacity(n);
    let mut item_widths = Vec::with_capacity(n);
    for item in items {
        let galley = item
            .header
            .clone()
            .size(PIVOT_HEADER_FONT_SIZE)
            .into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Body,
            );
        item_widths.push(PIVOT_HEADER_PADDING_HORIZONTAL * 2.0 + galley.size().x);
        galleys.push(galley);
    }

    // ---- 标题条容器（hover 级不抢命中——tab_view strip 先例；无容器底
    //      无底线：官方 PivotHeaderBackground 全透明直译；高 = 定值 48）----
    let available = ui.available_width();
    let (strip_rect, strip_resp) =
        ui.allocate_exact_size(vec2(available, PIVOT_HEADER_HEIGHT), Sense::hover());
    strip_resp.widget_info(|| WidgetInfo::labeled(Role::List, ui_enabled, String::new()));

    // 接缝修正后贴接条区底（tab_view 内容区封装先例）；容器悬停载体 =
    // 标题条 ∪ 内容面板（r3-R3-4 钉定——官方「焦点在内容区」的申报语义
    // 靠此成立，不得缩窄为标题条）
    ui.add_space(-ui.spacing().item_spacing.y);
    let panel_rect = Rect::from_min_max(
        pos2(strip_rect.left(), strip_rect.bottom()),
        pos2(ui.max_rect().right(), ui.max_rect().bottom()),
    );
    let panel_resp = ui.allocate_rect(panel_rect, Sense::hover());

    let mut item_rects = Vec::with_capacity(n);
    let mut x = strip_rect.left();
    for w in &item_widths {
        item_rects.push(Rect::from_min_size(
            pos2(x, strip_rect.top()),
            vec2(*w, PIVOT_HEADER_HEIGHT),
        ));
        x += w;
    }

    // ---- 交互注册（enabled 项 Sense::click——自带 FOCUSABLE + Space/
    //      Enter 合成点击白得；disabled 项 hover 级：点击不响应、焦点
    //      结构性跳过——nav_view 先例；a11y enabled=false 经 WidgetInfo
    //      透传）----
    let mut responses = Vec::with_capacity(n);
    for (i, item) in items.iter().enumerate() {
        let enabled = ui_enabled && item.enabled;
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let resp = ui.interact(item_rects[i], item_id(i), sense);
        resp.widget_info(|| {
            WidgetInfo::selected(
                Role::ListItem,
                enabled,
                *selected == i,
                item.header.text().to_string(),
            )
        });
        responses.push(resp);
    }

    // ---- 键盘（标题区 ←/→ = **直接换选 + 焦点随迁**——官方
    //      OnHeaderKeyDown 直译；与 segmented 移焦不换选语义相反勿照抄；
    //      无聚焦项结构 no-op；不回绕到端停）----

    // 聚焦项锁横向方向键逐帧（tab_view/segmented 家族先例——egui 内建
    // 方向键空间焦点导航会抢先移焦；filter 次帧生效——focus 后先 run 一帧）
    for (i, item) in items.iter().enumerate() {
        if ui_enabled && item.enabled && responses[i].has_focus() {
            ui.memory_mut(|mem| {
                mem.set_focus_lock_filter(
                    item_id(i),
                    egui::EventFilter {
                        horizontal_arrows: true,
                        ..Default::default()
                    },
                );
            });
        }
    }
    let arrow_right = ui.input(|i| i.key_pressed(Key::ArrowRight));
    let arrow_left = ui.input(|i| i.key_pressed(Key::ArrowLeft));
    let home = ui.input(|i| i.key_pressed(Key::Home));
    let end = ui.input(|i| i.key_pressed(Key::End));
    if arrow_right || arrow_left || home || end {
        // 聚焦项一次性捕获（has_focus 活读坑注——先 position 定位再单次
        // 操作，tab_view 同款）；无聚焦项 → no-op（结构上成立）
        let focused_idx = responses.iter().position(|resp| resp.has_focus());
        if let Some(i) = focused_idx {
            let target = if arrow_right || arrow_left {
                // ←/→ 换选相邻 enabled 项：跳过 disabled、不回绕到端停
                // （本库 enabled 扩展自定语义——跳过仅约束步进）
                let dir: isize = if arrow_right { 1 } else { -1 };
                let mut cur = i as isize;
                let mut t = None;
                loop {
                    cur += dir;
                    if !(0..n as isize).contains(&cur) {
                        break; // 到端停（不回绕）
                    }
                    if ui_enabled && items[cur as usize].enabled {
                        t = Some(cur as usize);
                        break;
                    }
                }
                t
            } else {
                // Home/End 直切首/末（**不跳 disabled**——官方 MoveTo* 无
                // enabled 过滤直译；两分语义：跳过仅约束 ←/→ 步进）
                Some(if home { 0 } else { n - 1 })
            };
            if let Some(t) = target {
                // Pivot 语义：**写 *selected**（换选本体）；焦点随迁仅
                // enabled 落点可达——disabled 落点焦点留原项（disabled
                // 项不进焦点链）= 聚焦/选中分离态（官方无此态，申报）
                *selected = t;
                if ui_enabled && items[t].enabled {
                    ui.ctx().memory_mut(|mem| mem.request_focus(item_id(t)));
                }
            }
        }
    }

    // ---- Ctrl+PageDown / Ctrl+PageUp 换页（容器级检测：指针悬停容器内
    //      （标题条 ∪ 内容面板）或焦点在标题项——egui 化裁定申报；钳位
    //      不回绕；consume_key 防上级滚动消费——number_box 先例）----
    let container_hover = strip_resp.contains_pointer() || panel_resp.contains_pointer();
    let focus_in_header = responses.iter().any(|resp| resp.has_focus());
    if container_hover || focus_in_header {
        let page_down =
            ui.input_mut(|i| i.count_and_consume_key(Modifiers::CTRL, Key::PageDown)) > 0;
        let page_up = ui.input_mut(|i| i.count_and_consume_key(Modifiers::CTRL, Key::PageUp)) > 0;
        if page_down {
            *selected = (*selected + 1).min(n - 1);
        }
        if page_up {
            *selected = selected.saturating_sub(1);
        }
    }

    // ---- 绘制（背景全透明零绘制——官方 Background* 7 槽全 Transparent
    //      直译：无底块无描边，hover/pressed 只变前景；插入序：项前景 →
    //      选中下划线 → 焦点环）----
    if ui.is_rect_visible(strip_rect) {
        let painter = ui.painter();
        for (i, item) in items.iter().enumerate() {
            let rect = item_rects[i];
            let resp = &responses[i];
            let enabled = ui_enabled && item.enabled;
            let is_selected = *selected == i;
            // 前景四阶（10-ui 色面表逐字）：disabled muted / hover·pressed
            // 同槽 pivot_header_fg_hover（未选中变亮 60→80 / 选中变暗
            // 100→80——官方同资源直译，反直觉档申报）/ selected
            // text_primary / rest pivot_header_fg
            let fg = if !enabled {
                p.text_muted
            } else if resp.contains_pointer() {
                p.pivot_header_fg_hover
            } else if is_selected {
                p.text_primary
            } else {
                p.pivot_header_fg
            };
            let galley = &galleys[i];
            // 24px 大字垂直居中（48px 定值行高锚 rect 中心）
            painter.galley(
                pos2(
                    rect.left() + PIVOT_HEADER_PADDING_HORIZONTAL,
                    rect.center().y - galley.size().y * 0.5,
                ),
                galley.clone(),
                fg,
            );
            // 选中下划线（瞬切无动画——官方模板无 pipe storyboard 直译；
            // 未选中不画、disabled 不画含 disabled 选中项——Disabled 态
            // Collapsed 直译，选中事实由 a11y selected 通道保持）
            if pipe_visible(is_selected, enabled) {
                painter.rect_filled(pipe_rect(rect), CornerRadius::ZERO, p.accent);
            }
        }
        // 焦点环（家族化 Outside accent；环角 CORNER_CONTROL 4；仅 enabled
        // 项可聚焦）
        for (i, item) in items.iter().enumerate() {
            if ui_enabled && item.enabled && responses[i].has_focus() {
                crate::paint_focus_ring(ui, &responses[i], item_rects[i], CORNER_CONTROL);
            }
        }
    }

    // ---- 交互处理（点击换选写回；disabled 不注册点击）----
    for (i, item) in items.iter().enumerate() {
        if ui_enabled && item.enabled && responses[i].clicked() {
            *selected = i;
        }
    }

    // ---- FlyIn 迁移锚（边沿触发——仅「上帧选中 ≠ 本帧选中」的帧间迁移
    //      起动画；prev temp 缺失 = 首帧直落终态无首帧闪烁；点已选同值
    //      无迁移无动画；动画中途再换选 = 覆盖旧锚重设（新方向 ±20 重新
    //      滑入——官方链式转向的简化申报）；调用方程序写回与点击/键盘同
    //      通道起锚——官方空闲态转 ProgrammaticInertial 直译）----
    let anim_id = id_base.with(SEL_ANIM_SALT);
    let prev_sel: Option<usize> = ui
        .ctx()
        .memory(|mem| mem.data.get_temp(id_base.with(PREV_SEL_SALT)));
    if let Some(prev) = prev_sel
        && prev != *selected
    {
        let dir: i8 = if *selected > prev { 1 } else { -1 };
        let now = ui.ctx().input(|input| input.time);
        ui.ctx()
            .memory_mut(|mem| mem.data.insert_temp(anim_id, (dir, now)));
    }
    ui.ctx()
        .memory_mut(|mem| mem.data.insert_temp(id_base.with(PREV_SEL_SALT), *selected));

    // ---- 内容面板（贴接条区底、水平侧距 12、占满剩余高；底色零绘制
    //      ——官方 PivotItemBackground 透明直译；无独立 role 挂点——
    //      PV-14 闭包控件树自带语义；换选 FlyIn 单页动画：child Ui rect
    //      平移（核实项 1 **兜底案定案——成本裁定弃用主案，非可行性
    //      裁定**，s3-r1 I-1R 勘正同坑注条 10 口径：主案「内容独立层 +
    //      `set_transform_layer`」可行性存在——官方补救通道
    //      `Memory::areas_mut().set_state` 层登记后三路命中全通；弃用
    //      理由 = 成本不成比例（每帧层登记 + 内容层置顶后 r3-R3-4 容器
    //      悬停门控需重构 + transform 一帧滞后）。实测障碍在案：未登记
    //      层被 `rect_contains_pointer` 层遮挡判定（context.rs L3711
    //      `layer_id_at` 判定）判到父层、contains_pointer/click 全 miss
    //      （隔离实验 settled 直拍 hover 实证）；归因：`Response::
    //      contains_pointer` 的 flags 来自 WidgetHits 路径（带反算），
    //      不反算的只有 container_contains_pointer / Ui::
    //      rect_contains_pointer。兜底案命中语义与官方 RenderTransform
    //      同构（闭包直接跑在偏移 rect 上——指针命中随内容移动，命中
    //      随动 ✓）；**布局可用区动画期缩 20px 申报**）+
    //      `multiply_opacity` 淡入（核实项 2 定案——子 Ui painter 继承
    //      opacity；s3-r1 I-2 勘正：须乘法语义，`set_opacity` 赋值会
    //      覆盖继承的容器 disabled 因子））----
    let inner_rect = Rect::from_min_max(
        pos2(
            panel_rect.left() + PIVOT_ITEM_PADDING_HORIZONTAL,
            panel_rect.top(),
        ),
        pos2(
            panel_rect.right() - PIVOT_ITEM_PADDING_HORIZONTAL,
            panel_rect.bottom(),
        ),
    );
    // 锚推进（双档时长共用锚：淡入 333ms 先到 1.0 锚不清、清除以长档
    // 767ms 到位为准——segmented FADE/PILL 双档锁定先例；动画期
    // request_repaint 驱动帧推进）
    let (fly_offset_now, fly_alpha_now) = match ui
        .ctx()
        .memory(|mem| mem.data.get_temp::<(i8, f64)>(anim_id))
    {
        Some((dir, start)) => {
            let elapsed = (ui.ctx().input(|input| input.time) - start) as f32;
            let t_slide = (elapsed / PIVOT_FLY_IN_SECS).clamp(0.0, 1.0);
            if t_slide >= 1.0 {
                // settled 清锚（长档到位为准——fade 333ms 先到不清）
                ui.ctx()
                    .memory_mut(|mem| mem.data.remove::<(i8, f64)>(anim_id));
                (0.0, 1.0)
            } else {
                ui.request_repaint();
                (
                    fly_offset(dir as f32, t_slide),
                    fly_alpha((elapsed / PIVOT_FADE_IN_SECS).clamp(0.0, 1.0)),
                )
            }
        }
        None => (0.0, 1.0), // 首帧直落 / settled：零偏移全 alpha
    };
    // 兜底案平移通道：child rect 水平偏移（offset=0 时 == inner_rect 原位
    // ——settled/首帧直落无偏移）；溢出面板/窗口部分不裁（painter clip =
    // CentralPanel 全域——官方 XAML ClipToBounds=false 同构申报）
    let shifted_rect = Rect::from_min_max(
        pos2(inner_rect.left() + fly_offset_now, inner_rect.top()),
        pos2(inner_rect.right() + fly_offset_now, inner_rect.bottom()),
    );
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(shifted_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    child.multiply_opacity(fly_alpha_now); // 乘法语义（s3-r1 I-2）——继承因子（容器 disabled_alpha）× 淡入因子，set_opacity 赋值会覆盖继承
    content(&mut child, *selected);

    strip_resp
}

/// 选中下划线 rect（贴选中项底缘、距底 [`PIVOT_PIPE_BOTTOM_MARGIN`] 2、
/// 高 [`PIVOT_PIPE_HEIGHT`] 2、横贯项全宽含内距区——官方
/// HorizontalAlignment=Stretch 直译；方角无圆角，色 = `accent` 归调用处）。
///
/// `pub(crate)` 探针（segmented `pill_rect` 方案甲同型——手绘元素无 a11y
/// 节点，几何判定值经模块内单元测试锁定；绘制路径消费本函数防「断言绿
/// 而绘制消费缺席」盲区）。
pub(crate) fn pipe_rect(header_rect: Rect) -> Rect {
    Rect::from_min_max(
        pos2(
            header_rect.left(),
            header_rect.bottom() - PIVOT_PIPE_BOTTOM_MARGIN - PIVOT_PIPE_HEIGHT,
        ),
        pos2(
            header_rect.right(),
            header_rect.bottom() - PIVOT_PIPE_BOTTOM_MARGIN,
        ),
    )
}

/// 下划线可见性三分支（r2-R2-4 补真载体——禁绘分支短路判定，绘制路径
/// 消费）：选中且 enabled 显；未选中隐；disabled 任意选中态隐（Disabled
/// 态 Collapsed 直译——选中落 disabled 项无下划线，选中事实由 a11y
/// selected 通道保持）。
///
/// `pub(crate)` 探针（方案甲口径同 [`pipe_rect`]）。
pub(crate) fn pipe_visible(is_selected: bool, enabled: bool) -> bool {
    is_selected && enabled
}

/// FlyIn 滑入偏移（px）：起点 ±[`PIVOT_FLY_IN_DISTANCE`] 20 × (1 −
/// key_spline(t))、settled 0；`dir` = 方向符号（+1 前进从右滑入 / −1 后退
/// 从左）、`t` = 线性时间进度 ∈ \[0,1\]（spline 在函数内套用——
/// `KEY_SPLINE_FLY_IN` (0.1,0.9)(0.2,1.0) 官方 CreateAnimation 逐字）。
///
/// `pub(crate)` 探针（方案甲同型——数值面模块内单测锁定，绘制路径消费；
/// 集成面断言锚在场性/方向/时序，复合覆盖 40-acceptance #6）。
pub(crate) fn fly_offset(dir: f32, t: f32) -> f32 {
    dir * PIVOT_FLY_IN_DISTANCE * (1.0 - super::progress::key_spline(t, KEY_SPLINE_FLY_IN))
}

/// FlyIn 淡入 alpha：0 → 1 同 spline（[`KEY_SPLINE_FLY_IN`]——r1-R1-1 勘正
/// 曲线：官方 flyIn opacity useSpline=TRUE 与滑入同曲线各自时长归一；
/// flyOut 淡出 67ms 才是 linear，两处方向勿标反）；`t` = 线性时间进度
/// ∈ \[0,1\]。
///
/// `pub(crate)` 探针（口径同 [`fly_offset`]）。
pub(crate) fn fly_alpha(t: f32) -> f32 {
    super::progress::key_spline(t, KEY_SPLINE_FLY_IN)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    /// 下划线几何锚（40-acceptance #7——载体 = 探针 [`pipe_rect`]，方案甲
    /// 同型）：高 2、距项底缘 2、横贯项全宽（左右缘 == 项 rect 左右缘，
    /// 含 12px 内距区）。
    #[test]
    fn pipe_geometry_anchors() {
        let item = Rect::from_min_max(pos2(100.0, 50.0), pos2(160.0, 98.0));
        let pipe = pipe_rect(item);
        assert_eq!(pipe.height(), PIVOT_PIPE_HEIGHT, "下划线高 2");
        assert_eq!(
            item.bottom() - pipe.bottom(),
            PIVOT_PIPE_BOTTOM_MARGIN,
            "贴项底缘距底 2"
        );
        assert_eq!(pipe.width(), item.width(), "横贯项全宽（含内距区）");
        assert_eq!(pipe.left(), item.left(), "左缘 == 项左缘");
        assert_eq!(pipe.right(), item.right(), "右缘 == 项右缘");
        assert_eq!(pipe.top(), item.bottom() - 4.0, "顶缘 = 底缘 − (2 + 2)");
    }

    /// 可见性三分支（40-acceptance #7——r2-R2-4 真载体）：选中且 enabled
    /// 显；未选中隐；disabled 任意选中态隐。
    #[test]
    fn pipe_visibility_three_branches() {
        assert!(pipe_visible(true, true), "选中且 enabled 显");
        assert!(!pipe_visible(false, true), "未选中隐（无下划线绘制）");
        assert!(
            !pipe_visible(true, false),
            "disabled 选中态隐（Disabled 态 Collapsed 直译）"
        );
        assert!(!pipe_visible(false, false));
    }

    /// FlyIn 探针端点与单调性（40-acceptance #6——值前置 50-plan T2 块逐字；
    /// 方案甲同型——手绘元素无 a11y 节点，数值面模块内锁定）：起点恒
    /// ±[`PIVOT_FLY_IN_DISTANCE`]、settled 恒 0/1、半程开区间（spline 单调
    /// 递增）、滑入与淡入同曲线（r1-R1-1 勘正——半程互余）。
    #[test]
    fn fly_probe_endpoints_and_monotonic() {
        assert_eq!(fly_offset(1.0, 0.0), 20.0, "前进（target>current）起点 +20");
        assert_eq!(fly_offset(-1.0, 0.0), -20.0, "后退起点 −20");
        assert_eq!(fly_offset(1.0, 1.0), 0.0, "settled 偏移归 0");
        assert_eq!(fly_offset(-1.0, 1.0), 0.0);
        let half = fly_offset(1.0, 0.5);
        assert!(
            half > 0.0 && half < 20.0,
            "t 半程 ∈ (0, 20)——spline 单调递增：{half}"
        );
        assert!(
            fly_offset(1.0, 0.25) > fly_offset(1.0, 0.5),
            "t 越小偏移越大（单调收敛）"
        );
        assert_eq!(fly_alpha(0.0), 0.0, "淡入起点 0");
        assert_eq!(fly_alpha(1.0), 1.0, "淡入终点 1");
        let a_half = fly_alpha(0.5);
        assert!(a_half > 0.0 && a_half < 1.0, "alpha 半程 ∈ (0,1)：{a_half}");
        assert!(fly_alpha(0.25) < a_half, "alpha 单调递增");
        // 同曲线锁定（r1-R1-1 勘正——flyIn opacity 与滑入同 spline 非线性）：
        // offset = ±20 × (1 − s(t))、alpha = s(t) → 半程互余恒等
        assert_eq!(
            1.0 - half / 20.0,
            a_half,
            "滑入与淡入同曲线（半程互余——r1-R1-1 勘正锚）"
        );
    }
}
