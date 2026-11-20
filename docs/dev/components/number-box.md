# number_box（+ NumberBox builder）

## 用途

数字输入框（WinUI 3 NumberBox 直译）：数值字段的键入与步进——端口、
超时、数量等。`None` 表示无值（清空、步进无效、清除钮清空都落在
None）；快捷函数覆盖最小消费面，`NumberBox` builder 承载范围/步长/
步进钮档/环绕开关。

## 规格

- 框本体与 text_edit 同源收敛档：32 高、`input_bg` 底、1px
  `border_default`、圆角 `CORNER_CONTROL`、内边距 10,5、聚焦底边
  accent 2px 下划线、hint `text_secondary`、disabled `text_muted`
  经框架 alpha；官方 rest/hover/focused 半透明分层不还原（text-box
  迭代既定收敛）
- 值模型：`Option<f64>` 单权威源（None = 官方 NaN「无值」）；文本
  缓冲控件内自持、跨帧持久，value 是唯一权威；外部改 value 以
  last-seen 比对判定（同值重写不触发缓冲重写）；`Some(NaN)` 未定义
  （NaN≠NaN 致 last-seen 恒不等、每帧缓冲重写——`None` 才是无值
  语义，内部解析有 is_finite 闸不产 NaN）
- 提交点两处：`lost_focus()`（含 Enter 丢焦路径；**Esc 按下帧豁免
  提交**——egui Esc 交焦点实锤，裁决式同 DragValue）+ 步进前置
  （步进前先解析缓冲，防未提交输入被覆盖）；解析 trim 后空串 →
  None、非空 → `f64::from_str` 且须 `is_finite()`（NaN/±inf 字面量
  视同解析失败）；成功 → clamp 到 range 后写入并归一缓冲为格式化
  文本；失败 → 不写 value、缓冲回退为当前 value 格式化文本
- 数显格式：`format!` 直出（Rust 浮点 shortest-roundtrip 无尾差）；
  解析无区域逗号通道
- 键盘：↑↓ ±`small_change`、PageUp/PageDown ±`large_change`
  （框内拦截为步进不移光标）；Enter 经丢焦顺带提交（官方提交不丢焦，
  egui 框架差异）；Esc 缓冲回退到当前 value 格式化文本不改 value
  （丢焦帧豁免提交）；Home/End 无步进绑定（文本光标行为保留 egui
  内建）；Tab 切焦点
- 范围：恒 clamp（超界夹回端点）；`wrap(true)` 时步进环绕跳端点
  （键入超界仍 clamp）；min > max 是调用方契约（debug_assert）
- Inline 双钮（`spin_button_placement(Inline)`）：上钮左、下钮右
  常驻框右缘；命中格 32×32 全高、恒定锚定框右缘（up=[右−72,右−40]、
  down=[右−36,右−4]——框右缘到上钮左缘 = 让位 72 = 68+4，清除可见
  让位 102 = 30+72）；视高 24（= 32−上下 4）、格内字形 12 居中；
  字形 E70E/E70D、圆角 4、无边框；框最小宽 120——色档：rest 底
  透明前景 `text_secondary`、hover 底 `hover_bg` 前景不变色、pressed
  底 `pressed_bg` 前景 `text_muted`、disabled 框架弱化；None 态双钮
  disabled（前景 `text_muted`，per-widget 无框架 alpha 通道——手绘
  弱化）；长按自动重复（首延迟 0.4s、重复 0.06s，每帧至多一发）；
  步后光标移到文本末尾；不进 Tab 序（`Sense::CLICK` 常量非
  focusable）
- 清除钮：复用 text_edit 全套（30 宽、右缘内缩 4、手势锁存防丢焦假
  触发）；出现条件聚焦且 value 非 None（以权威值判定，与 text_edit
  缓冲非空判定不同源——边缘申报）；点击置 None 并清缓冲、焦点留
  框内；Inline 态滑入双钮左侧专位（左缘 = 上钮左缘 − 30、右缘紧贴
  上钮左缘——官方 Delete 列同构），双钮恒定不动
- 零动效（官方模板全状态档瞬时切换——家族唯一零动画件）
- a11y：role 贴官方 Spinner 语义——Role::SpinButton 落地（内层
  TextEdit Response `widget_info` 覆写，value/placeholder 通道保全）；
  双钮 Role::Button + 名「增大」「减小」；清除钮同 text_edit「清除」

## 使用的 token 与常量

token：`input_bg`、`border_default`、`accent`、`accent_fg`、
`text_primary`、`text_secondary`、`text_muted`、`hover_bg`、
`pressed_bg`、`CORNER_CONTROL`、`FONT_SIZE_BODY`。

组件专有常量（住 src/widgets/number_box.rs 旁，pub + 两级 re-export）：
`SPIN_BUTTON_MIN_WIDTH`(32)、`SPIN_BUTTON_GLYPH_SIZE`(12)、
`SPIN_BUTTON_MARGIN`(4)、`SPIN_REPEAT_DELAY`(0.4)、
`SPIN_REPEAT_RATE`(0.06)、`INLINE_MIN_WIDTH`(120)。

复用 text_edit 现役（迭代晋升 `pub(crate)`，use 引用非复制——
单一真源）：`TEXT_BOX_HEIGHT`、`TEXT_BOX_MARGIN_X/Y`、
`CLEAR_BUTTON_WIDTH`、`CLEAR_BUTTON_INSET_Y`、
`CLEAR_BUTTON_GLYPH_SIZE`、`FOCUS_UNDERLINE_HEIGHT`。

## 坑注

- **官方加载期补解析无对应态**：官方 OnApplyTemplate 里「Text 已设、
  Value 未设本地值 → UpdateValueToText」（NB.cpp §225-230）是 XAML
  属性系统初始化态语义（绑定期 Text 带值补一次解析）——本库
  `Option<f64>` 无「未设」态（None 恒为已设）、缓冲自持首帧即空，
  无一致触发面，不设提交点；语义由「键入中逐帧解析会崩值模型」反证
- **Enter 提交不保焦点**（官方 Enter 提交且焦点留在框内；egui
  singleline Enter 即 surrender_focus，builder.rs:1333 实锤）——提交
  语义经 lost_focus 路径达成，焦点行为偏离官方，坑注申报
- **Esc 丢焦豁免**：egui 全局 Esc 交焦点（builder.rs:361 文档 +
  memory/mod.rs:598）——Esc 帧 lost_focus 恒真，不豁免会把已回退的
  缓冲再提交回去；豁免裁决式 `lost_focus() && !key_pressed(Escape)`
  与 egui DragValue 同款（drag_value.rs:532/579）
- **表达式解析不做**：官方 AcceptsExpression（默认 false）为前缀
  运算符五枚举 + 优先级 + 括号（NumberBoxParser 271 行，除零返回
  NaN→文本清空）；本库非默认态功能不做，机制留档
- **解析不认 NaN/inf 字面量**：`f64::from_str` 接受 "nan"/"inf"——
  Some(NaN) 会滞死 None 联动与步进；非有限（`is_finite()` 闸）视同
  解析失败走回退（官方 NumberFormatter.ParseDouble 不认，语义对齐）
- **ValidationMode 二档砍为恒 clamp**：官方 Disabled 档 = 控件不干预
  （解析成功照常提交、超界不夹、步进钮恒可用）——本库恒
  InvalidInputOverwritten 口径；官方 min/max 互夹是属性状态机语义，
  egui 即时参数下为调用方契约
- **清除钮宽 30 非官方 NumberBox 40**：官方同仓两代并存（NumberBox
  内嵌模板 MinWidth 40、标准 TextBox Width 30）——跟现役 text_edit
  30 口径（家族收敛）
- **清除钮可见判定以权威值为准**：本库「聚焦 + value 为 Some」，与
  text_edit 的「聚焦 + 缓冲非空」不同源（官方按 text 判）——边缘：
  全选删除未失焦时缓冲已空而 value 仍 Some，清除钮仍可见（点击照
  置 None，语义无害）
- **SpinButton 长按重复数值自定**：官方 RepeatButton 内建系统节奏
  （数值非控件档内值）——本库自定 0.4s/0.06s
- **官方 Text 公开属性不暴露**：官方 Value/Text 双公开属性双向传播；
  本库缓冲自持（id 状态通道）、value 唯一权威——egui 惯例调用方持
  权威状态，双源同步内部化
- **滚轮步进不做**：官方焦点内滚轮 ±SmallChange；egui 无焦点+悬停
  双条件原生滚轮语义、拦截与页面滚动冲突，留档不做
- **Header/Description 不做**：官方框上标签行（间距 0,0,0,8）与框下
  说明行——家族口径调用方自行 layout
- **官方「无绑定」辨析**：Home/End 官方 NumberBox 层无步进绑定，但
  文本域光标移动是 TextBox 基础行为——本库保留 egui 内建光标行为
- **disabled 文字官方临时色不对位**：官方 TemporaryTextFillColorDisabled
  半透明系（#5DFEFEFE/#5C010101）——本库 text_muted + 框架 alpha 家族
  口径（info_bar 先例）
- **官方 NaN 语义全家桶已直译 Option 化**：清空→None、None→文本空、
  NaN 步进无操作、双钮 disabled、清除即 None——语义零损；Learn 枚举
  页「InvalidInputOverwritten 替换为 PlaceholderText」是文档错误
  （实况替换为当前 Value 格式化文本，Learn-Guide 同页正确）
- **SpinButton role 经 WidgetInfo 覆写**：egui 0.37 WidgetInfo 持
  accesskit Role 原值（pub role 字段）——裸 `WidgetInfo::new(
  Role::SpinButton)` 会丢 value/placeholder 通道（其余字段全 None）；
  须 `WidgetInfo::text_edit(...)` 构造后直改 role 字段，三通道保全；
  kittest a11y 名检查对 SpinButton 生效（is_input 含 SpinButton），
  placeholder 在场即过（has_name = label 或 placeholder）
- **双钮框右缘锚定恒定不动**：官方 SpinButtonsColumn 列保留语义直译
  （列保留防文本压钮底——钮浮在保留列上、文本收缩绕行）；清除可见性
  切换双钮不横移，清除钮滑入双钮左侧专位（[上钮左缘−30, 上钮左缘]、
  右缘紧贴上钮左缘——官方 Delete 列同构）
- **双钮按压框体获焦**：双钮非 focusable（不进 Tab 序），但 hit_test
  的 drag 顶物是框本体（双钮不感 drag）——按压经 TextEdit 的
  did_interact 路径 request_focus 入框；GotFocus 全选照触发（设计无
  例外子句）——按钮起步后键入为替换语义（官方钮点击不夺焦、键入
  无处落）；方向良性（焦点入框可续键盘步进）
- **None 态双钮弱化无框架 alpha 通道**：`Ui::disable` 的 painter
  整体弱化只作用于框级禁用；None 态是 per-widget 不可用，egui 无
  per-widget alpha 通道——手绘前景 text_muted 承担弱化语义
- **文本垂直居中**（迭代㉙）：TextEdit 构造显式 `.align(LEFT_CENTER)`
  ——与 text-edit.md「单行垂直居中载体差异」坑注同源（官方无居中档、
  本库直取观感；非标准高下分叉——官方加高仍贴顶、本库居中）。单构造
  同服务 Hidden/Inline 双档，一处加双档白得
- **宽度通道未入**（迭代㉙现状说明）：number_box 吃全局
  `text_edit_width`(280) 现状维持——消费方未点名（change 非目标留档），
  真有点名需求时再立项

## 验收标准

- **断言**（14 面）：框高 32（TEXT_BOX_HEIGHT 复用，pub(crate) 对 tests 不可见
  断言字面值）；Inline 双钮命中格（上钮宽 32、上左→下右跨度 68、清除出现时
  上钮左移 30——外框宽不可作断言如实注记）；值显示（Some 格式化 value 通道 /
  None 空 + hint placeholder 通道）；非法串失焦回退旧值；超界 clamp 端点；空串
  提交 → None；None 态步进无操作；↑↓/PageUp/PageDown ±small/large；wrap 环绕
  跳端点 / 恒 clamp；步进前置提交（键入未失焦直接按 ↑ 基于新值步）；Esc 回退
  缓冲不改 value（丢焦帧豁免）；清除钮（点击置 None 焦点留框 + 可见判定
  value-based 正证——全选删除未失焦仍可见）；builder 面逐字段生效（range/
  small_change/large_change/wrap/placement 同款序列核）；长按重复步进 ≥2 发
  （with_step_dt 钉时间轴）；**垂直居中**（迭代㉙③——无独立断言，调参/观感
  类：快照 18 张重生成逐张核对仅文字垂直位移动 + agent 读图上下余隙均衡）
- **快照**：18 张（Hidden 9：dark rest/hover/focus/disabled/None-空/清除可见 +
  light rest/hover/disabled；Inline 9：dark rest/up-pressed/down-pressed/focus/
  disabled + light rest/up-hover/down-hover/disabled）裸跑绿
- **agent 读图**（6 条）：Inline 双钮「上左下右」布局 + 清除并存位其左；双钮
  hover/pressed 三态区分；None 空值态「空但可用」观感（hint + 双钮弱化）；聚焦
  下划线与 text_edit 同观感；disabled 框整体弱化；深浅对比度
- **人验收**（3 条）：demo Hidden 行键入/清空/非法回退实机；Inline 双钮长按
  重复手感（0.4s/0.06s 节奏）；消费方数值字段接入实机——留消费方批次
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）。
  快照同像注记：Hidden 档 focus 与清除钮可见态收敛后同像（可见性规则
  「聚焦 + value 为 Some」使聚焦态必然带清除钮——复合态属预期，两张
  基准各自钉住「聚焦档含下划线+全选」与「清除钮在档」两个回归面）；
  hover ≡ rest 是「官方 hover 无视觉变化」不变量的正确钉法；Inline
  up/down-pressed 含框获焦复合态（双钮按压 drag 通道抢收——坑注），
  按压底以钮格内浮现为准。
