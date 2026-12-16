# egui-fluent2 开发文档

> 本目录是本库的唯一设计依据。决策级变更（token 值、控件规格、字体栈安装
> 顺序）须先改文档再动代码。token 表即实现验收标准。

## 索引

- [foundations/tokens.md](foundations/tokens.md) — token 表（全库唯一数值源）
- [foundations/style.md](foundations/style.md) — Style 槽位映射、几何、字阶、交互状态档总则
- [foundations/fonts.md](foundations/fonts.md) — 字体栈安装顺序与规则
- [foundations/scroll-viewer.md](foundations/scroll-viewer.md) — Fluent 滚动视图（滚动条三段视觉与三态显隐、全库滚动面规格真源）
- [components/](components/) — 每组件一页

## 定位与范围

- Fluent 2（Windows 11 / WinUI 3）的**自用子集**：只实现自己用得上的 token、
  Style 映射与控件；不对标微软官方全集（官方实现是 WinUI 3 / Fluent UI Web，
  均无 Rust 版，egui 生态亦无成熟第三方 Fluent 2 库）
- 深色为默认主题，浅色可切换；`System` 偏好由 egui 内建跟随机制承担
- 不做：Mica/Acrylic 材质（egui 无背景模糊能力，硬做成本高且可读性差）、
  窗口圆角、阴影层级（深色下阴影几乎不可见，层级 = 色块差 + 1px 描边）

## 接入三连（setup 阶段，避免首帧闪烁）

```rust
install_fonts(ctx, &FontFallback { regular, bold }); // Segoe/MDL2 加载，打包字节调用方提供
install_styles(ctx);                                 // 深浅各装一份完整 Style
apply_preference(ctx, pref);                         // 按偏好生效（System 跟随 OS）
```

## 两条铁律（违反即 bug）

1. 手绘位取色一律每帧 `palette(ctx.theme())`，禁止启动时缓存 `Theme`——
   `System` 偏好下 OS 深浅切换后缓存色与 egui Style 脱钩
2. 字体安装只用 `add_font`（按名幂等追加），禁止 `set_fonts`（整体替换语义，
   会抹掉生态已装字体——包括图标字体）

## 版本与发布

- 锁定 egui 0.38（与消费项目同版本 unify；升级 egui 是决策级变更，先改文档）
- 发布走 tag（`v0.1.0` 起）；消费项目以 `branch = "main"` 依赖 + Cargo.lock 锁 rev

## 官方参考

> 官方文档是数值出处与查阅入口，不是本库验收标准；冲突以本库文档为准。
> 链接失效只修本表；其他文档就地指引写「官方参考-N」，不带 URL。

| # | 资源 | 查什么 | 对应 |
|---|---|---|---|
| 1 | [Geometry in Windows 11](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/geometry) | 圆角双档：页内控件 4px / 顶层容器（窗口/浮出/对话框）8px | foundations/style.md |
| 2 | [Typography in Windows](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography) | 字阶 ramp（Caption 12 / Body 14 / Subtitle 20 / Title 28）、标题 Semibold、最小字号 12px | foundations/style.md |
| 3 | [Motion in Windows](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/motion) | 动效时长与缓动表（Bare Minimum 淡入 83ms Linear、Direct 167/250/333ms） | components/ |
| 4 | [Segoe Fluent Icons 字形表](https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font) | 官方图标码位（MDL2 专页已下架，此表 E700–E8FF 区间兼容 MDL2 码位） | foundations/fonts.md |
| 5 | [microsoft-ui-xaml 源码](https://github.com/microsoft/microsoft-ui-xaml) | WinUI 3 控件真实主题资源值（hover/pressed 等实际 hex 无官方汇总表，此为最接近的源） | foundations/tokens.md |
| 6 | [WinUI Gallery](https://github.com/microsoft/WinUI-Gallery) | 官方示例应用，控件实机对照 | 验收参照 |
| 7 | [Fluent 2 官网](https://fluent2.microsoft.design) | 设计语言总纲（色彩/排版/动效理念） | 本页定位 |

Microsoft Learn 域内 URL 有迁移史（motion-timing-easing 独立页已并入 motion
页、MDL2 字形表专页已下架），链接失效时优先在同域找新路径。
