# check_box

## 用途

复选框：表单勾选项、列表多选。三个入口按数据形态与点击循环分：

- `check_box`：`&mut bool`，两态（未选 ↔ 选中）
- `check_box_two_state`：`&mut Option<bool>`，两态循环（未选 ↔ 选中；不确定态
  点击回到未选）
- `check_box_three_state`：`&mut Option<bool>`，三态复选框（点击按
  未选 → 选中 → 不确定态 → 未选 循环）

三个入口整行命中（点文字也切换）；键盘聚焦后 Space/Enter 切换（egui 内建）。
`None` 是不确定态（官方 IsChecked = null）：方框显示 accent 实底加一条短横线，
无障碍报「混合」。官方设计指导：不确定态只应由程序设置（典型场景是一组子选项
「部分选中」的父框），不建议让用户直接点出，也不要把它当作第三个可选项——
「全选」父框用 `check_box_two_state`、由子项回算；`check_box_three_state`
提供的是控件能力。

## 规格

- box 20×20、圆角 `CORNER_CONTROL`、边框 1px；box-label 间距 `ITEM_SPACING_X`；
  行高 `INTERACT_HEIGHT`；文字 Body 字阶（= `FONT_SIZE_BODY`，经
  `install_styles` 的 `TextStyle::Body` 绑定）；对勾为矢量路径（内缩 4px 的
  正方形内三点折线：左中 → 下中 → 右上，2px）——非图标字形（规避快照图标
  字体缺字形）
- 状态档（判定顺序 disabled → pressed → hovered）：
  - 未选中 rest：透明底 + 1px `border_strong`；hover：`hover_bg` + 1px `accent`
    边框；pressed：`pressed_bg` + 1px `accent` 边框（`border_focus` 深色与
    `border_strong` 同值不可辨，故 hover/pressed 边框用 accent）
  - 选中 rest：`accent` 底 + `accent_fg` 对勾；hover：
    `mix_colors(panel_bg, accent, 0.9)`（官方 AccentFillColorSecondary
    @0.9，dark `#026FC2` 比 rest 深/light `#196FBF` 零漂）；pressed：
    `mix_colors(panel_bg, accent, 0.8)`（官方 Tertiary @0.8，dark
    `#0566B0` / light `#337FC6`）
  - disabled 未选中：边框 50% alpha + 文字 `text_muted`；disabled 选中：底
    `accent_disabled_bg` 官方静态灰直填 + 对勾 50% alpha + 文字 `text_muted`
  - pressed 判定 `is_pointer_button_down_on()` 优先；焦点时对 box 画
    `paint_focus_ring`（Outside 描边）
- 文字不随 hover/pressed 变色；`border_focus` 本组件不消费（深色与
  `border_strong` 同值不可辨——hover/pressed 边框用 accent，见上）
- 可空布尔入口（`check_box_two_state` / `check_box_three_state`）的数据与点击
  循环（值 `Some(true)` 选中 / `Some(false)` 未选 / `None` 不确定态；官方
  `ToggleButton::OnToggleImpl` 转移表）：

  | 当前值 | 两态循环 | 三态循环 |
  |---|---|---|
  | `Some(false)` | → `Some(true)` | → `Some(true)` |
  | `Some(true)` | → `Some(false)` | → `None` |
  | `None` | → `Some(false)` | → `Some(false)` |

  两态循环是官方默认（IsThreeState = false）；每次点击 `mark_changed()`；
  鼠标 / 键盘 / 无障碍 Click 走同一循环。父子联动不是库 API——父框值由调用方
  每帧按子项回算（全选 → 选中 / 全不选 → 未选 / 其余 → 不确定态），「全选」
  父框用两态循环入口即可从不确定态一步清空
- 不确定态显示域：方框底、描边、标记色与选中域同表——rest `accent` 底 +
  横线；hover `mix_colors(panel_bg, accent, 0.9)`；pressed
  `mix_colors(panel_bg, accent, 0.8)`；disabled `accent_disabled_bg` 底 +
  横线 50% alpha + 文字 `text_muted`（disabled 弱化两层口径同上）。形态是
  「accent 实底 + 短横线」，配色选择位 = 「值不是 `Some(false)`」。显示只看
  值是否为 `None`，与入口的循环无关
- 横线：方框内居中的水平线段，中线长 `INDETERMINATE_DASH_LENGTH`、粗
  `INDETERMINATE_DASH_STROKE`，色同对勾（`accent_fg`），端点平端；矢量线不是
  图标字形；100% 缩放下占 1 个像素行（见坑注「横线被像素取整」）
- 无障碍：`Role::CheckBox`；`Some(true)` → Toggled True、`Some(false)` →
  False、`None` → Mixed；整行一个无障碍元素、名 = 标签文本
- 不做：小键盘加号 / 减号置选 / 清选；进出不确定态无过渡动画（官方动效标记
  表里三个不确定态是单帧静止点，本库颜色档直切）

## 使用的 token 与常量

token：`accent`、`accent_fg`、`accent_disabled_bg`、`panel_bg`（mix
起点）、`border_strong`、`hover_bg`、`pressed_bg`、`text_primary`、
`text_muted`、`CORNER_CONTROL`、`ITEM_SPACING_X`、`INTERACT_HEIGHT`、
`FOCUS_RING_WIDTH`。不确定态复用选中域 token，没有新增色槽。

组件专有常量（值随 §5.2 第三层记于本页，代码住 src/widgets/check_box.rs 旁）：
`CHECK_BOX_SIZE = 20.0`、`CHECK_MARK_STROKE = 2.0`、`CHECK_MARK_INSET = 4.0`、`INDETERMINATE_DASH_LENGTH = 7.24`（不确定态横线中线长：官方动效路径在
48×48 合成空间里的中线长按 20/48 折算、取两位小数）、
`INDETERMINATE_DASH_STROKE = 1.225`（不确定态横线粗：同路径描边按 20/48
折算）。

状态档配色与判定由 `widgets/indicator.rs` 共享层单源（radio-button 迭代提炼）；
`ACCENT_HOVER_OPACITY` / `ACCENT_PRESSED_OPACITY` / `DISABLED_ALPHA` 住
共享层（值与坑注正文住处见 tokens.md「指示器共享层常量与 accent 交互档」节）。

## 坑注

- **disabled 弱化两层口径**（迭代㉑按 I4 结论落地改写）：disabled 选中底
  直填 `accent_disabled_bg` 常量后，底色 = egui 框架
  `visuals.disabled_alpha()`（默认 0.5）对 disabled `Ui` 的**单重**弱化
  （非无弱化）；选中标记（对勾）= 共享层 `gamma_multiply(0.5)` × 框架 0.5
  **双重**弱化（gamma_multiply 连 RGB 一起压暗）。按状态表推色对不上
  快照时先查这里（2026-11-17 实测记录；正文随常量住 indicator.rs）
- 选中 hover/pressed 底走官方 opacity 阶梯（AccentFillColor Secondary/
  Tertiary 画刷 Opacity 0.9/0.8 直译——`ACCENT_HOVER_OPACITY`/
  `ACCENT_PRESSED_OPACITY` 单源，迭代㉑换轨；dark hover #026FC2 比 rest
  深——方向随官方，收敛值随 tokens.md「accent 交互档」表）
- disabled 选中底 = `accent_disabled_bg` 官方静态灰直填——换系申报：
  官方灰丢 accent 色相，现役褪色蓝观感身份变化（迭代㉑）
- 键盘切换勿改用 `clicked_by(Primary)`——会拒掉 AccessKit/键盘的合成点击
- **不确定态显示不看点击循环**（现象：照官方文档「必须把 IsThreeState 设为
  true 才能报出不确定态」去实现，两态循环入口拿到 `None` 时会显示成未选。
  根因：文档与实装不符——源码 `ChangeVisualState` / `ToggleState` /
  `OnIsCheckedChanged` 三处都不读 `IsThreeState`。解法：按源码做，两态循环
  入口拿到 `None` 照样显示横线、报 Mixed；出入未在 WinUI 实机验证）
- **循环序以实现为准**（现象：照 UI 自动化规范页实现会得到 On → Off →
  Indeterminate，与实装的 未选 → 选中 → 不确定态 不同。根因：规范页描述的是
  通用切换模式，不是 WinUI 实装；官方测试 `CanToggleThroughThreeStates` 与
  WinUI Gallery 界面测试都是后一序。解法：按 `ToggleButton::OnToggleImpl`
  实现；qfw（Qt Fluent Widgets，第三方 Qt 实现）的序是 未选 → 部分选中 →
  选中，亦不同）
- **横线是矢量线不是图标字形**（现象：用图标字形画横线，在没有图标字形的
  字体链下显示为替换形。根因：官方默认路径是动效视觉里的矢量线，回退字形
  U+E9AE（DashKey）只在动效视觉创建失败时显示。解法：画矢量线、不进
  `icons.rs`，内置字体链与系统字体链两条基线下形态一致；官方中点
  (10.0191, 9.9617) 偏方框几何中心不到 0.04 像素，按几何中心画）
- **横线端点是平端**（现象：横线每端比官方短 0.61 像素。根因：官方线端是
  圆帽；epaint 开放路径端点只有平端加 1 像素抗锯齿收尾三角，没有圆端帽接口。
  解法：取平端，中线长与粗细仍按官方值）
- **横线被像素取整**（现象：100% 缩放、方框落在整数坐标时，横线占 1 个像素
  行、8 像素长，上下各一行约 11% 羽化，行位置在方框中心下方 0.5 像素——不是
  精确居中的细线。根因：epaint 对轴对齐线段默认对齐物理像素网格
  （`TessellationOptions.round_line_segments_to_pixels` 默认 true）——中线
  取整到最近的像素行中心，两端各内收四分之一像素后取整到像素中心。解法：
  接受取整、常量仍用官方值；三条弯路都不要走——用 `rect_filled` 画细条躲不开
  （高度不超过 2 像素的无描边矩形同样被转成线段）；改走 `Painter::line`
  （路径通道无取整，但 100% 缩放下是跨两行、每行约 61% 的软线，且随亚像素
  滚动在软线与锐线之间摆动）；为「居中」手调 y 坐标（
  `INDETERMINATE_DASH_STROKE` 这么粗的线不可能既占一个像素行又正落在像素行
  边界上））
- **键盘：官方仅 Space、抬键触发；本库 Space / Enter 按下即切换**（现象：
  聚焦后按 Enter 也会切换，按住 Space 期间不显示按下态。根因：egui 把聚焦
  控件的 Space / Enter 按键事件、无障碍 Click 动作统一归入合成点击
  （`clicked()`），不记来源键；官方 CheckBox 构造时 `SetAcceptsReturn(false)`
  显式忽略 Enter、抬键才触发、按住期间显示按下态。解法：维持 egui 内建——
  吞掉 Enter 需旁路判定来源键，脆弱；无障碍 Click（UI 自动化 Toggle()）与
  鼠标点击走同一循环）
- **小键盘加号 / 减号不处理**（现象：小键盘加减号没有反应，官方有。根因：
  官方在两态且可用时小键盘加号置选中、减号置未选（公开文档未载，见
  `OnKeyDownInternal`）；egui 的 `Key` 不区分小键盘。解法：不处理）
- **无障碍 Mixed 靠 egui 的内建规则**（现象：`None` 分支不写任何 Toggled
  值，节点却报 Mixed。根因：`WidgetInfo.selected` 为空且角色为 CheckBox 时
  egui 写 `Toggled::Mixed`；本库 `None` 分支用 `WidgetInfo::labeled`（selected
  留空）吃到这条规则。解法：依赖这条规则但设防——它不是文档化契约，egui
  升级改映射时「None → Mixed」的验收断言会红；平台适配器（accesskit_windows，
  把 Mixed 映射为 ToggleState_Indeterminate）不在本仓依赖树、demo 的 eframe
  未开 accesskit 特性，本库无障碍只验到 kittest 进程内节点，真实窗口的读屏
  输出未验证）
- **可空入口与两态入口各带一份行脚手架**（现象：改了布局行为（如多行标签）
  只改一处，新旧入口的渲染出现分歧。根因：可空入口的行分配 / 方框 / 文字 /
  焦点环代码与 `check_box` 各带一份（纯接线、零数值——几何与颜色全经具名
  常量与共享层），不合并是为了让 `check_box` 的渲染与像素基线独立于
  可空入口。解法：改布局行为须两处同改；新旧入口在 `Some` 两值下整图逐像素
  相等的对照断言常驻，漏改即红）
- **两态复选框与官方的出入**（现象：现库两态件多处与官方不同。根因：历史
  取舍；官方列是源码读数与混色实算，未实机验证。解法：本库维持现值，不按
  官方数值对齐）：

  | 面 | 官方 | 本库 |
  |---|---|---|
  | 未选框底色 | rest = ControlAltFillColorSecondary（实算 dark `#1A1C1F` / light `#F9F9F9`）；hover / pressed = Tertiary / Quarternary（实算 dark `#27292C` / `#2D2F32`、light `#F0F0F0` / `#E7E7E7`） | rest 透明；hover / pressed = `hover_bg` / `pressed_bg` |
  | 未选框边框 | rest / hover = ControlStrongStrokeColorDefault（实算 dark `#98999A` / light `#8D8D8D`）；pressed / disabled = ControlStrongStrokeColorDisabled（实算 dark `#404245` / light `#C8C8C8`） | rest = `border_strong`（`#3A3D42` / `#D0D3D8`）；hover / pressed = `accent` |
  | 选中域标记色 | TextOnAccentFillColorPrimary：dark 黑 / light 白 | `accent_fg` 恒白（横线同色） |
  | 按下档标记 | TextOnAccentFillColorSecondary（减淡） | 不减淡 |
  | 禁用选中边框 | ControlStrongStrokeColorDisabled 1px | 无描边 |
  | 对勾几何 | 动效路径中线外接 9.34×6.29、描边与横线同粗（回退字形约 9.0×6.4） | 中线 12×12、2px |
  | 对勾出现动效 | NormalOffToNormalOn 316.7ms | 瞬切 |
  | 行高与标签 | MinHeight 32；标签 Padding 8,5,0,0、顶对齐、可换行 | 行高 28；标签单行垂直居中 |
  | 键盘 | 仅 Space、抬键触发、按住有按下态；Enter 显式忽略 | Space / Enter 按下即切换（egui 合成点击） |
  | 小键盘加号 / 减号 | 两态且可用时置选 / 清选 | 不处理 |

  方框尺寸 20 / 方框与标签间距 8 / 描边宽 1 / 圆角 4 与官方一致

## 验收标准

- **断言**：（两态 3 条 + 三态 29 条；另回归锚 1 条）点击切换 + AccessKit checked 同步翻转 + 键盘 Space 切换；行高 28.0；
  全套绿门槛（`cargo test` / `cargo clippy --all-targets` / demo build 零警告）。三态 29 条——转移表六锚与横线常量两值（模块内单测 1 条）；循环行为九条：
  三态循环鼠标四连点的值序列与无障碍同步序、两态循环三连点、两态循环从
  None 一击到未选、三态循环从 None 一击到未选、键盘 Space 三连、键盘 Enter
  一击、无障碍 Click 三连、`changed()` 每次点击恰一次、整行命中；无障碍
  两条：初值三态直通（False / True / Mixed）与角色 CheckBox、两态循环入口的
  None 同报 Mixed；像素六条：不确定态底色 = accent、横线墨迹（线行 / 羽化行 /
  端点）、light 底色与横线、hover / pressed 底色与选中域同值、禁用底色与横线
  弱化、两态循环入口的 None 同画横线；渲染等价对照八条：可空入口在
  Some(false) / Some(true) 下与现入口整图逐像素相等（dark rest / hover /
  pressed / focus / disabled、light rest / hover，另三态循环入口 dark rest）；
  默认路径两条：可空入口的行高、角色与首击推进同两态入口、禁用（不推进 /
  不聚焦 / 节点 disabled / 仍报 Mixed）；gallery 全选接线一条。回归锚一条
  （锚定对勾现役画法的断言）：现役对勾不墨染横线探针带，属回归保护
- **快照**：21 张（两态 14 张：dark×10 态含 checked-focus/-hover/-pressed、
  disabled 双态 + light×4；不确定态 7 张：dark rest/hover/pressed/focus/
  disabled + light rest/hover）裸跑绿；焦点环 Outside 载体 = focus、
  checked-focus、indeterminate-focus 三张
- **agent 读图**：14 张逐张——对勾清晰、状态档可辨（含 pressed/disabled 差异）、
  焦点环醒目、无错位；三态 7 张——横线形态与居中（accent 实底上的白色短横线，垂直落在方框中心
  紧下方的一个像素行，非混合方框、非对勾）、横线与对勾的粗细落差是否可接受、
  不确定域 hover / pressed 底色阶梯可辨、不确定域聚焦环醒目、禁用横线弱化
  可辨、深浅对比；smoke 复选框行带（一行五格互不相压、行高不变、行带以下
  内容零位移）
- **人验收**：demo 实机勾选交互 + 深浅快切正常；三态——三态循环手感（连点三次回到未选、Space 同序）、不确定态深浅观感
  （横线粗细长短与对勾并看、100% 与 125% 以上缩放各看一眼）、全选接线（勾
  子项父框出横线 / 全勾出对勾 / 点父框一步清空）、Enter 键也切换的知情确认；
  有 WinUI 3 实机时的两项对账：不开 IsThreeState、程序置 IsChecked = null
  是否显示横线并报不确定态；三态点击序是否 未选 → 选中 → 不确定态
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
