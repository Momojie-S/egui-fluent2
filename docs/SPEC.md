# egui-fluent2 规格（SPEC）

> 本文档是本库的唯一设计依据，自包含。决策级变更（token 值、控件规格、装链顺序）
> 须先改本文再动代码。token 表即实现验收标准。
>
> 来源：从 rust-switchhosts `docs/ui-style.md` §8（v0.5 Fluent 2 定稿，用户逐项
> 拍板 + 三轮实机审计修订）提炼通用部分而来，2026-11-16。

## 1. 定位与范围

- Fluent 2（Windows 11 / WinUI 3）的**自用子集**：只实现自己用得上的 token、
  Style 映射与控件；不对标微软官方全集（官方实现是 WinUI 3 / Fluent UI Web，
  均无 Rust 版，egui 生态亦无成熟第三方 Fluent 2 库）
- 深色为默认主题，浅色可切换；`System` 偏好由 egui 内建跟随机制承担
- 不做：Mica/Acrylic 材质（egui 无背景模糊能力，硬做成本高且可读性差）、
  窗口圆角、阴影层级（深色下阴影几乎不可见，层级 = 色块差 + 1px 描边）

## 2. 接入三连（setup 阶段，避免首帧闪烁）

```rust
install_fonts(ctx, &FontFallback { regular, bold }); // Segoe/MDL2 加载，兜底字节调用方打包
install_styles(ctx);                                 // 深浅各装一份完整 Style
apply_preference(ctx, pref);                         // 按偏好生效（System 跟随 OS）
```

两条铁律：

1. 手绘位取色一律每帧 `palette(ctx.theme())`，禁止启动时缓存 `Theme`——
   `System` 偏好下 OS 深浅切换后缓存色与 egui Style 脱钩
2. 字体安装只用 `add_font`（按名幂等追加），禁止 `set_fonts`（整体替换语义，
   会抹掉生态已装字体——包括图标字体）

## 3. token 表（深 / 浅）

| 字段 | 深色 | 浅色 | 语义 |
|---|---|---|---|
| `window_bg` | `#17181A` | `#F6F7F8` | 窗口底（哑光） |
| `panel_bg` | `#1D1F22` | `#FFFFFF` | 面板/卡片底 |
| `input_bg` | `#131416` | `#FFFFFF` | 下沉层（输入框/滚动条） |
| `hover_bg` | `#26282C` | `#ECEEF0` | 悬停档 |
| `pressed_bg` | `#2C2F33` | `#E2E4E8` | 按下档（hover 深一档） |
| `selected_bg` | `#1B3345` | `#DDEBF8` | 选中淡底（accent 叠 panel 的定值） |
| `border_default` | `#2C2F33` | `#E1E3E6` | 常规描边 |
| `border_focus` | `#3A3D42` | `#C9CDD3` | 按下态描边 |
| `border_strong` | `#3A3D42` | `#D0D3D8` | 分隔线/缩进线 |
| `text_primary` | `#E8EAED` | `#24292F` | 正文 |
| `text_secondary` | `#9AA0A6` | `#57606A` | 次要文字 |
| `text_muted` | `#5F6368` | `#6E7781` | 占位/空态弱化文字 |
| `accent` | `#0078D4` | `#005FB8` | Win11 系统强调蓝 |
| `accent_fg` | `#FFFFFF` | `#FFFFFF` | accent 底反白文字 |
| `success` | `#3FB950` | `#1A7F37` | 成功/启用 |
| `warning` | `#D29922` | `#9A6700` | 警告 |
| `danger` | `#F85149` | `#CF222E` | 错误/删除 |
| `danger_press` | `#C42B1C` | `#C42B1C` | 标题栏 ✕ hover 红（深浅同值） |
| `faint_bg` | `#1A1C1F` | `#F0F1F3` | 徽章/斑马纹 faint 底 |
| `code_bg` | `#1A1C1F` | `#F0F1F3` | 代码底 |

## 4. Style 槽位映射要点

- **增量构造**：基于 `Style::default()` + 基线 `Visuals::dark()/light()` 逐槽覆盖，
  禁止白手 new——保住 egui 0.37 新增槽位（`ImeComposition` 中文组合串配色、
  `text_edit_bg_color`、`disabled_alpha`、`weak_text_alpha`）
- 槽位对照：window/panel/input → `visuals.{window_fill,panel_fill,extreme_bg_color}`
  （+ `text_edit_bg_color = Some(input_bg)`）；选中 → `visuals.selection`
  （bg=selected_bg，stroke=accent——TextEdit 聚焦描边走此槽）；hover/pressed →
  `widgets.hovered/active`；展开态 `widgets.open = widgets.hovered.clone()`
  （不设会回退 egui 默认灰）；warning/danger → `warn_fg_color`/`error_fg_color`
- 几何：控件圆角 4px、窗口/菜单 8px 双档；间距 4px 网格（button_padding
  (12,6)、item_spacing (8,8)、interact_size.y 28）
- 字阶（FontId.size = 逻辑像素）：Heading 16（`ui-bold` 命名族）、Body=Button 14、
  Small 12、Monospace 13
- `interaction.selectable_labels = false`（chrome 文字不带 I-beam 编辑光标；
  内容区按需 `Label::selectable(true)`）

## 5. 控件规格

交互状态档总则：任何可交互控件 hover 必须有可见反馈、pressed 比 hover 再深一档
（`is_pointer_button_down_on()` 判定优先于 hovered）；自绘控件 `has_focus()` 画
1.5px accent 焦点环（`Sense::click` 自带 FOCUSABLE）。

| 控件 | 规格 |
|---|---|
| `filled_button` | 复刻 Button 尺寸（button_padding + Button 字阶）；hover 提亮 10%、pressed 压暗 12%+下移 1px、disabled 混底压暗 45% |
| `icon_button` | 26×26；hover 0.08s 淡入底（Fluent Bare-Minimum Fade 83ms 取整）、pressed 下移 1px；tooltip 必填 |
| `flat_text_button` | 文字 + pad(6,4)；整块命中；hover 淡入 + pressed 下移 |
| `caption_button_at` | 绝对坐标 `allocate_rect`（不推进光标，调用方补 add_space）；按下档优先判定；close 位 hover 反白文字 |
| `toggle_switch` | 40×20 胶囊 + 12px 圆钮，0.12s 滑动动画；on=accent / off=border_focus；off 态 hover 加深 14% 黑（两主题同向——不能用 hover_bg，深色下它比 rest 更暗会抵消） |
| `seg_control` | 连体容器：1px 描边 + hover_bg 底座，段间 2px，active=accent 丸（内缩 2px），段内距 8×2，容器总高 28；命中=容器一次 allocate 手动分段 `ui.interact`（id `.with(i)`）；无图标段 glyph=None |
| `fixed_list_row` | 34px 全宽、圆角 6、左缘内缩 10、图标 13px；hover=hover_bg；选中=selected_bg + 左缘 3px accent 竖条（上下留 4px） |
| `badge` | faint 底 + 1px 描边 + 圆角 4 + pad(6,2)，11px 次要色 |
| `card_frame` | panel 底 + 1px 描边 + 圆角 8 + 内距 12；内容常需 `set_min_width` 定宽 |
| `show_modal` | `egui::Modal` + 内容 `set_min_width`/`set_max_width` 双夹——Modal 是 Area，只设 min 会被首帧默认 600 宽锁死；id 必须逐帧稳定（`Id::unique` 确定性哈希） |
| `rtl_row` | `right_to_left(Align::TOP)` 钉死——参数是 cross_align（垂直对齐），传 Center 会让行漂到剩余可用高度正中 |
| `paint_focus_ring` | 1.5px accent Inside 描边；所有自绘控件收尾必调 |

## 6. 字体与图标装链（顺序钉死，勿改）

1. 正文 `segoeui.ttf` → Proportional **Highest**
2. 标题 `segoeuib.ttf` → 命名族 `ui-bold` **Highest**（Heading 字阶绑定此族）；
   缺失回落 `FontFallback.bold`，族名不变（正文/标题成对整体回落，防混搭观感）
3. 图标 `segmdl2.ttf` → Proportional **Lowest**（链尾）——兜底字体（如 Inter）与
   egui 内置兜底字体在 E700–E8FF 区间均 0 字形（本机 cmap 实测），MDL2 仍是图标
   码位第一命中；Inter 含 E145（Material 码位）但不在该区间，链尾不会抢先

- 图标字符一律以 Proportional 族渲染（`icon_text`/`icon_label`），**禁止**放进
  `ui-bold` 等命名字体族——命名族不含 MDL2，会走系统字体 discover 路径重演污染
- 图标字体缺失 → 图标位 tofu，调用方按钮位应提供文字降级路径
- 中文由 eframe `system_fonts`（fontique）系统兜底（消费方开启该 feature）
- 常用码位见 `src/icons.rs`（依据 Microsoft Learn MDL2 字形表 + 本机 cmap 实测；
  月亮 = E708 QuietHours，E971 是 ChevronUpMed 上箭头）

## 7. 版本与发布

- 锁定 egui 0.37（与消费项目同版本 unify；升级 egui 是决策级变更，先改本文）
- 发布走 tag（`v0.1.0` 起）；消费项目以 `branch = "main"` 依赖 + Cargo.lock 锁 rev
- 新控件准入：消费项目里手写满一个真实用例 → 提炼进来（带坑注），不预造
