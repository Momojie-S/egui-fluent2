# InfoBadge 族（info_badge_dot / info_badge_value / info_badge_icon / info_badge_at）

## 用途

徽标（WinUI 3 `InfoBadge` 直译——三形态一枚件）：未读计数、状态点、
通知角标等小尺寸状态指示。三形态显式拆 API（官方态机推断不在库内重现）：
[`info_badge_dot`]（4×4 圆点）、[`info_badge_value`]（数字胶囊）、
[`info_badge_icon`]（图标徽标），加 [`info_badge_at`] 六方位骑缝贴附
（目标角/边半嵌徽标）。

## 规格

- 几何（10-info-badge.md 几何表）：宽高下限 4（`BADGE_MIN`）、高上限 16
  （`BADGE_MAX_HEIGHT`）、数字字号 11（`BADGE_VALUE_FONT`）、文本区 margin
  4,0,4,2（`BADGE_VALUE_MARGIN`）、icon 区 margin 4,0,4,2
  （`BADGE_ICON_MARGIN`——FontIcon 态直译）、icon 绘制盒 12×8
  （`BADGE_ICON_WIDTH`/`BADGE_ICON_HEIGHT`）、预设档 Padding (0,4,0,2)
  （`BADGE_ICON_PADDING`——只进 attention/informational 图标态）、圆点
  4×4（`BADGE_DOT`）
- 胶囊形：圆角 = 高/2；宽 < 高拉正方形（官方 MeasureOverride 直译）；
  数字态两位数自然宽（无 clamp——调用方窄容器自裁）；图标徽标整体两档：
  attention/informational **20×16**、success/caution/critical **20×10**
- 五档色（IB-2/IB-3/IB-4）：Attention=`accent`（dark/light 同值）、
  Informational=`informational`、Success=`success`、Caution=`warning`、
  Critical=`danger`；前景全档 `on_accent_fg`
- 态机契约：`value = -1` 合法落圆点态（官方直译）；`value < -1`
  debug_assert（官方 out_of_bounds 对齐，`BadgeSpec::Value` 同契约）
- 贴附（IB-1/IB-6/IB-7）：[`BadgePosition`] 六值（TopRight / BottomRight /
  Right / TopLeft / BottomLeft / Left——qfw `InfoBadgePosition` 直译，去
  NAVIGATION_ITEM、无 Top/Bottom）；落点 = 目标角/边中点 − 徽标半宽高
  （骑缝居中）；同帧同 Ui 直画（painter 插入序 = 层序），不推进布局光标；
  全函数返回 `Response`（rect = 徽标框）
- 图标配字形（预设档直译配对）：attention=`ATTENTION`(EA38)、
  informational=`INFORMATIONAL_ICON`(F13F)、success/caution/critical 复用
  现役 `CHECKMARK`/`WARNING`/`CLOSE`（官方同码）
- a11y：零节点（官方无专用 peer + IsTabStop=False 纯展示——`Sense::hover`
  不挂 focusable 即不建 AccessKit 节点）；不进焦点序
- `BadgeLevel::ALL` / `BadgePosition::ALL` 关联常量（枚举全值数组）——
  遍历辅助，**库内首个 ALL 先例**（设计外扩展申报，r1-M1）：集成测试作为
  外部 crate 需公开遍历通道，消费面 = tests/info_badge.rs（五档色遍历 /
  六方位遍历）；demo/gallery 未消费（全显式变体）

## 使用的 token 与常量

token：`accent`、`informational`、`success`、`warning`、`danger`、
`on_accent_fg`。

组件专有常量（住 src/widgets/info_badge.rs 旁）：`BADGE_MIN = 4.0`、
`BADGE_MAX_HEIGHT = 16.0`、`BADGE_VALUE_FONT = 11.0`、
`BADGE_VALUE_MARGIN = (4,0,4,2)`、`BADGE_ICON_MARGIN = (4,0,4,2)`、
`BADGE_ICON_PADDING = (0,4,0,2)`、`BADGE_ICON_WIDTH = 12.0`、
`BADGE_ICON_HEIGHT = 8.0`、`BADGE_DOT = 4.0`。

## 坑注

- **官方 Image「Icon」态无本库 API 面**：`IconInfoBadgeIconMargin` 4,4,4,4、
  Viewbox+ContentPresenter 载体、16×16 系是 ImageSource 态——
  `info_badge_icon` 是 glyph 签名，只对位 FontIcon 态（五预设档图标走
  FontIconSource Glyph 同态；qfw 16×16 是 Image 态系对照不跟）
- **官方模板在 InfoBadge_themeresources.xaml 内**（DefaultInfoBadgeStyle +
  五档 × 三形态 Style），InfoBadge.xaml 只是 BasedOn 空壳——查源别扑空
  （research 勘误注 11）
- **Attention dark 底 = accent 直用**（IB-2）：官方 dark 档
  SystemAccentColorLight2（#76B9ED 仅默认盘成立）运行时随用户 accent 漂移，
  本库 accent 钉值回避派生系（与迭代㉑解读 C 同口径）
- **Informational 独立槽**（IB-3）：SystemFillColorSolidNeutral 直译；
  `text_muted` 不同源不冒用。informational 前景对比度双主题分别核：dark
  黑字 on #9D9D9D ≈7.7:1（良好）/ light 白字 on #8A8A8A ≈3.45:1（弱侧在
  light——读图层按主题把关）
- **qfw 色链两处错不跟**（research 勘误注 4）：qfw Warning dark 用了官方
  CautionBackground 的 light 值（#FFF4CE，官方 Caution dark = #FCE100）、
  Attention 用其自身主题色非官方 accentLight2——本库锚官方
- **icon 高 dark 8 / light 9 微差取 8**（research 勘误注 5——同值化，
  light 差 1px 无语义）
- **glyph 字号库定 12**（= `BADGE_ICON_WIDTH`）：官方模板 FontIcon 无独立
  FontSize 资源落盘（调研存档未捕获），取图标宽当量；galley 居中于 12×8
  绘制盒、裁剪在徽标框内——快照内置字体链替换形不破形（判位置不判字形）
- **贴附是同容器直画**（IB-1）：egui 无全局 overlay 基建，跨容器/全局层
  贴附后置；调用方拿目标 rect 后同帧调 `info_badge_at`（画在目标之后即
  在上层）
- **两位数自然宽**：官方无 clamp（MeasureOverride 只保证 ≥ 高）——调用方
  窄容器自裁
- **label 参数留扩展位**：官方无专用 AutomationPeer，本库零 a11y 节点；
  「3 个新通知」类语义命名归调用方/未来 label 参数扩展

## 验收标准

- **断言**：九常量逐字（MIN 4 / MAX_HEIGHT 16 / 字号 11 / 文本 margin
  4,0,4,2 / icon margin 4,0,4,2 / ICON_PADDING (0,4,0,2) / ICON_WIDTH 12 /
  ICON_HEIGHT 8 / DOT 4）；badge 图标码位 EA38/F13F；圆点 rect 4×4；
  value=-1 落圆点 / value<-1 panic（`#[should_panic]`）；value 徽标高在
  MIN..=MAX_HEIGHT 且宽 ≥ 高、两位数自然宽；icon 两档 20×16 / 20×10；
  BadgeSpec 三变体构造 + Value(-1) 同契约；六方位骑缝 rect 数学
  （枚举全覆盖，经 Response.rect）；五档底色中心像素逐字（dark）；全套绿门槛
- **快照**：dark + light 各一张（三形态×档抽样同框——icon 恰覆盖 20×16 /
  20×10 两档 + 贴附实例右上骑缝）；EA38/F13F 替换形判形态/位置不判字形
- **agent 读图**：胶囊 vs 正圆保形、两位数不溢出 MaxHeight、attention
  （accent 底）与 informational（中性灰底）可辨、informational 前景对比度
  双主题分别核（dark 良好 / light 弱侧）、贴附骑缝形态
- **人验收**：贴附骑缝位置手感

权威全文：badge-hyperlink-password change `10-info-badge.md`（.temp 过程
档案，清理后以本节为准）。
