# combo_box（含 combo_item）

## 用途

单值下拉选择：关闭态按钮（当前选中 + ChevronDown 箭头，无选中显示
placeholder）→ 点击展开列表弹层 → 点项选择即关。轻量单值选择首选；
项数 <5 官方建议考虑 radio（单选）。Editable 可编辑形态独立成件
`editable_combo_box`（本页不收其规格，见 editable-combo-box.md）；
TypeAhead 输入定位、Ctrl+点击取消选择、Header 未实现。

## 规格

- 关闭态：高 32（`COMBO_HEIGHT`）、最小宽 64、底 `input_bg`、边框 1px
  `border_default`、圆角 `CORNER_CONTROL`(4)、内容 padding 左 12/上 5/
  下 7/右 0；文本 `text_primary`、placeholder `text_secondary`、disabled
  `text_muted`；hover 底 `hover_bg`、pressed 底 `pressed_bg`（pressed
  前景退 `text_secondary`）；按下无位移（官方无此规格，勿套家族 1px 位移）
- 箭头列：列宽 38、glyph `CHEVRON_DOWN`（E70D）12px 右距 14、色
  `text_secondary`（disabled `text_muted`）
- 聚焦：`paint_focus_ring`（家族先例；官方 2px 外扩圆角 7 复合高亮层 +
  本体 pill 的差异见坑注）；展开期间本体底部两内角直角（官方
  KeepInteriorCornersSquare 直译，弹层侧全圆角不变）
- 弹层：底 `layer_bg`、边框 1px `border_default`、圆角 `CORNER_WINDOW`(8)、
  内容 margin 上 4 下 4（`COMBO_CONTENT_MARGIN`）、无阴影；宽度至少与
  锚件同宽（下限 `COMBO_POPUP_MIN_WIDTH`=80）、内容可撑宽（预算最长项
  自然宽，超限下帧放大）、上限窗宽；高度上限
  `COMBO_MAX_DROPDOWN_HEIGHT`=504 滚动；gap 0
- 关闭语义：项点选择即关；点弹层空白/沟不关不选择（CloseOnClickOutside）；
  Escape 关；多 ComboBox 同窗互斥（Memory 态一次只开一个）
- combo_item：padding 11,5,11,7 + margin 5,2（沟 5）+ 圆角 3、自然高
  28（padding 纵和 12 + 行高 16）；文本 `text_primary`、pressed/selected
  +pressed `text_secondary`、disabled `text_muted`；底色档——hover
  `hover_bg`、pressed `pressed_bg`、selected `hover_bg`（与 hover 同刷）、
  selected+hover `pressed_bg`、selected+pressed `hover_bg`（hover/pressed
  判定优先于 selected 底，官方镜像表）；**选中 pill**：左缘 accent 竖条
  16×3 圆角 1.5、selected 恒显、pressed 压缩至 10（0.625 倍、167ms、
  KeySpline (0,0,0,1)）；键盘焦点 `paint_focus_ring`；命中区 = item 本体
- 键盘：方向键移动焦点不提交（egui Menu kind 内建）；Enter（及 Space）
  选择焦点项并关

## 使用的 token 与常量

token：`input_bg`、`border_default`、`text_primary`、`text_secondary`、
`text_muted`、`hover_bg`、`pressed_bg`、`accent`、`layer_bg`、
`CORNER_CONTROL`、`CORNER_WINDOW`；共享常量 `FOCUS_RING_WIDTH`（本体与
item 焦点环消费，家族组件页同列）。

组件专有常量（住 src/widgets/combo_box.rs 旁，十七个）：`COMBO_HEIGHT`、
`COMBO_MIN_WIDTH`、`COMBO_PADDING`、`COMBO_ARROW_COLUMN_WIDTH`、
`COMBO_ARROW_GLYPH_SIZE`、`COMBO_ARROW_MARGIN_RIGHT`、
`COMBO_POPUP_MIN_WIDTH`、`COMBO_MAX_DROPDOWN_HEIGHT`、
`COMBO_CONTENT_MARGIN`、`COMBO_ITEM_PADDING`、`COMBO_ITEM_MARGIN`、
`COMBO_ITEM_CORNER`、`COMBO_PILL_HEIGHT`、`COMBO_PILL_WIDTH`、
`COMBO_PILL_CORNER`、`COMBO_PILL_PRESSED_SCALE`、
`COMBO_PILL_SCALE_ANIM_SECS`。icons 增 `CHEVRON_DOWN`（E70D）。

## 坑注

- 关闭态底色官方为半透明白叠加系（ControlFillColorDefault dark #0FFFFFFF，
  「亮于底」方向），本库取 `input_bg` 实色（与 text_edit 输入控件族同底
  32 同高）——方向与官方相反，取舍理由：输入控件族统一；hover/pressed
  官方 ControlFill Secondary/Tertiary 同理收敛家族 `hover_bg`/`pressed_bg`；
  pressed 前景档官方退 `TextFillColorSecondary`（本库跟进 `text_secondary`）；
  placeholder 的 Pressed 档官方退 Tertiary——本库不随动，恒 `text_secondary`
  （次要档坑注，与箭头 FocusedPressed 同性质）
- 边框官方 Rest/PointerOver 为 ControlElevationBorderBrush（3px 顶部渐变
  elevation 边），本库以 `border_default` 实色承担（pressed/disabled 官方
  本就退 ControlStrokeColorDefault——弹层边框同性质收敛先例，见 popup.md）
- 聚焦视觉官方为 2px 外扩焦点环（圆角 7）+ 本体左侧 accent pill 的复合
  高亮层，本库走家族 `paint_focus_ring`（1.5px Outside）且本体 pill 不做
  ——列表内选中 pill 才是选中语义载体；FocusedPressed 箭头色官方
  SystemControl 系无静态实值，本库维持 `text_secondary` 不做变档
- 选中档官方为 Subtle 淡底 + 左缘 accent pill（主模板）；文件内紫底白字
  （#FF4617B4）为 WinUI 2 legacy fallback，主模板不消费——勿误引
- item 高官方无定值（padding 纵和 12 + 文本行高算式），本库断言钉
  内置字体环境算式实测 28；关闭态按下无位移（官方模板实读）
- 关闭态文本纵向偏上 ≈2px 为预期形态：官方 padding 上 5/下 7 按官方
  行高 ≈20 恰满 32 高（5+20+7=32），本库内置字体行高 16 → 5+16+7=28
  靠 min 尺寸顶到 32——直译 padding 维持，勿按 bug 修
- pill 压缩动画（pressed 167ms ScaleY 0.625）为本库第二个帧驱动动画
  （key_spline 复用 progress 先例）；快照不拍 pressed 帧（动画态无静态
  意义），断言层兜底；释放瞬回（松开即回全高，无反向动画）是本库取舍
  ——官方松开有 storyboard 反向压缩，不做
- `alternatives` 传可重迭代源（数组/切片）：`impl IntoIterator` 按值
  迭代器（如 `vec.into_iter()`）首帧耗尽，弹层开着第二帧起内容空
  （内容闭包逐帧执行——egui 自家 ComboBox 同坑）
- 弹层宽度官方合成语义 max(ComboBox 宽, 80)、上限窗宽——egui 侧以
  builder `.width(max(锚件宽, 80))` 定宽 + 内容 `set_min_width(
  ui.available_width().max(最长项文本宽 + 34))` 承担；裸 `set_min_width`
  下限模式不成立——Area 无 default_width 时回退 600 宽默认值，内容拉伸
  下弹层恒撑满与锚宽无关（实测教训）；egui 自家 ComboBox 的撑宽靠
  Label widget 贡献 galley 宽，本库 item 手绘路径以预算最长项顶 min_rect
  承担撑宽（item 内构不同构，builder 两行同构而已）；menu_flyout 的
  固定宽模式不适配
- item 文本 wrap 钉 Extend（单行不折行）——长项由弹层撑宽容纳，超窗宽
  上限后裁剪（官方同构）
- combo_item 面向纵向列表容器设计：横向 Ui 下前后 add_space 翻转为横向
  间距、本体宽 = 行内剩余宽（快照 disabled 行载体即此用法，色档判读
  无碍）
- 打开时官方把焦点设置到选中项并滚入；egui Menu kind 首焦点
  语义为第一项——「初始焦点=选中项」未做，方向键可达选中项
- Escape 关层后焦点不回本体：官方 Escape 关闭并回焦 ComboBox；egui
  close_popup 路径无焦点回置——方向键进层后 Escape，焦点落点悬空（键盘
  导航起点丢失），行为不另做（家族弹层亦无焦点回置先例）
- Enter 提交是 egui 白得：聚焦 `Sense::click` 控件在 Enter/Space 帧得
  合成点击 → `clicked()` 真 → 选择即关同路径自动覆盖
  （MenuState::handle_keyboard 本身无 Enter 处理）——零编排补件
- Ctrl+点击已选中项取消选择（官方空选交互）未实现——selected 为
  Option 可表达空选，交互面后置
- 键盘提交 egui 白得面含 Space（聚焦 Sense::click 控件 Enter/Space 帧均得
  合成点击）——官方设计页只写 Enter，但官方实现 open 态 Space 显式
  fall-through 进 Enter 提交：行为与官方一致、非语义扩展；关闭态键盘
  差异：官方纯 Up/Down 原位改选、F4/Alt+Down 开层、
  open 态 Tab 关层，本库关闭态方向键走 egui 焦点链不改选、F4/Alt+Down/
  Tab 无对应动作——不另做
- 项多超出 `COMBO_MAX_DROPDOWN_HEIGHT` 时弹层出 egui 默认滚动条（家族尚无
  Fluent 化滚动条规格）
- item 沟 5 / 圆角 3 与 menu_item 沟 4 / 圆角 4 是两家族值（ComboBoxItem
  与 MenuFlyoutItem 官方即不同），勿混用
- 关闭态本体以手绘 + 整行 interact 落地（非 Frame::show）——Frame::show
  后再 interact 产生双交互节点（hover 拆双、a11y 面冗余）；视觉参数照本页
  规格逐项等效，menu_item 手绘为家族先例
- pill 只应出现在选中项：多画类缺陷（如 pill 画进全部 item）断言层测不出
  （a11y rect 不含 pill）、快照首生成即固化——唯读图判据「以 pill 有无
  辨析」能拦

## 验收标准

- **断言**：开合（层内容存在性通道 + Escape 双帧推进）；选择（点 item 更新
  `*selected` 且层关——层关探针 = 未选中项名缺席，选中项与按钮同名恒在场）；
  多实例互斥（甲乙横排层外安全位）；选中档 a11y `toggled()` 通道；placeholder
  通道（None 态 label = hint 文本、选中后换选中 label）；规格值（关闭态高 32/
  宽 ≥64 sanity bound；弹层外宽 == 锚件宽**双向精确**容差 0.5——item 本体 +
  沟 10 + stroke 2 反推，乙场景钉下限 80；item 高 28、项距 4）；pill 动画常量
  （0.625/0.167——动画帧不拍快照）；Enter 提交白得；全套绿门槛
- **快照**：13 张（dark closed-rest/-hover/-focus/-pressed/-disabled/open/
  item-hover/item-selected/item-hover-selected/item-focused/rich + light
  closed-rest/open）裸跑绿；rich 与 open 两态图不恒等属预期（label/pill/
  disabled 项/版式差异在档）
- **agent 读图**：13 张逐张——rest/hover 底色与边框、焦点环、pressed 换色 +
  文本退档、disabled `text_muted`、弹层与窗底层级差（浮 panel 辨析弱留意防
  误报）、8 圆角 + 本体底部两内角直角、内容 margin 上下 4、item hover 淡底
  （与 selected 同刷——以 pill 有无辨析防误报）、选中 pill 左缘竖条、
  selected+hover 进一档（Subtle 递进型）、item 焦点环、item 沟 5、无阴影、深浅对比；箭头判
  位置不判字形
- **人验收**：demo 实机开合/选择/键盘（方向键+Enter+Escape）/互斥/pill 呈现
  与按压手感/动画节奏
- 权威全文：change `40-acceptance.md`（.temp 过程档案，清理后以本节为准）
