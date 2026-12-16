# number_box（+ NumberBox builder）

## 用途

数字输入框（WinUI 3 NumberBox 直译）：数值字段的键入与步进——端口、
超时、数量等。`None` 表示无值（清空、步进无效、清除钮清空都落在
None）；快捷函数覆盖最小消费面，`NumberBox` builder 承载范围/步长/
步进钮档/环绕开关。步进钮三档：Hidden（默认，无钮）/ Inline（双钮常驻
框右缘）/ Compact（未聚焦时框右缘一枚上下双箭头指示符，聚焦时弹出小
面板承载双钮）——三档共用同一值模型与键盘行为。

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
- 步进钮可用性（Inline / Compact 两档统一）：框启用 ∧ 值非 None ∧
  （wrap 开 ∨ 值未到对应端点）——不环绕时值到上端禁上钮、到下端禁下钮
  （严格比较：到端点才禁）；默认范围（±f64::MAX）两钮可用，唯值恰为
  ±f64::MAX 端点时对应钮禁；禁用钮
  无点击、不长按、前景 `text_muted`、无障碍 enabled 为 false；键盘步进
  不受端点影响；按帧首权威值判，步进到端点次帧转禁
- Compact 档（`spin_button_placement(Compact)`）：
  - 指示符：框内右缘一枚上下双箭头字形（EC8F，字号 12），字形槽
    12×12 居框高中央、右外边距 8（列宽 20），色 `text_secondary`；
    Compact 档常显、不随焦点变、不是按钮、不注册无障碍节点
  - 弹层：聚焦时弹出，50×90（上下各：边框 1 + 内边距 6；中间：钮 36 +
    间距 4 + 钮 36）、`layer_bg` 底、1px `border_default`、圆角
    `CORNER_WINDOW`；
    左上角落位（框右缘 − 21，框顶 − 27）——盖住指示符整列，上伸 27 /
    下伸 31 / 右伸 29；开合只看焦点、本库无开合动画（egui 弹层自带的
    淡入仍在，见 popup.md 坑注）
  - 弹层钮：36×36 竖排、字形 E70E/E70D 字号 16、圆角 4 无边框；色档
    同内联钮（rest 透明底 `text_secondary` / hover `hover_bg` /
    pressed `pressed_bg` + `text_muted` / disabled 透明底 `text_muted`），
    hover / pressed 底铺满整格；长按重复同内联钮；点弹层钮焦点不丢
  - 文字区右缘让位 30（清除钮可见时 64）；清除钮矩形右缘 = 弹层左缘
    （框右缘 − 21），整钮在弹层外可点
- 清除钮：复用 text_edit 全套（30 宽、右缘内缩 4、手势锁存防丢焦假
  触发）；出现条件聚焦且 value 非 None（以权威值判定，与 text_edit
  缓冲非空判定不同源——边缘申报）；点击置 None 并清缓冲、焦点留
  框内；Inline 态滑入双钮左侧专位（左缘 = 上钮左缘 − 30、右缘紧贴
  上钮左缘——官方 Delete 列同构），双钮恒定不动；Compact 态矩形右缘 =
  弹层左缘（框右缘 − 21），整钮在弹层之外
- NumberBox 模板自身零动画（弹层开合 / 指示符显隐 / 钮色档切换全瞬时）；
  步进钮经 RepeatButton 共享模板带 83ms 底色过渡（官方有、本库未做——
  坑注申报）
- a11y：role 贴官方 Spinner 语义——Role::SpinButton 落地（内层
  TextEdit Response `widget_info` 覆写，value/placeholder 通道保全）；
  双钮 Role::Button + 名「增大」「减小」；清除钮同 text_edit「清除」；
  Compact 弹层钮同内联钮（Role::Button + 名「增大」「减小」，enabled 随
  可用性），无障碍祖先链指回框节点，不进 Tab 序；指示符与弹层表面不注册节点

## 使用的 token 与常量

token：`input_bg`、`border_default`、`accent`、`accent_fg`、
`text_primary`、`text_secondary`、`text_muted`、`hover_bg`、
`pressed_bg`、`layer_bg`、`CORNER_CONTROL`、`CORNER_WINDOW`、
`FONT_SIZE_BODY`。

组件专有常量（住 src/widgets/number_box.rs 旁，pub + 两级 re-export）：
`SPIN_BUTTON_MIN_WIDTH`(32)、`SPIN_BUTTON_GLYPH_SIZE`(12)、
`SPIN_BUTTON_MARGIN`(4)、`SPIN_REPEAT_DELAY`(0.4)、
`SPIN_REPEAT_RATE`(0.06)、`INLINE_MIN_WIDTH`(120)；Compact 档：
`COMPACT_SPIN_BUTTON_SIZE`(36)、`COMPACT_SPIN_BUTTON_GLYPH_SIZE`(16)、
`COMPACT_SPIN_BUTTON_GAP`(4)、`COMPACT_POPUP_PADDING`(6)、
`COMPACT_POPUP_OFFSET_X`(21)、`COMPACT_POPUP_OFFSET_Y`(27)、
`COMPACT_INDICATOR_SIZE`(12)、`COMPACT_INDICATOR_MARGIN`(8)。

图标码位（icons::icon）：`CHEVRON_UP`(E70E) / `CHEVRON_DOWN`(E70D)
（两档步进钮）、`SCROLL_UP_DOWN`(EC8F)（Compact 指示符）。

复用 text_edit 现役（`pub(crate)` 共享可见，use 引用非复制——
单一真源）：`TEXT_BOX_HEIGHT`、`TEXT_BOX_MARGIN_X/Y`、
`CLEAR_BUTTON_WIDTH`、`CLEAR_BUTTON_INSET_Y`、
`CLEAR_BUTTON_GLYPH_SIZE`、`FOCUS_UNDERLINE_HEIGHT`；复用弹层家族
`popup_frame`（`layer_bg` + 1px `border_default` + `CORNER_WINDOW`）。

## 坑注

- **官方加载期补解析无对应态**：官方 OnApplyTemplate 里「Text 已设、
  Value 未设本地值 → UpdateValueToText」（NB.cpp §225-230）是 XAML
  属性系统初始化态语义（绑定期 Text 带值补一次解析）——本库
  `Option<f64>` 无「未设」态（None 恒为已设）、缓冲自持首帧即空，
  无一致触发面，不设提交点；语义由「键入中逐帧解析会崩值模型」反证
- **Enter 提交不保焦点**（官方 Enter 提交且焦点留在框内；egui
  singleline Enter 即 surrender_focus，builder.rs:1357 实锤）——提交
  语义经 lost_focus 路径达成，焦点行为偏离官方，坑注申报
- **Esc 丢焦豁免**：egui 全局 Esc 交焦点（builder.rs:368 文档 +
  memory/mod.rs:614）——Esc 帧 lost_focus 恒真，不豁免会把已回退的
  缓冲再提交回去；豁免裁决式 `lost_focus() && !key_pressed(Escape)`
  与 egui DragValue 同款（drag_value.rs:532/583）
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
- **SpinButton 长按重复数值偏离官方默认**：官方 RepeatButton 默认 Delay
  250ms / Interval 250ms（learn 属性页；mux 两对步进钮模板未设、取控件
  默认）——本库自定 0.4s / 0.06s 是偏离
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
- **SpinButton role 经 WidgetInfo 覆写**：egui 0.38 WidgetInfo 持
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
- **Compact 焦点保挂**：egui 规定「本帧发生点击而持焦控件自身没被 hover，
  它立即放弃焦点」（默认 SurrenderFocusOn::Clicks）——点弹层钮会让输入框
  失焦、弹层当帧消失、这一下点击丢失。落法：帧首判「本帧有点击且点击点
  落在上一帧弹层矩形内」，加完输入框后同帧 `request_focus`：交焦与复焦
  同帧完成，无失焦沿（不触发失焦提交）、无获焦沿（不触发获焦全选），
  与官方「点弹层钮不改焦点」一致（官方靠钮不可聚焦使取焦失败）。代价：
  `request_focus` 打断输入法合成（数字框罕见）；判据依赖上一帧弹层矩形，
  布局变动当帧滞后一帧；弹层未开时矩形为空，失焦后点在旧弹层位置不会
  误取焦。**点击点取释放点**：释放帧里按下点已取不到（指针抬起即清空），
  判据只能按释放点判——按在弹层四周 6px 宽的内边距带上、释放到弹层外
  （位移不超过 6px 仍计一次点击）时按失焦处理（提交并关弹层）；官方语义
  是按下落在弹层上焦点不动。钮离弹层边至少 7px，从钮上出发不会触发，
  窄影响申报
- **弹层载体带 drag 位（整面吸收指针）**：egui 把最上层带 drag 位的控件
  判为拖目标并计为悬停——只带 click 位的弹层挡不住下层输入框：弹层与
  框矩形重叠的 21px 竖带内，输入框在弹层之下仍被判悬停 / 受压，按下即
  改选区（按住并移动指针会被判成输入框的拖选——同一机理的推断，未实测）。
  落法：`Popup::sense(Sense::CLICK | Sense::DRAG)`——只用常量位不带可聚焦位
  （带可聚焦位会建无障碍节点并进 Tab 链）；载体是 `fixed_pos`（不可移动），
  带 drag 位也不会被拖走
- **点弹层不动选区（选区快照回写）**：点击释放帧内，同帧交焦会让 egui
  TextEdit 把选区坍缩到主光标——坍缩发生在输入框添加期间、早于复焦，
  `request_focus()` 本身不恢复选区（裸 TextEdit 同现）；不处理则「获焦
  全选」在点弹层后丢失。落法：帧首快照光标范围，复焦后回写。钮点击之后
  由「步后光标移到文本末尾」覆盖，与官方一致
- **弹层开启首帧是测量帧**：`egui::Popup` 打开或重开时强制一次不可见、
  不可交互的测量帧，弹层内部矩形读数落在 (0,0) 起；次帧起落位精确。
  测量帧内弹层钮不进无障碍树（内容不可见即不建节点）——按名查询查无，
  不是节点在树而矩形不对。控件在测量帧不记录弹层矩形（防假矩形被焦点
  保挂判据误用）；测试的几何断言与点击从获焦后第 2 帧起
- **贴窗边弹层被推回窗内**：`egui::Popup` 默认约束在窗口内；官方
  `ShouldConstrainToRootBounds="False"` 越窗照画（聚焦后滚动页面弹层
  跟着跑出窗口也不消失，被用户当缺陷报过）——接受 egui 行为，申报
- **Esc / Enter / 点空白处都会关弹层**：官方三条都是焦点留、弹层留
  （Esc 文本回退、Enter 提交、点非控件空白处焦点不动——最后一条是源码
  推断未真机验证）；egui 全局 Esc 清焦点、单行输入框 Enter 即交焦、点
  任何别处都交焦——三条都经失焦关弹层，维持家族既有口径。**Esc 与点弹层
  同帧**：egui 的 Esc 清焦点发生在帧首、点弹层的焦点保挂复焦发生在帧中——焦点
  被同帧要回，`lost_focus` 恒假，该帧 Esc 缓冲回退与失焦提交都不发生
  （值不损；钮点击的步进前置提交照走），下一帧任意失焦路径照常收口，
  良性；kittest 事件逐事件逐帧消费、同帧构造不出 Esc + 点击，留档防误判
- **弹层表面沿家族口径**：官方弹层底是 AcrylicBackgroundFillColorDefault
  （平台级亚克力，值不在开源仓）+ ThemeShadow 深度 16；本库 `layer_bg`
  + 1px `border_default` + 无阴影（全库无背景模糊与阴影层级）。官方
  边框 SurfaceStrokeColorFlyout 半透明，本库 `border_default` 实色承担
- **步进钮 83ms 底色过渡未做**：官方步进钮经 RepeatButton 共享模板带
  BrushTransition 0.083s 底色过渡（前景、边框无过渡）；本库两档钮底色
  瞬切——偏离申报（`ANIM_FADE_SECS` 同值 0.083 现成）
- **弹层钮无障碍暴露偏离官方**：官方弹层钮 AccessibilityView=Raw 且未
  设名（不进无障碍树，数值调整语义由本体 Spinner 承担）；本库沿内联档
  暴露 Role::Button + 名「增大」「减小」，无障碍父节点经 `anchor_widget`
  指回框节点，不进 Tab 序；指示符与弹层表面不注册节点。禁用档色同样偏离
  官方——官方弹层钮禁用时底为 ControlFillColorDisabled 微弱填充、前景
  TextFillColorDisabled；本库沿内联档取透明底 + `text_muted`。
- **指示符列与清除钮让位**：指示符列宽 20 = 字形槽宽 12 + 右外边距 8；
  弹层左缘 = 框内边 1 + 列宽 20——恰好盖住整列；清除钮右缘 = 弹层左缘
  （整钮在弹层之外可点）；文字区右缘让位 30 / 64。指示符字形在快照内置
  兜底字体链下是替换形——槽宽恒 12 不随渲染宽度变，判位置不判字形
- **弹层钮与内联钮不同 id**：label 同为「增大」「减小」但命中 id 用专属
  salt——运行中切档时不继承按压态与命中史
- **值到端点禁用对应钮**：官方 UpdateSpinButtonEnabled——值为 NaN 双钮
  禁；wrap 开双钮恒可用；否则值 < Maximum 才启用上钮、> Minimum 才启用
  下钮（严格比较，到端点才禁；learn「再走一步会越界即禁」是同一规则的
  叙述面）。按帧首权威值判，未提交缓冲不计；键盘步进不受影响
- **指示符码位是 learn 字形表实条目**：EC8F 在 Segoe Fluent Icons 字形表
  （learn）载为 ScrollUpDown，官方 NumberBox 模板 PopupIndicator Glyph
  直译；码位在 E700–E9FF 声明段之外（`icons.rs` 模块 doc「声明段外条目」
  口径注所指），segmdl2 cmap + 轮廓几何实测在案
- **弹层开着期间同层其它控件的悬停提示不显示**：Compact 档框有焦点弹层
  就开，聚焦期间同一层里其它控件的悬停 tooltip（本库 `tooltip` 与 egui
  `on_hover_text` 同）都不出现，失焦后恢复；数字框自身的 tooltip 不受
  影响（本库 tooltip 的键盘聚焦分支为真）。根因：`egui::Popup`（非
  Tooltip 类）每帧把自己登记进所在层的已开弹层集合，egui 的 tooltip 判定
  链开头即查「本层上一帧有无已开弹层」，有则不显示；官方弹层开着不影响
  ToolTip。`egui::Popup` 公开面没有「不登记」的开关（只有 Tooltip 类豁免
  登记，其层级不适合承载步进钮）——egui 载体固有限制，换载体代价不成
  比例，申报。附带面：聚焦期间 `Context::any_popup_open()` 恒为 true，
  调用方据此分支会受影响
- **弹层内容根是无障碍树里的 Dialog 容器节点**：egui 为弹层内容根 Ui 自动
  建 `Role::Dialog` 节点且不带矩形（弹层表面自身不注册节点——本库不为其
  调 widget_info）；树自框节点起为 框 → Dialog → 弹层容器 → 双钮 的链
  （anchor 注册的父链）——双钮的直系父节点是弹层容器而非框节点。egui
  调整弹层容器节点的角色 / 矩形 / 父链行为时，树形与命中类核对需复核

## 验收标准

- **断言**（14 面 + Compact 与端点禁用追加面）：框高 32（TEXT_BOX_HEIGHT 复用，pub(crate) 对 tests 不可见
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
  ；Compact 几何与静态呈现（框矩形夹具锚 / 未聚焦无弹层 / 弹层钮矩形相对框
  四边、36×36、间距 4 / 清除钮矩形 / 指示符槽像素 / 文字区让位 / 弹层表面
  四角点采样 / 其它档不串味——Hidden 树内无弹层钮节点、Inline 钮矩形现役
  不变）+ 开合状态机（测量帧帧序——获焦当帧查无弹层钮节点、次帧弹层钮
  就位 / 失焦关并提交 / Tab 离开即关回焦重开 / Esc 关并回退 / Enter 关并
  提交 / 运行中切档含切档后长按不续步 / 陈旧矩形不误取焦）+ 焦点保挂
  （点钮步进保焦、点钮后光标到末尾 / 表面空白不动选区 / 重叠区不下沉到
  输入框 / 长按保焦 / 表面拖动弹层不位移）+ 弹层钮色档采样（hover /
  pressed / 弹层盖住指示符 / 禁用钮无 hover 底色）+ 弹层开着点清除钮置
  None + 无障碍（弹层钮节点在树 / 父节点指回框 / 不进 Tab 链 / 关即无
  节点 / 禁用标志——Compact 聚焦态钉现役 None 态与端点两态、与端点禁用
  同源 / 按钮节点计数 / 表面不注册节点）；端点禁用（Inline / Compact 两档
  各跑：三态 enabled 标志——含 None 态与默认范围两条现役回归锚 / 点禁用
  钮无步进 / 步到端点次帧转禁 / 禁用钮不长按 / wrap 双可用 / 键盘不受
  影响）+ 判定纯函数七锚；Compact 常量 8 枚与码位逐字；框禁用（不可聚焦 /
  聚焦途中禁用）与申报面（窗边约束锚、弹层期间 tooltip 抑制锚）
- **快照**：29 张（Hidden 9：dark rest/hover/focus/disabled/None-空/清除可见 +
  light rest/hover/disabled；Inline 10：dark rest/up-pressed/down-pressed/focus/
  disabled/up-disabled + light rest/up-hover/down-hover/disabled；Compact 10：
  dark rest/open/up-hover/up-pressed/none-open/disabled/up-disabled + light
  rest/open/up-hover）裸跑绿 + smoke
- **agent 读图**（6 条 + Compact 档 8 条）：Inline 双钮「上左下右」布局 + 清除并存位其左；双钮
  hover/pressed 三态区分；None 空值态「空但可用」观感（hint + 双钮弱化）；聚焦
  下划线与 text_edit 同观感；disabled 框整体弱化；深浅对比度
  ；Compact 指示符位置与让位；弹层几何比例（上伸 27 / 下伸 31 / 右伸 29）；
  钮字形朝向与大小；弹层表面与面板底层级可辨；清除钮紧贴弹层左缘；Compact
  None 态「弹层开着但双钮灰」可辨；禁用与端点禁用弱化可辨；Compact 档深浅
  对比度（指示符 / 禁用钮两档可辨、无 accent 误入弹层）
- **人验收**（3 条 + Compact 档 5 条）：demo Hidden 行键入/清空/非法回退实机；Inline 双钮长按
  重复手感（0.4s/0.06s 节奏）；消费方数值字段接入实机——留消费方批次
  ；Compact「点弹层钮弹层不关」实机确认（官方行为只有源码链推断、无官方
  测试基线）；弹层钮长按重复手感；弹层表面空白点击后全选仍在、按住钮小幅
  移动不出现拖选；贴窗边（弹层被推回窗内）观感；demo Compact 行实机
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）。
  快照同像注记：Hidden 档 focus 与清除钮可见态收敛后同像（可见性规则
  「聚焦 + value 为 Some」使聚焦态必然带清除钮——复合态属预期，两张
  基准各自钉住「聚焦档含下划线+全选」与「清除钮在档」两个回归面）；
  hover ≡ rest 是「官方 hover 无视觉变化」不变量的正确钉法；Inline
  up/down-pressed 含框获焦复合态（双钮按压 drag 通道抢收——坑注），
  按压底以钮格内浮现为准。
