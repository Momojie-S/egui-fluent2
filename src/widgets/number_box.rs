//! Fluent 数字输入框（WinUI 3 NumberBox 直译；规格：迭代 change 10-ui.md
//! 权威表，正典回写归 docs/dev/components/number-box.md 文档阶段）。
//!
//! 数值字段的键入与步进，框本体与 [`super::text_edit`] 同源收敛档（32 高、
//! 1px `border_default`、聚焦 accent 2px 底边下划线、案 B 手势锁存清除钮）。
//! 值模型 **`Option<f64>` 单权威源**：`Some(v)` 有值、`None` = 官方 NaN
//! 「无值」语义直译（文本空、步进无效、清除即 None）。文本缓冲控件内
//! 自持（id 状态通道跨帧），value 是唯一权威；外部改 value 以 last-seen
//! 比对判定（同值重写不触发缓冲重写——每帧同值安全，改值宜在无焦点时
//! 进行，见 [`NumberBox::show`] 契约）。数显格式 `format!` 直出（Rust 浮点
//! shortest-roundtrip；解析无区域逗号通道）。
//!
//! stage2 起 Hidden / Inline 双档全语义在档：Hidden = 值模型 + 键盘步进 +
//! 清除钮；Inline 双钮见模块 doc「Inline 双钮」块与坑注；Compact 弹层双钮
//! 见「Compact 弹层双钮」块。
//!
//! 坑注（迭代 review 实锤的机制结论，随实现留档；正典 30-spec §1 同源）：
//!
//! - **键盘步进预消费（探针 P1 定稿）**：TextEdit 读键走
//!   `input.filtered_events(&event_filter)`（egui builder.rs:1254）——
//!   与 `input.events` 同源。实现于 `ui.add` 前按帧首焦点预读
//!   （`mem.has_focus(id)`）经 `count_and_consume_key(Modifiers::NONE, key)`
//!   预消费 ↑↓/PageUp/PageDown（retain 删事件，input_state/mod.rs:712）
//!   ——TextEdit 看不到被消费的键（拦截不移动光标），步进量取返回计数。
//!   匹配走 `matches_logically`（modifiers.rs:211——NONE 图案不作 shift/alt
//!   否决，Shift+↑ 也步进），与官方 PreviewKeyDown 按裸键拦截不查修饰键
//!   同构。egui 内建方向键焦点导航不劫持（TextEdit 默认 event_filter 已含
//!   vertical_arrows——builder.rs:158，焦点豁免分支 memory/mod.rs:591）
//! - **GotFocus 全选（探针 P2 定稿）**：`response.gained_focus()` 上升沿
//!   `TextEditState::load` → `cursor.set_char_range(select_all_str)` →
//!   `store`——TextEdit 自存于 add 内（builder.rs:1111），我们的后存覆盖；
//!   下帧 TextEdit 载入时已聚焦（`owns_ime_events == has_focus`，memory/
//!   mod.rs:1118）跳过非聚焦选区坍缩分支（builder.rs:631-633）——全选渲染
//!   存活
//! - **Esc 丢焦豁免（探针 P3）**：egui 全局 Esc 交焦点清在 begin_pass
//!   （memory/mod.rs:614）——按下帧 `lost_focus()` 与
//!   `key_pressed(Escape)` 同帧恒真，豁免裁决式
//!   `lost_focus() && !key_pressed(Escape)`（egui DragValue 同款，
//!   drag_value.rs:532/583）同帧生效；缓冲回退写在豁免判定同帧——
//!   不豁免会把已回退的缓冲再提交回去
//! - **Enter 提交不保焦点**：egui singleline Enter 即 surrender_focus
//!   （builder.rs:1357「End input with enter」实锤）——提交语义经
//!   lost_focus 路径达成；官方 Enter 提交且焦点留框内，焦点行为偏离
//!   官方（框架差异申报）
//! - **官方加载期补解析无对应态**：官方 OnApplyTemplate「Text 已设、
//!   Value 未设本地值 → UpdateValueToText」（NB.cpp §225-230）是 XAML
//!   属性系统初始化态语义——本库 `Option<f64>` 无「未设」态、缓冲自持
//!   首帧即空，无一致触发面，不设提交点
//! - **解析不认 NaN/inf 字面量**：`f64::from_str` 接受 "nan"/"inf"——
//!   Some(NaN) 会滞死 None 联动与步进；非有限（`is_finite()` 闸）视同
//!   解析失败走回退（官方 NumberFormatter.ParseDouble 不认，语义对齐）
//! - **ValidationMode 二档砍为恒 clamp**：官方 Disabled 档（控件不干预）
//!   不做——解析成功恒 clamp 提交；min > max 是调用方契约（debug_assert，
//!   官方互夹是属性状态机语义、egui 即时参数无状态可夹）
//! - **清除钮宽 30 非官方 NumberBox 40**：官方同仓两代并存（NumberBox
//!   内嵌模板 MinWidth 40、标准 TextBox Width 30）——跟现役 text_edit
//!   30 口径（家族收敛）
//! - **清除钮可见判定以权威值为准**：本库「聚焦 + value 为 Some」，与
//!   text_edit 的「聚焦 + 缓冲非空」不同源（官方按 text 判）——边缘：
//!   全选删除未失焦时缓冲已空而 value 仍 Some，清除钮仍可见（点击照
//!   置 None，语义无害）
//! - **SpinButton role 经 WidgetInfo 覆写（探针 P4 定稿）**：egui 0.38
//!   WidgetInfo 持 accesskit Role 原值（data/output.rs:583 pub role）——
//!   裸 `WidgetInfo::new(Role::SpinButton)` 会丢 value/placeholder 通道；
//!   须 `WidgetInfo::text_edit(...)` 构造后直改 role 字段，三通道保全
//!   （response.rs:1045 set_role 映射经 `Response::widget_info` 注册，
//!   后到覆盖 TextEdit 自报 builder.rs:1114）。kittest a11y 名检查对
//!   SpinButton 生效（egui accessibility::is_input 含 SpinButton）——
//!   placeholder 在场即过（has_name = label 或 placeholder）
//! - **官方 Text 公开属性不暴露**：官方 Value/Text 双公开属性双向传播；
//!   本库缓冲自持（id 状态通道）、value 唯一权威——egui 惯例调用方持
//!   权威状态，双源同步内部化
//! - **Home/End 无步进绑定**：官方 NumberBox 层无分支（research 全文件
//!   核实）——文本域光标移动是 TextBox 基础面，保留 egui 内建
//! - **滚轮步进不做**：官方焦点内滚轮 ±SmallChange；egui 无「焦点+悬停」
//!   双条件原生滚轮语义、拦截与页面滚动冲突，留档不做
//! - **表达式解析不做**：官方 AcceptsExpression（默认 false）非默认态
//!   功能，机制留档 research
//!
//! Inline 双钮（`spin_button_placement(Inline)`，stage2 落地）：
//!
//! - **布局**：上钮左、下钮右常驻框右缘（官方模板直译——非常见上下竖排）；
//!   双钮命中格 32×32 全高、恒定锚定框右缘（官方 SpinButtonsColumn 列保留
//!   语义——清除出现不横移）：up=[R−72,R−40]、down=[R−36,R−4]，框右缘到
//!   上钮左缘 = 让位 72（= 68+4）；清除钮滑入双钮左侧专位 [上钮左缘−30,
//!   上钮左缘]（右缘紧贴上钮左缘，清除可见让位 102 = 30+72——官方 Delete
//!   列同构；官方 Up Margin 4 四向 / Down 0,4,4,4 在格模型内归一，视高
//!   均 24 = 32−上下 4）；字形 [`icons::icon::CHEVRON_UP`]/
//!   [`icons::icon::CHEVRON_DOWN`] 12 号居中、圆角 4、无边框；框最小宽
//!   [`INLINE_MIN_WIDTH`]
//! - **色档**：rest 底透明前景 `text_secondary`；hover 底 `hover_bg` 前景
//!   不变色（官方 hover 前景不变色）；pressed 底 `pressed_bg` 前景
//!   `text_muted`（官方 Tertiary「更弱」档语义收敛）；disabled 框级走
//!   Ui::disable painter alpha、None 态与到端点（见「Compact 弹层双钮」块
//!   「端点禁用」条——两档统一）双钮 disabled（前景 text_muted，
//!   per-widget 无框架 alpha 通道——手绘弱化）
//! - **长按自动重复**：按住重复步进——官方 RepeatButton 默认 Delay 250ms /
//!   Interval 250ms（learn 属性页；两对步进钮模板未设、取控件默认），本库
//!   自定 [`SPIN_REPEAT_DELAY`](0.4s) + [`SPIN_REPEAT_RATE`](0.06s) 是偏离
//!   （坑注申报）；快速点击步进一次由 clicked() 承接，按住超 click 阈值
//!   释放不重复计步
//! - **步进写入共用路径**：双钮与键盘同走 [`apply_steps`]（步进前置提交 →
//!   value 非 None 才步 → wrap 判定 → 步后缓冲归一 + 光标移到文本末尾
//!   ——官方 MoveCaretToTextEnd）；不可用钮（None 态 / 到端点）disabled
//!   无交互
//! - **不进 Tab 序**（手绘命中区非 focusable widget——官方 IsTabStop False
//!   直译）；点击双钮先经 egui SurrenderFocusOn::Clicks 令框失焦（未提交
//!   缓冲经 blur commit 落值不丢），步进本帧即作用于权威值。内联钮走的是
//!   egui 交焦路径（框失焦 → 失焦提交），与 Compact 弹层钮的「焦点保挂」
//!   （见「Compact 弹层双钮」块）是两条路径——勿互抄
//!
//! stage2 相关坑注补充：
//!
//! - **None 态双钮弱化无框架 alpha 通道**：`Ui::disable` 的 painter 整体
//!   弱化只作用于框级禁用（add_enabled_ui）；None 态是 per-widget 不可用，
//!   egui 无 per-widget alpha 通道——手绘前景 text_muted 承担弱化语义
//! - **点击双钮的两帧语义**：命中帧 clicked() 步进（作用在失焦提交前的
//!   权威值上——若框聚焦且有未提交缓冲，前置提交在 apply_steps 内先行），
//!   框失焦发生在命中帧末（surrender 注册），blur commit 次帧到——两次
//!   解析幂等（缓冲已归一），数值面单步
//! - **双钮按压框体获焦（TextEdit drag 通道抢收）**：双钮 Sense::CLICK
//!   常量非 focusable（不进 Tab 序——r1-I4 同款），但 hit_test 的 drag
//!   顶物是框本体（双钮不感 drag）——按压经 TextEdit 的 did_interact
//!   路径 request_focus 入框（builder.rs:891-897 实锤）。方向良性（焦点入框
//!   可续键盘步进）；GotFocus 全选照触发（设计无例外子句）——按钮起步
//!   后键入为替换语义（官方钮点击不夺焦、键入无处落），up-pressed 快照
//!   的「选中高亮+下划线」复合态属预期（基准已按实况钉住）
//!
//! Compact 弹层双钮（`spin_button_placement(Compact)`；值模型 / 解析 /
//! 步进链 / 键盘与提交 / 清除钮手势锁存与另两档全共用）：
//!
//! - **形态与落位**（官方 SpinButtonsPopup 直译）：未聚焦时框内右缘一枚
//!   上下双箭头指示符；聚焦时弹出 50×90 弹层（上下各：边框 1 + 内边距 6；
//!   中间：钮 36 + 间距 4 + 钮 36），内含两枚竖排 36×36 钮（字形
//!   [`icons::icon::CHEVRON_UP`] / [`icons::icon::CHEVRON_DOWN`] 16 号，
//!   圆角 4 无边框）。左上角落位 = (框右缘 − [`COMPACT_POPUP_OFFSET_X`],
//!   框顶 − [`COMPACT_POPUP_OFFSET_Y`])——弹层左缘 = 框内边 1 + 指示符列
//!   20，恰好盖住指示符整列；上伸 27 / 下伸 31 / 右伸 29。开合只看焦点
//!   （`Popup::open(response.has_focus())`——无持态），本库无开合动画
//!   （egui 弹层自带的淡入仍在，见 popup.rs 模块坑注）；Compact
//!   不设框最小宽（官方 Compact 态不设 InputBox.MinWidth）
//! - **指示符**：字形 [`icons::icon::SCROLL_UP_DOWN`]（官方 PopupIndicator
//!   Glyph 直译）12 号、色 `text_secondary`；字形槽 12×12 居框高中央、右
//!   外边距 8，经 `painter_at(槽 rect)` 绘制——槽宽恒 12 不随 galley 宽
//!   变，内置兜底字体链下的替换形超槽宽时裁在槽内（右边距恒净）。Compact
//!   档常显、不随焦点变、不是按钮（点它落在框上，照常取焦开弹层）、不
//!   注册无障碍节点（官方 AccessibilityView=Raw）；框禁用随 `Ui::disable`
//!   painter alpha 弱化（家族口径）
//! - **文字区让位与清除钮**：右缘让位 30（= 10 + 指示符列 20），清除钮
//!   可见时 64；清除钮矩形右缘 = 弹层左缘（框右缘 − 21）——整钮在弹层
//!   之外可点（官方按现行模板同构）。点击分流沿现役「手势锁存 + 框自身
//!   `clicked()` 按指针位置分流」：清除钮带点击归输入框，不触发交焦，
//!   与焦点保挂互不干扰
//! - **弹层载体**（`egui::Popup`）：`PopupAnchor::Position` 手工落位 +
//!   父子同为左上角对齐（[`RectAlign::from_align2`]）+
//!   `align_alternatives(&[])`（候选只剩一个——不翻屏）+ `gap(0)`；外观
//!   只复用 [`super::popup::popup_frame`]（`layer_bg` 底 + 1px
//!   `border_default` + 圆角 8、无阴影——家族口径；官方是亚克力 +
//!   ThemeShadow，申报）。现役 [`super::popup::flyout`] 不能直接用（最小宽
//!   96 / 大内边距 / 点击层外即关三样都与本件相悖）。
//!   `close_behavior(IgnoreClicks)`——关闭只来自焦点；`open(bool)` 无持态
//!   ——egui 的 Escape 关闭判定不改任何状态，真正关弹层的是全局 Esc 清
//!   焦点。`anchor_widget(框 id)`——弹层钮的无障碍祖先链指回框节点。弹层
//!   钮 id 用专属 salt（与内联钮不同 id——运行中切档不继承按压态与命中史）
//! - **焦点保挂**（本件核心机制面）：egui 规定「本帧发生点击而持焦控件
//!   自身没被 hover，它立即放弃焦点」（默认 SurrenderFocusOn::Clicks——
//!   context.rs `get_response` 的 `pointer_clicked_elsewhere` →
//!   `surrender_focus`）。弹层钮是另一层上的控件：朴素写法下点它输入框
//!   失焦、弹层当帧消失、这一下点击整个丢失。落法：帧首判「本帧有点击
//!   （`pointer.any_click()`）且点击点落在**上一帧**弹层矩形内」，加完
//!   输入框后同帧 `request_focus()`——交焦与复焦在 `ui.add` 内外同帧
//!   完成；`lost_focus` / `gained_focus` 都是读内存的实时谓词，无失焦沿
//!   （不触发失焦提交）、无获焦沿（不触发获焦全选），与官方「点弹层钮
//!   不改焦点」一致（官方靠钮 IsTabStop=False 使取焦失败）。代价与边界：
//!   `request_focus` 打断输入法合成（memory/mod.rs `request_focus` →
//!   `interrupt_ime`——数字框罕见）；判据依赖上一帧弹层矩形，布局变动
//!   当帧滞后一帧；弹层未开时矩形为空——失焦后点在旧弹层位置不会误
//!   取焦。**点击点取释放点**（`pointer.interact_pos()`）：释放帧里按下
//!   点已取不到（`press_origin()` 恒 None——指针抬起即清空）；按在弹层
//!   四周 6px 宽的内边距带上、释放到弹层外（位移不超过 6px 仍计一次
//!   click）时按失焦处理（提交并关弹层）——官方语义是按下落在弹层上
//!   焦点不动。钮离弹层边至少 7px，从钮上出发不会触发，窄影响申报
//! - **弹层载体带 drag 位（整面吸收指针）**：egui 把最上层带 drag 位的
//!   控件判为拖目标并计为悬停——只带 click 位的弹层挡不住下层输入框
//!   （命中结果是「click 归弹层、drag 归下层输入框」，interaction.rs
//!   `interact` 把二者一并计入悬停）：弹层与框矩形重叠的 21px 竖带内，
//!   输入框在弹层之下仍 `hovered()` / `is_pointer_button_down_on()`，按下
//!   即把选区当点击处理坍缩（按住并移动指针会被判成输入框的拖选——同一
//!   机理的推断，未实测）。落法：`Popup::sense(Sense::CLICK | Sense::DRAG)`
//!   ——只用常量位、不带可聚焦位（带可聚焦位会建无障碍节点并进 Tab 链，
//!   ㊵ 条带教训）；载体是 `fixed_pos`（`movable=false`），带 drag 位也
//!   不会被拖走
//! - **点弹层不动选区（选区快照回写）**：点击释放帧内，同帧交焦会让
//!   egui TextEdit 把选区坍缩到主光标——坍缩由同帧交焦路径触发、发生在
//!   输入框添加期间（`ui.add` 内部）、早于复焦；`request_focus()` 本身不
//!   恢复选区（裸 TextEdit 同现）。不处理则「获焦全选」在点弹层后丢失
//!   （点表面空白后键入变追加）。落法：帧首快照光标范围
//!   （`TextEditState::load(id).cursor.char_range()`），复焦后回写。钮点击
//!   之后由「步后光标移到文本末尾」覆盖（官方 MoveCaretToTextEnd 同构）
//! - **弹层矩形回存**：上一帧弹层实际矩形存 `NumberBoxState.popup_rect`
//!   （焦点保挂判据）。**测量帧写 None**：`egui::Popup` 打开或重开时强制
//!   一次不可见、不可交互的测量帧（`Popup::show` 的
//!   `sizing_pass || !was_open_last_frame`），弹层内部矩形读数落在 (0,0)
//!   起。上帧是否在场用 `ctx.read_response(popup_id).is_some()` 判，且须
//!   在 `Popup::show` **之前**读——show 之后本帧已登记、恒为 Some，守卫
//!   静默失效。非 Compact 档每帧清空（运行中切档不残留陈旧矩形）
//! - **测量帧与无障碍节点**：测量帧内容 Ui 不可见 → `Ui::interact` 给
//!   控件写 `visible: false` → egui 不建无障碍节点——获焦当帧按名查弹层
//!   钮得 None（不是节点在树而矩形不对），次帧起节点在精确位
//! - **弹层内容根是 egui 自动建的 Dialog 节点（无矩形）**：弹层内容根 Ui
//!   在无障碍树里是 egui 自动建的 `Role::Dialog` 容器节点
//!   （`UiKind::Popup` → Dialog——ui_stack.rs:76；本库未为弹层表面调
//!   widget_info、不为它注册信息），该节点不带矩形——按矩形扫描的断言
//!   （F7 命中计数）不会命中它；这是 egui 行为耦合，egui 若给容器节点带
//!   矩形则 F7 变红提醒重审（哨兵属性——G3 / G4 同型，50-plan 风险 11）。
//!   实测树形：框 → Dialog → Frame 内容根（GenericContainer）→ 双钮——双
//!   钮直系父是 Frame 内容根而非框节点（F7 变异倾倒实证），「父节点指回
//!   框」由 `anchor_widget` 的注册链承担（F2 按祖先链断言）
//! - **贴窗边弹层被推回窗内**：`egui::Popup` 的 Area 默认 `constrain`
//!   ——越窗时被推回窗内；官方 `ShouldConstrainToRootBounds=False` 越窗
//!   照画。接受 egui 行为，申报
//! - **Esc / Enter / 点空白处都会关弹层**：官方三条都是焦点留、弹层留；
//!   egui 全局 Esc 清焦点、单行输入框 Enter 即交焦、点任何别处都交焦
//!   ——三条都经失焦关弹层（现役「Esc 丢焦豁免」「Enter 提交不保焦点」
//!   口径不变）。**Esc 与点弹层同帧**：egui 的 Esc 清焦点发生在帧首、
//!   点弹层的焦点保挂复焦发生在帧中——焦点被同帧要回，`lost_focus` 恒假，该帧
//!   Esc 缓冲回退与失焦提交都不发生（值不损；钮点击的步进前置提交照走），
//!   下一帧任意失焦路径照常收口，良性；kittest 事件逐事件逐帧消费、同帧
//!   构造不出 Esc + 点击，留档防误判
//! - **弹层开着期间同层其它控件的悬停 tooltip 不显示**：`egui::Popup`
//!   （非 Tooltip 类）每帧把自己登记进所在层的「已开弹层」集合
//!   （`Popup::show` → `pass_state.layers.open_popups`），egui
//!   `Tooltip::should_show_tooltip` 开头查「本层上一帧有无已开弹层」、
//!   有则直接返回 false——没有焦点的控件只剩悬停一枝，被抑制；挂在数字
//!   框自身上的 tooltip 走本库的键盘聚焦分支，不受影响。生效区间 = 聚焦
//!   期间（获焦次帧起、失焦次帧止）。`egui::Popup` 公开面没有「不登记」
//!   的开关——载体固有偏离，申报；附带面：聚焦期间
//!   `Context::any_popup_open()` 恒为 true
//! - **弹层钮点击与长按**：可用钮 `Sense::CLICK`（禁用钮降 hover-only——
//!   无点击、不长按，计时锚就地清空）；点击步进 ±SmallChange，按住跨
//!   [`SPIN_REPEAT_DELAY`] 后按 [`SPIN_REPEAT_RATE`] 重复（与内联钮共用
//!   [`spin_hold_step`] / [`Steps`] / [`apply_steps`] 机制件——步进前置
//!   提交 + 步后光标移到文本末尾同走共用路径）。与内联钮是两条路径勿互抄：
//!   内联钮点击经 egui 交焦（框失焦 → 失焦提交），弹层钮焦点由「焦点保挂」
//!   保住（无失焦沿）；计时锚只随按压在场维护——弹层未开（无焦点）、
//!   切到 Hidden 档、钮转禁用即清锚，下一次按住从首延迟重新起算
//! - **弹层钮色档与暴露**：色档沿内联档（rest 透明底 `text_secondary` /
//!   hover `hover_bg` / pressed `pressed_bg` + `text_muted` / disabled 透明
//!   底 + `text_muted`），hover / pressed 底铺满整格 36×36（内联钮是
//!   32×24——官方弹层钮无 margin）；官方经 RepeatButton 共享模板带 83ms
//!   底色过渡——本库两档钮底色瞬切，偏离申报。官方弹层钮
//!   `AccessibilityView=Raw` 且未设名、不进无障碍树——本库沿内联档暴露
//!   `Role::Button` + 名「增大」「减小」，不进 Tab 序，偏离申报。禁用档色
//!   同样偏离官方——官方弹层钮禁用时底为 ControlFillColorDisabled 微弱
//!   填充、前景 TextFillColorDisabled；本库沿内联档取透明底 +
//!   `text_muted`。
//! - **端点禁用**（Inline / Compact 两档统一——官方 UpdateSpinButtonEnabled
//!   直译，判定见 [`spin_button_availability`]）：框禁用或无值 → 双钮禁；
//!   wrap 开 → 双钮恒可用；否则值到上端禁上钮、到下端禁下钮（严格比较
//!   ——到端点才禁）。按**帧首权威值**判（官方按已提交的 Value 判，未提交
//!   缓冲不计）——步进到端点次帧转禁；禁用钮无点击、不长按、前景
//!   `text_muted`、无障碍 enabled 为 false；键盘步进不受端点影响（值被
//!   夹回）；默认范围（±f64::MAX）下两钮可用，唯值恰为 ±f64::MAX 端点时
//!   对应钮禁（严格比较）

use std::ops::RangeInclusive;

use egui::text::{CCursor, CCursorRange};
use egui::widgets::text_edit::TextEditState;
use egui::{
    Align, Align2, CornerRadius, Frame, Key, Layout, Margin, Modifiers, Popup, PopupAnchor,
    PopupCloseBehavior, Pos2, Rect, RectAlign, Response, Role, Sense, Stroke, TextStyle,
    TextWrapMode, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use super::popup::popup_frame;
use super::text_edit::{
    CLEAR_BUTTON_GLYPH_SIZE, CLEAR_BUTTON_INSET_Y, CLEAR_BUTTON_WIDTH, FOCUS_UNDERLINE_HEIGHT,
    TEXT_BOX_HEIGHT, TEXT_BOX_MARGIN_X, TEXT_BOX_MARGIN_Y, clear_button_rect, inner_margin,
};
use crate::icons;
use crate::palette::{Palette, palette};
use crate::spec::CORNER_CONTROL;

// ---- 组件专有常量（pub + 两级 re-export——20-api 常量节）----

/// Inline 双钮命中格宽（官方 tpl §185 MinWidth 32；stage2 落地）
pub const SPIN_BUTTON_MIN_WIDTH: f32 = 32.0;
/// Inline 双钮字形字号（官方 tpl §189 FontSize 12；stage2 落地）
pub const SPIN_BUTTON_GLYPH_SIZE: f32 = 12.0;
/// Inline 上钮四向边距（官方 Up Margin 4 直译；stage2 落地）
pub const SPIN_BUTTON_MARGIN: f32 = 4.0;
/// 步进钮长按重复首延迟（Inline / Compact 弹层钮两档共用；本库自定——官方
/// RepeatButton 默认 Delay 250ms、步进钮模板未设取控件默认，偏离申报）
pub const SPIN_REPEAT_DELAY: f32 = 0.4;
/// 步进钮长按重复间隔（Inline / Compact 弹层钮两档共用；本库自定——官方
/// RepeatButton 默认 Interval 250ms，偏离申报）
pub const SPIN_REPEAT_RATE: f32 = 0.06;
/// Inline 档框最小宽（官方 res §34 NumberBoxMinWidth 直译；stage2 落地）
pub const INLINE_MIN_WIDTH: f32 = 120.0;
/// NumberBox Compact 档弹层步进钮边长（官方 NumberBoxPopupSpinButtonStyle
/// Width/Height 36）
pub const COMPACT_SPIN_BUTTON_SIZE: f32 = 36.0;
/// NumberBox Compact 档弹层步进钮字形字号（官方同样式 FontSize 16）
pub const COMPACT_SPIN_BUTTON_GLYPH_SIZE: f32 = 16.0;
/// NumberBox Compact 档弹层上下钮间距（官方上钮 Margin 0,0,0,4）
pub const COMPACT_SPIN_BUTTON_GAP: f32 = 4.0;
/// NumberBox Compact 档弹层内边距（官方 PopupContentRoot Padding 6，四向）
pub const COMPACT_POPUP_PADDING: f32 = 6.0;
/// NumberBox Compact 档弹层左缘相对框右缘的内缩量（官方
/// NumberBoxPopupHorizonalOffset = −21，取正值——算式 框右缘 − 本值）
pub const COMPACT_POPUP_OFFSET_X: f32 = 21.0;
/// NumberBox Compact 档弹层顶相对框顶的上伸量（官方
/// NumberBoxPopupVerticalOffset = −27——算式 框顶 − 本值）
pub const COMPACT_POPUP_OFFSET_Y: f32 = 27.0;
/// NumberBox Compact 档指示符字号 = 字形槽宽（官方 PopupIndicator
/// FontSize 12）
pub const COMPACT_INDICATOR_SIZE: f32 = 12.0;
/// NumberBox Compact 档指示符右外边距（官方 NumberBoxPopupIndicatorMargin
/// 0,0,8,0）
pub const COMPACT_INDICATOR_MARGIN: f32 = 8.0;

// ---- 模块私有 ----

/// 值模型状态子 id salt（由 TextEdit 的 auto id 派生，禁全局常量 id——
/// text_edit r1-M5 同纪律）
const STATE_SALT: &str = "fluent2_number_box_state";
/// 清除按钮无障碍 label（同 text_edit「清除」语义；per-module label 常量
/// 先例——info_bar INFOBAR_CLOSE_BUTTON_LABEL）
const CLEAR_BUTTON_LABEL: &str = "清除";
/// 清除按钮子节点 id salt（由 TextEdit 的 auto id 派生）
const CLEAR_BUTTON_ID_SALT: &str = "fluent2_nb_clear_button";
/// 清除按钮分流 gate 锁存子 id salt（案 B 手势锁存——语义见 text_edit
/// 模块坑注「案 B」条）
const CLEAR_BUTTON_LATCH_ID_SALT: &str = "fluent2_nb_clear_button_latch";
/// 步进上钮无障碍 label（内联钮与 Compact 弹层钮共用；30-spec a11y 条定稿）
const SPIN_UP_BUTTON_LABEL: &str = "增大";
/// 步进下钮无障碍 label（同上）
const SPIN_DOWN_BUTTON_LABEL: &str = "减小";
/// Inline 上钮子节点 id salt（由 TextEdit 的 auto id 派生）
const SPIN_UP_ID_SALT: &str = "fluent2_nb_spin_up";
/// Inline 下钮子节点 id salt（由 TextEdit 的 auto id 派生）
const SPIN_DOWN_ID_SALT: &str = "fluent2_nb_spin_down";
/// Compact 弹层 `Popup` id salt（由 TextEdit 的 auto id 派生）
const POPUP_ID_SALT: &str = "fluent2_nb_spin_popup";
/// Compact 弹层上钮子节点 id salt（由 TextEdit 的 auto id 派生——与内联钮
/// 不同 id：运行中切档时不继承按压态与命中史）
const POPUP_SPIN_UP_ID_SALT: &str = "fluent2_nb_popup_spin_up";
/// Compact 弹层下钮子节点 id salt（同上）
const POPUP_SPIN_DOWN_ID_SALT: &str = "fluent2_nb_popup_spin_down";
/// Compact 指示符列宽 = 字形槽 12 + 右外边距 8（派生量，不 pub——10-ui §2）
const COMPACT_INDICATOR_WIDTH: f32 = COMPACT_INDICATOR_SIZE + COMPACT_INDICATOR_MARGIN;

/// 步进钮长按重复计时锚（Inline / Compact 弹层钮两档共用——状态通道按 id
/// 持久，切档 / 失焦 / 钮转禁用即清锚）：`start` = 按下帧时刻（首延迟基准），
/// `last_step` = 上次重复步进时刻（速率基准）。
#[derive(Clone, Copy)]
struct SpinHold {
    start: f64,
    last_step: f64,
}

/// 值模型状态（id 状态通道跨帧持久）：文本缓冲自持 + 上次所见外部值
/// （last-seen 比对判「外部改」——同值重写不触发缓冲重写）+ 双钮长按
/// 计时锚（stage2）+ 上一帧 Compact 弹层实际矩形（焦点保挂判据——未开 /
/// 上帧测量帧 / 非 Compact 档恒 None）。
#[derive(Clone, Default)]
struct NumberBoxState {
    buffer: String,
    last_seen: Option<f64>,
    hold_up: Option<SpinHold>,
    hold_down: Option<SpinHold>,
    popup_rect: Option<Rect>,
}

/// 缓冲解析三分（10-ui 解析规则）：trim 后空串 → 无值；非空 →
/// `f64::from_str` 且须 `is_finite()`（NaN/±inf 字面量视同解析失败——
/// 坑注）；其余 → 解析失败。
enum Parsed {
    Empty,
    Finite(f64),
    Invalid,
}

fn parse(text: &str) -> Parsed {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        Parsed::Empty
    } else if let Ok(v) = trimmed.parse::<f64>() {
        if v.is_finite() {
            Parsed::Finite(v)
        } else {
            Parsed::Invalid
        }
    } else {
        Parsed::Invalid
    }
}

/// 数显格式：`format!` 直出（Rust 浮点 shortest-roundtrip 无尾差）。
fn format_value(v: f64) -> String {
    format!("{v}")
}

/// 单步进：wrap 开时环绕跳端点（官方实装跳端点非模差——勘误 7），
/// 关时恒 clamp。
fn step_value(v: f64, delta: f64, min: f64, max: f64, wrap: bool) -> f64 {
    let next = v + delta;
    if wrap {
        if next > max {
            min
        } else if next < min {
            max
        } else {
            next
        }
    } else {
        next.clamp(min, max)
    }
}

/// 步进请求四向计数（键盘预消费 / 双钮点击与长按重复共用格式——Inline 双钮
/// 与 Compact 弹层钮两路）。
#[derive(Default)]
struct Steps {
    small_up: usize,
    small_down: usize,
    large_up: usize,
    large_down: usize,
}

impl Steps {
    fn total(&self) -> usize {
        self.small_up + self.small_down + self.large_up + self.large_down
    }
}

/// 步进配置（builder 面打包——apply_steps 参数收敛）。
struct StepConfig {
    min: f64,
    max: f64,
    wrap: bool,
    small_change: f64,
    large_change: f64,
}

/// 步进前置共用路径（官方 StepValue 语义）：先解析缓冲提交（两提交点之二
/// ——ValidateInput 直译），再基于权威值步进（value 非 None 才步进——None
/// 态无操作）；步后缓冲归一。键盘（add 前——归一缓冲本帧即显示）与
/// Inline 双钮（add 后——命中区几何依赖 response.rect，次帧显示）共用。
fn apply_steps(
    steps: &Steps,
    cfg: &StepConfig,
    text: &mut String,
    value: &mut Option<f64>,
    last_seen: &mut Option<f64>,
    value_changed: &mut bool,
) {
    let StepConfig {
        min,
        max,
        wrap,
        small_change,
        large_change,
    } = *cfg;
    match parse(text) {
        Parsed::Empty => {
            if value.is_some() {
                *value_changed = true;
            }
            *value = None;
            *last_seen = None;
        }
        Parsed::Finite(v) => {
            let clamped = v.clamp(min, max);
            if *value != Some(clamped) {
                *value_changed = true;
            }
            *value = Some(clamped);
            *last_seen = Some(clamped);
            // 解析成功恒归一（官方「1+2→3」归一语义的表达式砍除版）
            *text = format_value(clamped);
        }
        Parsed::Invalid => {
            // 不写 value，缓冲回退为当前 value 格式化文本
            // （InvalidInputOverwritten 口径）；步进随后基于权威值
            *text = (*last_seen).map_or_else(String::new, format_value);
        }
    }
    if let Some(current) = *value {
        let mut v = current;
        for _ in 0..steps.small_up {
            v = step_value(v, small_change, min, max, wrap);
        }
        for _ in 0..steps.large_up {
            v = step_value(v, large_change, min, max, wrap);
        }
        for _ in 0..steps.small_down {
            v = step_value(v, -small_change, min, max, wrap);
        }
        for _ in 0..steps.large_down {
            v = step_value(v, -large_change, min, max, wrap);
        }
        if (v - current).abs() > f64::EPSILON {
            *value = Some(v);
            *last_seen = Some(v);
            *value_changed = true;
            *text = format_value(v);
        }
    }
}

/// 步进钮可用性（官方 UpdateSpinButtonEnabled 直译——Inline / Compact 两档
/// 共用一处）→ (up, down)：框禁用或无值 → 双钮禁；wrap 开 → 双钮恒可用；
/// 否则值 < max 才启用上钮、值 > min 才启用下钮（严格比较——到端点才禁）。
/// 调用方传**帧首权威值**（外部同步之后、本帧步进之前）：官方按已提交的
/// Value 判，未提交缓冲不计——步进到端点当帧按步进前的值判、次帧转禁。
/// 默认范围（±f64::MAX）下两钮可用，唯值恰为 ±f64::MAX 端点时对应钮禁
/// （严格比较——t2t3-r1 N1 措辞收紧）。
fn spin_button_availability(
    value: Option<f64>,
    min: f64,
    max: f64,
    wrap: bool,
    enabled: bool,
) -> (bool, bool) {
    if !enabled {
        return (false, false);
    }
    match value {
        Some(_) if wrap => (true, true),
        Some(v) => (v < max, v > min),
        None => (false, false),
    }
}

/// Inline 右缘总让位（frame 右缘 → 文本内容缘）：不可见 82 = 10 文本间距 +
/// 72 钮带（[上 32][4][下 32][4 尾]——「让位 72 = 68+4」）；清除可见
/// 112 = 82 + 30（清除钮滑入双钮左侧专位 [上钮左缘−30, 上钮左缘]——官方
/// Delete 列同构；双钮框右缘锚定恒定不动）。Hidden 档走
/// [`super::text_edit::inner_margin`]。
fn inline_right_margin(clear_visible: bool) -> f32 {
    TEXT_BOX_MARGIN_X
        + SPIN_BUTTON_MIN_WIDTH
        + SPIN_BUTTON_MARGIN
        + SPIN_BUTTON_MIN_WIDTH
        + if clear_visible {
            CLEAR_BUTTON_WIDTH + CLEAR_BUTTON_INSET_Y
        } else {
            SPIN_BUTTON_MARGIN
        }
}

/// Inline 文本区内边距（左右同 [`TEXT_BOX_MARGIN_X`]，右缘总让位见
/// [`inline_right_margin`]）。
fn inline_margin(clear_visible: bool) -> Margin {
    Margin {
        left: TEXT_BOX_MARGIN_X as i8,
        right: inline_right_margin(clear_visible) as i8,
        top: TEXT_BOX_MARGIN_Y as i8,
        bottom: TEXT_BOX_MARGIN_Y as i8,
    }
}

/// Compact 右缘让位（frame 右缘 → 文本内容缘）：指示符列 20（字形槽 12 +
/// 右外边距 8）+ 文本间距 [`TEXT_BOX_MARGIN_X`] = 30；清除钮可见时再让
/// 34（清除钮宽 30 + 内缩 4，口径同 [`inline_right_margin`]）= 64。
fn compact_right_margin(clear_visible: bool) -> f32 {
    TEXT_BOX_MARGIN_X
        + COMPACT_INDICATOR_WIDTH
        + if clear_visible {
            CLEAR_BUTTON_WIDTH + CLEAR_BUTTON_INSET_Y
        } else {
            0.0
        }
}

/// Compact 文本区内边距（左 / 上下同 Inline 口径，右缘让位见
/// [`compact_right_margin`]）。
fn compact_margin(clear_visible: bool) -> Margin {
    Margin {
        left: TEXT_BOX_MARGIN_X as i8,
        right: compact_right_margin(clear_visible) as i8,
        top: TEXT_BOX_MARGIN_Y as i8,
        bottom: TEXT_BOX_MARGIN_Y as i8,
    }
}

/// Compact 清除钮矩形：右缘 = 弹层左缘（框右缘 − [`COMPACT_POPUP_OFFSET_X`]
/// ——整钮在弹层之外可点），宽 30、上下内缩 4 沿 text_edit 口径。
fn compact_clear_button_rect(frame_rect: Rect) -> Rect {
    let popup_left = compact_popup_pos(frame_rect).x;
    Rect::from_min_max(
        pos2(
            popup_left - CLEAR_BUTTON_WIDTH,
            frame_rect.top() + CLEAR_BUTTON_INSET_Y,
        ),
        pos2(popup_left, frame_rect.bottom() - CLEAR_BUTTON_INSET_Y),
    )
}

/// Compact 弹层左上角落位：(框右缘 − [`COMPACT_POPUP_OFFSET_X`], 框顶 −
/// [`COMPACT_POPUP_OFFSET_Y`])——弹层左缘 = 框内边 1 + 指示符列 20，恰好
/// 盖住指示符整列。
fn compact_popup_pos(frame_rect: Rect) -> Pos2 {
    pos2(
        frame_rect.right() - COMPACT_POPUP_OFFSET_X,
        frame_rect.top() - COMPACT_POPUP_OFFSET_Y,
    )
}

/// Compact 指示符字形槽（12×12）：列 = [R − 1 − 列宽, R − 1]（框内边 1
/// 起算——框描边 1px，同 frame 的 `Stroke::new(1.0, …)`），槽居列左、框高
/// 内垂直居中（官方 VerticalAlignment / HorizontalAlignment 均 Center）。
fn compact_indicator_slot(frame_rect: Rect) -> Rect {
    let left = frame_rect.right() - 1.0 - COMPACT_INDICATOR_WIDTH;
    let center_y = frame_rect.center().y;
    Rect::from_min_max(
        pos2(left, center_y - COMPACT_INDICATOR_SIZE * 0.5),
        pos2(
            left + COMPACT_INDICATOR_SIZE,
            center_y + COMPACT_INDICATOR_SIZE * 0.5,
        ),
    )
}

/// Compact 指示符绘制：字形 U+EC8F 12 号、`text_secondary`，经
/// `painter_at(槽 rect)` 裁切绘制——槽宽恒 12 不随 galley 宽变，内置兜底
/// 字体链下的替换形（步进异于 12）超槽宽时裁在槽内，右边距 8 恒净（判
/// 位置不判字形）。走框所在 Ui 的 painter：框禁用随 `Ui::disable` 的
/// painter alpha 弱化（家族口径）。不注册无障碍节点（官方 Raw）。
fn paint_compact_indicator(ui: &Ui, p: &Palette, frame_rect: Rect) {
    let slot = compact_indicator_slot(frame_rect);
    if !ui.is_rect_visible(slot) {
        return;
    }
    let glyph: WidgetText =
        icons::icon_text(icons::icon::SCROLL_UP_DOWN, COMPACT_INDICATOR_SIZE).into();
    let galley = glyph.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    ui.painter_at(slot).galley(
        pos2(
            slot.center().x - galley.size().x * 0.5,
            slot.center().y - galley.size().y * 0.5,
        ),
        galley,
        p.text_secondary,
    );
}

/// 长按重复计时（按下沿记录锚 → 跨 [`SPIN_REPEAT_DELAY`] 后按
/// [`SPIN_REPEAT_RATE`] 每帧至多一发；释放沿清锚——快速点击的步进由
/// clicked() 承接，按住时长超 click 阈值不触发单击）。计时推进依赖帧
/// 循环，按住期间请求重绘（真实窗口手感载体；kittest step() 直驱不受此限）。
fn spin_hold_step(
    ui: &Ui,
    now: f64,
    hold: Option<SpinHold>,
    pointer_down: bool,
    steps: &mut usize,
) -> Option<SpinHold> {
    if !pointer_down {
        return None;
    }
    let mut h = hold.unwrap_or(SpinHold {
        start: now,
        last_step: now,
    });
    if now - h.start >= f64::from(SPIN_REPEAT_DELAY)
        && now - h.last_step >= f64::from(SPIN_REPEAT_RATE)
    {
        *steps += 1;
        h.last_step = now;
    }
    let next_in = if now - h.start < f64::from(SPIN_REPEAT_DELAY) {
        f64::from(SPIN_REPEAT_DELAY) - (now - h.start)
    } else {
        f64::from(SPIN_REPEAT_RATE) - (now - h.last_step)
    };
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_secs_f64(next_in.max(0.001)));
    Some(h)
}

/// 步进钮视觉（Inline / Compact 弹层钮共用——字形字号与上下内缩参数化）：
/// 命中格 `cell`；hover/pressed 底为上下各内缩 `inset_y` 的居中矩形
/// （Inline：格 32×32 全高、底 32×24 居中——视高 = 32−上下 4，margin 模型
/// 归一；Compact：格 36×36、底铺满整格，inset_y = 0）；None 态 / 到端点 /
/// 框禁用呈 disabled 弱化：透明底 + 前景 text_muted；框级禁用叠加
/// Ui::disable painter alpha——框架弱化家族口径，slider 同源。
#[allow(clippy::too_many_arguments)]
fn paint_spin_button(
    ui: &Ui,
    p: &Palette,
    cell: Rect,
    resp: &Response,
    available: bool,
    glyph: char,
    glyph_size: f32,
    inset_y: f32,
) {
    if !ui.is_rect_visible(cell) {
        return;
    }
    let pressed = available && resp.is_pointer_button_down_on();
    let visual = Rect::from_min_max(
        pos2(cell.left(), cell.top() + inset_y),
        pos2(cell.right(), cell.bottom() - inset_y),
    );
    if pressed {
        ui.painter()
            .rect_filled(visual, CornerRadius::same(CORNER_CONTROL), p.pressed_bg);
    } else if available && resp.hovered() {
        ui.painter()
            .rect_filled(visual, CornerRadius::same(CORNER_CONTROL), p.hover_bg);
    }
    // 前景：pressed → text_muted（官方 Tertiary「更弱」档语义收敛）；不可用
    // （None 态 / 到端点 / 框禁用——无框架 alpha 通道）→ text_muted 弱化；
    // 其余 text_secondary（官方 hover 前景不变色）。字形居中（快照内置
    // 字体链为替换形，判位置不判字形）
    let color = if pressed || !available {
        p.text_muted
    } else {
        p.text_secondary
    };
    let glyph_text: WidgetText = icons::icon_text(glyph, glyph_size).into();
    let galley = glyph_text.into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    ui.painter().galley(
        pos2(
            cell.center().x - galley.size().x * 0.5,
            cell.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
}

/// 步进钮档（官方 NumberBoxSpinButtonPlacementMode 直译收敛三档）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberBoxSpinButtonPlacement {
    /// 默认：无步进钮（官方 Hidden）
    #[default]
    Hidden,
    /// 双钮常驻框右缘（官方 Inline；上左下右、长按重复——stage2 落地）
    Inline,
    /// 弹层双钮（官方 Compact）：未聚焦时框右缘一枚上下双箭头指示符，聚焦时
    /// 弹出 50×90 弹层（两枚竖排 36×36 钮，长按重复）；开合只看焦点，点弹层
    /// 钮焦点不丢
    Compact,
}

/// 数字输入框 builder（官方属性面收敛后的可配置形态）；[`number_box`]
/// 快捷函数 = 全默认 [`NumberBox::show`] 同一实现路径。
///
/// - `range` 默认 `f64::MIN..=f64::MAX`（官方 ±max double 直译）；
///   min > max 是调用方契约（debug_assert）
/// - `small_change` 默认 1.0、`large_change` 默认 10.0（官方 idl 默认直译）
/// - `spin_button_placement` 默认 [`NumberBoxSpinButtonPlacement::Hidden`]
///   （Inline / Compact 两档可选——档位差异见模块 doc）
/// - `wrap` 默认 false（步进环绕跳端点；键入超界仍恒 clamp）
pub struct NumberBox {
    range: RangeInclusive<f64>,
    small_change: f64,
    large_change: f64,
    placement: NumberBoxSpinButtonPlacement,
    wrap: bool,
}

impl Default for NumberBox {
    fn default() -> Self {
        Self {
            range: f64::MIN..=f64::MAX,
            small_change: 1.0,
            large_change: 10.0,
            placement: NumberBoxSpinButtonPlacement::Hidden,
            wrap: false,
        }
    }
}

impl NumberBox {
    /// 全默认配置（默认值见类型 doc）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 数值范围（解析成功恒 clamp 到此区间；步进 wrap 时环绕跳端点）。
    pub fn range(mut self, range: RangeInclusive<f64>) -> Self {
        self.range = range;
        self
    }

    /// ↑/↓ 步长（默认 1.0）。
    pub fn small_change(mut self, step: f64) -> Self {
        self.small_change = step;
        self
    }

    /// PageUp/PageDown 步长（默认 10.0）。
    pub fn large_change(mut self, step: f64) -> Self {
        self.large_change = step;
        self
    }

    /// 步进钮档（默认 Hidden；Inline 双钮常驻框右缘 / Compact 聚焦弹层双钮）。
    pub fn spin_button_placement(mut self, mode: NumberBoxSpinButtonPlacement) -> Self {
        self.placement = mode;
        self
    }

    /// 步进环绕开关（默认 false）：开时步进跳端点（max→min / min→max），
    /// 键入超界仍恒 clamp 不环绕。
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// 渲染本框。
    ///
    /// # value 写入契约（调用方）
    ///
    /// 控件以 last-seen 比对判定「外部改」：每帧重写同值安全（不触发
    /// 缓冲重写）；每帧**改值**与用户键入冲突（键入中途缓冲会被重写
    /// 吞入）——程序化改值宜在控件无焦点时进行；`Some(NaN)` 未定义
    /// （NaN≠NaN 致 last-seen 恒不等、每帧缓冲重写——`None` 才是无值
    /// 语义，内部解析有 is_finite 闸不产 NaN）。
    ///
    /// 返回内层 TextEdit `Response`（信号全透传）；控件内数值变化点
    /// （失焦提交 / 步进前置写入 / 清除置 None）均 `mark_changed()`。
    pub fn show(
        self,
        ui: &mut Ui,
        value: &mut Option<f64>,
        hint: impl Into<WidgetText>,
    ) -> Response {
        let NumberBox {
            range,
            small_change,
            large_change,
            placement,
            wrap,
        } = self;
        let (min, max) = (*range.start(), *range.end());
        debug_assert!(
            min <= max,
            "number_box: range min > max 是调用方契约（官方互夹是属性状态机 \
             语义，egui 即时参数无状态可夹——坑注）"
        );
        let hint: WidgetText = hint.into();
        let hint_str = hint.text().to_owned();

        let enabled = ui.is_enabled();
        let p = palette(ui.ctx().theme());

        // id 预查：builder 不设显式 id 时 show() 内部取 ui.next_auto_id()
        // （text_edit 同法——帧首聚焦预查与各子 id 派生同一锚）
        let id = ui.next_auto_id();
        let state_id = id.with(STATE_SALT);

        // ---- 帧首：状态载入 + 外部 value 同步（last-seen 比对）----
        // 首帧默认 last_seen=None：value 有值即触发重写（缓冲初始化），
        // value=None 时缓冲本就空、同值安全
        let mut st = ui
            .ctx()
            .memory(|mem| mem.data.get_temp::<NumberBoxState>(state_id))
            .unwrap_or_default();
        if st.last_seen != *value {
            st.last_seen = *value;
            st.buffer = st.last_seen.map_or_else(String::new, format_value);
        }

        // ---- 步进钮可用性（帧首权威值——外部同步之后、本帧步进之前；Inline
        //      / Compact 两档共用一处判定，模块 doc「端点禁用」条）----
        let (up_available, down_available) =
            spin_button_availability(*value, min, max, wrap, enabled);

        // ---- 键盘步进预消费（探针 P1 定稿——模块坑注首条）----
        // 帧首聚焦预读 gate：非聚焦不消费（方向键/Page 语义还给 egui）；
        // 预消费删事件 → TextEdit 看不到（拦截不移动光标），步进量取计数
        let mut kb_steps = Steps::default();
        if enabled && ui.ctx().memory(|mem| mem.has_focus(id)) {
            ui.ctx().input_mut(|input| {
                kb_steps.small_up = input.count_and_consume_key(Modifiers::NONE, Key::ArrowUp);
                kb_steps.small_down = input.count_and_consume_key(Modifiers::NONE, Key::ArrowDown);
                kb_steps.large_up = input.count_and_consume_key(Modifiers::NONE, Key::PageUp);
                kb_steps.large_down = input.count_and_consume_key(Modifiers::NONE, Key::PageDown);
            });
        }

        // 缓冲取出为工作副本：提交/步进/清除的变更都落在这份上，函数尾
        // 统一回存状态通道
        let mut text = std::mem::take(&mut st.buffer);
        let mut value_changed = false;
        let mut stepped = false;

        // ---- 步进前置提交 + 步进（键盘路径 add 前完成——归一缓冲本帧即
        //      显示；共用路径 apply_steps，双钮路径 add 后走同一函数）----
        let cfg = StepConfig {
            min,
            max,
            wrap,
            small_change,
            large_change,
        };
        if kb_steps.total() > 0 {
            apply_steps(
                &kb_steps,
                &cfg,
                &mut text,
                value,
                &mut st.last_seen,
                &mut value_changed,
            );
            stepped = true;
        }
        let spin_inline = placement == NumberBoxSpinButtonPlacement::Inline;
        let spin_compact = placement == NumberBoxSpinButtonPlacement::Compact;
        let popup_id = id.with(POPUP_ID_SALT);

        // ---- 焦点保挂（Compact——模块 doc「焦点保挂」条）：帧首判据 =
        //      本帧有点击 ∧ 释放点落在上一帧弹层矩形内（弹层未开 / 上帧
        //      测量帧 → 矩形为空，判据自然不命中）。命中则帧首快照选区
        //      （同帧交焦会让 TextEdit 坍缩选区，复焦后回写——补强②）----
        let keep_focus = spin_compact
            && enabled
            && ui.input(|input| {
                input.pointer.any_click()
                    && input
                        .pointer
                        .interact_pos()
                        .is_some_and(|pos| st.popup_rect.is_some_and(|r| r.contains(pos)))
            });
        let selection_snapshot = if keep_focus {
            TextEditState::load(ui.ctx(), id).and_then(|t| t.cursor.char_range())
        } else {
            None
        };

        // ---- 清除按钮可见性（帧首预查——权威值判定，坑注）与分流锁存 ----
        let clear_visible = enabled && value.is_some() && ui.ctx().memory(|mem| mem.has_focus(id));
        let latch_id = id.with(CLEAR_BUTTON_LATCH_ID_SALT);
        let clear_latched = ui
            .ctx()
            .memory(|mem| mem.data.get_temp::<bool>(latch_id))
            .unwrap_or(false);

        // builder.frame 整只换框（text_edit 同源收敛档——模块 doc）；文本区
        // 让位分档：Hidden = text_edit::inner_margin（10 / 10+30），Inline =
        // inline_margin（10+72 / 10+102——margin 模型见函数 doc），Compact =
        // compact_margin（左 10、右 30 / 64——指示符列 20，清除钮可见再让 34）
        let frame = Frame {
            fill: p.input_bg,
            inner_margin: if spin_inline {
                inline_margin(clear_visible)
            } else if spin_compact {
                compact_margin(clear_visible)
            } else {
                inner_margin(clear_visible)
            },
            corner_radius: CornerRadius::same(CORNER_CONTROL),
            stroke: Stroke::new(1.0, p.border_default),
            ..Frame::default()
        };

        let mut edit = egui::TextEdit::singleline(&mut text)
            .hint_text(hint.clone())
            .frame(frame)
            // 垂直居中（单行家族底座同款——官方无居中档、贴顶 + padding
            // 补偿观感，标准 32 高下显式居中对齐官方观感；坑注归组件页。
            // 单构造同服务三档，一处加三档白得）
            .align(Align2::LEFT_CENTER)
            // 官方高 32；宽度沿用 egui text_edit_width(280) 默认，随可用宽
            // 收缩；Inline 框最小宽 INLINE_MIN_WIDTH（官方 NumberBoxMinWidth
            // ——min_size 只能抬不能压）；Compact 不设最小宽（官方 Compact
            // 态不设 InputBox.MinWidth）
            .min_size(vec2(
                if spin_inline { INLINE_MIN_WIDTH } else { 0.0 },
                TEXT_BOX_HEIGHT,
            ));
        if !enabled {
            // disabled 键入文字 text_muted（text_edit 同口径）
            edit = edit.text_color(p.text_muted);
        }

        let mut response = ui.add(edit);

        // ---- 焦点保挂：同帧复焦 + 选区回写（加完输入框后紧随其后）——
        //      交焦发生在 ui.add 内部（点击帧输入框未被 hover → egui 令其
        //      放弃焦点），此处复焦使 lost_focus / gained_focus 两沿皆无：
        //      不触发失焦提交、不触发获焦全选 ----
        if keep_focus {
            response.request_focus();
            if let Some(range) = selection_snapshot {
                let mut tstate = TextEditState::load(ui.ctx(), response.id).unwrap_or_default();
                tstate.cursor.set_char_range(Some(range));
                tstate.store(ui.ctx(), response.id);
            }
        }

        // ---- 几何：Inline 双钮命中格（32×32 全高）恒定锚定框右缘（官方
        //      SpinButtonsColumn 列保留语义——清除出现不横移）：up=[R−72,
        //      R−40]、down=[R−36, R−4]；清除钮分档矩形——Inline+可见 =
        //      [up.left−30, up.left]（清除左位专位，右缘紧贴上钮左缘），
        //      Compact = compact_clear_button_rect（右缘 = 弹层左缘，整钮在
        //      弹层之外），Hidden = text_edit 同位（右缘内缩 4）----
        let frame_rect = response.rect;
        let (up_cell, down_cell) = if spin_inline {
            let band_right = frame_rect.right() - SPIN_BUTTON_MARGIN;
            let down = Rect::from_min_max(
                pos2(band_right - SPIN_BUTTON_MIN_WIDTH, frame_rect.top()),
                pos2(band_right, frame_rect.bottom()),
            );
            let up = Rect::from_min_max(
                pos2(
                    down.left() - SPIN_BUTTON_MARGIN - SPIN_BUTTON_MIN_WIDTH,
                    frame_rect.top(),
                ),
                pos2(down.left() - SPIN_BUTTON_MARGIN, frame_rect.bottom()),
            );
            (up, down)
        } else {
            (Rect::NOTHING, Rect::NOTHING)
        };
        let button_rect = if spin_inline {
            Rect::from_min_max(
                pos2(
                    up_cell.left() - CLEAR_BUTTON_WIDTH,
                    frame_rect.top() + CLEAR_BUTTON_INSET_Y,
                ),
                pos2(up_cell.left(), frame_rect.bottom() - CLEAR_BUTTON_INSET_Y),
            )
        } else if spin_compact {
            compact_clear_button_rect(frame_rect)
        } else {
            clear_button_rect(frame_rect)
        };

        // ---- GotFocus 全选（探针 P2 定稿——模块坑注）----
        if response.gained_focus() {
            let mut tstate = TextEditState::load(ui.ctx(), response.id).unwrap_or_default();
            tstate
                .cursor
                .set_char_range(Some(CCursorRange::select_all_str(&text)));
            tstate.store(ui.ctx(), response.id);
        }

        // ---- 清除按钮点击分流（案 B 复用：锁存 gate + 点击命中区分流）----
        if clear_latched
            && response.clicked()
            && response
                .interact_pointer_pos()
                .is_some_and(|pos| button_rect.contains(pos))
        {
            if value.is_some() {
                value_changed = true;
            }
            *value = None;
            st.last_seen = None;
            text.clear();
        }

        // ---- 失焦提交（两提交点之一；Esc 豁免——探针 P3 定稿）----
        if response.lost_focus() {
            let esc_pressed = ui.input(|input| input.key_pressed(Key::Escape));
            if esc_pressed {
                // 豁免提交：缓冲回退为当前 value 格式化文本，不改 value
                // （不豁免会把已回退的缓冲再提交回去——坑注）
                text = st.last_seen.map_or_else(String::new, format_value);
            } else {
                match parse(&text) {
                    Parsed::Empty => {
                        if value.is_some() {
                            value_changed = true;
                        }
                        *value = None;
                        st.last_seen = None;
                    }
                    Parsed::Finite(v) => {
                        let clamped = v.clamp(min, max);
                        if *value != Some(clamped) {
                            value_changed = true;
                        }
                        *value = Some(clamped);
                        st.last_seen = Some(clamped);
                        text = format_value(clamped);
                    }
                    Parsed::Invalid => {
                        // 不写 value；缓冲回退（InvalidInputOverwritten）
                        text = st.last_seen.map_or_else(String::new, format_value);
                    }
                }
            }
        }

        // ---- 聚焦底边 accent 2px 下划线（text_edit 同源收敛档）----
        if response.has_focus() {
            let rect = response.rect;
            let underline = Rect::from_min_max(
                pos2(rect.left() + 1.0, rect.bottom() - FOCUS_UNDERLINE_HEIGHT),
                pos2(rect.right() - 1.0, rect.bottom()),
            );
            ui.painter()
                .rect_filled(underline, CornerRadius::same(CORNER_CONTROL), p.accent);
        }

        // ---- 清除按钮 hover 感知子节点 + 视觉（案 B 同款）----
        if clear_visible {
            let button = ui.interact(button_rect, id.with(CLEAR_BUTTON_ID_SALT), Sense::hover());
            button.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, CLEAR_BUTTON_LABEL));

            if ui.is_rect_visible(button_rect) {
                if button.hovered() {
                    ui.painter().rect_filled(
                        button_rect,
                        CornerRadius::same(CORNER_CONTROL),
                        p.hover_bg,
                    );
                }
                // 字形 U+E894 Clear 居中（text_edit 同款：快照内置字体链为
                // 替换形，判位置不判字形）
                let glyph: WidgetText =
                    icons::icon_text(icons::icon::CLEAR, CLEAR_BUTTON_GLYPH_SIZE).into();
                let galley = glyph.into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextStyle::Body,
                );
                ui.painter().galley(
                    pos2(
                        button_rect.center().x - galley.size().x * 0.5,
                        button_rect.center().y - galley.size().y * 0.5,
                    ),
                    galley,
                    p.text_secondary,
                );
            }
        }

        // ---- 指示符（Compact 档常显——不随焦点变；聚焦时被弹层整列盖住）----
        if spin_compact {
            paint_compact_indicator(ui, p, frame_rect);
        }

        // ---- Inline 双钮（stage2）：交互 + 长按重复 + 视觉 ----
        // 手绘命中区 allocate_rect Sense::CLICK 非 focusable（官方 IsTabStop
        // False 直译——不进 Tab 序）；不可用（None 态 / 到端点 / 框禁用）→
        // Sense::hover 只报位（disabled 呈现：透明底 + text_muted，无交互
        // ——点击 / 长按一并失效）。点击双钮先经 egui SurrenderFocusOn::Clicks
        // 令框失焦（次帧 blur commit——键入未提交缓冲不丢），步进本帧即作用
        // 于权威值
        if spin_inline {
            let now = ui.ctx().input(|input| input.time);
            let mut spin_steps = Steps::default();

            let up_resp = ui.interact(
                up_cell,
                id.with(SPIN_UP_ID_SALT),
                if up_available {
                    Sense::CLICK
                } else {
                    Sense::hover()
                },
            );
            up_resp.widget_info(|| {
                WidgetInfo::labeled(Role::Button, up_available, SPIN_UP_BUTTON_LABEL)
            });
            let down_resp = ui.interact(
                down_cell,
                id.with(SPIN_DOWN_ID_SALT),
                if down_available {
                    Sense::CLICK
                } else {
                    Sense::hover()
                },
            );
            down_resp.widget_info(|| {
                WidgetInfo::labeled(Role::Button, down_available, SPIN_DOWN_BUTTON_LABEL)
            });

            if up_available {
                if up_resp.clicked() {
                    spin_steps.small_up += 1;
                }
                st.hold_up = spin_hold_step(
                    ui,
                    now,
                    st.hold_up,
                    up_resp.is_pointer_button_down_on(),
                    &mut spin_steps.small_up,
                );
            } else {
                st.hold_up = None;
            }
            if down_available {
                if down_resp.clicked() {
                    spin_steps.small_down += 1;
                }
                st.hold_down = spin_hold_step(
                    ui,
                    now,
                    st.hold_down,
                    down_resp.is_pointer_button_down_on(),
                    &mut spin_steps.small_down,
                );
            } else {
                st.hold_down = None;
            }

            if spin_steps.total() > 0 {
                apply_steps(
                    &spin_steps,
                    &cfg,
                    &mut text,
                    value,
                    &mut st.last_seen,
                    &mut value_changed,
                );
                stepped = true;
            }

            paint_spin_button(
                ui,
                p,
                up_cell,
                &up_resp,
                up_available,
                icons::icon::CHEVRON_UP,
                SPIN_BUTTON_GLYPH_SIZE,
                SPIN_BUTTON_MARGIN,
            );
            paint_spin_button(
                ui,
                p,
                down_cell,
                &down_resp,
                down_available,
                icons::icon::CHEVRON_DOWN,
                SPIN_BUTTON_GLYPH_SIZE,
                SPIN_BUTTON_MARGIN,
            );
        } else if !spin_compact {
            // Hidden 档无长按载体：hold 遗留清空（状态通道按 id 持久，切档
            // 后旧 hold 不应残留计时——C12②「切档后长按不续步」依赖此面）。
            // Compact 档的长按在下方弹层内容闭包内管理（帧序在本分支之后），
            // 不在此清——勿与内联钮的长按路径互抄（命中层与焦点语义两样）
            st.hold_up = None;
            st.hold_down = None;
        }

        // ---- Compact 弹层（开 = 框有焦点——焦点唯一触发，取焦点保挂复焦
        //      之后的读数）。上一帧弹层矩形先清后写：非 Compact 档 / 弹层
        //      关着 / 测量帧恒 None——运行中切档不残留陈旧矩形，测量帧的
        //      假矩形（内部读数落在 (0,0) 起）不被焦点保挂判据误用 ----
        st.popup_rect = None;
        if spin_compact {
            let popup_open = response.has_focus();
            if popup_open {
                // 上帧弹层是否在场——须在 Popup::show 之前读：show 之后本帧
                // 已登记、恒为 Some，测量帧守卫静默失效
                let was_open_last_frame = ui.ctx().read_response(popup_id).is_some();
                let pad = COMPACT_POPUP_PADDING as i8;
                let popup = Popup::new(
                    popup_id,
                    ui.ctx().clone(),
                    PopupAnchor::Position(compact_popup_pos(frame_rect)),
                    ui.layer_id(),
                )
                .open(popup_open)
                // 关闭只来自焦点——点层内外都不关（官方弹层无「点击层外
                // 关闭」）；open(bool) 无持态，Escape 判定不改任何状态
                .close_behavior(PopupCloseBehavior::IgnoreClicks)
                // 载体整面吸收指针（模块 doc「弹层载体带 drag 位」条）——
                // 只用常量位、不带可聚焦位：带可聚焦位会建无障碍节点并进
                // Tab 链（㊵ 条带教训），F3 / F7 断言钉住
                .sense(Sense::CLICK | Sense::DRAG)
                // 弹层钮的无障碍祖先链指回框节点
                .anchor_widget(id)
                // 父子同为左上角对齐；候选只剩一个——不翻屏；无间隙
                .align(RectAlign::from_align2(Align2::LEFT_TOP))
                .align_alternatives(&[])
                .gap(0.0)
                .layout(Layout::top_down(Align::Min))
                // 家族口径：layer_bg 底 + 1px border_default + 圆角 8、无阴影
                .frame(popup_frame(p, Margin::symmetric(pad, pad)));
                st.popup_rect = popup
                    .show(|ui| {
                        // 两钮竖排 36×36、间距 4：间距全显式（官方上钮
                        // Margin 0,0,0,4——关掉 egui 默认项距）。可用钮
                        // Sense::CLICK：点击步进 + 长按重复（见模块 doc
                        // 「Compact 弹层双钮」块「弹层钮点击与长按」条）；
                        // 禁用钮降 hover-only 只报位（无障碍节点 enabled =
                        // 可用性、rest / disabled 绘制）。字形 16、底铺满
                        // 整格（inset_y = 0）
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        let size = vec2(COMPACT_SPIN_BUTTON_SIZE, COMPACT_SPIN_BUTTON_SIZE);
                        let (_, up_rect) = ui.allocate_space(size);
                        let up_resp = ui.interact(
                            up_rect,
                            id.with(POPUP_SPIN_UP_ID_SALT),
                            if up_available {
                                Sense::CLICK
                            } else {
                                Sense::hover()
                            },
                        );
                        up_resp.widget_info(|| {
                            WidgetInfo::labeled(Role::Button, up_available, SPIN_UP_BUTTON_LABEL)
                        });
                        ui.add_space(COMPACT_SPIN_BUTTON_GAP);
                        let (_, down_rect) = ui.allocate_space(size);
                        let down_resp = ui.interact(
                            down_rect,
                            id.with(POPUP_SPIN_DOWN_ID_SALT),
                            if down_available {
                                Sense::CLICK
                            } else {
                                Sense::hover()
                            },
                        );
                        down_resp.widget_info(|| {
                            WidgetInfo::labeled(
                                Role::Button,
                                down_available,
                                SPIN_DOWN_BUTTON_LABEL,
                            )
                        });

                        // 点击步进 + 长按重复（与内联钮同一套机制件：Steps +
                        // spin_hold_step + apply_steps；焦点语义不同——内联钮
                        // 走 egui 交焦路径，本路径焦点由「焦点保挂」保住，
                        // 两路勿互抄）。可用门控同内联钮：不可用钮无点击、
                        // 不长按（计时锚就地清空）
                        let now = ui.ctx().input(|input| input.time);
                        let mut spin_steps = Steps::default();
                        if up_available {
                            if up_resp.clicked() {
                                spin_steps.small_up += 1;
                            }
                            st.hold_up = spin_hold_step(
                                ui,
                                now,
                                st.hold_up,
                                up_resp.is_pointer_button_down_on(),
                                &mut spin_steps.small_up,
                            );
                        } else {
                            st.hold_up = None;
                        }
                        if down_available {
                            if down_resp.clicked() {
                                spin_steps.small_down += 1;
                            }
                            st.hold_down = spin_hold_step(
                                ui,
                                now,
                                st.hold_down,
                                down_resp.is_pointer_button_down_on(),
                                &mut spin_steps.small_down,
                            );
                        } else {
                            st.hold_down = None;
                        }
                        if spin_steps.total() > 0 {
                            apply_steps(
                                &spin_steps,
                                &cfg,
                                &mut text,
                                value,
                                &mut st.last_seen,
                                &mut value_changed,
                            );
                            stepped = true;
                        }
                        paint_spin_button(
                            ui,
                            p,
                            up_rect,
                            &up_resp,
                            up_available,
                            icons::icon::CHEVRON_UP,
                            COMPACT_SPIN_BUTTON_GLYPH_SIZE,
                            0.0,
                        );
                        paint_spin_button(
                            ui,
                            p,
                            down_rect,
                            &down_resp,
                            down_available,
                            icons::icon::CHEVRON_DOWN,
                            COMPACT_SPIN_BUTTON_GLYPH_SIZE,
                            0.0,
                        );
                    })
                    // 测量帧（开启 / 重开当帧）弹层不可见、内部矩形落在
                    // (0,0) 起——不回存
                    .filter(|_| was_open_last_frame)
                    .map(|popup| popup.response.rect);
            } else {
                // 弹层未开（无焦点）：长按计时锚清空——弹层钮路径的锚只随
                // 弹层在场维护（内容闭包不运行的帧没人清它），残留锚会让
                // 下一次按住从旧计时续跑、首延迟失效。切到非 Compact 档的
                // 清锚在上面的非 Inline 分支（C12② 面）
                st.hold_up = None;
                st.hold_down = None;
            }
        }

        // ---- 步后光标移到文本末尾（官方 MoveCaretToTextEnd——键盘与双钮
        //      共用；add 后写 TextEditState，下帧生效）----
        if stepped {
            let mut tstate = TextEditState::load(ui.ctx(), response.id).unwrap_or_default();
            tstate
                .cursor
                .set_char_range(Some(CCursorRange::one(CCursor::end_of_str(&text))));
            tstate.store(ui.ctx(), response.id);
        }

        // ---- 锁存写入（渲染收尾；按住本框期间冻结——案 B 手势锁存）----
        if !response.is_pointer_button_down_on() {
            ui.ctx()
                .memory_mut(|mem| mem.data.insert_temp(latch_id, clear_visible));
        }

        // ---- a11y role 覆写（探针 P4 定稿——模块坑注）：SpinButton 三通道
        //      保全（value=缓冲、placeholder=hint；后到覆盖 TextEdit 自报）----
        let mut info = WidgetInfo::text_edit(enabled, &text, &text, &hint_str);
        info.role = Role::SpinButton;
        response.widget_info(|| info.clone());

        // ---- 状态回存（缓冲工作副本 + last-seen）----
        st.buffer = text;
        ui.ctx()
            .memory_mut(|mem| mem.data.insert_temp(state_id, st));

        // ---- 数值变化点信号（20-api Response 契约）----
        if value_changed {
            response.mark_changed();
        }

        response
    }
}

/// 数字输入框快捷函数（Hidden 档默认形态）：数值字段最小消费面。
///
/// `None` = 无值（官方 NaN 语义直译）——文本空、步进无效、清除即 None。
/// range/步长/步进钮档/环绕开关走 [`NumberBox`] builder。
///
/// 返回内层 TextEdit `Response`（信号全透传，契约见 [`NumberBox::show`]）。
pub fn number_box(ui: &mut Ui, value: &mut Option<f64>, hint: impl Into<WidgetText>) -> Response {
    NumberBox::new().show(ui, value, hint)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B3 端点可用性纯函数七锚（50-plan §3 值前置块逐字；判定式 10-ui §9
    /// ——Inline / Compact 两档共用一处）：`spin_button_availability(value,
    /// min, max, wrap, enabled) -> (up, down)`
    #[test]
    fn b3_spin_button_availability_seven_anchors() {
        // 区间内 → 双可用
        assert_eq!(
            spin_button_availability(Some(5.0), 0.0, 10.0, false, true),
            (true, true)
        );
        // 到上端点（严格比较）→ 上钮禁
        assert_eq!(
            spin_button_availability(Some(10.0), 0.0, 10.0, false, true),
            (false, true)
        );
        // 到下端点 → 下钮禁
        assert_eq!(
            spin_button_availability(Some(0.0), 0.0, 10.0, false, true),
            (true, false)
        );
        // wrap 开 → 端点双可用
        assert_eq!(
            spin_button_availability(Some(10.0), 0.0, 10.0, true, true),
            (true, true)
        );
        // 超界同到端点
        assert_eq!(
            spin_button_availability(Some(11.0), 0.0, 10.0, false, true),
            (false, true)
        );
        // None 态 → 双禁
        assert_eq!(
            spin_button_availability(None, 0.0, 10.0, false, true),
            (false, false)
        );
        // 框禁用 → 双禁
        assert_eq!(
            spin_button_availability(Some(5.0), 0.0, 10.0, false, false),
            (false, false)
        );
    }
}
