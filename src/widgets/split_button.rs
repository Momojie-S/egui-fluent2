//! Fluent SplitButton（拆分按钮；规格：迭代 change 10-splitbutton.md 权威表，
//! 正典回写归 docs/dev/components/split-button.md 文档阶段）。
//!
//! WinUI SplitButton：主半执行 + 次半开层的双命中区按钮（官方 = mux 库控件
//! ——ContentControl 本体 + 模板内两个真实 Button + Flyout 属性外挂弹层；
//! 本库对位 = combo_box「本体手绘 + 弹层分离」结构 + button 家族 Default
//! 档色档（SB-12——消费 ㉓ 立的 control_fill 系四槽，零新增 palette 槽位）+
//! popup.rs [`crate::flyout`] 复用）。两次 allocate 出双 Response（SB-2——
//! 结构直贴官方双 Button，主/次半 hover·pressed 独立、信号面天然分立）。
//!
//! 编排口径（SB-1，drop_down_button / combo_box 家族同构）：本体单函数，
//! 弹层完全调用方侧——`secondary.clicked()`（指针源）或 `open_requested`
//! （键盘源，SB-11）置 open 后自编排 [`crate::flyout`]：
//!
//! ```text
//! let r = split_button(ui, text);
//! if r.secondary.clicked() || r.open_requested { *open = true; }
//! if r.primary.clicked() { /* 主操作 */ }
//! if *open {
//!     flyout(ui, &r.primary, open, |ui| { … });   // 锚必须是 primary——SB-10 契约
//! }
//! ```
//!
//! 坑注（迭代 review 裁定 + 官方源码实读，随实现留档）：
//!
//! - **弹层锚定契约（SB-10）**：flyoutOpen 视觉与返回面 `open` 经
//!   `default_response_id(&primary)` 每帧自判（检测通道实现期修正：
//!   `read_response` 非 `is_id_open`——后者读 Memory popup 登记表，flyout()
//!   的 open_bool 路线不登记恒 false，见函数体坑注；语义不变——combo_box
//!   同构自判）——`flyout()` 的锚必须传本函数返回的 **primary
//!   Response**（其左缘 = 整钮左缘、底缘共享；官方 ShowAt(whole) +
//!   BottomEdgeAlignedLeft 在 egui 默认 BOTTOM_START 下唯有锚 primary 才位置
//!   正确）。锚 secondary → 弹层偏右半；自定义 id / 不经 flyout() 的弹层 →
//!   open 视觉与 `open` 字段**静默失效**（不报错——契约偏离无运行时防护）。
//!   开合判定滞后一帧（弹层 show 发生在本体之后的同帧——combo 同口径）
//!   带方位的 `flyout_with_placement` 弹层 id 同样从 primary 派生——锚
//!   primary 时开合检测同样成立；选右侧档的弹层从主半右缘起算、会盖住次
//!   半边（调用方选档责任）
//! - **视觉态收敛 7 态 + chevron 前景 2 档**（SB-3）：rest / primary hover /
//!   primary pressed / secondary hover / secondary pressed / flyoutOpen /
//!   disabled，判定序照抄官方（disabled → flyoutOpen → pressed → over →
//!   rest）。**状态切换瞬时无过渡动画**（官方全模板零 Storyboard——
//!   research A.1.3 实读，与 button 家族的 0.083s hover 淡入**不同源**，勿
//!   混用家族 hover_fade 手法）；触屏三态（TouchPressed 系）与 checked 系
//!   六态不进（egui 无触屏维度；checked 随 ToggleSplitButton 另立，SB-Q4）
//! - **次半 pressed chevron 色 = text_muted**（r1-I2 裁定）：官方
//!   ForegroundSecondaryPressed = TextFillColorTertiary——主半 pressed 官方
//!   Secondary、次半 pressed 官方 Tertiary 两档不同源，本库各自直译（主文
//!   text_secondary / 次半 chevron text_muted）；research B.1 预判表
//!   「Tertiary→text_secondary 收敛」行与本裁定不符，以裁定为准（勘误注）
//! - **SecondaryButtonSpan 不做**（SB-4）：官方键盘 Space/Enter 按住期间次钮
//!   跨三列全钮化（m_isKeyDown 判定 + ColumnSpan=3）——egui 逐帧键盘查询
//!   成本 > 视觉收益（按压瞬间全钮 vs 半钮），坑注留官方语义
//! - **Command 双路径砍**（SB-6）：官方鼠标通道 Command 由内层 Button
//!   自执行、键盘通道 OnClickPrimary 手动补执行（ExecuteCommand 双路径）——
//!   Rust 无 ICommand，`primary.clicked()` 即 Click 信号单路径
//! - **F4 不做**（SB-7）：非官方独占键位消费习惯（Alt+Down 官方双键之一，
//!   本库只取 Alt+Down——`open_requested` 独立字段）
//! - **圆角两半拆分是官方字面量硬编码**（勘误 6）：用户改 CornerRadius 属性
//!   只影响 RootGrid 圆角、两半边框圆角不变——本库钉
//!   SPLIT_BUTTON_CORNER_PRIMARY/SECONDARY 即官方实效值
//! - **pressed 边框与分隔线官方同资源**（勘误 7）：都是
//!   ControlStrokeColorDefaultBrush——资源复用非语义同源，本库两语义位
//!   各自命名（边框 stroke / 分隔线直绘），防未来对齐时误并
//! - **elevation 3px 渐变不可表达**（button 家族省略先例）：官方 rest/hover
//!   边框是 ControlElevationBorderBrush 纵向渐变，egui 单色 Stroke 收敛
//!   `border_default`（SB-8；官方实算 #2D2F32 近现役值）
//! - **回退与官方的差别**：现役编排（`flyout` 锚 primary）下方无空间时
//!   按 egui 缺省备选链换档；官方 placement（拆分按钮硬编码
//!   BottomEdgeAlignedLeft）同样会回退（首选、对侧、剩下两侧），差别在
//!   回退顺序、沿缘滑动与间距（官方值见 popup.rs 的 `FLYOUT_MARGIN`，
//!   现役值是 `POPUP_GAP`）——视觉差异小、留档；
//!   按官方规则落位用 `flyout_with_placement`（仍锚 primary）
//! - **键盘焦点语义**：单一 Tab 停靠点（主半 id 承载 focus——官方本体
//!   IsTabStop=True + 内层钮 AccessibilityView=Raw 直译）；次半
//!   `Sense::CLICK` 常量显式 sense 构造不入 Tab 序（caption_button_at
//!   陷阱坑注手法——`Sense::click()` 方法自带 FOCUSABLE）；焦点环画整钮
//!   外沿（双半 union rect 直调 paint_focus_ring——官方 FocusVisualMargin -1
//!   的外扩语义由现役固定 1.5px Outside 外扩近似，r2-M2）；键盘 Space/Enter
//!   = 主半激活信号（egui 聚焦 Sense::click 合成点击白得）
//! - **a11y**（r2-M1 定案）：role 收敛 Button（accesskit 0.25.2——egui 0.37
//!   锁定依赖——Role 枚举无 SplitButton 变体）；官方 SplitButton +
//!   Invoke+ExpandCollapse 双 pattern 直译尽力面，ExpandCollapse 语义 egui
//!   无惯例通道——坑注留升级位；次半 a11y label 定案「更多」（官方本地化
//!   SR_SplitButtonSecondaryButtonName 的中文同法承载——text_edit 清除钮
//!   `CLEAR_BUTTON_LABEL =「清除」`先例）

use egui::{
    CornerRadius, Key, Modifiers, Popup, Rect, Response, Role, Sense, Stroke, StrokeKind,
    TextStyle, TextWrapMode, Ui, Vec2, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::icons;
use crate::palette::{Palette, palette};
use crate::spec::CORNER_CONTROL;

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----

/// 主半最小宽 35（官方 `SplitButtonPrimaryButtonSize`；SB.res §101）
pub const SPLIT_BUTTON_PRIMARY_MIN_WIDTH: f32 = 35.0;
/// 次半宽 35 固定（官方 `SplitButtonSecondaryButtonSize`；SB.res §102）
pub const SPLIT_BUTTON_SECONDARY_WIDTH: f32 = 35.0;
/// 分隔线宽 1px 直绘（官方模板 Grid 列 1；SB.xaml §221/§225——官方
/// DividerBackgroundGrid 无态档恒绘）
pub const SPLIT_BUTTON_DIVIDER_WIDTH: f32 = 1.0;
/// padding (11, 6)（官方 SplitButtonPadding "11,6,11,7" 上下差收敛——
/// BUTTON_PADDING (11,5) 先例同法；SB.res §103）
pub const SPLIT_BUTTON_PADDING: Vec2 = Vec2::new(11.0, 6.0);
/// chevron 字形字号 12（官方 AnimatedIcon 12×12 槽——SB.xaml §230；fallback
/// FontIconSource FontSize 8 是字体档不取）。次半右缘内距 12 官方直译见
/// [`SECONDARY_CHEVRON_RIGHT_MARGIN`]，两常量共同锁定槽位
pub const SPLIT_BUTTON_CHEVRON_SIZE: f32 = 12.0;
/// 次钮 chevron 右距 12（官方 SecondaryButton Padding "0,0,12,0" 右距直译，
/// AnimatedIcon HorizontalAlignment=Right——chevron 右缘 = 次半右缘 − 12；
/// 与 [`SPLIT_BUTTON_CHEVRON_SIZE`] 共同锁定槽位）
pub const SECONDARY_CHEVRON_RIGHT_MARGIN: f32 = 12.0;
/// 主半圆角 "4,0,0,4"（官方 PrimaryButtonBorder CornerRadius 字面量硬编码
/// = 实效值，勘误 6；左上/左下 4、靠分隔侧直角）
pub const SPLIT_BUTTON_CORNER_PRIMARY: CornerRadius = CornerRadius {
    nw: 4,
    ne: 0,
    se: 0,
    sw: 4,
};
/// 次半圆角 "0,4,4,0"（官方 SecondaryButtonBorder CornerRadius 字面量；
/// 右上/右下 4、靠分隔侧直角）
pub const SPLIT_BUTTON_CORNER_SECONDARY: CornerRadius = CornerRadius {
    nw: 0,
    ne: 4,
    se: 4,
    sw: 0,
};

/// 次半 a11y label（r2-M1 定案——官方本地化 SR_SplitButtonSecondaryButtonName
/// 的中文同法承载；repo 先例 text_edit `CLEAR_BUTTON_LABEL =「清除」`）
const SECONDARY_A11Y_LABEL: &str = "更多";

/// SplitButton 返回面（SB-1/SB-10/SB-11）：主次两 Response + 开合检测 +
/// 键盘开层请求。弹层编排契约见 [`split_button`] 与模块坑注。
pub struct SplitButtonResponse {
    /// 主半 Response：`clicked()` = Click 信号（SB-6 单路径）；focus 承载
    /// （官方本体 IsTabStop=True 直译）。**flyout() 锚必须传本字段**（SB-10）
    pub primary: Response,
    /// 次半 Response：`clicked()` = 开层信号（指针源）；`Sense::CLICK` 常量
    /// 构造不入 Tab 序
    pub secondary: Response,
    /// flyoutOpen 态（`read_response` 判 primary 默认 id 的上帧弹层在场——
    /// SB-10，检测通道实现期修正见模块坑注；滞后一帧：弹层 show 发生在
    /// 本体之后的同帧；锚定契约偏离时静默失效）
    pub open: bool,
    /// 键盘开层请求（本体有焦点 + Alt+Down 帧 true——SB-11；与
    /// `secondary.clicked()` 指针源并行独立、互不混流）
    pub open_requested: bool,
}

/// 视觉档槽位枚举（状态→槽位映射的断言载体——渲染端经 [`FillTier::color`]
/// / [`FgTier::color`] 落到 Palette 字段；纯函数 [`tiers`] 供 #[cfg(test)]
/// 七态断言，值真源在 tests/palette.rs / tests/drop_down_button.rs 逐字钉）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FillTier {
    /// rest / 非活动半回落档（SB-12 control_fill_default）
    Default,
    /// hover 档（SB-12 control_fill_hover）
    Hover,
    /// pressed / flyoutOpen 档（SB-12 control_fill_pressed——flyoutOpen 两半
    /// 同档，r1-I1 官方全 Pressed 系直译）
    Pressed,
    /// disabled 档（SB-12 control_fill_disabled——脱离 combo input_bg 口径）
    Disabled,
}

impl FillTier {
    fn color(self, p: &Palette) -> egui::Color32 {
        match self {
            FillTier::Default => p.control_fill_default,
            FillTier::Hover => p.control_fill_hover,
            FillTier::Pressed => p.control_fill_pressed,
            FillTier::Disabled => p.control_fill_disabled,
        }
    }
}

/// 前景档槽位枚举（主文与 chevron 共用通道；映射见 [`tiers`]）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FgTier {
    Primary,
    Secondary,
    Muted,
}

impl FgTier {
    fn color(self, p: &Palette) -> egui::Color32 {
        match self {
            FgTier::Primary => p.text_primary,
            FgTier::Secondary => p.text_secondary,
            FgTier::Muted => p.text_muted,
        }
    }
}

/// 视觉档判定（官方 UpdateVisualStates 判定序直译：disabled → flyoutOpen →
/// pressed → over → rest，SB.cpp §133-218；纯函数——七态断言见本模块
/// #[cfg(test)]）。返回 (主半底, 次半底, 主文, chevron)。
///
/// 色档表语义（10-splitbutton 权威表）：非活动半恒回落 rest 档
/// （官方 §104/§111/§117/§126 Secondary/PrimaryBackgroundGrid 回落直译）；
/// flyoutOpen 两半同 pressed（r1-I1）；pressed 主文退 text_secondary（官方
/// TextFillSecondary）、次半 pressed chevron 降 text_muted（官方 Tertiary
/// 档位直译，r1-I2）；flyoutOpen chevron 降 text_muted（impl-r1 C2 补正
/// ——官方 FlyoutOpen Setter SecondaryButton.Foreground =
/// SplitButtonForegroundSecondaryPressed，与次半 pressed 同资源 =
/// TextFillColorTertiary 直译同档）。
fn tiers(
    enabled: bool,
    open: bool,
    primary_pressed: bool,
    primary_hovered: bool,
    secondary_pressed: bool,
    secondary_hovered: bool,
) -> (FillTier, FillTier, FgTier, FgTier) {
    if !enabled {
        return (
            FillTier::Disabled,
            FillTier::Disabled,
            FgTier::Muted,
            FgTier::Muted,
        );
    }
    if open {
        // flyoutOpen：两半同 pressed 档（官方 FlyoutOpen Setter 全 Pressed 系）；
        // chevron 降 Muted（impl-r1 C2——官方 FlyoutOpen SecondaryButton.
        // Foreground = ForegroundSecondaryPressed = Tertiary 档直译）
        return (
            FillTier::Pressed,
            FillTier::Pressed,
            FgTier::Secondary,
            FgTier::Muted,
        );
    }
    let (primary_fill, secondary_fill, fg, chevron) = if secondary_pressed {
        (
            FillTier::Default, // 非活动半回落 rest（官方 §126）
            FillTier::Pressed,
            FgTier::Secondary,
            FgTier::Muted, // 次半 pressed chevron = Tertiary 档位直译（r1-I2）
        )
    } else if primary_pressed {
        (
            FillTier::Pressed,
            FillTier::Default, // 非活动半回落 rest（官方 §111）
            FgTier::Secondary,
            FgTier::Secondary,
        )
    } else if secondary_hovered {
        (
            FillTier::Default, // 非活动半回落 rest（官方 §117）
            FillTier::Hover,
            FgTier::Primary,
            FgTier::Secondary,
        )
    } else if primary_hovered {
        (
            FillTier::Hover,
            FillTier::Default, // 非活动半回落 rest（官方 §104）
            FgTier::Primary,
            FgTier::Secondary,
        )
    } else {
        (
            FillTier::Default,
            FillTier::Default,
            FgTier::Primary,
            FgTier::Secondary,
        )
    };
    (primary_fill, secondary_fill, fg, chevron)
}

/// Fluent SplitButton：主半执行 + 次半开层的双命中区按钮（DefaultButtonStyle
/// 档——SB-12 底色消费 control_fill 系四槽）。返回 [`SplitButtonResponse`]，
/// 弹层完全调用方侧（编排契约与样板见模块 doc 与 [`SplitButtonResponse`]）；
/// 无 Flyout 时次半点击 = 调用方侧无事发生（官方静默语义——库不拦截）。
pub fn split_button(ui: &mut Ui, text: impl Into<WidgetText>) -> SplitButtonResponse {
    let enabled = ui.is_enabled();
    let p = palette(ui.ctx().theme());
    let text: WidgetText = text.into();
    let label = text.text().to_string();
    let galley = text.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );

    // 几何（10-splitbutton 几何表）：主半宽 = max(35, padding 11×2 + 文本宽)
    // （官方列 0 Width=* MinWidth=35 直译）；次半 35 固定；高 = padding 6×2 +
    // 文本行高（总高随内容不钉死）
    let primary_w =
        (SPLIT_BUTTON_PADDING.x * 2.0 + galley.size().x).max(SPLIT_BUTTON_PRIMARY_MIN_WIDTH);
    let height = SPLIT_BUTTON_PADDING.y * 2.0 + galley.size().y;

    // 显式横排（Layout::left_to_right(Align::TOP)——调用方 ui 常是 top_down，
    // 裸两次 allocate 会竖排；menu_item 行布局同款手法，兼避 Center fill
    // 陷阱）。with_layout 子 Ui 自持 Style 副本——item_spacing.x 归零不出界
    ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
        // 双 allocate 命中区（SB-2）：主半 focus 承载 + 次半显式 click-only
        // 常量 sense。分隔列经 add_space 走位（无独立 Response——官方
        // DividerBackgroundGrid 纯视觉层）；item_spacing.x 归零，三段紧贴成整钮
        ui.spacing_mut().item_spacing.x = 0.0;
        let (primary_rect, primary) =
            ui.allocate_exact_size(vec2(primary_w, height), Sense::click());
        ui.add_space(SPLIT_BUTTON_DIVIDER_WIDTH);
        let (secondary_rect, secondary) =
            ui.allocate_exact_size(vec2(SPLIT_BUTTON_SECONDARY_WIDTH, height), Sense::CLICK);
        // 主半底绘制含分隔列（官方 PrimaryBackgroundGrid ColumnSpan=2 直译）
        let primary_bg_rect = Rect::from_min_max(
            primary_rect.min,
            pos2(secondary_rect.left(), primary_rect.bottom()),
        );
        let divider_rect = Rect::from_min_max(
            pos2(primary_rect.right(), primary_rect.top()),
            pos2(secondary_rect.left(), primary_rect.bottom()),
        );

        // 开合判定（SB-10）：每帧自判 primary 默认 id——flyout() 锚 primary 时
        // 弹层默认 id 恰挂此（契约见模块坑注）。
        // 坑注（SB-10 实现期机制修正，语义不变）：不取 Popup::is_id_open
        // （combo 同构先例）——它读 Memory 的 popup 开合登记表，而该表只有
        // OpenKind::Memory 路线（open_memory，combo 自构造在用）写入；
        // flyout() 走 open_bool 路线（OpenKind::Bool），**从不登记** →
        // is_id_open 恒 false（实测踩坑）。改用 read_response 通道：弹层
        // Area 每帧在 popup id 下存 response（egui Popup::show 的
        // was_open_last_frame 同通道——popup.rs edit_menu 锚探针同先例），
        // 语义等价「上帧弹层在场」，滞后一帧口径不变（关闭当帧仍渲染、
        // None 从次帧起——popup.rs 家规）
        let open = ui
            .ctx()
            .read_response(Popup::default_response_id(&primary))
            .is_some();
        // Alt+Down 信号（SB-11）：本体有焦点帧消费键位（count_and_consume
        // 拦截——number_box 手法；消费同时挡 egui end-pass 焦点导航误跳）
        let open_requested = enabled
            && primary.has_focus()
            && ui
                .input_mut(|input| input.count_and_consume_key(Modifiers::ALT, Key::ArrowDown) > 0);

        primary.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label.clone()));
        secondary.widget_info(|| {
            WidgetInfo::labeled(Role::Button, enabled, SECONDARY_A11Y_LABEL.to_owned())
        });

        // 视觉档（判定序官方直译——模块坑注；瞬时切换零过渡动画）
        let (primary_fill, secondary_fill, fg, chevron) = tiers(
            enabled,
            open,
            primary.is_pointer_button_down_on(),
            primary.hovered(),
            secondary.is_pointer_button_down_on(),
            secondary.hovered(),
        );

        if ui.is_rect_visible(primary_bg_rect) {
            let painter = ui.painter();
            // 底色两层（官方 Primary/SecondaryBackgroundGrid；主半含分隔列）
            painter.rect_filled(
                primary_bg_rect,
                SPLIT_BUTTON_CORNER_PRIMARY,
                primary_fill.color(p),
            );
            painter.rect_filled(
                secondary_rect,
                SPLIT_BUTTON_CORNER_SECONDARY,
                secondary_fill.color(p),
            );
            // 分隔线恒绘（disabled 同——官方 DividerBackgroundGrid 无态档；
            // 色 border_default = 官方 SplitButtonBorderBrushDivider 收敛档）
            painter.rect_filled(divider_rect, 0, p.border_default);
            // 边框整钮单次描边（impl-r1 C1 修正——原双段 rect_stroke 的主半右缘
            // 与次半左缘落在相邻两列，渲染出 2px 分隔带，官方为 1px）：官方
            // PrimaryButtonBorder "1,1,0,1"（右 0）+ SecondaryButtonBorder
            // "0,1,1,1"（左 0）——衔接处无描边，合成实效 = 全周长 1px + 内部
            // 分隔线 1px；union rect 单次描边几何精确等价（两半圆角 4,0,0,4 +
            // 0,4,4,0 拼合恰为均一 4 = CORNER_CONTROL），分隔线由上方直绘承担；
            // elevation 渐变收敛单色——坑注②）
            painter.rect_stroke(
                Rect::from_min_max(primary_bg_rect.min, secondary_rect.max),
                CORNER_CONTROL,
                Stroke::new(1.0, p.border_default),
                StrokeKind::Inside,
            );

            // 主文（官方 PrimaryButton Padding TemplateBinding——主半 padding
            // 左上直落；前景档随视觉态）
            painter.galley(
                pos2(
                    primary_rect.left() + SPLIT_BUTTON_PADDING.x,
                    primary_rect.top() + SPLIT_BUTTON_PADDING.y,
                ),
                galley,
                fg.color(p),
            );

            // 次钮 chevron（E96E——SB-9；右缘 = 次半右缘 − 12 官方 padding
            // 直译、垂直居中；渲染走 Proportional 族链尾，快照内置字体无
            // MDL2 为替换形——判位置不判字形）
            let chev_text: WidgetText =
                icons::icon_text(icons::icon::CHEVRON_DOWN_SMALL, SPLIT_BUTTON_CHEVRON_SIZE).into();
            let chev_gal = chev_text.into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            painter.galley(
                pos2(
                    secondary_rect.right() - SECONDARY_CHEVRON_RIGHT_MARGIN - chev_gal.size().x,
                    secondary_rect.center().y - chev_gal.size().y * 0.5,
                ),
                chev_gal,
                chevron.color(p),
            );

            // 焦点环（主半 id 承载——整钮外沿双半 union rect；官方
            // FocusVisualMargin -1 外扩语义由固定 1.5px Outside 近似，r2-M2）
            if primary.has_focus() {
                let union = Rect::from_min_max(primary_rect.min, secondary_rect.max);
                crate::paint_focus_ring(ui, &primary, union, CORNER_CONTROL);
            }
        }

        SplitButtonResponse {
            primary,
            secondary,
            open,
            open_requested,
        }
    })
    .inner
}

// ---- 视觉档映射断言（10-splitbutton 测试面「色档断言」组——状态→槽位
//      映射逐格钉；槽位值由 ㉓ tests/drop_down_button.rs + tests/palette.rs
//      逐字钉，单一真源不在此重复）----
#[cfg(test)]
mod tests {
    use super::*;

    /// 七态 + chevron 两档映射（判定序 disabled → flyoutOpen → pressed →
    /// over → rest；非活动半恒回落 Default 档——官方 §104/§111/§117/§126）
    #[test]
    fn tiers_map_matches_color_table() {
        let no = (false, false, false, false);
        // rest
        assert_eq!(
            tiers(true, false, no.0, no.1, no.2, no.3),
            (
                FillTier::Default,
                FillTier::Default,
                FgTier::Primary,
                FgTier::Secondary
            )
        );
        // primary hover（次半回落）
        assert_eq!(
            tiers(true, false, false, true, false, false),
            (
                FillTier::Hover,
                FillTier::Default,
                FgTier::Primary,
                FgTier::Secondary
            )
        );
        // primary pressed（次半回落、主文退 Secondary）
        assert_eq!(
            tiers(true, false, true, false, false, false),
            (
                FillTier::Pressed,
                FillTier::Default,
                FgTier::Secondary,
                FgTier::Secondary
            )
        );
        // secondary hover（主半回落）
        assert_eq!(
            tiers(true, false, false, false, false, true),
            (
                FillTier::Default,
                FillTier::Hover,
                FgTier::Primary,
                FgTier::Secondary
            )
        );
        // secondary pressed（主半回落、chevron 降 Muted——r1-I2）
        assert_eq!(
            tiers(true, false, false, false, true, false),
            (
                FillTier::Default,
                FillTier::Pressed,
                FgTier::Secondary,
                FgTier::Muted
            )
        );
        // flyoutOpen（两半同 pressed——r1-I1；chevron 降 Muted——impl-r1 C2，
        // 官方 FlyoutOpen Setter = ForegroundSecondaryPressed 同次半 pressed）
        assert_eq!(
            tiers(true, true, false, false, false, false),
            (
                FillTier::Pressed,
                FillTier::Pressed,
                FgTier::Secondary,
                FgTier::Muted
            )
        );
        // disabled（两半 Disabled 档、前景 Muted）
        assert_eq!(
            tiers(false, false, false, false, false, false),
            (
                FillTier::Disabled,
                FillTier::Disabled,
                FgTier::Muted,
                FgTier::Muted
            )
        );
    }

    /// 判定序优先级：disabled 压过一切；flyoutOpen 压过 pressed/hover
    #[test]
    fn tiers_decision_order_matches_official() {
        // disabled 最先（官方判定序首位——pressed/hover/open 全不进）
        assert_eq!(
            tiers(false, true, true, true, true, true).0,
            FillTier::Disabled
        );
        // flyoutOpen 次之（pressed/hover 同帧也让位；chevron 降 Muted——C2）
        let t = tiers(true, true, true, true, true, true);
        assert_eq!(
            t,
            (
                FillTier::Pressed,
                FillTier::Pressed,
                FgTier::Secondary,
                FgTier::Muted
            )
        );
        // 双半同帧按压是合成输入才可能出现的边界（单指针物理互斥）——
        // 判定器让次半 pressed 胜出（次半分支先查）：次半 pressed、主半回落
        let t = tiers(true, false, true, true, true, true);
        assert_eq!(t.1, FillTier::Pressed);
        assert_eq!(t.0, FillTier::Default);
    }
}
