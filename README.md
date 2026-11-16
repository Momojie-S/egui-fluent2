# egui-fluent2

自用 Fluent 2（Windows 11 / WinUI 3 原生设计语言）主题与控件子集，实现于 egui 0.37。

从 rust-switchhosts R3–R5 三轮实机打磨的手绘控件提炼而来；不追求覆盖 Fluent 2 全集，
只沉淀自己用得上的部分。目标：应用一眼可辨「Win11 原生应用」。

## 定位

- **非通用库**：API 稳定性只对自己项目负责；控件集随消费项目需求增长，够用即停
- **自绘优先**：egui 原生 `Button` 显式 `.fill()` 会覆盖全局状态档（hover/pressed
  永远无反馈），`Button::frame(false)` 零反馈——本库控件统一实现 Fluent 交互
  状态档：hover 必须可见、pressed 比 hover 深一档、键盘焦点画 accent 焦点环
- **Windows 语义**：字体（Segoe UI / Segoe MDL2 Assets）与图标码位是 Windows 专属；
  缺失时退化到兜底字体链，观感降级但可编译可用

## 接入

```toml
[dependencies]
egui-fluent2 = { git = "https://github.com/Momojie-S/egui-fluent2", branch = "main" }
```

```rust
use egui_fluent2::*;

// setup 阶段（eframe AppCreator 内）三连，避免首帧闪烁：
install_fonts(&cc.egui_ctx, &FontFallback {
    regular: Some(include_bytes!("assets/Inter-Regular.ttf")),
    bold: Some(include_bytes!("assets/Inter-SemiBold.ttf")),
});
install_styles(&cc.egui_ctx);
apply_preference(&cc.egui_ctx, ThemePreference::Dark);

// 每帧手绘位取色（铁律：每帧取，禁止缓存 Theme）：
let p = palette(ctx.theme());
```

两条铁律（详见 crate 文档）：手绘色每帧经 `palette(ctx.theme())` 取；字体安装只
用 `add_font`，禁止 `set_fonts`。

## 控件清单

| 函数 | 说明 |
|---|---|
| `filled_button` | 实底按钮（primary/danger），hover 提亮/pressed 压暗+下移 |
| `icon_button` | 26×26 行内图标钮，hover 0.08s 淡入，必带 tooltip |
| `flat_text_button` | 扁平文本钮（设置行/次级动作），整块命中 |
| `caption_button_at` | 标题栏 caption 钮（绝对坐标命中，close hover 红） |
| `toggle_switch` | 40×20 开关，0.12s 滑动动画，on=accent |
| `seg_control` | 分段选择器（连体容器，active=accent 丸） |
| `fixed_list_row` | 34px 固定列表行，选中=淡 accent 底+左缘 3px 条（Win11 ListView） |
| `badge` | 胶囊小徽章（faint 底+描边） |
| `card_frame` | Win11 设置卡片容器（panel 底+1px 描边+圆角 8） |
| `paint_focus_ring` | 键盘焦点环（自绘控件收尾必调） |
| `show_modal` | 居中 Modal + 内容宽度 min/max 双夹（防 Area 默认 600 宽锁死） |
| `rtl_row` | 右到左一行式布局（cross_align=TOP 钉死，防垂直居中漂移） |
| `palette` / `DARK` / `LIGHT` / `mix_colors` | 深浅色板与插值 |
| `install_styles` / `apply_preference` | 深浅双 Style 装配与偏好生效 |
| `install_fonts` / `FontFallback` | Segoe/MDL2 运行时加载 + 打包兜底 |
| `icon::*` / `icon_text` / `icon_label` | MDL2 码位常量与图标文本 |

跑 `cargo run --example demo` 看全部控件的实机渲染（深浅快切在窗口右上）。

## 规格文档

[docs/SPEC.md](docs/SPEC.md) 是唯一规格依据：token 表（深/浅 hex）、Style 槽位
映射要点、控件规格、字体装链规则。**token 表即实现验收标准**；改规格先改文档留痕。

## 迭代工作流（消费方视角）

- 改库 → 新仓 commit + push → 消费项目 `cargo update -p egui-fluent2`
- 消费项目活跃开发期可临时把依赖切到 `path = "../egui-fluent2"` 加速迭代，
  **该临时改动不提交**
- 版本发布走 tag（`v0.1.0` 起）；消费项目 Cargo.lock 锁定 rev 保证可复现
