# 字体栈安装（顺序钉死，勿改）

1. 正文 `segoeui.ttf` → Proportional **Highest**
2. 标题 `segoeuib.ttf` → 命名族 `ui-bold` **Highest**（Heading 字阶绑定此族）；
   缺失回落 `FontFallback.bold`，族名不变（正文/标题成对整体回落，防混搭观感）
3. 图标 `segmdl2.ttf` → Proportional **Lowest**（链尾）——回退字体（如 Inter）与
   egui 内置回退字体在 E700–E8FF 区间均 0 字形（本机 cmap 实测），MDL2 仍是图标
   码位第一命中；Inter 含 E145（Material 码位）但不在该区间，链尾不会抢先

- 图标字符一律以 Proportional 族渲染（`icon_text`/`icon_label`），**禁止**放进
  `ui-bold` 等命名字体族——命名族不含 MDL2，会走系统字体 discover 路径重演污染
- 图标字体缺失 → 图标位 tofu，调用方按钮位应提供文字降级路径
- 中文由 eframe `system_fonts`（fontique）系统回退（消费方开启该 feature）
- 常用码位见 `src/icons.rs`（依据 Microsoft Learn 图标码位表，官方参考-4——
  MDL2 专页已下架，现指 Segoe Fluent Icons 表，E700–E8FF 码位兼容——+ 本机
  cmap 实测；月亮 = E708 QuietHours，E971 是 ChevronUpMed 上箭头）
- **码位声明段外条目口径注（迭代㉕）**：`ATTENTION`(EA38) /
  `INFORMATIONAL_ICON`(F13F) / `REVEAL`(E052) 三码位超出现役声明段
  E700–E9FF（E052 = U+E052 在段**之前**，EA38/F13F 在段**之后**）——均
  Segoe Fluent Icons 表实条目（RedEye / Attention / Informational 官方
  直译），本机 segmdl2.ttf cmap 三码位实测在案（2026-11-20）；快照内置
  字体链无该字形恒替换形（判位置不判字形，生产侧真字形）

## 快照系统字体通道（tests/common，仅测试面）

生产字体栈走上文的 install_fonts / eframe system_fonts；快照测试的双基线字体通
道独立于两者，机制如下：

- **模式进入**：环境变量 `FLUENT2_SNAPSHOT_FONTS`——未设/`builtin` = 兜底模式
  （egui 内置字体链 + 入库基线 `tests/snapshots`）；`system` = 系统模式；其他值
  拒绝启动。
- **系统模式字体集**（`C:\Windows\Fonts`，5 文件 all-or-nothing，任一读取失败整
  跑降级兜底模式）：`segoeui.ttf`（Proportional Highest）、`segoeuib.ttf`
  （ui-bold 族 Highest）、`segmdl2.ttf`（Proportional Lowest 链尾）、`msyh.ttc`
  face 0（Proportional Lowest）、`msyhbd.ttc` face 0（ui-bold 族 Lowest）。
  雅黑按 ttc face index 直载（egui `FontData.index` 原生支持 TrueType
  Collection），无抽取无缓存。
- **链序**（装载顺序即 Lowest 项先后，图标恒链尾家规照守；加载名口径）：
  `Proportional = [ui-body, Ubuntu-Light, egui-icons, yahei-regular, mdl2-icons]`；
  `ui-bold = [ui-bold(segoeuib), yahei-bold]`（ui-bold 是命名族、无跨族回退，粗
  体 CJK 必须显式挂 yahei-bold）。
- **基线路由**：基线跟实际装载的字体源——内置 → `tests/snapshots`（入库红线）；
  系统 → `tests/snapshots-local`（gitignore 本机评审面）。两目录快照同名镜像。
- **指纹绑定**：5 文件内容 SHA-256（名称+长度分帧连哈）存
  `tests/snapshots-local/FINGERPRINT`；不符即红并提示重生
  （`FLUENT2_SNAPSHOT_FONTS=system UPDATE_SNAPSHOTS=1 cargo test`）。
- **读图口径（第 3 层）**：系统模式渲染图中 CJK 与图标为真实字形，按 WinUI
  Gallery 实机观感判读（字形本身可判）；兜底模式维持替换形口径（判位置不判字
  形）。组件页坑注中「替换形不判字形」条目在系统模式下一并解锁为可判，逐页随
  组件迭代换文。
- **已知断言红（系统模式当前态）**：系统模式全量跑存在 12 处预期内断言红——
  内置字体度量/替换形宽度编码为绝对值断言（info_bar ×2、card 角采样、combo_box
  项高、command_bar 跨 harness 取数、popup 容器宽、segmented 项高、teaching_tip
  ×5），属预期内行为差异非回归；断言红线以兜底模式（入库基线全绿）为准。断言
  改造归后续 change。
- 生产面不受影响：install_fonts / FontFallback / eframe system_fonts 语义原样。
