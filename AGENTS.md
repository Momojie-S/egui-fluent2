# egui-fluent2

## 1. 项目简述

按 Fluent 2 官方规范实现的组件库。

### 1.1 文件目录树

```text
egui-fluent2/
├── Cargo.toml          # 包定义；锁 egui 0.38
├── README.md           # 快速上手：定位 / 接入 / 控件清单
├── src/
│   ├── lib.rs          # crate 入口：模块声明 + 全量 re-export（对外 API 面在这看）
│   ├── palette.rs      # 色板：DARK / LIGHT token、palette() 每帧取色、mix_colors()
│   ├── spec.rs         # 共享非颜色规格常量（圆角/字阶/间距/动效；真源 tokens.md）
│   ├── gallery.rs      # [doc(hidden)] demo 材质：gallery_ui() 窗口与快照测试共用
│   ├── style.rs        # install_styles() / apply_preference()：深浅双 Style 构造与生效
│   ├── fonts.rs        # install_fonts() / FontFallback：字体栈安装（系统字体加载 + 打包回退字体）
│   ├── icons.rs        # icon() / icon_text() / icon_label()：图标码位常量与图标文本
│   └── widgets/        # 控件集（一组件一文件；mod.rs + 各控件约 30 个，不逐一枚举——清单看 mod.rs / lib.rs re-export，规格见 docs/dev/components/）
├── examples/
│   └── demo.rs         # 全控件实机演示（cargo run --example demo）
├── docs/
│   ├── dev/            # 开发者文档
│   └── user/           # 使用者文档
└── .temp/              # 临时目录（不入库）
```

### 1.2 临时目录

一切临时需要的文件，存放到 `.temp/` 目录下（已 gitignore，不入库）。

## 2. 组件库规范

一切实现，以官方规范为准。

**非官方形态的处理方法论**（官方未定义、但使用方有要求时）：

- 实现为**可选项，默认不启用**（opt-in）——不进默认行为路径，不影响官方形态消费者的行为面
- UE / UI 一律尽量贴近官方规范；**与规范相差较大的需求，予以拒绝**（拒绝理由留档于 change 目录与组件页坑注）

UI（视觉）：

1. [Geometry in Windows 11](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/geometry) — 圆角规范：页内控件 / 顶层容器分层
2. [Typography in Windows](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography) — 字阶 ramp 与标题字重
3. [Segoe Fluent Icons 字形表](https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font) — 官方图标码位（兼容 MDL2 码位）
4. [microsoft-ui-xaml 源码](https://github.com/microsoft/microsoft-ui-xaml) — 控件主题资源的实际数值（hover/pressed 等状态色）
5. [Fluent 2 官网](https://fluent2.microsoft.design) — 设计语言总纲

UE（交互 / 体验）：

6. [Motion in Windows](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/motion) — 动效时长与缓动
7. [WinUI Gallery](https://github.com/microsoft/WinUI-Gallery) — 官方示例应用，控件实机对照（外观与交互行为）

## 3. 开发流程规范

项目改动，遵循「迭代设计 → 设计 review → 代码实现 → 代码 review → 文档更新」的开发周期。改动分级：代码和文档的决策内容走 change；其余直接修改。

两个 review 关口均由子 agent 执行，用户不参与 review。

两个 review 关口均由子 agent 执行，用户不参与 review。

### 3.1 迭代设计

在 `.temp/changes/` 下创建 `yyyy-MM-dd-xxx/` 目录（每次改动一个目录），内部
采用总分方式，用多文档写设计文档：

```text
.temp/changes/<slug>/
├── overview.md        # 总文档（必有）：状态行（阶段/轮次/终态）、背景与目标、
│                      #   非目标、方案对比（带推荐与理由）、决策表（决策/选择/理由，
│                      #   重审翻案标 🔁）、分文档索引
├── 10-ui.md           # 分：UI / 交互规格（token、控件、状态档、视觉验收点）
├── 20-api.md          # 分：接口设计（公开签名、re-export 变化、破坏性变更标注）
├── 30-spec.md         # 分：正典文档修订草案（决策级变更必填，改哪个文件哪些节）
├── 40-acceptance.md   # 分：验收标准（单测点 + demo 实机验收操作与命令）
├── 50-plan.md         # 分：实现策略（任务分解、实现顺序、任务依赖精确到签名、
│                      #   每任务验证点）
├── review-design/     # 设计 review 产物：r1.md、r2.md…（轮次不限）
└── review-code/       # 代码 review 产物：<阶段>-rN.md、overall-rN.md
```

- 分文档按需开：四个常见件不是必开清单，小改动可以只有 `overview.md` 加一个
  分文档
- `50-plan.md` 在设计 review 无阻断项后定稿；设计被打回重改则实现顺序与依赖
  作废重排

### 3.2 设计 review

发起子 agent 做**无前提** review：审查者只拿到 `.temp/changes/<目录>/` 的设计
文档本身，不带设计者的意图说明与倾向引导，自由挖掘设计中的问题。

结论分三级：Critical（阻断项，立即处理）、Important（阻断项，不处理不得进入
下一阶段）、Minor（记录，不阻断）。目标是 review 收敛到无阻断项：发现阻断项
打回 3.1 优化设计，迭代至无阻断项再进入代码实现。

review 多轮进行，每轮都是**全量**无前提 review——冷读当前版全部设计文档、自由
挖掘，不做「只核对上轮修复」的范围收窄；第 2 轮起额外带入上一轮发现清单
（`review-design/r(N-1).md`）。每轮产出 `review-design/rN.md`：本轮三级发现
清单 + 终态（仍有阻断项 → 打回 3.1；无阻断项 → 放行）。

### 3.3 代码实现

按定稿的 `50-plan.md` 分阶段派子 agent 实现。**每阶段**实现完成后，触发代码
review（机制见 3.4，阶段级），发现问题打回**该阶段的实现子 agent**修复，修完
重审；阶段收敛到无阻断项才进入下一阶段。进入新阶段时，可以换一个新的子 agent
实现。实现遵循 4.3 的测试先行分级。

### 3.4 代码 review

无前提 review（同 3.2 的机制：冷读全量、自由挖掘、三级分诊、多轮至无阻断项，
每轮产出 rN 文件），审查对象从设计文档换成代码。两个触发场景：

- **阶段级**（3.3 引用）：每阶段实现完成后审查该阶段交付；有问题打回该阶段
  实现 agent
- **整体级**：全部阶段完成后做 change 收口审查——跨阶段集成 + 对照
  `40-acceptance.md` 全量验收（`cargo test` / `cargo clippy` / demo 实机过目），
  产物 `review-code/overall-rN.md`；过了这道进入 3.5 文档更新

### 3.5 文档更新

步骤：

1. `30-spec.md` 草案正式回写正典（改哪节、改成什么，设计期已定稿）
2. 新 token / 常量进 `tokens.md`；新控件建组件页；`README.md` 索引更新
3. 派子 agent 核对回写完整性：对照 change 目录逐项检查正典是否更新到位、
   数值是否与代码一致
4. 核对通过后本 change 才算关闭；`.temp/changes/` 下该目录为过程档案，
   不入库，关闭后可清理——结论已进正典

## 4. 测试规范

### 4.1 测试基座

两套工具并用：

- **`cargo test` 单元测试**：纯逻辑（palette 计算、颜色插值、Style 构造）
- **`egui_kittest`**：UI 层测试。egui 官方测试库，与 egui 0.38 同版本。渲染
  画到内存里（不开窗口），输入（hover/点击/键盘）是构造好的事件直接塞进
  egui 的输入队列——不操作真实窗口，桌面零干扰（本机常跑占用桌面的任务，
  测试与之互不影响）

两条基座规则：

- **快照字体双基线**：字体文件零入库；基线跟实际装载的字体源走，两套基线永不混比。
  - **兜底模式（默认）**：字体固定用 egui 内置字体链（同版本字节恒定，零资产），
    比入库基线 `tests/snapshots`——CI 与所有机器的回归红线。涉及回退路径或内置
    链外字形的行为测试改用打包字体（bundled font：随程序分发、嵌在程序里的字体
    文件，即 `FontFallback` 传入的字节；生产运行时作为 Segoe 缺失时的回退字体）。
    系统字体因机器而异，确定字体源保证基准图（首次跑测试生成的参照图，存仓库）
    换机器不漂。快照测的是确定字体源下的形态：控件几何、颜色、布局全真实；内置
    字体链无 CJK 与图标字形，快照中为替换形（kittest 显式
    `.allow_missing_glyphs()`）。
  - **系统模式（显式进入）**：`FLUENT2_SNAPSHOT_FONTS=system` 才启用；测试运行时
    直接读系统盘字体文件（`C:\Windows\Fonts` 的 Segoe UI 正文/粗体、MDL2 图标、
    雅黑 Regular/Bold——雅黑 ttc 集合按 face index 直载，与程序运行时读系统字体
    同一授权场景，零字体字节进仓库），比本地基线 `tests/snapshots-local`
    （gitignore，只在本机存在）——定位是第 3 层 agent 读图的可读评审面（CJK/
    图标真实字形观感在此判）。
  - **探测静默、换基线显式**：系统模式下字体读取失败自动降级内置（探测可以静
    默），基线**必须跟着实际装载的字体源走**（换基线必须显式）——5 个字体文件
    all-or-nothing，任一缺失整跑落兜底模式比入库基线；禁止字体源与基线目录交叉
    组合。
  - **本地基线跟字体指纹绑定**：`tests/snapshots-local/FINGERPRINT` 记录 5 个字体
    文件的 SHA-256 内容指纹；Windows 更新改变字体字节后，指纹不符即测试红并给出
    重生指令（`FLUENT2_SNAPSHOT_FONTS=system UPDATE_SNAPSHOTS=1 cargo test`），
    不给静默错比；重生 = 有意改动，同 `UPDATE_SNAPSHOTS` 现役语义。
  - 机制真源：docs/dev/foundations/fonts.md「快照系统字体通道」节。
- **架构要求**：demo 的 UI 代码是独立函数，真窗口（eframe）和测试共用
  同一份——UI 与窗口壳分离

### 4.2 四层测试模型

| 层 | 谁判断 | 判断什么 |
|---|---|---|
| 1 断言 | 机器自动 | token 值（有名字的设计决策值：颜色、字号、间距、时长）、规格值（控件尺寸：开关 40×20、行高 34px）、控件状态（点击后 on）、控件角色 |
| 2 快照回归 | 机器像素对比 | 渲染图与基准图逐像素比对，防未来无意漂移；有意改视觉时 `UPDATE_SNAPSHOTS=true` 重生成基准 |
| 3 agent 读图 | 子 agent 读渲染图 | 语义判断：像不像 Win11 原生、焦点环是否醒目、hover 与选中两态是否区分得开、深浅主题文字对比度、图标是否显示为豆腐块；判断标准写在 `40-acceptance.md` |
| 4 人验收 | 用户 | 最终观感拍板、动画节奏（截图截不出手感） |

三层、四层用的图就是测试管线产出的内存渲染图，不另开真 GUI；agent 判断
不了的条目升级给人。

### 4.3 测试先行分级

按改动性质分级适用，不搞一刀切：

- **新控件、新公开接口**：断言先行——token 值与规格值先写成断言，跑一遍确认
  失败（红），再实现到通过（绿）
- **纯逻辑改动**：照走断言先行，成本低
- **调参 / 观感类改动**（token 微调、间距手感）：不要求断言先行，实现后更新
  快照基准，由第 3 层 agent 读图把关

改动的归类写在 change 目录的 `overview.md` 或 `50-plan.md`；实现子 agent 按
类执行，代码 review（3.4）按类核对。

### 4.4 测试的编写与执行

**时点**：

- 3.1：`40-acceptance.md` 写验收标准——测试的源稿（自然语言，还不执行）
- 3.3：每阶段开工**第一步**，实现子 agent 先写断言测试，跑红，再实现到绿；
  测试与实现是同一个子 agent 的先后动作，不另派人
- 3.3 绿后：同一子 agent 生成/更新快照基准
- 3.4：只核对不新写——测试提交是否在实现提交之前、标准是否条条有着落

**验收标准的质量要求**：每条必须**可转写**——要么唯一对应一条断言（数字、
状态明确），要么明确标注归 agent 读图或人验收；写不出验证动作的标准是空话，
设计 review（3.2）打回。每条标注四层归属（断言 / 快照 / 读图 / 人验收），
3.4 逐条对账。

**值前置，写法后置**：

- 数字断言（token 值、规格值）在 `50-plan.md` 对应任务里**直接给出断言代码
  块**（值从 tokens.md / 组件页逐字复制），实现子 agent 照建测试文件跑红——值是决策，
  前置；防转写抄错数
- 行为/驱动类测试（kittest 怎么驱动控件、点击序列、多帧推进）3.3 现写——
  写法是劳动，后置

**红的验证**：跑出红不算数，要**正确地失败**——失败原因必须是功能缺失；
测试报错是假红（先修测试），直接通过说明测的是已有行为（改测试）。

**绿的验证**：整个测试套件全过才算绿，不只跑新测试；跑出的无关失败也要
如实报告。

**修 bug**：先写能复现 bug 的失败测试，再修到绿——禁止无测试修 bug。

## 5. 文档规范

文档只描述当前设计：不写「当前是什么、准备做什么、何时裁定」这类过程与
历史信息——历史归 git 记录，过程归 change 目录，文档更新即覆盖，不追加
变更记录。change 目录（`.temp/`）是过程档案，不受此限。

### 5.1 文档结构（docs/dev 拆分后）

```text
docs/dev/
├── README.md          # 索引 + 定位与非目标 + 两条铁律 + 官方参考表
├── foundations/       # 跨组件基础规范
│   ├── tokens.md      # 全部 token 与常量的唯一数值源
│   ├── style.md       # Style 槽位映射 + 几何 + 字阶
│   └── fonts.md       # 字体栈安装顺序与规则
└── components/        # 每组件（或一族）一页
    ├── button.md
    └── ...
```

`docs/user/` 为使用者文档（接入指南等），与开发文档分开。

### 5.2 数值的单一真源

数值分三层，各有唯一住处，其余地方只引用名字：

| 层 | 例子 | 住处 |
|---|---|---|
| 颜色 token（随主题变） | accent、hover_bg | `palette.rs` 的 Palette（深浅各一份）+ `tokens.md` |
| 共享几何/动效常量（不随主题变） | 圆角 4/8、按下位移 1px、淡入 0.08s、焦点环 1.5px | 单份共享常量模块 + `tokens.md` |
| 控件专有规格 | 开关 40×20、行高 34px | 控件代码旁具名常量 + 所属组件页 |

组件页、测试断言引用名字或从真源逐字复制；两处各写一份数值即违规。

### 5.3 组件页模板

每个组件一页，统一五项：

1. **用途**：一句话，什么场景用
2. **规格**：几何、状态档、动效
3. **使用的 token 与常量**：只写名字
4. **坑注**：实测教训（现象 + 根因 + 解法）
5. **验收标准**：change 的 `40-acceptance.md` 从这里转写
