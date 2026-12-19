//! 快照双基线机制宿主（tests 侧共享模块）。
//!
//! 模块树惯例：tests/ 顶层各测试文件 `mod common;` 引入；本目录无 main.rs，
//! cargo 不将其当独立测试目标编译（10-mechanics 开篇口径）。
//!
//! 阶段交付（50-plan）：S1 模式判定与基线路由；S2 字体指纹；S3 系统字体装载
//! 接线（探测装载 + 链序插装 + `snapshot_opts` 初始化点串联指纹校验，本文件
//! 现状含三者）。
//!
//! 不变量（10-mechanics §1）：兜底模式零系统字体读取——不探测、不读盘、
//! 不装字体，现役 `cargo test` 形态逐字节不变。

use std::io;
use std::path::Path;
use std::sync::{Arc, OnceLock};

use egui::{Context, FontData, FontFamily, FontInsert, FontPriority, InsertFontFamily};
use sha2::{Digest, Sha256};

/// 快照字体模式环境变量名（双基线唯一切换开关，10-mechanics §1）。
pub const ENV_FLUENT2_SNAPSHOT_FONTS: &str = "FLUENT2_SNAPSHOT_FONTS";

/// 请求模式：环境变量表达的用户意图。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontMode {
    /// 未设 / `"builtin"`——兜底模式 = 现役形态原样。
    Builtin,
    /// `"system"`——系统模式。
    System,
}

/// 实际装载的字体源。基线跟它走，不跟请求模式走（10-mechanics §5.1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontSource {
    /// egui 内置字体链 → 入库基线 `tests/snapshots`（CI 与所有机器的回归红线）。
    Builtin,
    /// 系统字体装载 → 本地基线 `tests/snapshots-local`（gitignore 评审面）。
    System,
}

/// 5 个字体文件的标签。五变体顺序 = `FONT_FILES` 表序 = 指纹帧序（r1-M12）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontLabel {
    /// `segoeui.ttf` 正文。
    Body,
    /// `segoeuib.ttf` 标题粗体。
    Bold,
    /// `segmdl2.ttf` 图标。
    Icons,
    /// `msyh.ttc` 雅黑 Regular。
    YaheiRegular,
    /// `msyhbd.ttc` 雅黑 Bold。
    YaheiBold,
}

/// 模式解析纯函数：ENV 原始值 → 模式（单测直接喂参数，不碰环境变量，
/// 免 `env::set_var` 的 unsafe 块——r1-M1 口径）。
///
/// 未设 / `"builtin"` → 兜底；`"system"` → 系统；其他任意值 panic——
/// 防拼错静默落默认的假绿（10-mechanics §1）。
pub fn mode_of(raw: Option<&str>) -> FontMode {
    match raw {
        None | Some("builtin") => FontMode::Builtin,
        Some("system") => FontMode::System,
        Some(other) => panic!(
            "{ENV_FLUENT2_SNAPSHOT_FONTS} 非法值 {other:?}（合法值：未设 / \"builtin\" / \"system\"）"
        ),
    }
}

/// 读 ENV 原始值。非 UTF-8 值经 `to_string_lossy` 变形后进未知值分支 → panic
/// （任意未知值不静默落默认）。
///
/// 边界声明（s1-r1 Minor-3）：非 UTF-8 值路径无进程级单测——`env_raw` 私有且
/// 需真实进程 env（edition 2024 下 `env::set_var` 为 unsafe），变形值落未知值
/// 域已被 A1 未知值 panic 断言的覆盖域间接包含；进程级集成覆盖归 S3 系统模式
/// 实跑（50-plan S3 验证点）。
fn env_raw() -> Option<String> {
    std::env::var_os(ENV_FLUENT2_SNAPSHOT_FONTS).map(|v| v.to_string_lossy().into_owned())
}

/// 请求模式：进程内解析一次（`OnceLock` 包 `mode_of`；每个测试二进制各自
/// 解析——环境变量进程内恒定，无中途变体，10-mechanics §1）。
pub fn mode() -> FontMode {
    static MODE: OnceLock<FontMode> = OnceLock::new();
    *MODE.get_or_init(|| mode_of(env_raw().as_deref()))
}

/// 探测 all-or-nothing 纯函数：全部 Ok → `System`；任一 Err → 整跑降级
/// `Builtin`（决策 D2——禁止部分装载：「Segoe 有而雅黑缺」的半套像素与哪套
/// 基线都不合）。生产路径喂真实读盘结果，单测喂构造的缺失项（A2）。
pub fn resolve(results: &[(FontLabel, io::Result<Vec<u8>>)]) -> FontSource {
    if results.iter().all(|(_, read)| read.is_ok()) {
        FontSource::System
    } else {
        FontSource::Builtin
    }
}

/// 实际装载的字体源：进程内一次（OnceLock 读数 accessor——A4/A5 skip 判定
/// 与 `render_with` 分岔用，r1-I1）。
///
/// 兜底模式零系统字体读取（短路，不触探测）；系统模式走 [`system_fonts`]
/// 探测装载——任一文件读取失败整跑降级 `Builtin`（探测静默、换基线必须
/// 显式，10-mechanics §2.1）。
pub fn resolved() -> FontSource {
    static SOURCE: OnceLock<FontSource> = OnceLock::new();
    *SOURCE.get_or_init(|| match mode() {
        FontMode::Builtin => FontSource::Builtin,
        FontMode::System => system_fonts().0,
    })
}

// ── S2 字体指纹（50-plan S2 / 10-mechanics §4 / 决策 D5、D6）──────────────

/// 本地基线目录（gitignore 评审面）：与 `.gitignore` 的 `/tests/snapshots-local/`
/// 行、`route` 的 System 侧路由值同源（决策 D9）。
pub const LOCAL_BASELINE_DIR: &str = "tests/snapshots-local";

/// 指纹文件住址：单行 64 hex（10-mechanics §4.2）；住 `LOCAL_BASELINE_DIR` 内。
/// S3 起 [`snapshot_opts`] 初始化点消费（`verify_fingerprint` 落点）。
pub const FINGERPRINT_FILE: &str = "tests/snapshots-local/FINGERPRINT";

/// `UPDATE_SNAPSHOTS` 环境变量名（与 kittest 同名同通道）。
const ENV_UPDATE_SNAPSHOTS: &str = "UPDATE_SNAPSHOTS";

/// 快照更新模式：与 kittest 内部 `Mode`（egui_kittest-0.38.1/src/snapshot.rs
/// :383-387）同义的三态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateMode {
    /// 比对模式（缺基线红 + 给更新指令）。
    Test,
    /// 失败项重生（kittest `UPDATE_SNAPSHOTS` 开语义）。
    UpdateFailing,
    /// 全量重生（`force` 语义）。
    UpdateAll,
}

/// 更新模式解析纯函数：ENV 原始值 → 更新模式，与 kittest `Mode::from_env`
/// （egui_kittest-0.38.1/src/snapshot.rs:390-403）逐值同语义：未设 / `"false"` /
/// `"0"` / `"no"` / `"off"` → `Test`；`"true"` / `"1"` / `"yes"` / `"on"` →
/// `UpdateFailing`；`"force"` → `UpdateAll`；其余值 panic（未知值不归入关闭集
/// ——与 kittest 同一家规，大小写敏感）。单测直接喂参数，不碰环境变量
/// （r1-M1 口径）。
pub fn parse_update_mode(raw: Option<&str>) -> UpdateMode {
    match raw {
        None => UpdateMode::Test,
        Some("false" | "0" | "no" | "off") => UpdateMode::Test,
        Some("true" | "1" | "yes" | "on") => UpdateMode::UpdateFailing,
        Some("force") => UpdateMode::UpdateAll,
        Some(other) => panic!("Unsupported value for UPDATE_SNAPSHOTS: {other:?}"),
    }
}

/// 读 `UPDATE_SNAPSHOTS` 环境变量包一层（生产调用点把它注入 `verify_fingerprint`
/// ——更新模式经参数注入保持纯函数可测，r1-M2 口径）。
///
/// 非 UTF-8 值：`env::var` 返回 Err（NotUnicode）→ `ok()` 折叠为 None → `Test`
/// ——与 kittest 同款 `env::var` 的 Err→Test 语义逐字对齐（kittest 对未设与非
/// UTF-8 同落 Test）。S2 无进程级真实 env 测试，覆盖归 S3 系统模式集成实跑。
///
/// S3 起生产消费面 = [`snapshot_opts`] 初始化点（注入 [`verify_fingerprint`]）。
pub fn update_snapshots_mode() -> UpdateMode {
    parse_update_mode(std::env::var(ENV_UPDATE_SNAPSHOTS).ok().as_deref())
}

/// 字体标签 → 磁盘文件名：以 [`FONT_FILES`（S3 公开表）](FONT_FILES) 为单一
/// 来源反查（帧名变化 = 指纹方案变化，走 change 不走重生——10-mechanics
/// §4.1）。
fn file_name_of(label: FontLabel) -> &'static str {
    FONT_FILES
        .iter()
        .find_map(|(l, file)| (*l == label).then_some(*file))
        // 数组类型 `[(FontLabel, &str); 5]` 不静态钉死变体覆盖（可重复可缺）
        // ——覆盖性由本运行时 expect 兜底（s3-r1 Minor-3a 措辞收紧）。
        .expect("FONT_FILES 覆盖全部 FontLabel 变体（运行时兜底）")
}

/// 字体指纹纯函数（决策 D5）：按输入顺序对「文件名 UTF-8 字节 ⊕ 字节长度
/// u64 LE ⊕ 文件字节」逐文件连哈（SHA-256），输出 64 hex 小写。
///
/// - 分帧（名称 + 长度前缀）防「不同文件拼接出同字节流」歧义；
/// - 顺序参与哈希——生产调用点必须按 `FONT_FILES` 帧序（Body → Bold → Icons →
///   YaheiRegular → YaheiBold，r1-M12）喂入；
/// - 雅黑哈希 ttc 整文件字节（face index 是钉死的常量，不进哈希——变了等于换
///   方案，走 change；10-mechanics §4.1）。
///
/// 单测只喂变体 + 构造字节（A3；值前置断言不触真实字体）。
pub fn fingerprint(fonts: &[(FontLabel, &[u8])]) -> String {
    let mut hasher = Sha256::new();
    for (label, bytes) in fonts {
        hasher.update(file_name_of(*label).as_bytes());
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(bytes);
    }
    to_hex(&hasher.finalize())
}

/// 摘要字节 → 64 hex 小写字符串（std-only，不引 hex 依赖）。
fn to_hex(digest: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// 指纹守卫（决策 D6 + r1-M2）：不符/缺失的处置随注入的更新模式分岔——
///
/// - 指纹匹配 → 放行（任何 `UpdateMode`），不写盘；
/// - 不符/缺失 + `UpdateMode::Test` → panic：文案含当前指纹、存储指纹（或
///   「缺失」）、重生指令全文与根因说明（本地基线与当前系统字体不一致）——
///   本地基线是像素评审面，Test 模式静默错比被硬失败挡住（「探测可以静默，
///   换基线必须显式」的指纹侧形态，与 kittest「缺基线=红+给更新指令」同一
///   体验）；
/// - 不符/缺失 + `UpdateFailing` / `UpdateAll` → 重写指纹文件为当前值后放行
///   （基线本体由 kittest 的 update 语义刷新；父目录不存在时先建——首生跑
///   `tests/snapshots-local/` 可能尚未存在）。
///
/// 更新模式经参数注入（生产调用点传 [`update_snapshots_mode`]），函数本身不碰
/// 环境变量——tmpdir 注入 + 模式注入即可单测（A3 守卫四条）。
///
/// 校验放行后的「当前模式 + 指纹前 8 位」溯源 println 在 S3 的 `snapshot_opts`
/// 初始化点输出（模式在该作用域才在册；10-mechanics §4.2）。
pub fn verify_fingerprint(fp: &str, fingerprint_file: &Path, updates: UpdateMode) {
    let stored = std::fs::read_to_string(fingerprint_file)
        .ok()
        .map(|text| text.trim().to_string());
    match stored {
        Some(text) if text == fp => {}
        stored => match updates {
            UpdateMode::Test => panic!(
                "快照字体指纹不符：本地基线与当前系统字体不一致（系统字体比上次生成基线时已变化）。\n当前指纹：{fp}\n存储指纹：{}\n重生本地基线：FLUENT2_SNAPSHOT_FONTS=system UPDATE_SNAPSHOTS=1 cargo test",
                stored.as_deref().unwrap_or("缺失"),
            ),
            UpdateMode::UpdateFailing | UpdateMode::UpdateAll => {
                if let Some(parent) = fingerprint_file.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(fingerprint_file, fp).unwrap_or_else(|e| {
                    panic!("重写指纹文件 {} 失败：{e}", fingerprint_file.display())
                });
                println!(
                    "[snapshot-fonts] 指纹不符已重写 {}（当前指纹前 8 位 {}），基线随 UPDATE_SNAPSHOTS 重生",
                    fingerprint_file.display(),
                    &fp[..8],
                );
            }
        },
    }
}

// ── S3 系统字体装载（50-plan S3 / 10-mechanics §2-§3 / 决策 D2、D3、D7）──────

/// 系统字体目录（与 `src/fonts.rs` `read_system_font` 同一路径口径，
/// 10-mechanics §2.1；非 Windows 平台读取全失败 → 探测自然降级 Builtin）。
const WINDOWS_FONTS_DIR: &str = r"C:\Windows\Fonts";

/// 系统字体文件表（label ↔ `C:\Windows\Fonts\` 相对名）：探测、装载、指纹
/// 三面共用的单一来源；五元素顺序 = 指纹帧序（r1-M12），钉死。
pub const FONT_FILES: [(FontLabel, &str); 5] = [
    (FontLabel::Body, "segoeui.ttf"),
    (FontLabel::Bold, "segoeuib.ttf"),
    (FontLabel::Icons, "segmdl2.ttf"),
    (FontLabel::YaheiRegular, "msyh.ttc"),
    (FontLabel::YaheiBold, "msyhbd.ttc"),
];

/// 雅黑 ttc face 序号（决策 D3：egui `FontData::from_blob` 原生支持 ttcf
/// 取 face，不抽取不缓存；face 0 =「Microsoft YaHei」惯例主 face，CJK 字形面
/// 与「YaHei UI」等同、仅 UI 度量微差，变体差异由指纹钉死——换变体只动
/// 这一处，10-mechanics §3）。
pub const YAHEI_FACE_INDEX: u32 = 0;

/// 系统字体字节缓存（5 文件整跑 all-or-nothing 的成功态字节；OnceLock 装载
/// 一次，同一测试二进制内全部 harness 共享、指纹哈希复用——10-mechanics
/// §2.1；38.8 MB 常驻已评估接受）。探测降级时缺读文件为空 `Arc` 占位，
/// 零消费（装载被 `resolved() == System` 门禁挡住）。
pub struct SystemBlobs {
    /// `segoeui.ttf` 正文。
    pub body: Arc<Vec<u8>>,
    /// `segoeuib.ttf` 标题粗体。
    pub bold: Arc<Vec<u8>>,
    /// `segmdl2.ttf` 图标。
    pub icons: Arc<Vec<u8>>,
    /// `msyh.ttc` 雅黑 Regular（ttc 整文件，face 取 [`YAHEI_FACE_INDEX`]）。
    pub yahei_regular: Arc<Vec<u8>>,
    /// `msyhbd.ttc` 雅黑 Bold。
    pub yahei_bold: Arc<Vec<u8>>,
}

impl SystemBlobs {
    /// 按标签取字节切片（指纹帧序由调用方按 [`FONT_FILES`] 表序组织）。
    fn slice(&self, label: FontLabel) -> &[u8] {
        match label {
            FontLabel::Body => &self.body,
            FontLabel::Bold => &self.bold,
            FontLabel::Icons => &self.icons,
            FontLabel::YaheiRegular => &self.yahei_regular,
            FontLabel::YaheiBold => &self.yahei_bold,
        }
    }
}

/// 系统字体探测装载（进程内一次）：读 [`FONT_FILES`] 五文件 → [`resolve`]
/// （all-or-nothing）。任一文件读取失败 → 整跑降级 `Builtin` + println 一行
/// 提示（探测静默不 panic、不中断，但基线跟着降级走，绝不混比——决策 D2）；
/// 成功则五份字节驻 OnceLock。
///
/// 仅 `mode() == System` 路径可达（[`resolved`] / [`context_setup`] /
/// [`snapshot_opts`] 的 System 分支）——兜底模式零系统字体读取不变量
/// （10-mechanics §1）由调用侧门禁保证。
fn system_fonts() -> &'static (FontSource, SystemBlobs) {
    static FONTS: OnceLock<(FontSource, SystemBlobs)> = OnceLock::new();
    FONTS.get_or_init(|| {
        let reads: Vec<(FontLabel, io::Result<Vec<u8>>)> = FONT_FILES
            .iter()
            .map(|(label, file)| {
                (
                    *label,
                    std::fs::read(Path::new(WINDOWS_FONTS_DIR).join(file)),
                )
            })
            .collect();
        let source = resolve(&reads);
        if source == FontSource::Builtin {
            println!(
                "[snapshot-fonts] 请求 system 但系统字体探测失败（任一文件缺失即整跑降级）：\
                 resolved=Builtin，零字体插装、基线落 tests/snapshots（探测可以静默，\
                 换基线必须显式）"
            );
        }
        let blob = |reads: &[(FontLabel, io::Result<Vec<u8>>)], label: FontLabel| {
            match reads.iter().find(|(l, _)| *l == label) {
                Some((_, Ok(bytes))) => Arc::new(bytes.clone()),
                // 降级占位：Builtin 下零消费。
                _ => Arc::new(Vec::new()),
            }
        };
        (
            source,
            SystemBlobs {
                body: blob(&reads, FontLabel::Body),
                bold: blob(&reads, FontLabel::Bold),
                icons: blob(&reads, FontLabel::Icons),
                yahei_regular: blob(&reads, FontLabel::YaheiRegular),
                yahei_bold: blob(&reads, FontLabel::YaheiBold),
            },
        )
    })
}

/// 测试侧 context setup（S4 快照驱动面换装落点，10-mechanics §2.2）：
/// [`egui_fluent2::install_styles`] 恒定生效；系统字体插装仅在
/// `resolved() == System` 时进行（探测降级与兜底模式一律零插装——「连 Segoe
/// 也不装」，基线跟实际像素的字体源走）。
///
/// 不复用 `src/fonts.rs::install_fonts`（决策 D7）：粒度不符（生产是正文/粗体
/// 成对回落 + 图标独立，此处要 5 文件整跑 all-or-nothing）、生产 OnceLock 与
/// 打包兜底语义不适用；仅复用 [`egui_fluent2::BOLD_FAMILY`] 族名常量保 Heading
/// 字阶绑定不断。
pub fn context_setup(ctx: &egui::Context) {
    egui_fluent2::install_styles(ctx);
    if resolved() == FontSource::System {
        install_system_fonts(ctx, &system_fonts().1);
    }
}

/// 系统字体插装（`add_font` 按名幂等；只用 `add_font` 不 `set_fonts`——crate
/// 级铁律）。链序镜像正典链规 + 雅黑扩位（10-mechanics §2.3 表；顺序即 Lowest
/// 项的先后，「图标恒链尾」家规照守）：
///
/// 1. `yahei-regular` → Proportional **Lowest**（CJK 扩位，落在 egui-icons 之后）
/// 2. `yahei-bold` → ui-bold 命名族 **Lowest**（粗体 CJK 承接——命名族无跨族
///    回退，不挂则粗体 CJK 仍是替换形，决策 D4）
/// 3. `ui-body` → Proportional **Highest**（拉丁/符号第一命中，Win11 原生观感）
/// 4. `ui-bold`（segoeuib.ttf）→ ui-bold 命名族 **Highest**（Heading 字阶绑定不断）
/// 5. `mdl2-icons` → Proportional **Lowest**（图标恒链尾：雅黑无 E700–E8FF 段，
///    共享码位 MDL2 赢）
///
/// 最终链（egui 内置 Proportional 基链 = `["Ubuntu-Light", "egui-icons"]`）：
/// `Proportional = [ui-body, Ubuntu-Light, egui-icons, yahei-regular, mdl2-icons]`、
/// `ui-bold = [ui-bold(segoeuib), yahei-bold]`。
fn install_system_fonts(ctx: &Context, blobs: &SystemBlobs) {
    let proportional = |priority: FontPriority| InsertFontFamily {
        family: FontFamily::Proportional,
        priority,
    };
    let bold_family = |priority: FontPriority| InsertFontFamily {
        family: FontFamily::Name(egui_fluent2::BOLD_FAMILY.into()),
        priority,
    };

    ctx.add_font(FontInsert::new(
        "yahei-regular",
        FontData::from_blob(blobs.yahei_regular.clone(), YAHEI_FACE_INDEX),
        vec![proportional(FontPriority::Lowest)],
    ));
    ctx.add_font(FontInsert::new(
        "yahei-bold",
        FontData::from_blob(blobs.yahei_bold.clone(), YAHEI_FACE_INDEX),
        vec![bold_family(FontPriority::Lowest)],
    ));
    ctx.add_font(FontInsert::new(
        "ui-body",
        FontData::from_blob(blobs.body.clone(), 0),
        vec![proportional(FontPriority::Highest)],
    ));
    ctx.add_font(FontInsert::new(
        egui_fluent2::BOLD_FAMILY,
        FontData::from_blob(blobs.bold.clone(), 0),
        vec![bold_family(FontPriority::Highest)],
    ));
    ctx.add_font(FontInsert::new(
        "mdl2-icons",
        FontData::from_blob(blobs.icons.clone(), 0),
        vec![proportional(FontPriority::Lowest)],
    ));
}

/// 最小渲染 helper（40-acceptance §A5 的唯一驱动解，r1-I1）：按**显式参数**
/// 分岔 context_setup——不走进程 OnceLock 模式绑定：
///
/// - `Builtin` 分支：`with_context_setup(egui_fluent2::install_styles)`——纯
///   内置字体，任何模式绑定下都能产出兜底图（绕开「系统模式二进制产不出内置
///   渲染」的绑定问题）；
/// - `System` 分支：`with_context_setup(context_setup)`——resolved=System 的
///   二进制里真装系统字体（resolved=Builtin 时由 A4/A5 的 skip 条件挡住不产
///   假系统图；`context_setup` 内部 resolved 门禁兜底）。
///
/// 最小 harness：固定窗 320×160、`allow_missing_glyphs`（缺字替换形不 panic）、
/// 可访问性检查关、单帧 `step()` 后 `render()`（渲染失败一跳 `expect`——测试
/// helper 语义：渲染失败即测试失败）。内容覆盖「内置链零字形」的两个盲区
/// （CJK、MDL2 PUA 段）与 ui-bold 命名族（粗体 CJK）。
///
/// 共享模块的按目标死代码豁免：本 helper 仅 common_tests 目标消费
/// （A5），在 36 快照目标内 dead——测试目标各自编译 common，跨目标
/// 「部分消费」形态预期如此（s4：快照驱动面换装后目标数扩大）。
#[allow(dead_code)]
pub fn render_with(source: FontSource) -> image::RgbaImage {
    let builder = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(320.0, 160.0));
    let mut harness = match source {
        FontSource::Builtin => builder.with_context_setup(egui_fluent2::install_styles),
        FontSource::System => builder.with_context_setup(context_setup),
    }
    .build_ui(|ui| {
        ui.label("第一页");
        ui.label(egui_fluent2::icon_text(egui_fluent2::icon::SEARCH, 14.0));
        ui.heading("第一页标题");
    });
    harness.step();
    harness.render().expect("render_with 渲染失败")
}

/// 基线路由：**只覆写 `output_path`**，threshold / max_failed_pixels 保持
/// `SnapshotOptions::new()` 默认（与现役 `SnapshotOptions::default()` 路径
/// 同源，kittest 升版时新默认自动跟随——20-impact §3 / §7）。
pub fn route(source: FontSource) -> egui_kittest::SnapshotOptions {
    let path = match source {
        // 入库基线（372 张 PNG 现役原样）。
        FontSource::Builtin => "tests/snapshots",
        // 本地基线（S2 起由 `LOCAL_BASELINE_DIR` 常量承载）。
        FontSource::System => LOCAL_BASELINE_DIR,
    };
    egui_kittest::SnapshotOptions::new().output_path(path)
}

/// 快照选项：进程内一次，`mode` → 探测装载（resolved）→ 指纹校验 → `route`
/// 串联。
///
/// S4 起消费面 = 36 快照文件中全部快照驱动面 harness builder 的
/// `with_options(common::snapshot_opts().clone())`（本函数是 kittest 快照
/// 管线换装的唯一取数点；行为断言 harness 不换装、不取数——10-mechanics
/// §6）。S3 阶段本函数零调用点——S3 式豁免（零调用点即全库死代码）已由
/// 下述按目标豁免接替，非豁免延续（s3-r1 Minor-3b、s4-r1 Minor-2 承接）；
/// 链上 resolved / mode / env_raw /
/// system_fonts / verify_fingerprint / update_snapshots_mode 由本函数串联。
///
/// 指纹校验与系统字体装载探测在同一 OnceLock 初始化内联完成——首个快照落盘
/// 前必然经过，无法绕过（10-mechanics §4.2，r1-M9）；校验仅 `resolved ==
/// System` 分支进行——兜底模式（含降级）零系统字体读取与指纹读数（r2-M21）。
/// 校验放行后 println 一行当前模式 + 指纹前 8 位（跑批日志可溯源，
/// 10-mechanics §4.2；S2 评审 Minor-2 承接）。
///
/// 共享模块的按目标死代码豁免：36 快照目标经 `with_options` 消费，唯
/// common_tests 目标不快照落盘（A4/A5 不走快照）故 dead——机制同
/// [`render_with`] 注。
#[allow(dead_code)]
pub fn snapshot_opts() -> &'static egui_kittest::SnapshotOptions {
    static OPTS: OnceLock<egui_kittest::SnapshotOptions> = OnceLock::new();
    OPTS.get_or_init(|| {
        let source = resolved();
        if source == FontSource::System {
            let blobs = &system_fonts().1;
            let fp = fingerprint(
                &FONT_FILES
                    .iter()
                    .map(|(label, _)| (*label, blobs.slice(*label)))
                    .collect::<Vec<_>>(),
            );
            verify_fingerprint(&fp, Path::new(FINGERPRINT_FILE), update_snapshots_mode());
            println!(
                "[snapshot-fonts] 指纹校验放行：模式 system（resolved System），指纹前 8 位 {}",
                &fp[..8]
            );
        }
        route(source)
    })
}

// ── S4 smoke 预算常数表（50-plan S4 / 10-mechanics §7 / 决策 D10）────────────

/// smoke harness 窗高预算表：按实际装载的字体源给 `(窗宽, 窗高)`。
///
/// - 兜底模式窗高**随 gallery 加节逐批上调**（历次上调均主控批准——
///   现值与逐批上调留档以函数体为准，本注不复载数值防陈值；决策 D10
///   的「兜底值逐字不动」自迭代㉟ 起由逐批批准上调接替，入库基线像素
///   与守卫语义始终随窗高同源、无漂移）；守卫常数由调用侧从窗高推导
///   （内容底 `h - 16.0`、nav 末项 `h`），608 可用宽守卫字体无关
///   （CentralPanel margin 推导），两模式共用、不进本表；
/// - 系统模式窗高 = S5 实测回填基准 + 历次加节与兜底窗同调（雅黑 hhea
///   行高系数 ≈1.32 em，整图内容高粗估 +13%——超的是「系统模式真实需要
///   的窗高」，不是布局缺陷；实测依据见 10-mechanics §7，现值同样以
///   函数体为准）。
///
/// 共享模块的按目标死代码豁免：仅 snapshot 目标消费，其余目标内 dead
/// （机制同 [`render_with`] 注）。
#[allow(dead_code)]
pub fn smoke_budget() -> (f32, f32) {
    match resolved() {
        // 迭代㉟ NavigationBar 节入 gallery 窗高随批上调（4600→5010——加节
        // 消耗实测恰 410，主控批准）；迭代㊲ ToggleButton 节（按钮区紧后
        // 两行自然高）再上调（5010→5114——加节消耗实测恰 104，两模式消耗
        // 逐值相同、两窗同调，主控批准）；迭代㊲ PillButton 节（ToggleButton
        // 节紧后同构节）三调（5114→5218——加节消耗实测恰 104 与 TB 节同值、
        // 两模式 nav 末项同值 5130.25、两窗同调，主控批准）；迭代㊳
        // EditableComboBox 节（combo 行紧后交互行 + disabled 两档行——自然
        // 高）四调（5218→5322——加节消耗实测恰 104 与 TB/PB 节同值、两模式
        // nav 末项同值 5130.25→5234.25、两窗同调，主控批准；依据见
        // tests/snapshot.rs 守卫注释）；迭代㊴ PipsPager 节（breadcrumb
        // 节紧后三载体）五调（5322→5542——加节消耗实测恰 220、两模式
        // nav 末项同值 5234.25→5454.25、两窗同调，主控批准；依据见
        // tests/snapshot.rs 守卫注释）；迭代㊵ ScrollViewer 节（pips 节
        // 紧后三载体——纵向长列表 150 视口 + 横向宽条带 340 + 双向小窗
        // 260×130）六调（5542→5946——加节消耗实测恰 404、两模式 nav 末项
        // 同值 5454.25→5858.25、两窗同调，主控批准；依据见
        // tests/snapshot.rs 守卫注释）；同批 t8 修复批 M2 横向载体留边
        // +16——留边后 nav 末项 5874.25、余量 71.75 / 231.75（当时守卫
        // 全过，窗高不调——主控裁定）；迭代㊶ NumberBox Compact 演示行
        // 再 +40、窗高未调；迭代㊾ FlowLayout 节（scroll_viewer 节紧后
        // 标题 + Flow 混合演示 + Adaptive 卡片演示——自然高）七调
        // （5946→6136——内置模式实测加节消耗恰 190、nav 末项
        // 5914.25→6104.25、余量 31.75、两窗同调，主控批准；依据见
        // tests/snapshot.rs 守卫注释）。系统模式沿用迭代㊷ t3-r1 存档
        // 读数 6111.19（旧窗 6106 时超 5.19），本批两窗同调 +190 至 6296，
        // 按同差口径存量 6301.19 超 6296 共 5.19 维持挂账。
        // 内置模式 nav 末项现值 6104.25、余量现值 31.75。
        FontSource::Builtin => (640.0, 6136.0),
        // S5 实测回填（50-plan S5.1，2026-11-23 本机实测；依据见 10-mechanics
        // §7 与 tests/snapshot.rs smoke 长注）：nav 末项实测 4963.1875（4600/
        // 5010/5300 三窗同值——系统模式下定位窗无关，与内置「随窗走」形态
        // 不同）+ 余量 206.8125 = 5170——余量对齐内置模式哨兵（内置 nav 末项
        // 余量 207.75，加节增长两模式红灯触发点近似同步，可两窗同调）；
        // 迭代㊲ 两窗同调 +104（5170→5274——ToggleButton 节加节消耗两模式
        // 逐值相同，主控批准；S5 档差 160.94 至本批实测已收敛为零——迭代
        // 累计漂移非本批面，仅申报，差值 40.94 若后续批次再触 smoke 域复核）；
        // 迭代㊲ PillButton 节两窗同调再 +104（5274→5378——消耗与 TB 节同值，
        // 主控批准）；迭代㊳ EditableComboBox 节两窗同调再 +104（5378→5482
        // ——消耗与 TB/PB 节同值，主控批准）；迭代㊴ PipsPager 节两窗同调
        // 再 +220（5482→5702——消耗与内置同值，主控批准）；迭代㊵ 两窗
        // 同调再 +404（5702→6106——消耗与内置同值，主控批准）；迭代㊾
        // 两窗同调再 +190（6106→6296——加节消耗与内置同值、按同差口径
        // 存量 6301.19 超 6296 共 5.19 维持挂账，主控批准）。
        FontSource::System => (640.0, 6296.0),
    }
}
