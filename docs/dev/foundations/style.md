# Style 槽位映射与全局规范

## 交互状态档总则

任何可交互控件 hover 必须有可见反馈、pressed 相对 hover **明确可辨
且更进一档**（`is_pointer_button_down_on()` 判定优先于 hovered）。
「进一档」方向按系分型：**Subtle 系**（hover_bg/pressed_bg 等 panel
基色上的白/黑叠加递进档）随主题升档——dark 下 pressed 更亮、light
下字面更深（settings_card / menu_item / flat_text_button /
icon_button 等 Subtle 底件现役形态；standard_button /
drop_down_button 走 control_fill 专槽、dark 下 pressed 反向走深——
`control_fill_pressed` `#242629` < hover `#303134`，不属本型勿按
「dark 更亮」读法判，见第四型对照）；
**实体底色卡系**（card_hover/card_pressed，qfw 卡锚 a21/a8）按压
下沉——pressed 字面更深（dark 下比 hover 暗、比 rest 略深，按下
沉降感）。两型互为对照声明，禁止按单读法互改对方档位。第三型——
**前景 α 阶递减系**（breadcrumb_bar inline 项 hover/pressed
前景，官方 TextFill 系语义）：无底块、前景逐档向背景色收敛（dark
逐档变暗 / light 逐档变浅，两主题同型反向「接近背景」）；与底块各
型并立。第四型——**accent opacity 阶梯系**（check_box /
radio_button / toggle_switch / segmented / slider / filled_button /
content_dialog / toggle_button / pill_button / primary_icon_button 等 accent 交互面）：
底 = 不定底向 accent（或传入 fill）色插值的 opacity 阶梯
（`ACCENT_HOVER_OPACITY` 0.9 / `ACCENT_PRESSED_OPACITY` 0.8 单源
——数值真源住 tokens.md「accent 交互档」节，本型只承载方向
判读）；pressed 两型方向随主题反向——**dark 下 pressed 比 hover
深、light 下比 hover 浅**（官方 AccentFillColor Secondary/Tertiary
画刷 Opacity 阶梯语义直译；light pressed 变浅 = 官方阶梯语义
非偏离——accent-overhaul 批裁定）。四型互为对照声明，判读各随
各型勿互串。自绘控件
`has_focus()` 画 `FOCUS_RING_WIDTH` px accent 焦点环（**Outside
描边**——Inside 在 accent 等实底控件上不可见；`Sense::click` 自带
FOCUSABLE）。

例外——文本类控件（text_edit）三条：① 无 hover 档（官方 hover 态全同色）；
② 无 pressed 档（官方模板无按压视觉）；③ 聚焦反馈为底边 accent 下划线，
不画焦点环（官方聚焦厚度 1,1,1,2 口径）。

## Style 槽位映射

- **增量构造**：基于 `Style::default()` + 基线 `Visuals::dark()/light()` 逐槽覆盖，
  禁止白手 new——保住 egui 0.38 的内建槽位（`ImeComposition` 中文组合串配色、
  `text_edit_bg_color`、`disabled_alpha`、`weak_text_alpha`、`code: CodeVisuals`）
- 槽位对照：window/panel/input → `visuals.{window_fill,panel_fill,extreme_bg_color}`
  （+ `text_edit_bg_color = Some(input_bg)`）；选中 → `visuals.selection`
  （bg=accent，stroke=1px accent_fg 作选中文本色——原 bg=selected_bg、
  stroke=accent 自 text-edit 迭代起替换；`selected_bg` 因此暂零消费，
  list-row 落地前勿清；egui theme 的 Active 边框也读
  selection.stroke，text_edit 经 builder.frame 绕开，本槽只承担选中文本色）；
  光标 → `text_cursor.stroke`（1px accent；WinUI 无 caret 级主题资源，取
  accent 为 Win11 惯例）；hint/弱化文字 → `weak_text_color`
  （= text_secondary）；hover/pressed →
  `widgets.hovered/active`；展开态 `widgets.open = widgets.hovered.clone()`
  （不设会回退 egui 默认灰）；warning/danger → `warn_fg_color`/`error_fg_color`；
  弹层阴影 → `popup_shadow = NONE`（本库层级=色块差+描边；egui 默认弹层
  阴影清零，弹层勿加回阴影）；杂项底色 → `faint_bg_color`（= faint_bg）；
  代码底 → `code.bg_color`（= code_bg，`CodeVisuals` 的唯一本库映射字段，
  其余字面保持 egui 缺省：stroke NONE / text_color None / corner_radius 1 /
  margin 2,2,-1,-1）；窗口轮廓 → `window_stroke`（1px border_default）+
  `window_corner_radius`/`menu_corner_radius`（8 = CORNER_WINDOW）；链接 →
  `hyperlink_color`（= accent）；非交互区 → `widgets.noninteractive`
  （fg_stroke = text_primary 1px 正文、bg_stroke = border_strong 1px 分隔线/
  缩进线）；静置态 → `widgets.inactive`（weak_bg_fill/bg_fill = panel_bg、
  bg_stroke = border_default 1px、fg_stroke = text_primary 1px、圆角 4——
  hovered/active 同角）

## 滚动样式

- `spacing.scroll.fade.strength = 0.0`：官方滚动容器无边缘渐晕面
  （内容延伸由滚动条本身指示）——egui 内建 fade 清零（全局通道唯一，
  scroll_viewer 基建接管该值；迭代㊵）。
- `spacing.scroll.kinetic` 保留 egui 内建默认（decay 0.5s / stop 0.5pt /
  rubber band）——拖内容/触控板惯性通道；非官方 InteractionTracker
  复刻（参数系不同行为域一致，scroll-viewer.md 坑注申报）。
- `spacing.scroll` 其余槽位不配（内建滚动条由 scroll_viewer 统一关闭
  ——`AlwaysHidden`；未迁移使用点过渡态跑 floating 预设，迁移批收口）。

## 几何

控件圆角 `CORNER_CONTROL`、窗口/菜单圆角 `CORNER_WINDOW`（官方参考-1）；间距
4px 网格（button_padding——全局 Style 槽位 (12,6)，per-widget 钮内距常量
`BUTTON_PADDING`、item_spacing (`ITEM_SPACING_X`, `ITEM_SPACING_Y`)、
interact_size.y `INTERACT_HEIGHT`）。常量清单与值见 tokens.md「共享几何 /
动效常量」节。

## 字阶

官方 Typography ramp 九档（官方序，值与常量名见 tokens.md 字阶行；封装
函数族 `label_*` 见 typography.md）：Caption `FONT_SIZE_SMALL`(12) /
Body=Button `FONT_SIZE_BODY`(14) / Body Strong（同 Body 号，Semibold→
`ui-bold` 槽映射）/ Body Large `FONT_SIZE_BODY_LARGE`(18) / Body Large
Strong（同上粗档）/ Subtitle `FONT_SIZE_SUBTITLE`(20——原
`FONT_SIZE_TITLE` 正名改名，破坏性申报见 README) / Title
`FONT_SIZE_TITLE`(28——正名重立) / Title Large `FONT_SIZE_TITLE_LARGE`(40) /
Display `FONT_SIZE_DISPLAY`(68，Strong 系全档 Semibold→ui-bold 命名族)。
非 ramp 档：Heading `FONT_SIZE_HEADING`（16，`ui-bold` 命名族）/ Monospace
`FONT_SIZE_MONO`(13)。行高 ramp 不进常量面（坑注见 typography.md）。

## 全局交互设置

`interaction.selectable_labels = false`（chrome 文字不带 I-beam 编辑光标；
内容区按需 `Label::selectable(true)`）。

`interaction.tooltip_delay = 0.8`（tooltip 首显延迟——官方默认系统档
直译：SPI_GETMOUSEHOVERTIME 默认 400ms ×2；egui 内建默认 0.5s；波及
全部 tooltip 链，含调用方残余的 `on_hover_text`）。
