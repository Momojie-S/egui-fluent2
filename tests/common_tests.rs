//! 快照双基线机制断言宿主（独立集成测试目标，自 S1 可直跑——r2-M17）。
//!
//! 断言值前置逐字转写自 change 目录 40-acceptance.md §A1/§A2；按 AGENTS §4.3
//! 断言先行：先跑红（功能缺失），实现到绿。

mod common;

use common::{FontLabel, FontMode, FontSource, UpdateMode};
use std::io;
use std::path::PathBuf;

/// A1 模式路由断言【断言】：环境变量解析与基线路由三态。
///
/// mode_of 是 Option 参数纯函数——不碰环境变量；OnceLock 无（也不需要）
/// 重置 API，本组断言不经过它（r1-M1）。
#[test]
fn a1_mode_routing() {
    // 未设环境变量
    assert_eq!(common::mode_of(None), FontMode::Builtin);
    // 显式兜底
    assert_eq!(common::mode_of(Some("builtin")), FontMode::Builtin);
    // 系统模式
    assert_eq!(common::mode_of(Some("system")), FontMode::System);
    // 未知值必须 panic（防拼错静默跑默认）：
    // 大小写敏感，防误进
    assert!(std::panic::catch_unwind(|| common::mode_of(Some("SYSTEM"))).is_err());
    assert!(std::panic::catch_unwind(|| common::mode_of(Some("sys"))).is_err());
    // 空串非合法值
    assert!(std::panic::catch_unwind(|| common::mode_of(Some(""))).is_err());

    // 路由：resolved 决定基线目录（output_path 是 SnapshotOptions 的 pub 字段）
    assert_eq!(
        common::route(FontSource::Builtin).output_path,
        PathBuf::from("tests/snapshots")
    );
    assert_eq!(
        common::route(FontSource::System).output_path,
        PathBuf::from("tests/snapshots-local")
    );
}

/// A2 降级路由断言【断言】：探测 all-or-nothing（`common::resolve` 纯函数，
/// 注入构造结果；构造字节非真实字体）。
///
/// 任一文件缺失 → Builtin（绝不产出「Segoe 有雅黑缺」的半套状态）；部分装载
/// 被类型层禁止：resolve 返回 FontSource 而非「半套字体」。
#[test]
fn a2_probe_all_or_nothing() {
    let full: Vec<(FontLabel, io::Result<Vec<u8>>)> = vec![
        (FontLabel::Body, Ok(b"a".to_vec())),
        (FontLabel::Bold, Ok(b"b".to_vec())),
        (FontLabel::Icons, Ok(b"c".to_vec())),
        (FontLabel::YaheiRegular, Ok(b"d".to_vec())),
        (FontLabel::YaheiBold, Ok(b"e".to_vec())),
    ];
    let missing_yahei: Vec<(FontLabel, io::Result<Vec<u8>>)> = vec![
        (FontLabel::Body, Ok(b"a".to_vec())),
        (FontLabel::Bold, Ok(b"b".to_vec())),
        (FontLabel::Icons, Ok(b"c".to_vec())),
        (
            FontLabel::YaheiRegular,
            Err(io::Error::from(io::ErrorKind::NotFound)),
        ),
        (FontLabel::YaheiBold, Ok(b"e".to_vec())),
    ];
    let missing_icon: Vec<(FontLabel, io::Result<Vec<u8>>)> = vec![
        (FontLabel::Body, Ok(b"a".to_vec())),
        (FontLabel::Bold, Ok(b"b".to_vec())),
        (
            FontLabel::Icons,
            Err(io::Error::from(io::ErrorKind::NotFound)),
        ),
        (FontLabel::YaheiRegular, Ok(b"d".to_vec())),
        (FontLabel::YaheiBold, Ok(b"e".to_vec())),
    ];

    assert_eq!(common::resolve(&full), FontSource::System);
    // 任一缺 → 整跑降级
    assert_eq!(common::resolve(&missing_yahei), FontSource::Builtin);
    assert_eq!(common::resolve(&missing_icon), FontSource::Builtin);
}

/// A3 指纹绑定断言【断言】：内容哈希幂等 / 改一字节即异 / 顺序参与 / 分帧防拼接
/// 歧义（40-acceptance §A3 代码块逐字转写）。
///
/// 帧内文件名来自 FONT_FILES 映射（FontLabel → "segoeui.ttf" 等字面量），
/// 断言只喂变体 + 字节（与 S2 签名 fingerprint(&[(FontLabel, &[u8])]) 同型，
/// r2-M18）。
#[test]
fn a3_fingerprint_binding() {
    let f1 = common::fingerprint(&[(FontLabel::Body, b"hello"), (FontLabel::Bold, b"world")]);
    // 幂等
    assert_eq!(
        f1,
        common::fingerprint(&[(FontLabel::Body, b"hello"), (FontLabel::Bold, b"world")])
    );
    assert_eq!(f1.len(), 64);
    // 改一字节即异
    assert_ne!(
        f1,
        common::fingerprint(&[(FontLabel::Body, b"hellO"), (FontLabel::Bold, b"world")])
    );
    // 顺序参与哈希
    assert_ne!(
        f1,
        common::fingerprint(&[(FontLabel::Bold, b"world"), (FontLabel::Body, b"hello")])
    );
    // 分帧防拼接歧义
    assert_ne!(
        f1,
        common::fingerprint(&[(FontLabel::Body, b"helloworld"), (FontLabel::Bold, b"")])
    );
}

/// 测试私有临时目录：进程 + 纳秒唯一命名，Drop 时清理——A3 守卫行为的
/// FINGERPRINT 注入点，绝不触碰真实 tests/snapshots-local（行为类测试现写，
/// AGENTS §4.3「写法后置」档）。
struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "fluent2-common-tests-{tag}-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// 取 panic 载荷文本（String / &str 两种载荷形态；其余载荷返回空串——
/// 本文件所有被测 panic 均为格式化字符串载荷）。
fn panic_message(err: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = err.downcast_ref::<String>() {
        s.clone()
    } else if let Some(s) = err.downcast_ref::<&'static str>() {
        (*s).to_string()
    } else {
        String::new()
    }
}

/// A3 守卫 1)：指纹匹配 → 放行不写盘（任何 UpdateMode）——放行以不 panic 表达，
/// 不写盘以文件 mtime 不变断言（写盘即使内容相同也会刷新 mtime）。
#[test]
fn a3_verify_matching_passes_without_write() {
    let fp = common::fingerprint(&[(FontLabel::Body, b"hello"), (FontLabel::Bold, b"world")]);
    let dir = TempDir::new("match");
    let file = dir.path().join("FINGERPRINT");
    std::fs::write(&file, &fp).unwrap();

    for updates in [
        UpdateMode::Test,
        UpdateMode::UpdateFailing,
        UpdateMode::UpdateAll,
    ] {
        let before = std::fs::metadata(&file).unwrap().modified().unwrap();
        // 放行 = 不 panic
        common::verify_fingerprint(&fp, &file, updates);
        let after = std::fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(before, after, "指纹匹配放行不得写盘（{updates:?}）");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), fp);
    }
}

/// A3 守卫 2)：缺失/不符 + UpdateMode::Test → panic，文案含当前指纹、存储值
/// （或「缺失」标注）、重生指令全文
/// "FLUENT2_SNAPSHOT_FONTS=system UPDATE_SNAPSHOTS=1 cargo test"。
#[test]
fn a3_verify_panics_in_test_mode() {
    let fp = common::fingerprint(&[(FontLabel::Body, b"hello"), (FontLabel::Bold, b"world")]);
    let dir = TempDir::new("panic");
    let mismatch = dir.path().join("FINGERPRINT-mismatch");
    std::fs::write(&mismatch, "deadbeef").unwrap();
    let missing = dir.path().join("FINGERPRINT-missing");

    for (file, label) in [(&mismatch, "不符"), (&missing, "缺失")] {
        let err =
            std::panic::catch_unwind(|| common::verify_fingerprint(&fp, file, UpdateMode::Test))
                .expect_err("不符/缺失 + Test 必须 panic");
        let msg = panic_message(err);
        assert!(msg.contains(fp.as_str()), "{label}：文案含当前指纹：{msg}");
        if file == &mismatch {
            assert!(msg.contains("deadbeef"), "{label}：文案含存储值：{msg}");
        } else {
            assert!(msg.contains("缺失"), "{label}：文案含缺失标注：{msg}");
        }
        assert!(
            msg.contains("FLUENT2_SNAPSHOT_FONTS=system UPDATE_SNAPSHOTS=1 cargo test"),
            "{label}：文案含重生指令全文：{msg}"
        );
    }
}

/// A3 守卫 3)：缺失/不符 + UpdateFailing / UpdateAll → 放行并重写 FINGERPRINT
/// 为当前值（基线本体由 kittest 的 update 语义刷新，此处只验指纹文件落盘）。
#[test]
fn a3_verify_rewrites_in_update_modes() {
    let fp = common::fingerprint(&[(FontLabel::Body, b"hello"), (FontLabel::Bold, b"world")]);
    let dir = TempDir::new("rewrite");
    let mismatch = dir.path().join("FINGERPRINT-mismatch");
    let missing = dir.path().join("FINGERPRINT-missing");

    for updates in [UpdateMode::UpdateFailing, UpdateMode::UpdateAll] {
        // 每轮重置：mismatch 回置异值、missing 删除，保证走到「不符/缺失」分支
        std::fs::write(&mismatch, "deadbeef").unwrap();
        let _ = std::fs::remove_file(&missing);

        // 放行 = 不 panic
        common::verify_fingerprint(&fp, &mismatch, updates);
        assert_eq!(
            std::fs::read_to_string(&mismatch).unwrap(),
            fp,
            "不符 + {updates:?} 须重写 FINGERPRINT 为当前值"
        );

        common::verify_fingerprint(&fp, &missing, updates);
        assert_eq!(
            std::fs::read_to_string(&missing).unwrap(),
            fp,
            "缺失 + {updates:?} 须新建 FINGERPRINT 为当前值"
        );
    }
}

/// A3 守卫 4)：parse_update_mode 与 kittest `Mode::from_env`
/// （egui_kittest-0.38.1/src/snapshot.rs:390-403）逐值同语义：未设/false/0/no/
/// off → Test；true/1/yes/on → UpdateFailing；force → UpdateAll；未知值
/// panic（不归入关闭集——与 kittest 同一家规，大小写敏感）。
#[test]
fn a3_parse_update_mode_matches_kittest() {
    // 未设环境变量
    assert_eq!(common::parse_update_mode(None), UpdateMode::Test);
    for value in ["false", "0", "no", "off"] {
        assert_eq!(
            common::parse_update_mode(Some(value)),
            UpdateMode::Test,
            "值 {value:?} 须解析为 Test"
        );
    }
    for value in ["true", "1", "yes", "on"] {
        assert_eq!(
            common::parse_update_mode(Some(value)),
            UpdateMode::UpdateFailing,
            "值 {value:?} 须解析为 UpdateFailing"
        );
    }
    assert_eq!(
        common::parse_update_mode(Some("force")),
        UpdateMode::UpdateAll
    );
    // 未知值必须 panic（大小写敏感，防误进）：
    assert!(std::panic::catch_unwind(|| common::parse_update_mode(Some("maybe"))).is_err());
    assert!(std::panic::catch_unwind(|| common::parse_update_mode(Some("FORCE"))).is_err());
}

/// A4/A5 共用 skip 判定（40-acceptance §A4/§A5，r1-I1）：`resolved() != System`
/// 时整条 skip 并 println 原因——默认 `cargo test` 的二进制（resolved=Builtin）
/// 与系统模式降级二进制同样 skip，不只「本机无字体环境」。
fn skip_reason() -> Option<String> {
    let resolved = common::resolved();
    (resolved != FontSource::System)
        .then(|| format!("resolved = {resolved:?} ≠ System（默认二进制或探测降级）"))
}

/// A4 ttc 直载与链序断言【断言】（40-acceptance §A4 代码块逐字转写）。
///
/// 系统模式构造最小 harness 走 `common::context_setup`，首帧后读
/// `ctx.fonts(|f| f.definitions().clone())`。`#[cfg(windows)]` 叠加：字体路径
/// `C:\Windows\Fonts` 为 Windows 专有（r1-I1）。
#[test]
#[cfg(windows)]
fn a4_system_font_chain() {
    if let Some(reason) = skip_reason() {
        println!("skip a4：{reason}");
        return;
    }

    // face 变体钉定（40-acceptance §A4「另附」）：face index 常量（0）在
    // common 具名，换「YaHei UI」变体时只动这一处。
    assert_eq!(common::YAHEI_FACE_INDEX, 0);

    use egui::FontFamily;

    let mut harness = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .with_size(egui::vec2(320.0, 160.0))
        .with_context_setup(common::context_setup)
        .build_ui(|ui| {
            ui.label("第一页");
        });
    harness.step();
    let defs = harness.ctx.fonts(|f| f.definitions().clone());

    // msyh.ttc 直载在档
    assert!(defs.font_data.contains_key("yahei-regular"));
    // msyhbd.ttc face 0 在档
    assert!(defs.font_data.contains_key("yahei-bold"));
    let prop = &defs.families[&FontFamily::Proportional];
    // 图标恒链尾
    assert_eq!(prop.last(), Some(&"mdl2-icons".to_string()));
    // 雅黑在图标之前（40-acceptance §A4 伪码 Option<usize> < usize 不可编译，
    // 转写为编译等价形态：两侧 unwrap——链内缺失即响亮失败，语义不变）
    assert!(
        prop.iter().position(|n| n == "yahei-regular").unwrap()
            < prop.iter().position(|n| n == "mdl2-icons").unwrap(),
        "yahei-regular 须在 mdl2-icons 之前（10-mechanics §2.3 链序）：{prop:?}"
    );
    // 粗体 CJK 有承接
    assert!(
        defs.families[&FontFamily::Name(egui_fluent2::BOLD_FAMILY.into())]
            .contains(&"yahei-bold".to_string()),
        "ui-bold 命名族须含 yahei-bold：{:?}",
        defs.families[&FontFamily::Name(egui_fluent2::BOLD_FAMILY.into())]
    );
}

/// 像素差 helper（S3 测试本地，不进 common 公开面——r2-M18 同族口径）：
/// 尺寸一致且至少一像素不同。
fn pixels_differ(a: &image::RgbaImage, b: &image::RgbaImage) -> bool {
    a.dimensions() == b.dimensions() && a.pixels().zip(b.pixels()).any(|(p, q)| p != q)
}

/// A5 真字形渲染断言【断言】（40-acceptance §A5 代码块逐字转写；skip 条件同
/// A4——System 分支无字源可渲染，r1-I1）。
///
/// 渲染驱动 = `common::render_with(FontSource)`：helper 按显式参数分岔
/// context_setup，不走进程 OnceLock 模式绑定（Builtin 分支任何模式绑定下可产
/// 内置渲染；System 分支在 resolved=System 的二进制里真装系统字体）。
#[test]
#[cfg(windows)]
fn a5_real_glyph_rendering() {
    if let Some(reason) = skip_reason() {
        println!("skip a5：{reason}");
        return;
    }

    let builtin_img = common::render_with(FontSource::Builtin);
    let system_img = common::render_with(FontSource::System);
    // 系统模式产出真字形像素（非替换形）
    assert!(
        pixels_differ(&builtin_img, &system_img),
        "内置与系统渲染须逐像素不同（内置链 CJK/图标为替换形）"
    );
    // 同环境两次渲染逐像素相同（确定性）
    assert_eq!(
        common::render_with(FontSource::System),
        system_img,
        "同模式两次渲染须逐像素相同"
    );
}
