//! Fluent TeachingTip 教学气泡（WinUI 3 TeachingTip 直译，弹层家族成员；
//! 规格真源：迭代 change 10-teaching-tip.md，正典回写归
//! docs/dev/components/teaching-tip.md 文档阶段）。
//!
//! 半持久内容丰富指导气泡：显式 `open` 开合（非悬停）、Target 模式带尾巴
//! 锚定宿主（多边形本体 20×10、体内 2px 遮切、可见尾 16×8）、14 成员方位
//! 枚举 + 择位矩阵回退、非目标模式挂窗缘、hero 通栏槽、头部 ✕ 关闭钮、
//! light dismiss 档（opt-in）。载体 = egui [`Popup`]（继承 light dismiss/
//! 两帧自锁/关闭当帧渲染全链家族机制），尾巴/方位/择位是
//! `PopupAnchor::Position` 手工落位之上的自绘层。
//!
//! # 坑注（设计 review 裁定的机制申报，随实现留档——组件页全量迁入）
//!
//! - **出场动画降档**：官方 300ms「从尾尖长大」缩放（TeachingTip.h L234）
//!   ——egui Area 无缩放通道，取家族 Bare Minimum 档淡入
//!   [`ANIM_FADE_SECS`](crate::spec::ANIM_FADE_SECS)(83ms) 申报；**退场
//!   动画不做**（官方 200ms 缩回 + 动画完真关——家族即时关惯例，r1 M-2）
//! - **气泡 = 可见区口径**：官方 320/336/40/520 四值是含边带**外层矩形**
//!   口径（5×5 Grid 列/行 = [短边 8, 尾隙 10, \*, 尾隙 10, 短边 8]，
//!   ContentRootGrid 跨中 3 列/行把两个 10px 尾隙带包在自身之内——外层
//!   **−16** 才是可见气泡）；本库 Area/实体 = 可见气泡（304~320/高上限
//!   504），落位含 SHORT_SIDE_BAND (8,8) 平移；滚动不做（超高 504 截断
//!   申报——官方走 ScrollViewer）
//! - **择位阈值 = 外层当量重建**（r3 I-15 定案）：官方择位条件的量全是
//!   外层矩形口径（contentHeight/Width = 外层实测 = 可见 + 16、择位 tip =
//!   content + 尾短边 8 = 可见 + 24、MinimumTipEdgeToTailCenter 28 系外层
//!   缘→尾尖不换算）——本库可见口径按外层当量代入官方公式（见
//!   [`determine_effective_placement`] 注），阈值行为与官方逐档一致
//! - **尾巴遮切口径**：多边形本体 20×10（xaml PlacementStates 顶点逐字）、
//!   体内侧 2px（`s_tailOcclusionAmount`）画在气泡之上被同底色填充遮切 →
//!   可见尾 16 长 × 8 短（官方注释原文直译：「为使气泡描边跟随尾形、且
//!   不在尾的气泡侧画描边」）；外缘描边（两条斜边）充当尾侧过渡线，与
//!   气泡尾侧开边（ContentBorderThickness 尾侧 0）配合成连续描边
//! - **Esc 关闭 = 载体机制申报偏离**（TT-6 / r2 I-13 定案）：egui
//!   `Popup::show` 的 should_close 无条件含 Escape 判定——官方无 Esc 判定，
//!   默认档偏离申报；light dismiss 档 Esc 关与官方轻扫关闭语义相合
//! - **层外点击不吸收**（light dismiss 档）：popup 家族既有差异——开层时
//!   点击层外控件 = 关层**且该控件照常触发**（egui hit-test 单目标模型）
//! - **越界显示不做**（ShouldConstrainToRootBounds 恒 true——egui Area
//!   机制边界）；Closing Cancel/Deferral 不做（立即式无异步关闭仲裁）；
//!   底部自定义 CloseButtonContent 换位不做（头部 ✕ + 底部 action 首期
//!   口径）；亚克力底 layer_bg 代用（light dismiss 档）
//! - **尾巴多边形越界外绘**：尾尖画在气泡 rect 外 8px（= 目标缘上）——
//!   egui painter 默认裁切为屏不入 rect，越界段走层 painter
//!   （[`Context::layer_painter`]，阴影先例同法）
//! - **非目标多实例不避让**（TeachingTip 侧）：非目标层 Id 按 Ui 持久派生
//!   （[`Ui::make_persistent_id`]）——同一 Ui 多枚非目标 tip 会撞层；
//!   官方非目标同样单挂窗缘语义，多实例场景归 StateToolTip（内建唯一 Id）

use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, Popup, PopupAnchor, PopupCloseBehavior,
    Rect, RectAlign, Response, Role, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui, WidgetInfo,
    WidgetText, pos2, vec2,
};

use crate::palette::{Palette, palette};
use crate::spec::{ANIM_FADE_SECS, CORNER_CONTROL, CORNER_WINDOW, FONT_SIZE_BODY};

// ---- 组件专有规格（不进 spec.rs 共享常量，住代码旁——spec.rs 模块纪律）----
// 值真源：docs/dev/foundations/tokens.md + 10-teaching-tip.md（官方
// themeresources L71-100 全表直译；304/320/504 为官方外层 320/336/520 的
// 可见气泡换算值 = 外层 −16，推导链见模块坑注）

/// 可见气泡最小宽（官方 TeachingTipMinWidth 320 外层 − 16 短边带）
pub const BUBBLE_MIN_WIDTH: f32 = 304.0;
/// 可见气泡最大宽（官方 TeachingTipMaxWidth 336 外层 − 16）
pub const BUBBLE_MAX_WIDTH: f32 = 320.0;
/// 可见气泡高上限（官方 TeachingTipMaxHeight 520 外层 − 16；超高截断申报）
pub const BUBBLE_MAX_HEIGHT: f32 = 504.0;
/// 尾巴多边形本体长边（官方 TailLongSide 本体 20——可见长 + 2×遮切）
pub const TAIL_BODY_LONG_SIDE: f32 = 20.0;
/// 尾巴多边形本体短边（官方 TailShortSide 本体 10——可见短 + 遮切）
pub const TAIL_BODY_SHORT_SIDE: f32 = 10.0;
/// 尾巴体内遮切量（官方 `s_tailOcclusionAmount` 2px——多边形画在气泡之上
/// 被同底色填充遮切的体内侵入段）
pub const TAIL_OCCLUSION: f32 = 2.0;
/// 可见尾长边（20 − 2×2）
pub const TAIL_VISIBLE_LONG_SIDE: f32 = 16.0;
/// 可见尾短边（10 − 2；气泡与目标之间隙 = 此值——Top 档气泡底缘距目标
/// 顶缘 8，尾尖恰触目标顶缘）
pub const TAIL_VISIBLE_SHORT_SIDE: f32 = 8.0;
/// 尾隙带（官方 TeachingTipTailMargin 10——外层 Grid 的尾隙列/行宽，可见
/// 气泡内部 padding 的一半；换算申报值，不参与本库布局）
pub const TAIL_MARGIN: f32 = 10.0;
/// 外层短边带（官方 5×5 Grid 边缘 8px 列/行——外层 −16 换算的平移基准量：
/// 官方逐档公式定位外层矩形，本库 Area=可见气泡，落位恒 +(8,8) 平移）
pub const SHORT_SIDE_BAND: f32 = 8.0;
/// 内容区 padding（官方 TeachingTipContentMargin 12）
pub const CONTENT_MARGIN: f32 = 12.0;
/// 头部 ✕ 命中区边长（官方 TeachingTipAlternateCloseButtonSize 40）
pub const CLOSE_BUTTON_SIZE: f32 = 40.0;
/// 头部 ✕ 字形字号（官方 TeachingTipAlternateCloseButtonGlyphSize 16——
/// E711 码位 [`crate::icon::CLOSE`]）
pub const CLOSE_GLYPH_SIZE: f32 = 16.0;
/// 标题行右距（官方 TeachingTipTitleStackPanelMarginWithHeaderCloseButton
/// 0,0,28,0——标题列让位头部 ✕）
pub const TITLE_RIGHT_MARGIN: f32 = 28.0;
/// icon 槽右距（官方 TeachingTipIconPresenterMarginWithIcon 0,0,12,0）
pub const ICON_RIGHT_MARGIN: f32 = 12.0;
/// 双钮中缝（官方 TeachingTipLeftButtonMargin/RightButtonMargin 横向
/// 4+4 = 8——底部 action 钮行间距，T3 消费）
pub const BUTTON_ROW_GAP: f32 = 8.0;
/// 顶 1px 高光线高（官方 TeachingTipTopHighlightHeight 1）
pub const TOP_HIGHLIGHT_HEIGHT: f32 = 1.0;
/// 顶 1px 高光色·深色（官方 TeachingTipTopHighlightBrush dark `#0DFFFFFF`
/// ——ARGB 记法 α 0x0D 白，premultiplied 存储等值构造）
pub const TOP_HIGHLIGHT_DARK: Color32 =
    Color32::from_rgba_unmultiplied_const(0xFF, 0xFF, 0xFF, 0x0D);
/// 顶 1px 高光色·浅色（官方 `#99FFFFFF`——α 0x99 白）
pub const TOP_HIGHLIGHT_LIGHT: Color32 =
    Color32::from_rgba_unmultiplied_const(0xFF, 0xFF, 0xFF, 0x99);
/// 非目标档窗缘裕量（官方硬编码 `s_untargetedTipWindowEdgeMargin` 24——
/// 非 PlacementMargin 属性；可见气泡口径净空 = 24 + 短边带 8 = 32）
pub const UNTARGETED_WINDOW_MARGIN: f32 = 24.0;

// ---- 择位/落位内部系数（外层当量重建的派生量——10「择位阈值口径」
//      r3 I-15；数值与语义逐字自官方源码，私有不进公开 API 面）----

/// 官方外层矩形与可见气泡的尺寸差（外层 = 可见 + 16——两侧短边带 8×2；
/// cpp contentHeight/Width = TailOcclusionGrid 实测 = 可见 + 16）
const OUTER_MINUS_VISIBLE: f32 = 16.0;
/// 内容缘到尾尖中心距（官方 `MinimumTipEdgeToTailCenter` = 列0 8 + 列1 10
/// + 尾本体长边 20/2 = 28，cpp L2346-2358——外层缘→尾尖距离，本库几何
///   同构不换算；副词档身位偏移与择位阈值共用）
const MIN_TIP_EDGE_TO_TAIL_CENTER: f32 = 28.0;

/// 淡入出生时间戳 temp 的 salt（key = 弹层 id 派生——tooltip.rs
/// FADE_BIRTH_SALT 手法同源）
const FADE_BIRTH_SALT: &str = "fluent_teaching_tip_fade_birth";

/// 气泡尺寸收敛桩 temp 的 salt（两帧自锁——menu_popup_shell scan_applied
/// 同构：本帧闭包尾存实测尺寸、下帧择位消费——首帧 sizing pass 无存档
/// 不判不写 false，r1 M-9）
const BUBBLE_SIZE_SALT: &str = "fluent_teaching_tip_bubble_size";

// ---- 方位枚举（官方 TeachingTipPlacementMode / TeachingTipTailVisibility
//      全集直译——idl L6-11 / L24-40）----

/// 方位档（官方 TeachingTipPlacementMode 14 成员全量直译）：第一个词 =
/// 气泡出现在目标的哪一侧、尾恒指目标该侧缘中心；第二个词（副词）= 身位
/// 沿缘偏移（官方文档图注直译）。Auto = 择位矩阵自动选档（回退序基序）；
/// Center = 尾指点目标中心、气泡盖目标上半。
///
/// 两词顺序不影响落位（TopRight≡RightTop 等四角等价类——官方文档图注）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TipPlacement {
    /// 自动择位（默认）：择位矩阵逐条件判定 + 回退序取首个可用档
    Auto,
    /// 上方（尾尖==目标顶缘中点）
    Top,
    /// 下方
    Bottom,
    /// 左方
    Left,
    /// 右方
    Right,
    /// 上方·身位右偏（气泡左缘==目标中心 X − 20）
    TopRight,
    /// 上方·身位左偏（≡LeftTop）
    TopLeft,
    /// 下方·身位右偏
    BottomRight,
    /// 下方·身位左偏（≡LeftBottom）
    BottomLeft,
    /// 左方·身位上偏（≡TopLeft）
    LeftTop,
    /// 左方·身位下偏（≡BottomLeft）
    LeftBottom,
    /// 右方·身位上偏（≡TopRight）
    RightTop,
    /// 右方·身位下偏（≡BottomRight）
    RightBottom,
    /// 尾指点目标中心、气泡盖目标上半（目标 Center 与非目标 Center 分立
    /// ——r1 I-7）
    Center,
}

/// 尾可见性（官方 TeachingTipTailVisibility 三档直译）：Auto=有 Target 才
/// 出尾；Visible=强出（非目标也出——恒朝上顶缘居中，r4 M-25）；Collapsed=
/// 恒藏（无尾锚定保留——落位不变、尾侧开边合拢，r3 M-23）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TailVisibility {
    /// 有 Target 出尾、非目标藏尾（默认）
    #[default]
    Auto,
    /// 强出尾（含非目标——恒朝上顶缘居中，官方 UpdateTail Visible 直译）
    Visible,
    /// 恒藏尾（Target 档也藏——无尾锚定保留）
    Collapsed,
}

/// HeroContent 槽位（官方 TeachingTipHeroContentPlacementMode 三成员直译
/// ——idl L44-49）：Top = 通栏图在标题列之上、Bottom = 在按钮行之下；
/// Auto 首期静态 ≡ Top（官方动态换位 UpdateDynamicHeroContentPlacement*
/// 不做——TT-9 申报）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HeroContentPlacement {
    /// 首期静态 ≡ Top（官方动态换位不做——TT-9 申报）
    #[default]
    Auto,
    /// 通栏图在标题列之上（HeroContentBorder Row 0 直译）
    Top,
    /// 通栏图在按钮行之下（Row 2 直译）
    Bottom,
}

/// 尾巴顶点系（跟随 xaml PlacementStates 的系名；放置边由系决定：
/// Top 系画在气泡底缘朝下尖、Bottom 系顶缘朝上尖、Left 系右缘朝右尖、
/// Right 系左缘朝左尖——尖点恒指目标中心，官方语义）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TailSide {
    /// Top 系（placement Top/TopRight/TopLeft/Center 用）——朝下尖
    Top,
    /// Bottom 系（Bottom/BottomLeft/BottomRight 用）——朝上尖
    Bottom,
    /// Left 系（Left/LeftTop/LeftBottom 用）——朝右尖
    Left,
    /// Right 系（Right/RightTop/RightBottom 用）——朝左尖
    Right,
}

/// 生效档 → 尾顶点系（xaml PlacementStates 逐档系归属直译）
fn tail_side_of(placement: TipPlacement) -> TailSide {
    match placement {
        TipPlacement::Bottom | TipPlacement::BottomLeft | TipPlacement::BottomRight => {
            TailSide::Bottom
        }
        TipPlacement::Left | TipPlacement::LeftTop | TipPlacement::LeftBottom => TailSide::Left,
        TipPlacement::Right | TipPlacement::RightTop | TipPlacement::RightBottom => TailSide::Right,
        _ => TailSide::Top, // Top/TopRight/TopLeft/Center（Auto 兜底——择位后恒非 Auto）
    }
}

/// 尾多边形本体顶点（局部坐标，本体 20×10——长边 20、短边 10；
/// xaml PlacementStates 逐字直译：Top 系 `0,0 10,10 20,0` 朝下 /
/// Bottom 系 `0,10 10,0 20,10` 朝上 / Left 系 `0,0 10,10 0,20` 朝右 /
/// Right 系 `10,0 0,10 10,20` 朝左）
fn tail_vertices_local(side: TailSide) -> [egui::Vec2; 3] {
    match side {
        TailSide::Top => [vec2(0.0, 0.0), vec2(10.0, 10.0), vec2(20.0, 0.0)],
        TailSide::Bottom => [vec2(0.0, 10.0), vec2(10.0, 0.0), vec2(20.0, 10.0)],
        TailSide::Left => [vec2(0.0, 0.0), vec2(10.0, 10.0), vec2(0.0, 20.0)],
        TailSide::Right => [vec2(10.0, 0.0), vec2(0.0, 10.0), vec2(10.0, 20.0)],
    }
}

/// 尖点局部坐标（指目标中心的那枚顶点——全局放置的锚定点）
fn tail_apex_local(side: TailSide) -> egui::Vec2 {
    match side {
        TailSide::Top | TailSide::Left => vec2(10.0, 10.0),
        TailSide::Bottom => vec2(10.0, 0.0),
        TailSide::Right => vec2(0.0, 10.0),
    }
}

/// 局部顶点 → 全局：尖点锚定 `tail_tip`（气泡尾侧缘外 TAIL_VISIBLE_SHORT_SIDE
/// 处——Top/Center 系尾尖在气泡底缘下方 8、Bottom 系上方 8、Left 系右方 8、
/// Right 系左方 8），本体侵入段（TAIL_OCCLUSION 2）自然落在气泡内侧。
/// 缘线上的可见横跨 = TAIL_VISIBLE_LONG_SIDE（16）——单元测试推算钉值。
fn tail_vertices_global(side: TailSide, tail_tip: egui::Pos2) -> [egui::Pos2; 3] {
    let apex = tail_apex_local(side);
    tail_vertices_local(side).map(|v| tail_tip + (v - apex))
}

// ---- 择位矩阵（官方 DetermineEffectivePlacementTargeted 直译——cpp
//      L1882-2085；回退序 GetPlacementFallbackOrder——L2191-2253）----

/// 回退序基序（官方 GetPlacementFallbackOrder 初始表直译：Top > Bottom >
/// Left > Right > 四角 > 四角副词 > Center——十三档，Auto 不入序）
const BASE_ORDER: [TipPlacement; 13] = [
    TipPlacement::Top,
    TipPlacement::Bottom,
    TipPlacement::Left,
    TipPlacement::Right,
    TipPlacement::TopLeft,
    TipPlacement::TopRight,
    TipPlacement::BottomLeft,
    TipPlacement::BottomRight,
    TipPlacement::LeftTop,
    TipPlacement::LeftBottom,
    TipPlacement::RightTop,
    TipPlacement::RightBottom,
    TipPlacement::Center,
];

/// 档位在基序中的位次（择位数组下标——Auto 不入矩阵，永不查询）
fn placement_index(p: TipPlacement) -> usize {
    BASE_ORDER
        .iter()
        .position(|&m| m == p)
        .expect("择位档必为十三档成员（Auto 恒 false 不占预算条件——r5 M-31）")
}

/// 族判定（官方 IsPlacementBottom/Left/Right 直译——.h L244-258；三词成员
/// 等价类，副词档随主词归族）
fn is_placement_bottom(p: TipPlacement) -> bool {
    matches!(
        p,
        TipPlacement::Bottom | TipPlacement::BottomLeft | TipPlacement::BottomRight
    )
}

fn is_placement_left(p: TipPlacement) -> bool {
    matches!(
        p,
        TipPlacement::Left | TipPlacement::LeftTop | TipPlacement::LeftBottom
    )
}

fn is_placement_right(p: TipPlacement) -> bool {
    matches!(
        p,
        TipPlacement::Right | TipPlacement::RightTop | TipPlacement::RightBottom
    )
}

/// 回退序（官方 GetPlacementFallbackOrder 直译）：基序 + 偏好族三组交换 +
/// 偏好档旋转到队首；Auto 不在序中 = 基序原样（官方「Auto = 基序原样」）。
fn placement_fallback_order(preferred: TipPlacement) -> [TipPlacement; 13] {
    let mut list = BASE_ORDER;
    if is_placement_bottom(preferred) {
        // Bottom > Top（含四角 TopLeft↔BottomLeft / TopRight↔BottomRight）
        list.swap(0, 1);
        list.swap(4, 6);
        list.swap(5, 7);
    } else if is_placement_left(preferred) {
        // 横向优先于纵向
        list.swap(0, 2);
        list.swap(1, 3);
        list.swap(4, 8);
        list.swap(5, 9);
        list.swap(6, 10);
        list.swap(7, 11);
    } else if is_placement_right(preferred) {
        // 横向优先 + Right > Left（左系交换后套 Bottom 式三组交换）
        list.swap(0, 2);
        list.swap(1, 3);
        list.swap(4, 8);
        list.swap(5, 9);
        list.swap(6, 10);
        list.swap(7, 11);
        list.swap(0, 1);
        list.swap(4, 6);
        list.swap(5, 7);
    }
    // 偏好档旋转到队首（官方 std::rotate 直译——偏好档在序中才旋转）
    if let Some(pivot) = list.iter().position(|&m| m == preferred) {
        list.rotate_left(pivot);
    }
    list
}

/// Hero 择位条件入参（内部态——判定函数 T2 落码参数化；公开 hero 通道随
/// T3 点亮，此前 [`TeachingTip::show`] 恒传 None = 三组条件不触发）
#[derive(Clone, Copy)]
struct HeroPlacementInput {
    /// Hero 区实测高（官方 HeroContentBorder ActualHeight 对位）
    area_h: f32,
    /// 非 Hero 区实测高（官方 NonHeroContentRootGrid 对位——标题/正文/按钮行）
    non_hero_h: f32,
    /// HeroContentPlacement = Bottom
    at_bottom: bool,
    /// HeroContentPlacement = Top
    at_top: bool,
}

/// Target 模式十三档可用性矩阵 + 回退（官方 DetermineEffectivePlacementTargeted
/// 逐条件全量直译）。全部量按**外层当量**代入官方公式（r3 I-15 定案口径，
/// 见各量注）；返回 None = tipDoesNotFit（全档放不下——调用方强制关）。
/// 可用性对全部 13 档生效（含固定首选档——空间不足同样回退，r4 M-24；
/// 偏好档仅经回退序决定优先，Auto=基序原样）。
fn determine_effective_placement(
    window: Rect,
    target: Rect,
    bubble: egui::Vec2,
    preferred: TipPlacement,
    hero: Option<HeroPlacementInput>,
) -> Option<TipPlacement> {
    let (w, h) = (bubble.x, bubble.y);
    // 外层当量：官方 contentHeight/Width = TailOcclusionGrid 实测 = 可见+16；
    // 择位 tipHeight/tipWidth = content + 尾短边 8 = 可见+24（cpp L1902-1903）
    let content_h = h + OUTER_MINUS_VISIBLE;
    let content_w = w + OUTER_MINUS_VISIBLE;
    let tip_h = content_h + TAIL_VISIBLE_SHORT_SIDE;
    let tip_w = content_w + TAIL_VISIBLE_SHORT_SIDE;
    let m = MIN_TIP_EDGE_TO_TAIL_CENTER; // 28 不换算（外层缘→尾尖，几何同构）
    // 可用空间（ShouldConstrainToRootBounds=true 恒窗口径——官方
    // DetermineSpaceAroundTarget 的 clipped == available 分支）
    let avail_top = target.top() - window.top();
    let avail_bottom = window.bottom() - target.bottom();
    let avail_left = target.left() - window.left();
    let avail_right = window.right() - target.right();
    let half_tw = target.width() / 2.0;
    let half_th = target.height() / 2.0;

    // 十三档可用性（全 true 起步、逐条件翻 false；Auto 在矩阵初始化处恒
    // false 不占预算条件——r5 M-31，不入数组）
    let mut a = [true; 13];

    // Hero 三组条件（Hero 存在时；避免尾触 HeroContent——cpp L1905-1937）
    if let Some(hero) = hero {
        // ① 高度比较条件（非「存在即排」——hero 区高过非 Hero 区 − 尾本体
        //    长边 20 时才排 Left/Right，cpp L1912）
        if hero.area_h > hero.non_hero_h - TAIL_BODY_LONG_SIDE {
            a[placement_index(TipPlacement::Left)] = false;
            a[placement_index(TipPlacement::Right)] = false;
        }
        // ② Bottom → 排顶系六档（Top/TopRight/TopLeft/RightTop/LeftTop/Center）
        if hero.at_bottom {
            for p in [
                TipPlacement::Top,
                TipPlacement::TopRight,
                TipPlacement::TopLeft,
                TipPlacement::RightTop,
                TipPlacement::LeftTop,
                TipPlacement::Center,
            ] {
                a[placement_index(p)] = false;
            }
        }
        // ③ Top → 排底系五档（Bottom/BottomLeft/BottomRight/RightBottom/
        //    LeftBottom；Auto 不落②③——官方 switch 仅 Top/Bottom）
        if hero.at_top {
            for p in [
                TipPlacement::Bottom,
                TipPlacement::BottomLeft,
                TipPlacement::BottomRight,
                TipPlacement::RightBottom,
                TipPlacement::LeftBottom,
            ] {
                a[placement_index(p)] = false;
            }
        }
    }

    // 目标出窗条件（clippedTargetBounds 边 < 0 → 对应三系档全排）
    if avail_left < 0.0 {
        a[placement_index(TipPlacement::Left)] = false;
        a[placement_index(TipPlacement::LeftTop)] = false;
        a[placement_index(TipPlacement::LeftBottom)] = false;
    }
    if avail_right < 0.0 {
        a[placement_index(TipPlacement::Right)] = false;
        a[placement_index(TipPlacement::RightTop)] = false;
        a[placement_index(TipPlacement::RightBottom)] = false;
    }
    if avail_top < 0.0 {
        a[placement_index(TipPlacement::Top)] = false;
        a[placement_index(TipPlacement::TopLeft)] = false;
        a[placement_index(TipPlacement::TopRight)] = false;
    }
    if avail_bottom < 0.0 {
        a[placement_index(TipPlacement::Bottom)] = false;
        a[placement_index(TipPlacement::BottomLeft)] = false;
        a[placement_index(TipPlacement::BottomRight)] = false;
    }
    // 目标水平/垂直中点出窗 → 顶底系/左右系 + Center 全排
    if avail_left < -target.width() / 2.0 || avail_right < -target.width() / 2.0 {
        for p in [
            TipPlacement::Top,
            TipPlacement::TopLeft,
            TipPlacement::TopRight,
            TipPlacement::Bottom,
            TipPlacement::BottomLeft,
            TipPlacement::BottomRight,
            TipPlacement::Center,
        ] {
            a[placement_index(p)] = false;
        }
    }
    if avail_top < -target.height() / 2.0 || avail_bottom < -target.height() / 2.0 {
        for p in [
            TipPlacement::Left,
            TipPlacement::LeftTop,
            TipPlacement::LeftBottom,
            TipPlacement::Right,
            TipPlacement::RightTop,
            TipPlacement::RightBottom,
            TipPlacement::Center,
        ] {
            a[placement_index(p)] = false;
        }
    }

    // 可用空间条件（cpp L2000-2071 十三档条件直译；阈值逐档归属——v5 勘正
    // r4 I-17：−28 系副词档纵向专属（RightTop/LeftTop/RightBottom/
    // LeftBottom vs 上/下方 + 目标半高）、四角档的 −28 在横向作用在
    // contentWidth 上、四角档纵向判据 = tipHeight 与 Top/Bottom 同族）
    // 纵向：
    if tip_h > avail_top {
        a[placement_index(TipPlacement::Top)] = false;
        a[placement_index(TipPlacement::TopRight)] = false;
        a[placement_index(TipPlacement::TopLeft)] = false;
    }
    if tip_h > avail_top + half_th {
        a[placement_index(TipPlacement::Center)] = false;
    }
    if content_h - m > avail_top + half_th {
        a[placement_index(TipPlacement::RightTop)] = false;
        a[placement_index(TipPlacement::LeftTop)] = false;
    }
    if content_h / 2.0 > avail_top + half_th || content_h / 2.0 > avail_bottom + half_th {
        a[placement_index(TipPlacement::Right)] = false;
        a[placement_index(TipPlacement::Left)] = false;
    }
    if content_h - m > avail_bottom + half_th {
        a[placement_index(TipPlacement::RightBottom)] = false;
        a[placement_index(TipPlacement::LeftBottom)] = false;
    }
    if tip_h > avail_bottom {
        a[placement_index(TipPlacement::Bottom)] = false;
        a[placement_index(TipPlacement::BottomLeft)] = false;
        a[placement_index(TipPlacement::BottomRight)] = false;
    }
    // 横向：
    if tip_w > avail_left {
        a[placement_index(TipPlacement::Left)] = false;
        a[placement_index(TipPlacement::LeftTop)] = false;
        a[placement_index(TipPlacement::LeftBottom)] = false;
    }
    if content_w - m > avail_left + half_tw {
        a[placement_index(TipPlacement::TopLeft)] = false;
        a[placement_index(TipPlacement::BottomLeft)] = false;
    }
    if content_w / 2.0 > avail_left + half_tw || content_w / 2.0 > avail_right + half_tw {
        a[placement_index(TipPlacement::Top)] = false;
        a[placement_index(TipPlacement::Bottom)] = false;
        a[placement_index(TipPlacement::Center)] = false;
    }
    if content_w - m > avail_right + half_tw {
        a[placement_index(TipPlacement::TopRight)] = false;
        a[placement_index(TipPlacement::BottomRight)] = false;
    }
    if tip_w > avail_right {
        a[placement_index(TipPlacement::Right)] = false;
        a[placement_index(TipPlacement::RightTop)] = false;
        a[placement_index(TipPlacement::RightBottom)] = false;
    }

    // 回退序取首个可用档；全 false → tipDoesNotFit（cpp L2073-2082）
    placement_fallback_order(preferred)
        .into_iter()
        .find(|&mode| a[placement_index(mode)])
}

// ---- 落位公式（官方 PositionTargetedPopup / PositionUntargetedPopup 直译
//      ——cpp L500-563 / L594-660 + .h L274-276 三公式）----

/// Target 模式逐档落位（可见口径等价式）：官方公式定位**外层矩形**左上角，
/// 本库 Area = 可见气泡，落位 = 官式结果 + (SHORT_SIDE_BAND, SHORT_SIDE_BAND)。
/// 等价式推导：横向中线 = 目标中心 − 可见宽/2、贴缘 = 目标缘 ∓ 尾短边 8、
/// 副词身位 = ∓(MinimumTipEdgeToTailCenter − 8)（28 − 8 = 20）。
fn targeted_position(placement: TipPlacement, target: Rect, bubble: egui::Vec2) -> egui::Pos2 {
    let (w, h) = (bubble.x, bubble.y);
    let band = SHORT_SIDE_BAND;
    let shift = MIN_TIP_EDGE_TO_TAIL_CENTER - band; // 副词身位偏移 20
    let tcx = target.center().x;
    let tcy = target.center().y;
    let cx_col = tcx - w / 2.0; // 横向中线对齐（Top/Bottom/Center）
    let cy_row = tcy - h / 2.0; // 纵向中线对齐（Left/Right）
    let above = target.top() - h - band; // 底缘 = 目标顶 − 8
    let below = target.bottom() + band; // 顶缘 = 目标底 + 8
    let left_of = target.left() - w - band; // 右缘 = 目标左 − 8
    let right_of = target.right() + band; // 左缘 = 目标右 + 8
    match placement {
        TipPlacement::Top | TipPlacement::Auto => pos2(cx_col, above),
        TipPlacement::Bottom => pos2(cx_col, below),
        TipPlacement::Left => pos2(left_of, cy_row),
        TipPlacement::Right => pos2(right_of, cy_row),
        TipPlacement::TopRight => pos2(tcx - shift, above),
        TipPlacement::TopLeft => pos2(tcx - w + shift, above),
        TipPlacement::BottomRight => pos2(tcx - shift, below),
        TipPlacement::BottomLeft => pos2(tcx - w + shift, below),
        TipPlacement::LeftTop => pos2(left_of, tcy - h + shift),
        TipPlacement::LeftBottom => pos2(left_of, tcy - shift),
        TipPlacement::RightTop => pos2(right_of, tcy - h + shift),
        TipPlacement::RightBottom => pos2(right_of, tcy - shift),
        TipPlacement::Center => pos2(cx_col, tcy - h - band), // 底缘 = 目标中心 Y − 8
    }
}

/// 非目标模式逐档落位（官方 PositionUntargetedPopup switch 直译——落位按
/// PreferredPlacement 直取公式、与择位结果无关，cpp L594-660；Auto≡Bottom
/// 窗底居中）。官方三公式（.h L274-276，offset = PlacementMargin 恒 0）：
/// Near = 窗缘 + 24、Far = 窗远缘 − (外层 + 24)、Center = 双轴居中——可见
/// 气泡口径 = 外层公式结果 + (8, 8) 平移，净空 = 24 + 8 = 32。
fn untargeted_position(placement: TipPlacement, window: Rect, bubble: egui::Vec2) -> egui::Pos2 {
    let (w, h) = (bubble.x, bubble.y);
    let clear = UNTARGETED_WINDOW_MARGIN + SHORT_SIDE_BAND; // 可见口径净空 32
    let cx = window.center().x - w / 2.0;
    let cy = window.center().y - h / 2.0;
    let near = |edge: f32| edge + clear; // 可见近缘 = 窗缘 + 32
    let far = |far_edge: f32, size: f32| far_edge - clear - size; // 可见远缘 = 窗远缘 − 32
    match placement {
        TipPlacement::Auto | TipPlacement::Bottom => {
            pos2(cx, far(window.bottom(), h)) // 底缘 = 窗底 − 32
        }
        TipPlacement::Top => pos2(cx, near(window.top())), // 顶缘 = 窗顶 + 32
        TipPlacement::Left => pos2(near(window.left()), cy),
        TipPlacement::Right => pos2(far(window.right(), w), cy),
        TipPlacement::TopRight | TipPlacement::RightTop => {
            pos2(far(window.right(), w), near(window.top()))
        }
        // 四角等价类：两词顺序同组 Near/Far 组合（官方 switch 逐名映射）
        TipPlacement::TopLeft | TipPlacement::LeftTop => {
            pos2(near(window.left()), near(window.top()))
        }
        TipPlacement::BottomRight | TipPlacement::RightBottom => {
            pos2(far(window.right(), w), far(window.bottom(), h))
        }
        TipPlacement::BottomLeft | TipPlacement::LeftBottom => {
            pos2(near(window.left()), far(window.bottom(), h))
        }
        TipPlacement::Center => pos2(cx, cy), // 双轴居中（窗正中、无尾）
    }
}

/// Fluent 教学气泡 Response 信号面：`response` 是可见气泡 rect 的体级命中
/// Response（hover/体级判断用——非目标模式同为气泡体；✕/action 点击语义
/// 只认 `close_clicked`/`action_clicked`，体 response 不承诺排除钮区点击
/// ——Response 契约 r2 M-16）。
pub struct TeachingTipResponse {
    /// 可见气泡 rect 体级命中
    pub response: egui::Response,
    /// 底部 action 钮点击（官方 ActionButtonClick——点击后气泡留存不关）
    pub action_clicked: bool,
    /// 头部 ✕ 点击（官方 CloseButtonClick——同时 open 写回 false）
    pub close_clicked: bool,
}

/// Fluent 教学气泡 builder（组成槽经 `.content()` / `.hero()` 等链式装配
/// ——组成槽 7+ 个直排难看，builder 形态；官方 TeachingTip 属性面直译）。
///
/// # 用法（Target 锚定模式）
///
/// ```text
/// let resp = ui.button("新功能");
/// if resp.clicked() { *open = true; }
/// let tip = TeachingTip::new("新功能上线")
///     .content("点这里可以收藏常用操作")
///     .action("知道了")
///     .show(ui, Some(&resp), open);
/// if tip.action_clicked { *open = false; }  // action 留存语义官方直译，示例自行关
/// ```
///
/// `anchor = None` 为非目标模式（无尾挂窗缘——Auto≡Bottom 窗底居中 +
/// 固定方位七档公式）。关闭路径契约：open 写回 false 且
/// `close_clicked == false` 的路径三种——Esc（载体机制）/ light dismiss
/// 点外（opt-in）/ 放不下强制关；✕ 与 action 信号只走
/// `close_clicked`/`action_clicked`。
#[derive(Clone)]
pub struct TeachingTip {
    title: WidgetText,
    /// 方位档（缺省 Auto——择位矩阵自动选档）
    placement: TipPlacement,
    /// 尾可见性（缺省 Auto——有 Target 才出尾）
    tail_visibility: TailVisibility,
    /// 正文槽（官方 Content / MainContentPresenter——r1 I-1）
    content: Option<WidgetText>,
    /// 副标题槽（官方 Subtitle——Title/Subtitle/Content 三槽分立）
    subtitle: Option<WidgetText>,
    /// 标题左侧图标槽（官方 IconSource——WidgetText 码位 16 槽位链）
    icon: Option<WidgetText>,
    /// HeroContent 通栏槽（官方 HeroContent——egui::load::SizedTexture 单通道，
    /// r1 I-4：像素调用方 `ctx.load_texture` 装填，零新依赖）
    hero: Option<egui::load::SizedTexture>,
    /// Hero 槽位（缺省 Auto≡Top 静态——TT-9 申报）
    hero_placement: HeroContentPlacement,
    /// 底部 action 钮文本（官方 ActionButtonContent——standard_button 直译）
    action: Option<WidgetText>,
    /// light dismiss 档（官方 IsLightDismissEnabled——opt-in，默认 false=
    /// 官方默认半持久档）
    light_dismiss: bool,
}

impl TeachingTip {
    /// 新建教学气泡（标题必填——官方 Title 槽）
    pub fn new(title: impl Into<WidgetText>) -> Self {
        Self {
            title: title.into(),
            placement: TipPlacement::Auto,
            tail_visibility: TailVisibility::Auto,
            content: None,
            subtitle: None,
            icon: None,
            hero: None,
            hero_placement: HeroContentPlacement::Auto,
            action: None,
            light_dismiss: false,
        }
    }

    /// 方位档（官方 PreferredPlacement 直译；缺省 [`TipPlacement::Auto`]）
    pub fn placement(mut self, placement: TipPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// 尾可见性（官方 TailVisibility 直译；缺省 [`TailVisibility::Auto`]）
    pub fn tail_visibility(mut self, tail_visibility: TailVisibility) -> Self {
        self.tail_visibility = tail_visibility;
        self
    }

    /// 正文槽（官方 Content 槽——标题列下方独立文本，与标题距 12）
    pub fn content(mut self, content: impl Into<WidgetText>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// 副标题槽（官方 Subtitle——Title/Subtitle/Content 三槽分立）
    pub fn subtitle(mut self, subtitle: impl Into<WidgetText>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// 标题左侧图标槽（官方 IconSource——WidgetText 码位构造，推荐 16px
    /// 经 [`crate::icon_text`]；右距 12）
    pub fn icon(mut self, icon: impl Into<WidgetText>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// HeroContent 通栏槽（官方 HeroContent 直译）：egui::load::SizedTexture 单
    /// 通道——像素调用方 `ctx.load_texture` 装填（r1 I-4 通道定案，零新
    /// 依赖）；绘制宽度贴气泡全宽（full-bleed——官方 HeroContentBorder 挂
    /// ContentRootGrid Row 0/2 直译；fit-width 保纵横比）
    pub fn hero(mut self, hero: impl Into<egui::load::SizedTexture>) -> Self {
        self.hero = Some(hero.into());
        self
    }

    /// Hero 槽位（官方 HeroContentPlacement 直译；缺省
    /// [`HeroContentPlacement::Auto`]——首期静态 ≡ Top，TT-9 申报）
    pub fn hero_placement(mut self, hero_placement: HeroContentPlacement) -> Self {
        self.hero_placement = hero_placement;
        self
    }

    /// 底部 action 钮（官方 ActionButtonContent——家族 standard_button 文本
    /// 钮直译，函数形态 r4 M-27；点击置 `action_clicked`、气泡留存不关）
    pub fn action(mut self, action: impl Into<WidgetText>) -> Self {
        self.action = Some(action.into());
        self
    }

    /// light dismiss 档（官方 IsLightDismissEnabled 直译——opt-in 默认
    /// false）：点外关（载体 CloseOnClickOutside）+ 头部 ✕ 自动移除 +
    /// 底色 layer_bg 代用（亚克力不可达坑注）
    pub fn light_dismiss(mut self, light_dismiss: bool) -> Self {
        self.light_dismiss = light_dismiss;
        self
    }

    /// 渲染教学气泡（每帧调用，跟随锚件渲染路径；`open` 由调用方持态
    /// ——flyout 家族同构）。返回 [`TeachingTipResponse`] 信号面。
    pub fn show(
        self,
        ui: &mut Ui,
        anchor: Option<&egui::Response>,
        open: &mut bool,
    ) -> TeachingTipResponse {
        let TeachingTip {
            title,
            placement,
            tail_visibility,
            content,
            subtitle,
            icon,
            hero,
            hero_placement,
            action,
            light_dismiss,
        } = self;
        let ctx = ui.ctx().clone();
        let p = palette(ctx.theme());
        // 窗界（ShouldConstrainToRootBounds 恒 true 口径）——content_rect
        // 与 egui popup 翻屏判定同基准（ctx.content_rect()）
        let window = ctx.content_rect();
        let is_targeted = anchor.is_some();

        let popup_id = match anchor {
            Some(a) => a.id.with("teaching_tip"),
            None => ui.make_persistent_id("teaching_tip_untargeted"),
        };

        // 尺寸收敛桩（两帧自锁——menu_popup_shell scan_applied 同构）：择位
        // 判定消费上帧闭包存的气泡实测布局；首帧（无存档）跳过判定不写
        // false（r1 M-9——防贴边场景首帧误判开而立关）
        let size_key = popup_id.with(BUBBLE_SIZE_SALT);
        let prev_layout = ctx.data(|d| d.get_temp::<MeasuredLayout>(size_key));

        // Hero 三组择位条件入参（公开通道 T3 点亮——hero 存在且上帧有实测
        // 时进矩阵；首帧无实测随 M-9 一并跳过）
        let hero_input = prev_layout
            .filter(|_| hero.is_some())
            .map(|m| HeroPlacementInput {
                area_h: m.hero_h,
                non_hero_h: m.non_hero_h,
                at_bottom: hero_placement == HeroContentPlacement::Bottom,
                at_top: hero_placement == HeroContentPlacement::Top,
            });

        // 择位（尺寸定后帧才判）：Target = 十三档矩阵 + 回退序；非目标 =
        // 只判装不下（窗 > 可见+16 严格大于——生效择位恒 Bottom 不看
        // preferred，r4 M-25）
        let mut effective = placement;
        let mut does_not_fit = false;
        if *open && let Some(m) = prev_layout {
            if let Some(a) = anchor {
                match determine_effective_placement(window, a.rect, m.bubble, placement, hero_input)
                {
                    Some(e) => effective = e,
                    None => does_not_fit = true,
                }
            } else {
                does_not_fit = window.width() <= m.bubble.x + OUTER_MINUS_VISIBLE
                    || window.height() <= m.bubble.y + OUTER_MINUS_VISIBLE;
            }
        }
        // 放不下强制关（官方 cpp L467-470 直译「不显示无可达关闭钮的
        // tip」）——open 已被 open_bool 独占借用，Cell 中转 show 返回后
        // 写回（关闭当帧仍渲染——家族机制）
        let force_close = std::cell::Cell::new(does_not_fit);
        let mut close_clicked = false;
        let mut action_clicked = false;
        // ✕ 写回通道：同上经 Cell 中转（闭包内共享借用不冲突）
        let close_requested = std::cell::Cell::new(false);

        // 淡入 alpha（出生时间戳手法——egui animate_value_with_time 新 id
        // 首帧直达目标值，不能驱动从 0 起的淡入；tooltip.rs fade_alpha
        // 同源）：上帧层不存在 & 本帧要开 = 出生边沿，记账 ctx.time
        let was_open_last_frame = ctx.read_response(popup_id).is_some();
        let now = ctx.input(|i| i.time);
        let birth_key = popup_id.with(FADE_BIRTH_SALT);
        if *open && !was_open_last_frame {
            ctx.data_mut(|d| d.insert_temp(birth_key, now));
        }
        let birth = ctx.data(|d| d.get_temp::<f64>(birth_key)).unwrap_or(now);
        let alpha = if *open {
            ((now - birth) / ANIM_FADE_SECS as f64).clamp(0.0, 1.0) as f32
        } else {
            1.0
        };
        if alpha < 1.0 {
            ctx.request_repaint();
        }

        // 落位（PopupAnchor::Position 手工落位）：气泡尺寸 = 上帧实测；
        // 首帧估宽 BUBBLE_MIN_WIDTH（set_min_width 恒成立）、高未知贴 0
        // ——首帧 sizing pass 不可见无感，次帧起实测修正
        let size = prev_layout.map_or(vec2(BUBBLE_MIN_WIDTH, 0.0), |m| m.bubble);
        let pos = if let Some(a) = anchor {
            targeted_position(effective, a.rect, size)
        } else {
            // 非目标：落位按 PreferredPlacement 直取公式（与择位结果无关
            // ——官方 PositionUntargetedPopup 同构，cpp L594-660）
            untargeted_position(placement, window, size)
        };
        let layer_id = anchor.map_or(ui.layer_id(), |a| a.layer_id);
        let target_center = anchor.map(|a| a.rect.center());

        // 容器 = egui Popup 载体：Position 锚 + 锁定单一 align 不翻屏
        // （egui find_best_align 的翻屏候选链由择位矩阵接管——align
        // alternatives 置空切片即锁）；close_behavior：默认 IgnoreClicks
        //（半持久点外不关——官方默认档直译）/ light dismiss 档
        // CloseOnClickOutside（点外关）；Esc 关闭 = 载体机制（egui
        // should_close 无条件含 Escape——模块坑注申报偏离）
        let close_behavior = if light_dismiss {
            PopupCloseBehavior::CloseOnClickOutside
        } else {
            PopupCloseBehavior::IgnoreClicks
        };
        let result = Popup::new(popup_id, ctx.clone(), PopupAnchor::Position(pos), layer_id)
            .open_bool(open)
            .close_behavior(close_behavior)
            .align(RectAlign::BOTTOM_START)
            .align_alternatives(&[])
            .gap(0.0)
            .layout(Layout::top_down(Align::Min))
            .frame(bubble_frame(p, alpha, light_dismiss))
            .show(|ui| {
                ui.set_opacity(alpha);
                // 可见气泡宽约束 304~320 + 高上限 504 截断申报
                ui.set_min_width(BUBBLE_MIN_WIDTH);
                ui.set_max_width(BUBBLE_MAX_WIDTH);
                ui.set_max_height(BUBBLE_MAX_HEIGHT);
                // 间距全显式（官方 margin 表逐槽直译——关掉 egui 默认 8px
                // 项距；两帧之间同样无缝）
                ui.spacing_mut().item_spacing.y = 0.0;
                // 内容区 padding 12（官方 TeachingTipContentMargin）分帧
                // 表达：标题行帧右 padding 0——官方 ✕ 是 NonHeroContentRootGrid
                // 直子（HorizontalAlignment=Right 贴可见气泡右缘，xaml L350
                // + themeresources L107-108），在 ContentMargin 包裹的
                // StackPanel 之外；其余内容行保持 12px 右 padding（帧 B）。
                // Hero 两槽在帧外独立通栏（full-bleed——官方 HeroContentBorder
                // 挂 ContentRootGrid Row 0/2 直译，M-1 裁定）：贴气泡缘、
                // 宽 = 气泡全宽，贴边侧圆角由 hero 图逐角承接
                let mut hero_h = 0.0_f32;
                // ✕ 垂直锚定基准 = 非 Hero 区顶（官方 AlternateCloseButton
                // 是 NonHeroContentRootGrid 直子、VerticalAlignment=Top——
                // ✕ 命中区顶恒钉该区顶、行高无关；hero Top 档该区顶 = hero
                // 底、无 hero 档 = 气泡顶，r3 定案）
                let mut hero_top_h = 0.0_f32;
                // Hero Top 档（Auto≡Top 静态——TT-9）：标题列之上
                let hero_at_top = hero.is_some() && hero_placement != HeroContentPlacement::Bottom;
                // 贴宽基准 = 上帧实测气泡宽（两帧自锁桩同源——首帧取地板
                // BUBBLE_MIN_WIDTH）：标题列/Hero 按它顶满 → ✕ 恒贴缘、气泡
                // 最小宽不被贪满 max_rect 链顶到上限（官方外层 MinWidth
                // 320 / MaxWidth 336 → 可见 304~320 带内，最小气泡 304 直译；
                // 其他内容行换行自限于带内——超带宽内容下两帧收敛、✕ 仍贴缘）
                let base_w = prev_layout
                    .map_or(BUBBLE_MIN_WIDTH, |m| m.bubble.x)
                    .min(BUBBLE_MAX_WIDTH);
                // Hero Top 槽：独立通栏块（帧 A 之前）——贴气泡顶、宽 = 气泡
                // 全宽 base_w（不在 ContentMargin 12 之内）；顶角圆角由 hero
                // 图自身承接（官方 TopCornerRadiusFilterConverter 直译——
                // 贴边侧 = 气泡圆角、另一侧 0）。与标题行间距 = 帧 A 顶
                // padding 12
                if hero_at_top {
                    hero_h = hero_section(
                        ui,
                        hero.as_ref(),
                        base_w,
                        CornerRadius {
                            nw: CORNER_WINDOW,
                            ne: CORNER_WINDOW,
                            sw: 0,
                            se: 0,
                        },
                    );
                    hero_top_h = hero_h;
                }
                // 帧 A：上/左 padding 12 + 标题行（右 padding 0——✕ 绝对锚定
                // 气泡右缘，见 show 尾部 ✕ 块与 title_row doc）
                Frame::new()
                    .inner_margin(Margin {
                        left: CONTENT_MARGIN as i8,
                        right: 0,
                        top: CONTENT_MARGIN as i8,
                        bottom: 0,
                    })
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        // 标题行（icon + 标题列——头部 ✕ 不在行流：官方
                        // NonHeroContentRootGrid 直子、绝对锚非 Hero 区顶右
                        // （见 show 尾部 ✕ 块）；light dismiss 档 ✕ 自动
                        // 移除，官方 Note 直译）
                        title_row(ui, p, icon.as_ref(), &title, base_w, light_dismiss);
                    });
                // 帧 B：左右下 padding 12——副标题/正文/按钮行
                Frame::new()
                    .inner_margin(Margin {
                        left: CONTENT_MARGIN as i8,
                        right: CONTENT_MARGIN as i8,
                        top: 0,
                        bottom: CONTENT_MARGIN as i8,
                    })
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        // 副标题（Title/Subtitle/Content 三槽分立；与标题
                        // 紧排——官方 StackPanel 无间距）
                        if let Some(sub) = &subtitle {
                            body_label(ui, sub.clone());
                        }
                        // 正文（官方 Content 槽——与标题距 12
                        // MainContentPresentMargin 直译）
                        if let Some(body) = &content {
                            ui.add_space(12.0);
                            body_label(ui, body.clone());
                        }
                        // 底部 action 钮（与正文/上邻距 12
                        // ButtonPanelMargin 直译；standard_button 直译——
                        // 点击留存不关，官方语义）
                        if action.is_some() {
                            ui.add_space(12.0);
                            if let Some(a) = &action {
                                let resp = crate::standard_button(ui, a.clone());
                                if resp.clicked() {
                                    action_clicked = true;
                                }
                            }
                        }
                    });
                // Hero Bottom 槽：独立通栏块（帧 B 之后）——贴气泡底（官方
                // HeroContentBorder .(Grid.Row)=2 直译——ContentRootGrid Row2
                // 在按钮行之下，xaml L110-111；full-bleed，M-1 裁定）；与上邻
                // action/正文间距 = 帧 B 底 padding 12（ButtonPanelMargin
                // 同款上距口径）；底角圆角由 hero 图自身承接（官方
                // BottomCornerRadiusFilterConverter 直译——贴边侧 = 气泡
                // 圆角、另一侧 0）
                if hero.is_some() && !hero_at_top {
                    hero_h = hero_section(
                        ui,
                        hero.as_ref(),
                        base_w,
                        CornerRadius {
                            nw: 0,
                            ne: 0,
                            sw: CORNER_WINDOW,
                            se: CORNER_WINDOW,
                        },
                    );
                }
                // 布局收敛后画装饰（min_rect = 气泡 rect；frame stroke 已置
                // NONE，尾侧开边由本步骤自绘）+ 布局实测入桩（下帧择位消费
                // ——bubble 尺寸 + hero 区/非 Hero 区高，Hero 三组条件源）
                let bubble = ui.min_rect();
                ctx.data_mut(|d| {
                    d.insert_temp(
                        size_key,
                        MeasuredLayout {
                            bubble: bubble.size(),
                            hero_h,
                            non_hero_h: bubble.height() - hero_h,
                        },
                    )
                });
                // 尾显隐（官方 UpdateTail 直译——cpp L295-313：Collapsed 恒藏 /
                // Auto 有 Target 才出 / Visible 强出含非目标）；非目标尾恒
                // 朝上顶缘居中（生效择位恒 Bottom ⇒ 尾朝上，r4 M-25）
                let tail = if tail_visibility == TailVisibility::Collapsed
                    || (!is_targeted && tail_visibility != TailVisibility::Visible)
                {
                    None
                } else {
                    let side = if is_targeted {
                        tail_side_of(effective)
                    } else {
                        TailSide::Bottom
                    };
                    let tail_tip = if is_targeted {
                        let tc = target_center.expect("Target 模式目标中心必在");
                        match side {
                            TailSide::Top => pos2(tc.x, bubble.bottom() + TAIL_VISIBLE_SHORT_SIDE),
                            TailSide::Bottom => pos2(tc.x, bubble.top() - TAIL_VISIBLE_SHORT_SIDE),
                            TailSide::Left => pos2(bubble.right() + TAIL_VISIBLE_SHORT_SIDE, tc.y),
                            TailSide::Right => pos2(bubble.left() - TAIL_VISIBLE_SHORT_SIDE, tc.y),
                        }
                    } else {
                        // 非目标 + Visible：尾朝上、顶缘居中（与 placement 档无关）
                        pos2(bubble.center().x, bubble.top() - TAIL_VISIBLE_SHORT_SIDE)
                    };
                    Some((side, tail_tip))
                };
                // 头部 ✕ 关闭钮（light dismiss 档自动移除）：绝对 rect 锚定
                // 「非 Hero 区」顶右角——命中区 [气泡顶 + hero_top_h,
                // +40] × 右缘贴气泡右缘（官方 NonHeroContentRootGrid 直子 +
                // VerticalAlignment=Top 直译：顶差 0 行高无关恒钉，r3 定案；
                // 40×40 的行高实测参与由标题列期望高承担——1 行态气泡高 64
                // 保持）。hero Top 档 hero 通栏贴气泡顶（full-bleed）——
                // 命中顶 = hero 底；无 hero 档命中顶 = 气泡顶。字形 16px 于
                // 命中区居中 → 字形顶 = 命中顶 + 12 == 标题文本顶（padding
                // 区 12）——官方字形-标题顶对齐设计。命中区上探段（命中顶 =
                // 标题行顶 − 12）与 hero Bottom 档 hero 图无接触（hero_top_h
                // 只计 Top 档）
                if !light_dismiss {
                    let close_rect = Rect::from_min_max(
                        pos2(
                            bubble.right() - CLOSE_BUTTON_SIZE,
                            bubble.top() + hero_top_h,
                        ),
                        pos2(
                            bubble.right(),
                            bubble.top() + hero_top_h + CLOSE_BUTTON_SIZE,
                        ),
                    );
                    let close = close_button(ui, p, close_rect);
                    if close.clicked() {
                        close_clicked = true;
                        close_requested.set(true);
                    }
                }
                paint_decorations(ui, p, bubble_fill(p, light_dismiss), bubble, alpha, tail);
            });

        // 写回（Cell 中转统一落账）：✕ 点击 / 放不下强制关（action 不关
        // ——官方语义 action 后留存）
        if close_requested.get() || force_close.get() {
            *open = false;
        }

        match result {
            Some(inner) => TeachingTipResponse {
                response: inner.response,
                action_clicked,
                close_clicked,
            },
            None => TeachingTipResponse {
                response: ui.allocate_response(vec2(0.0, 0.0), Sense::hover()),
                action_clicked: false,
                close_clicked: false,
            },
        }
    }
}

/// 气泡布局实测（尺寸收敛桩载荷——择位矩阵两帧自锁消费）：气泡尺寸 +
/// Hero 区高 / 非 Hero 区高（官方 HeroContentBorder / NonHeroContentRootGrid
/// ActualHeight 对位——Hero 三组条件的输入）。
#[derive(Clone, Copy)]
struct MeasuredLayout {
    bubble: egui::Vec2,
    hero_h: f32,
    non_hero_h: f32,
}

/// 气泡实际底色（frame fill 与尾巴多边形填充的**唯一同源**）：默认档
/// `teaching_tip_bg`（官方 SolidBackgroundFillColorTertiary）；light dismiss
/// 档 layer_bg 代用（官方 TeachingTipTransientBackground =
/// AcrylicInAppFillColorDefault——egui 无亚克力，坑注申报）。官方 LightDismiss
/// 视觉态显式 `TailPolygon.Fill = TeachingTipTransientBackground`（xaml L21）
/// ——尾巴随气泡同步换底，故尾填充须与本函数同源（I-2 修复）。
fn bubble_fill(p: &Palette, light_dismiss: bool) -> egui::Color32 {
    if light_dismiss {
        p.layer_bg // 亚克力不可达代用——坑注申报
    } else {
        p.teaching_tip_bg
    }
}

/// 气泡 frame 预设：[`bubble_fill`] 底 + 圆角 CORNER_WINDOW 8（官方
/// OverlayCornerRadius）+ **stroke NONE**（尾侧开边——官方
/// ContentBorderThickness 尾侧 0 直译；三边描边与尾巴多边形过渡线由
/// [`paint_decorations`] 自绘）；无阴影（家族纪律）。alpha 经
/// `multiply_with_opacity` 乘入 frame 自身色（淡入全覆盖——tooltip.rs
/// 分支 C 同款）。
fn bubble_frame(p: &Palette, alpha: f32, light_dismiss: bool) -> Frame {
    Frame {
        inner_margin: Margin::ZERO,
        fill: bubble_fill(p, light_dismiss),
        stroke: Stroke::NONE,
        corner_radius: CornerRadius::same(CORNER_WINDOW),
        ..Frame::new()
    }
    .multiply_with_opacity(alpha)
}

/// Hero 通栏槽：宽度贴**气泡全宽**（full-bleed——官方 HeroContentBorder 挂
/// ContentRootGrid Row 0/2 直译，M-1 裁定；fit-width 保纵横比——官方
/// HeroContent Image Stretch=Uniform 直译：窄图同样放大贴满、宽图缩至贴满，
/// `content_w` 即目标宽，r1 I-4 + M-3 裁定显式 resize；SizedTexture 单通道）。
/// `corner_radius` = 贴气泡边一侧的角部承接（官方 Top/BottomCornerRadius
/// FilterConverter 直译——贴边侧 = 气泡圆角 CORNER_WINDOW、另一侧 0；
/// egui Image 逐角 CornerRadius 经 tessellator 圆角路径裁切纹理，与气泡
/// frame 圆角同径无缝）。返回渲染高（Hero 三组择位条件的实测源——两帧
/// 自锁桩）。
fn hero_section(
    ui: &mut Ui,
    hero: Option<&egui::load::SizedTexture>,
    content_w: f32,
    corner_radius: CornerRadius,
) -> f32 {
    let Some(tex) = hero else { return 0.0 };
    let tex_size = tex.size;
    let h = if tex_size.x > 0.0 {
        content_w * tex_size.y / tex_size.x
    } else {
        0.0
    };
    let response = ui.add(
        egui::Image::new(*tex)
            .fit_to_exact_size(vec2(content_w, h))
            .corner_radius(corner_radius),
    );
    response.rect.height()
}

/// 正文/副标题槽（FONT_SIZE_BODY 14 regular、text_primary 自动换行——
/// 官方 Subtitle/Content 无字号分档直译）。
fn body_label(ui: &mut Ui, text: WidgetText) {
    let label = text
        .size(FONT_SIZE_BODY)
        .color(palette(ui.ctx().theme()).text_primary);
    ui.add(egui::Label::new(label).wrap());
}

/// 标题行：icon 槽（WidgetText 码位，右距 12）+ 标题 FONT_SIZE_BODY 14 +
/// Bold 族（官方 Title 无 FontSize 继承默认 14、字重 SemiBold 无库内通道
/// 收敛 Bold 族申报）+ 头部 ✕（light dismiss 档自动移除——官方 Note 直译）。
///
/// 几何 = 官方模板直译：✕（AlternateCloseButton）是 NonHeroContentRootGrid
/// **直子节点**（`HorizontalAlignment=Right` / `VerticalAlignment=Top`，
/// xaml L350 + themeresources L107-108）——贴**可见气泡右缘**、在
/// ContentMargin 12 包裹的 StackPanel 之外，故调用方所在 ui 右缘须 ==
/// 气泡右缘（show 的标题行帧右 padding 0）。标题（TitlesStackPanel）在
/// padding 区内：带 ✕ 时右距 28（官方
/// TeachingTipTitleStackPanelMarginWithHeaderCloseButton 0,0,28,0）——
/// 40（✕ 命中区）− 12（右 padding）= 28 恰抵 ✕ 左缘；无 ✕ 档 margin 0，
/// 标题行：icon 槽（WidgetText 码位，右距 12）+ 标题 FONT_SIZE_BODY 14 +
/// Bold 族（官方 Title 无 FontSize 继承默认 14、字重 SemiBold 无库内通道
/// 收敛 Bold 族申报）。头部 ✕ **不在行流**——官方 NonHeroContentRootGrid
/// 直子（`VerticalAlignment=Top` / `HorizontalAlignment=Right`，xaml L350 +
/// themeresources L107-108），由 show 以绝对 rect 锚定「非 Hero 区」顶右
/// 角（命中区顶 = 气泡顶 + hero_top_h、行高无关恒钉——r3 定案）。
///
/// 垂直模型（r3 定案）：行 `Align::Min` 顶锚——标题文本/icon 顶恒 =
/// 气泡顶 + ContentMargin 12（官方 TitlesStackPanel/IconPresenter 在
/// ContentMargin(12) StackPanel 内顶对齐直译；1 行态气泡高 64 由标题列
/// 期望高 CLOSE_BUTTON_SIZE 40 承担 ✕ 的行高实测参与）。字形 16px 于 ✕
/// 命中区居中 → 字形顶 = 命中顶 + 12 == 标题文本顶（官方字形-标题顶
/// 对齐设计）。
///
/// `base_w` = 贴宽基准（上帧实测气泡宽，show 传入）：标题列顶满
/// base_w − 12 行宽（allocate_ui_with_layout 的 desired_size 非强制最小宽
/// ——egui 0.38 ui.rs:2452 scope_dyn 按子实际 min_rect 推进父游标；set_min_width
/// 钳住子 ui 宽度 → 游标推进满列 → ✕ 落点钉在气泡右缘、不随标题长度浮动
/// ——I-1 修复；基准取实测宽而非 max_rect，防最小气泡被贪满链顶到 320）。
fn title_row(
    ui: &mut Ui,
    p: &Palette,
    icon: Option<&WidgetText>,
    title: &WidgetText,
    base_w: f32,
    light_dismiss: bool,
) {
    // 行顶锚（Align::Min）——标题文本/icon 顶恒 = 行顶 = 气泡顶 + 12，
    // 标题换行增高行高时 ✕/文本锚位均不漂（r3 定案；Align::Center 会把
    // 超 40 行高的标题块居中下沉）
    ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
        // 横向间距全显式（官方 margin 表逐槽直译——关掉 egui 默认 8px
        // 项距，icon 右距 12 用显式间隙表达）
        ui.spacing_mut().item_spacing.x = 0.0;
        // icon 槽（右距 12——官方 IconPresenterMarginWithIcon 直译；占用
        // 宽度随 glyph 自身尺寸）
        let mut icon_w = 0.0;
        if let Some(glyph) = icon {
            let gal = glyph.clone().color(p.text_primary).into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
            icon_w = gal.size().x;
            let (irect, _) = ui.allocate_exact_size(gal.size(), Sense::hover());
            ui.painter().galley(irect.min, gal, p.text_primary);
            ui.add_space(ICON_RIGHT_MARGIN);
        }
        // 标题列右让位（本行 ui 右缘 == 气泡右缘、行坐标下让位 = ✕ 命中
        // 区 40；换算官方口径：padding 区内 TitleStackPanelMarginWithHeader-
        // CloseButton 0,0,28,0——28 + 右 padding 12 = 40，标题右缘同样落
        // 在气泡右缘内 40 = ✕ 左缘。light dismiss 档 ✕ 移除、让位仅剩
        // padding 区右界 12）
        let title_right_inset = if light_dismiss {
            CONTENT_MARGIN
        } else {
            CLOSE_BUTTON_SIZE
        };
        // 标题列宽 = 贴宽基准行宽 − icon − 标题右让位（icon 的推进量已被
        // 游标扣除、只减一次；基准 = 上帧实测气泡宽——见 fn doc）
        let title_w = ((base_w - CONTENT_MARGIN) - icon_w - title_right_inset).max(0.0);
        let label = title.clone().size(FONT_SIZE_BODY).strong();
        // 强制占满标题列（allocate_ui_with_layout 的 desired_size 非强制
        // 最小宽——egui 0.38 ui.rs:2452 scope_dyn 按子实际 min_rect 推进父游标；
        // set_min_width 钳住子 ui 宽度 → 游标推进满列 → ✕ 落点钉在气泡
        // 右缘、不随标题长度浮动——I-1 修复）。set_min_height 钳列高
        // CLOSE_BUTTON_SIZE 40 = ✕ 命中区的行高实测参与（Align::Min 无
        // Center 的 frame 填充分支、子 min_rect 会塌回文本自然高——显式
        // 钳 40 保 1 行态气泡高 64，r3 定案「参与行高实测、勿缩」；多行
        // 标题自然生长超过 40 照常撑高）。列内 Align::Min 顶锚——文本顶
        // = 行顶，多行换行自然向下生长
        ui.allocate_ui_with_layout(
            vec2(title_w, CLOSE_BUTTON_SIZE),
            Layout::left_to_right(Align::Min),
            |ui| {
                ui.set_min_width(title_w);
                ui.set_min_height(CLOSE_BUTTON_SIZE);
                ui.add(egui::Label::new(label).wrap());
            },
        );
    });
}

/// 头部 ✕ 关闭钮：40×40 命中区、字形 16px E711、Subtle 四态链
/// （rest 透明 / hover_bg / pressed_bg / disabled text_muted 弱化）。
/// `rect` = 绝对命中区（show 锚定非 Hero 区顶右——`Ui::allocate_rect`
/// 忽略布局游标直落给定 rect，游标推进/min_rect 并入均不越气泡界）。
fn close_button(ui: &mut Ui, p: &Palette, rect: Rect) -> Response {
    let enabled = ui.is_enabled();
    let resp = ui.allocate_rect(rect, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, "关闭".to_owned()));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let fill = if resp.is_pointer_button_down_on() {
            Some(p.pressed_bg)
        } else if resp.hovered() {
            Some(p.hover_bg)
        } else {
            None
        };
        if let Some(fill) = fill {
            painter.rect_filled(rect, CornerRadius::same(CORNER_CONTROL), fill);
        }
        let glyph = WidgetText::from(crate::icon_text(crate::icon::CLOSE, CLOSE_GLYPH_SIZE))
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Body,
            );
        let color = if enabled {
            p.text_primary
        } else {
            p.text_muted
        };
        painter.galley(
            pos2(
                rect.center().x - glyph.size().x / 2.0,
                rect.center().y - glyph.size().y / 2.0,
            ),
            glyph,
            color,
        );
        if resp.has_focus() {
            crate::paint_focus_ring(ui, &resp, rect, CORNER_CONTROL);
        }
    }
    resp
}

/// 气泡装饰（描边/高光/尾巴——`tail` None = 尾隐藏（Collapsed 或非目标
/// Auto 档）：全框描边连续 = 尾侧开边合拢，r3 M-23）：
///
/// 1. **气泡描边**：整框 1px border_default Inside（含圆角）——尾侧开边
///    由尾巴多边形填充遮盖（多边形画在气泡之上、fill 盖掉尾段描边线，
///    官方「不在尾的气泡侧画描边」直译）
/// 2. **顶 1px 高光**：Bottom 系三档（尾朝上）绕尾两段式
///    （TopHighlightLeft/Right 直译——左段=左缘→尾左缘、右段=尾右缘→右缘），
///    其余档通条一线
/// 3. **尾巴多边形**：画在气泡之上（layer painter 越界外绘）——同底色
///    填充盖体内侵入段，外缘两条斜边描边充当尾侧过渡线
///
/// `fill` = 气泡实际底色（[`bubble_fill`] 同源——light dismiss 档随气泡换
/// layer_bg，官方 LightDismiss 态 TailPolygon.Fill 直译，I-2 修复）。
fn paint_decorations(
    ui: &mut Ui,
    p: &Palette,
    fill: egui::Color32,
    bubble: Rect,
    alpha: f32,
    tail: Option<(TailSide, egui::Pos2)>,
) {
    let painter = ui.painter();
    // 1. 整框描边（Inside——气泡 rect 精确 = Area rect，oracle 口径）
    painter.rect_stroke(
        bubble,
        CORNER_WINDOW,
        Stroke::new(1.0, p.border_default),
        StrokeKind::Inside,
    );
    // 2. 顶 1px 高光（线中心内侧 0.5px；色随主题；Bottom 系绕尾两段式）
    let highlight = if ui.ctx().theme() == egui::Theme::Dark {
        TOP_HIGHLIGHT_DARK
    } else {
        TOP_HIGHLIGHT_LIGHT
    };
    let hl_y = bubble.top() + 0.5;
    if tail.is_some_and(|(side, _tip)| side == TailSide::Bottom) {
        let tail_tip = tail.expect("上方分支已判 Some").1;
        // 两段式：左段 = 左缘→尾左缘、右段 = 尾右缘→右缘（尾在顶缘时
        // 可见横跨 = 尾尖 ± 尾短边 8）
        let (hl_inset, half_vis) = (CORNER_WINDOW as f32, TAIL_VISIBLE_SHORT_SIDE);
        painter.line_segment(
            [
                pos2(bubble.left() + hl_inset, hl_y),
                pos2(tail_tip.x - half_vis, hl_y),
            ],
            Stroke::new(TOP_HIGHLIGHT_HEIGHT, highlight),
        );
        painter.line_segment(
            [
                pos2(tail_tip.x + half_vis, hl_y),
                pos2(bubble.right() - hl_inset, hl_y),
            ],
            Stroke::new(TOP_HIGHLIGHT_HEIGHT, highlight),
        );
    } else {
        painter.line_segment(
            [
                pos2(bubble.left() + CORNER_WINDOW as f32, hl_y),
                pos2(bubble.right() - CORNER_WINDOW as f32, hl_y),
            ],
            Stroke::new(TOP_HIGHLIGHT_HEIGHT, highlight),
        );
    }
    // 3. 尾巴多边形（越界段走层 painter——ui painter 的 clip 不含 rect 外）
    if let Some((side, tail_tip)) = tail {
        paint_tail(
            ui.ctx().layer_painter(ui.layer_id()),
            p,
            fill,
            side,
            tail_tip,
            alpha,
        );
    }
}

/// 尾巴多边形绘制（画在气泡之上）：同底色填充盖体内侵入段（fill 先于
/// 描边线画、后于气泡描边——自动遮掉尾段边线，官方「体内 2px 被同底色
/// 填充遮切」直译）+ 外缘两条斜边描边（v0→尖→v2 开放折线——气泡侧不画
/// 描边，官方注释原文直译）。填充色 `fill` 与气泡 frame fill 同源
/// （[`bubble_fill`]——light dismiss 档随气泡换 transient 底，I-2 修复）。
fn paint_tail(
    painter: egui::Painter,
    p: &Palette,
    fill: egui::Color32,
    side: TailSide,
    tail_tip: egui::Pos2,
    alpha: f32,
) {
    let pts: Vec<egui::Pos2> = tail_vertices_global(side, tail_tip).to_vec();
    painter.add(Shape::convex_polygon(
        pts.clone(),
        fill.gamma_multiply(alpha),
        Stroke::NONE,
    ));
    painter.add(Shape::line(
        pts,
        Stroke::new(1.0, p.border_default.gamma_multiply(alpha)),
    ));
}

// ---- 单元测试：尾巴顶点四系直译 + 可见尾 16×8 推算 + 择位矩阵/回退序
//      （tests/ 集成测试面外的几何内部态，cargo test lib target 承载）----

#[cfg(test)]
mod tests {
    use super::*;

    /// 顶点四系逐字（xaml PlacementStates——10 组成件「尾巴」条）
    #[test]
    fn tail_vertices_match_xaml() {
        let top = tail_vertices_local(TailSide::Top);
        assert_eq!((top[0].x, top[0].y), (0.0, 0.0));
        assert_eq!((top[1].x, top[1].y), (10.0, 10.0));
        assert_eq!((top[2].x, top[2].y), (20.0, 0.0));
        let bottom = tail_vertices_local(TailSide::Bottom);
        assert_eq!((bottom[0].x, bottom[0].y), (0.0, 10.0));
        assert_eq!((bottom[1].x, bottom[1].y), (10.0, 0.0));
        assert_eq!((bottom[2].x, bottom[2].y), (20.0, 10.0));
        let left = tail_vertices_local(TailSide::Left);
        assert_eq!((left[0].x, left[0].y), (0.0, 0.0));
        assert_eq!((left[1].x, left[1].y), (10.0, 10.0));
        assert_eq!((left[2].x, left[2].y), (0.0, 20.0));
        let right = tail_vertices_local(TailSide::Right);
        assert_eq!((right[0].x, right[0].y), (10.0, 0.0));
        assert_eq!((right[1].x, right[1].y), (0.0, 10.0));
        assert_eq!((right[2].x, right[2].y), (10.0, 20.0));
    }

    /// 可见尾 16 长 × 8 短推算（本体 20×10 − TAIL_OCCLUSION 2 遮切）：
    /// 全局化后（尾尖锚定）缘线（气泡尾侧缘）上的横跨 = 16、本体侵入段
    /// = 2px、可见伸出段 = 8px。
    #[test]
    fn tail_visible_extent_matches_occlusion() {
        // Top 系：气泡底缘 y=100、尾中心 x=50 → 尾尖 (50, 108)（缘外 8）
        let tip = pos2(50.0, 100.0 + TAIL_VISIBLE_SHORT_SIDE);
        let pts = tail_vertices_global(TailSide::Top, tip);
        // 侵入段：本体顶边 y = 尖 − 10 = 缘 − 2（TAIL_OCCLUSION 2）
        assert_eq!(pts[0].y, 98.0, "本体顶边应在缘内 2px（遮切量）");
        assert_eq!(pts[2].y, 98.0);
        // 尖点 = 缘外 8（可见短边）
        assert_eq!(pts[1].y, 108.0);
        // 缘线（y=100）上的横跨：左斜边 v0→v1 在 y=100 处 x = 50−8（可见
        // 长边 16 = 20 − 2×2）
        let t = (100.0 - pts[0].y) / (pts[1].y - pts[0].y);
        let left_x = pts[0].x + t * (pts[1].x - pts[0].x);
        assert!(
            ((left_x - (50.0 - TAIL_VISIBLE_LONG_SIDE / 2.0)).abs() < 1e-4),
            "缘线左交点 {left_x} 应为 尖x − 8"
        );
        // 常量自洽：可见 = 本体 − 遮切
        assert_eq!(
            TAIL_VISIBLE_LONG_SIDE,
            TAIL_BODY_LONG_SIDE - 2.0 * TAIL_OCCLUSION
        );
        assert_eq!(
            TAIL_VISIBLE_SHORT_SIDE,
            TAIL_BODY_SHORT_SIDE - TAIL_OCCLUSION
        );
    }

    /// 回退序：Auto = 基序原样（官方 GetPlacementFallbackOrder 直译）。
    #[test]
    fn fallback_order_auto_is_base() {
        assert_eq!(
            placement_fallback_order(TipPlacement::Auto),
            BASE_ORDER,
            "Auto 应 = 基序原样"
        );
    }

    /// 回退序：偏好 Bottom → Bottom 队首 + Top/Bottom 族互换（官方三组
    /// swap 直译：位置0↔1 = Top↔Bottom、4↔6 = TopLeft↔BottomLeft、
    /// 5↔7 = TopRight↔BottomRight）；偏好档旋转到队首。
    #[test]
    fn fallback_order_bottom_prefers_bottom() {
        let order = placement_fallback_order(TipPlacement::Bottom);
        assert_eq!(order[0], TipPlacement::Bottom, "偏好档应旋转到队首");
        assert_eq!(order[1], TipPlacement::Top, "Top/Bottom 应互换");
        assert_eq!(order[2], TipPlacement::Left, "Left/Right 位次不变");
        assert_eq!(order[3], TipPlacement::Right);
        assert_eq!(order[4], TipPlacement::BottomLeft, "TopLeft↔BottomLeft");
        assert_eq!(order[5], TipPlacement::BottomRight, "TopRight↔BottomRight");
    }

    /// 回退序：偏好 Left → 横向优先于纵向（0↔2 = Top↔Left、1↔3 =
    /// Bottom↔Right、四角横纵互换 4↔8/5↔9/6↔10/7↔11）+ Left 队首。
    #[test]
    fn fallback_order_left_lateral_first() {
        let order = placement_fallback_order(TipPlacement::Left);
        assert_eq!(order[0], TipPlacement::Left);
        assert_eq!(order[1], TipPlacement::Right, "Bottom↔Right（横向占 1）");
        assert_eq!(order[2], TipPlacement::Top, "Top↔Left（横向优先）");
        assert_eq!(order[3], TipPlacement::Bottom);
        assert_eq!(order[4], TipPlacement::LeftTop, "TopLeft↔LeftTop");
        assert_eq!(order[5], TipPlacement::LeftBottom, "TopRight↔LeftBottom");
        assert_eq!(order[6], TipPlacement::RightTop, "BottomLeft↔RightTop");
    }

    /// 回退序：偏好 Right → 横向优先 + Right > Left（左系交换后套 Bottom
    /// 式三组交换——官方同构）。
    #[test]
    fn fallback_order_right_lateral_first_right_over_left() {
        let order = placement_fallback_order(TipPlacement::Right);
        assert_eq!(order[0], TipPlacement::Right);
        assert_eq!(order[1], TipPlacement::Left, "Right > Left");
        assert_eq!(order[2], TipPlacement::Top, "纵向退居横向后");
        assert_eq!(order[3], TipPlacement::Bottom);
    }

    /// 择位矩阵·空间充足：Auto → 基序头 Top（官方文档「默认档上方」直译）。
    #[test]
    fn placement_matrix_auto_picks_top_when_space_allows() {
        let window = Rect::from_min_max(pos2(0.0, 0.0), pos2(640.0, 400.0));
        let target = Rect::from_min_max(pos2(300.0, 200.0), pos2(340.0, 228.0));
        let bubble = vec2(304.0, 64.0);
        let got = determine_effective_placement(window, target, bubble, TipPlacement::Auto, None);
        assert_eq!(got, Some(TipPlacement::Top), "空间充足时 Auto 应取 Top");
    }

    /// 择位矩阵·固定首选档空间不足同样回退（r4 M-24）：Top 放不下（择位
    /// tipHeight = 可见+24 > 上方空间）→ 回退 Bottom。
    #[test]
    fn placement_matrix_fixed_top_falls_back_to_bottom() {
        let window = Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 300.0));
        // target 顶缘 40：上方空间 40 < 择位 tipHeight（64+24=88）→ Top 排
        let target = Rect::from_min_max(pos2(380.0, 40.0), pos2(420.0, 68.0));
        let bubble = vec2(304.0, 64.0);
        let got = determine_effective_placement(window, target, bubble, TipPlacement::Top, None);
        assert_eq!(got, Some(TipPlacement::Bottom), "Top 放不下应回退 Bottom");
    }

    /// 择位矩阵·全档放不下 → tipDoesNotFit（None——调用方强制关）：
    /// 贴边场景（四侧空间 < 择位阈值）。
    #[test]
    fn placement_matrix_nowhere_fits_returns_none() {
        let window = Rect::from_min_max(pos2(0.0, 0.0), pos2(360.0, 150.0));
        // target (160..200, 60..88)：上方 60 < tipHeight 88（Center 判据
        // 88 > 60+14=74 亦排）、下方 62 < 88、左右 160 < tipWidth 328——
        // 十三档全排
        let target = Rect::from_min_max(pos2(160.0, 60.0), pos2(200.0, 88.0));
        let bubble = vec2(304.0, 64.0);
        let got = determine_effective_placement(window, target, bubble, TipPlacement::Auto, None);
        assert_eq!(got, None, "十三档全排应返回 tipDoesNotFit");
    }

    /// Hero 条②：HeroContentPlacement=Bottom → 排 Top/TopRight/TopLeft/
    /// RightTop/LeftTop/Center 六档（空间充足底系可用——回退 Bottom）。
    #[test]
    fn placement_matrix_hero_bottom_bans_top_family() {
        let window = Rect::from_min_max(pos2(0.0, 0.0), pos2(640.0, 400.0));
        let target = Rect::from_min_max(pos2(300.0, 200.0), pos2(340.0, 228.0));
        let bubble = vec2(304.0, 64.0);
        let hero = HeroPlacementInput {
            area_h: 20.0,
            non_hero_h: 200.0,
            at_bottom: true,
            at_top: false,
        };
        let got =
            determine_effective_placement(window, target, bubble, TipPlacement::Auto, Some(hero));
        assert_eq!(
            got,
            Some(TipPlacement::Bottom),
            "hero=Bottom 应排顶系六档、回退序取 Bottom"
        );
    }

    /// Hero 条③：HeroContentPlacement=Top → 排底系五档（顶系可用——取 Top）。
    #[test]
    fn placement_matrix_hero_top_bans_bottom_family() {
        let window = Rect::from_min_max(pos2(0.0, 0.0), pos2(640.0, 400.0));
        let target = Rect::from_min_max(pos2(300.0, 200.0), pos2(340.0, 228.0));
        let bubble = vec2(304.0, 64.0);
        let hero = HeroPlacementInput {
            area_h: 20.0,
            non_hero_h: 200.0,
            at_bottom: false,
            at_top: true,
        };
        let got =
            determine_effective_placement(window, target, bubble, TipPlacement::Auto, Some(hero));
        assert_eq!(
            got,
            Some(TipPlacement::Top),
            "hero=Top 应排底系五档、Top 仍可用"
        );
    }

    /// Hero 条①（cpp L1912 高度比较非「存在即排」）：hero 区高 ≤ 非 Hero
    /// 区高 − 尾本体长边 20 时 Left/Right 仍可选（偏好 Left 场景取 Left）。
    /// target 居窗中部（左右空间 ≥ 择位 tipWidth 328——Left 档横向可用）。
    #[test]
    fn placement_matrix_hero_height_below_threshold_keeps_left_right() {
        let window = Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 400.0));
        let target = Rect::from_min_max(pos2(380.0, 180.0), pos2(420.0, 208.0));
        let bubble = vec2(304.0, 64.0);
        // hero 区高 20 ≤ 非 Hero 200 − 20 = 180 → 不排 Left/Right
        let hero = HeroPlacementInput {
            area_h: 20.0,
            non_hero_h: 200.0,
            at_bottom: false,
            at_top: false,
        };
        let got =
            determine_effective_placement(window, target, bubble, TipPlacement::Left, Some(hero));
        assert_eq!(
            got,
            Some(TipPlacement::Left),
            "hero 区高恰低于阈值时 Left/Right 应仍可选（高度比较条件反例）"
        );
    }

    /// 非目标落位：Auto≡Bottom（窗底居中——气泡底缘 = 窗底 − 32）、
    /// Top（顶缘 = 窗顶 + 32）、BottomLeft（左缘 = 窗左 + 32、底缘 =
    /// 窗底 − 32）、Center（双轴居中）——净空 32 = 裕量 24 + 短边带 8。
    #[test]
    fn untargeted_position_matches_formulas() {
        let window = Rect::from_min_max(pos2(0.0, 0.0), pos2(640.0, 400.0));
        let bubble = vec2(304.0, 64.0);
        let auto = untargeted_position(TipPlacement::Auto, window, bubble);
        assert!(
            ((auto.y + 64.0) - (400.0 - 32.0)).abs() < 1e-4,
            "Auto≡Bottom：气泡底缘应 = 窗底 − 32"
        );
        let top = untargeted_position(TipPlacement::Top, window, bubble);
        assert!((top.y - 32.0).abs() < 1e-4, "Top：气泡顶缘应 = 窗顶 + 32");
        let bl = untargeted_position(TipPlacement::BottomLeft, window, bubble);
        assert!((bl.x - 32.0).abs() < 1e-4, "BottomLeft：左缘应 = 窗左 + 32");
        assert!(
            ((bl.y + 64.0) - (400.0 - 32.0)).abs() < 1e-4,
            "BottomLeft：底缘应 = 窗底 − 32"
        );
        let center = untargeted_position(TipPlacement::Center, window, bubble);
        assert!(
            ((center.x + 152.0) - 320.0).abs() < 1e-4 && ((center.y + 32.0) - 200.0).abs() < 1e-4,
            "Center：气泡中心应 = 窗中心"
        );
    }

    /// Target 落位等价式：Top（底缘 = 目标顶 − 8、中线对齐）、TopRight
    /// （左缘 = 目标中心 X − 20、尾尖 X == 目标中心 X）、LeftTop（底缘 =
    /// 目标中心 Y + 20）、Center（底缘 = 目标中心 Y − 8）。
    #[test]
    fn targeted_position_matches_formulas() {
        let target = Rect::from_min_max(pos2(300.0, 200.0), pos2(340.0, 228.0));
        let bubble = vec2(304.0, 64.0);
        let top = targeted_position(TipPlacement::Top, target, bubble);
        assert!(
            ((top.y + 64.0) - (200.0 - 8.0)).abs() < 1e-4,
            "Top 底缘贴目标顶 − 8"
        );
        assert!(((top.x + 152.0) - 320.0).abs() < 1e-4, "Top 中线对齐");
        let tr = targeted_position(TipPlacement::TopRight, target, bubble);
        assert!(
            (tr.x - (320.0 - 20.0)).abs() < 1e-4,
            "TopRight 左缘 = 中心 X − 20"
        );
        let lt = targeted_position(TipPlacement::LeftTop, target, bubble);
        assert!(
            ((lt.y + 64.0) - (214.0 + 20.0)).abs() < 1e-4,
            "LeftTop 底缘 = 目标中心 Y + 20"
        );
        let center = targeted_position(TipPlacement::Center, target, bubble);
        assert!(
            ((center.y + 64.0) - (214.0 - 8.0)).abs() < 1e-4,
            "Center 底缘 = 目标中心 Y − 8"
        );
    }
}
