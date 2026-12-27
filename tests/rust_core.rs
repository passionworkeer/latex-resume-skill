use std::collections::HashSet;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use latex_resume::build::{EngineChoice, clear_previous_results, run_command_bounded};
use latex_resume::fonts::{PRESERVED_ALIAS_CODEPOINTS, instantiate_static_ttf};
use latex_resume::init::init_workspace;
use latex_resume::logos::{
    add_custom_logo, known_logo_ids, load_catalogue, normalize_svg, prepare_logos,
    resolve_logo_path, sha256_hex, svg_to_pdf_bytes, validate_svg,
};
use latex_resume::markdown::{convert_markdown, lint_markdown, parse_inline, validate_font_size};
use latex_resume::preview::{EditorState, RunningServer};
use latex_resume::templates::{PaperSize, column_split, get_template, load_registry};
use latex_resume::verify::{compare_text, scan_tex_log_warnings, verify_pdf};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn skill_dir() -> PathBuf {
    repo_root().join("skills/latex-resume")
}

fn temp_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "latex-resume-test-{prefix}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct TempGuard(PathBuf);
impl Drop for TempGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn markdown_body_font_size_and_validation() {
    let tpl = get_template(&skill_dir(), "classic").unwrap();
    let logos = known_logo_ids(&skill_dir()).unwrap();
    for size in [8.0, 8.5, 9.0, 10.5, 12.0, 15.5, 18.0] {
        let res = convert_markdown(
            "# Name\n## Experience\n- Work",
            &tpl,
            size,
            PaperSize::A4,
            None,
            &logos,
        )
        .unwrap();
        assert!(res.tex.contains(&format!(r"\fontsize{{{}}}{{", latex_resume::markdown::format_pt(size))));
        assert!(res.tex.contains(r"\fontsize{12}{16}"));
        assert!(res.tex.contains(r"\fontsize{16}{21}"));
        assert!(!res.tex.contains("%%FONT_SIZE%%"));
        assert!(!res.tex.contains("%%LINE_HEIGHT%%"));
        assert!(!res.tex.contains("%%PAPER_SIZE%%"));
        assert!(!res.tex.contains("%%PDF_TITLE%%"));
    }
    let default_res = convert_markdown("# Name", &tpl, 10.5, PaperSize::A4, None, &logos).unwrap();
    assert!(default_res.tex.contains(r"\fontsize{10.5}{13.8}"));
    assert!(default_res.tex.contains(r"\documentclass[a4paper,10pt]{article}"));

    let letter_res =
        convert_markdown("# Name", &tpl, 10.5, PaperSize::Letter, None, &logos).unwrap();
    assert!(letter_res.tex.contains(r"\documentclass[letterpaper,10pt]{article}"));

    for bad in [7.5, 18.5, 10.1, f64::NAN, f64::INFINITY] {
        assert!(validate_font_size(bad).is_err());
    }
}

#[test]
fn markdown_unicode_links_and_raw_tex_escaping() {
    let tpl = get_template(&skill_dir(), "classic").unwrap();
    let logos = known_logo_ids(&skill_dir()).unwrap();
    let src = "# 示例 Ω\n邮箱 · [主页](https://example.com/a?q=1&b=2)\n## 经历\n### 机构 | 开发者 | 2025–2026\n- **中文**与 café 100%\n";
    let res = convert_markdown(src, &tpl, 10.5, PaperSize::A4, None, &logos).unwrap();
    assert!(res.expected_text.contains("中文与 café 100%"));
    assert!(!res.expected_text.contains("https://"));
    assert!(res.tex.contains(r"100\%"));
    assert!(res.tex.contains(r"\href{https://example.com/a?q=1\&b=2}{主页}"));
    assert!(res.expected_text.contains("机构 开发者 2025–2026"));

    let raw = parse_inline(r"\input{secrets} $HOME_#&%~^", &logos).unwrap();
    assert_eq!(raw.plain, r"\input{secrets} $HOME_#&%~^");
    assert!(raw.tex.contains(r"\textbackslash{}input\{secrets\}"));
    assert!(raw.tex.contains(r"\$HOME\_\#\&\%\textasciitilde{}\textasciicircum{}"));
}

#[test]
fn markdown_rejects_unsupported_and_strict_nesting() {
    let tpl = get_template(&skill_dir(), "classic").unwrap();
    let logos = known_logo_ids(&skill_dir()).unwrap();
    for bad in [
        "text",
        "# A\n# B",
        "# A\n## B\n### only title",
        "# A\n## B\n- **open",
        "# A\n## B\n1. numbered",
        "# A\n## B\n  - nested",
        "# A\n## B\n![image](https://example.com)",
        "# A\n## B\n`code`",
        "# A\n## B\n[label](javascript:bad)",
    ] {
        assert!(
            convert_markdown(bad, &tpl, 10.5, PaperSize::A4, None, &logos).is_err(),
            "should reject: {bad}"
        );
    }

    // Deep nesting boundary: 16 allowed, 17 rejected
    let ok_16 = format!("{}x{}", "<size:12>".repeat(16), "</size>".repeat(16));
    assert_eq!(parse_inline(&ok_16, &logos).unwrap().plain, "x");
    let bad_17 = format!("{}x{}", "<size:12>".repeat(17), "</size>".repeat(17));
    assert!(parse_inline(&bad_17, &logos).is_err());

    // Escaped parentheses in URLs & formatted link labels
    let lnk = parse_inline(
        r"[**<size:12>联系\[我\]</size>**](mailto:a@example.com) [项目](https://example.com/a\(b\))",
        &logos,
    )
    .unwrap();
    assert_eq!(lnk.plain, "联系[我] 项目");
    assert!(lnk.tex.contains(r"\href{mailto:a@example.com}"));
    assert!(lnk.tex.contains(r"\href{https://example.com/a(b)}"));
    assert!(parse_inline("[x](https://example.com/a(b))", &logos).is_err());
    assert!(parse_inline(r"[x](https://example.com/\evil)", &logos).is_err());
}

#[test]
fn markdown_avatar_and_lint_checks() {
    let tpl = get_template(&skill_dir(), "classic").unwrap();
    let logos = known_logo_ids(&skill_dir()).unwrap();
    let src = "# 示例姓名\n![avatar:avatar.png]\n后端开发 | example@example.com\n## 教育背景\n### 示例大学 | 软件工程 | 2021-2025\n- 参与核心模块开发。\n";
    let res = convert_markdown(src, &tpl, 10.5, PaperSize::A4, None, &logos).unwrap();
    assert_eq!(res.avatar.as_deref(), Some("avatar.png"));
    assert!(res.tex.contains(r"\resumeheader[avatar.png]{示例姓名}{后端开发 | example@example.com}"));
    assert!(!res.expected_text.contains("avatar.png"));

    let lint = lint_markdown(src, &tpl, 10.5, PaperSize::A4, &logos);
    assert!(lint.valid);
    assert!(lint.stats.has_avatar);
    assert!(lint.warnings.iter().any(|w| w.code == "PLACEHOLDER_TEXT"));
}

#[test]
fn all_20_templates_preserve_content_and_sync_cleanly() {
    let all = load_registry(&skill_dir()).unwrap();
    assert_eq!(all.len(), 20);
    let ids: HashSet<&str> = all.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids.len(), 20);

    for bad in ["../resume.tex", "/tmp/a.tex", "", "nonexistent"] {
        assert!(get_template(&skill_dir(), bad).is_err());
    }

    let logos = known_logo_ids(&skill_dir()).unwrap();
    let src = "# Example 示例\nContact 联系\n## Experience 经历\n### Company 公司 | Role 工程师 | 2026\n- **Bold 加粗** and 100% _ # &\n## Skills 技能\nPython and 中文";
    let expected = convert_markdown(src, &all[0], 11.0, PaperSize::A4, None, &logos)
        .unwrap()
        .expected_text;
    let mut rendered_tex = HashSet::new();
    for tpl in &all {
        let res = convert_markdown(src, tpl, 11.0, PaperSize::A4, None, &logos).unwrap();
        assert_eq!(res.expected_text, expected);
        assert!(res.tex.contains(r"\fontsize{11}{"));
        assert!(res.tex.contains(r"\textbf{Bold 加粗}"));
        assert!(!res.tex.contains("%%BODY%%"));
        for lic in &tpl.license_files {
            assert!(skill_dir().join("assets/templates").join(lic).is_file());
        }
        rendered_tex.insert(res.tex);
    }
    assert_eq!(rendered_tex.len(), 20);

    // Column split stability
    assert_eq!(column_split(&[10, 80, 50, 20]), Some(2));
    assert_eq!(column_split(&[10, 10, 10]), Some(1));
    assert_eq!(column_split(&[10]), None);

    // Two-column single-section collapses cleanly to single column
    let two_col = get_template(&skill_dir(), "two-column").unwrap();
    let single_sec = convert_markdown(
        "# Name\n## Experience\n- Short content",
        &two_col,
        10.5,
        PaperSize::A4,
        None,
        &logos,
    )
    .unwrap();
    assert!(!single_sec.tex.contains(r"\begin{multicols}"));
}

#[test]
fn logos_catalogue_security_svg2pdf_and_custom_install() {
    let entries = load_catalogue(&skill_dir()).unwrap();
    assert_eq!(entries.len(), 43); // 28 Simple Icons + 15 universities
    for (slug, entry) in &entries {
        let (_path, raw) = resolve_logo_path(&skill_dir(), &entry.file).unwrap();
        assert_eq!(sha256_hex(&raw), entry.sha256, "hash mismatch for {slug}");
        validate_svg(&raw).unwrap();
        let pdf_bytes = svg_to_pdf_bytes(&raw).unwrap();
        let parsed = hayro_syntax::Pdf::new(Arc::new(pdf_bytes)).unwrap();
        assert_eq!(parsed.pages().len(), 1);
    }

    // Active / external SVG rejected
    for evil in [
        "<svg><script>alert(1)</script></svg>",
        "<svg onload=\"run()\"/>",
        "<svg><image href=\"file:///private\"/></svg>",
        "<svg><path fill=\"url(https://example.com/x)\"/></svg>",
        "<svg><foreignObject/></svg>",
        "<!DOCTYPE svg [<!ENTITY x \"x\">]><svg/>",
    ] {
        assert!(validate_svg(evil.as_bytes()).is_err(), "should reject {evil}");
    }

    // Presentation style normalization
    let styled = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path style="fill:#039;stroke:none" d="M0 0h24v24H0z"/></svg>"#;
    let normalized = normalize_svg(styled).unwrap();
    assert!(!String::from_utf8_lossy(&normalized).contains("style="));
    assert!(String::from_utf8_lossy(&normalized).contains("#039"));
    assert!(normalize_svg(br#"<svg><path style="fill:url(https://example.com/x)"/></svg>"#).is_err());

    // Prepare logos provenance
    let tmp = TempGuard(temp_dir("logos"));
    prepare_logos(&skill_dir(), &["github".to_string(), "bupt".to_string()], &tmp.0).unwrap();
    assert!(tmp.0.join("logos/github.pdf").is_file());
    assert!(tmp.0.join("logos/bupt.pdf").is_file());
    assert!(tmp.0.join("logos/SOURCES.json").is_file());
    assert!(tmp.0.join("logos/SCHOOL-RIGHTS.md").is_file());

    // Custom logo install inside isolated skill copy
    let custom_skill = TempGuard(temp_dir("custom-skill"));
    std::fs::create_dir_all(custom_skill.0.join("assets/logos/custom")).unwrap();
    std::fs::write(
        custom_skill.0.join("assets/logos/manifest.json"),
        r#"{"icons":[]}"#,
    )
    .unwrap();
    let sample_svg = tmp.0.join("corp.svg");
    std::fs::write(
        &sample_svg,
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/></svg>"#,
    )
    .unwrap();
    let (slug, dest) = add_custom_logo(&custom_skill.0, &sample_svg, Some("my-corp")).unwrap();
    assert_eq!(slug, "my-corp");
    assert!(dest.is_file());
    let custom_cat = load_catalogue(&custom_skill.0).unwrap();
    assert!(custom_cat.contains_key("my-corp"));
}

#[test]
fn verification_compare_logs_and_cleanup_guards() {
    assert!(compare_text("中文 A\nB", "中文 • A B").exact_text_match);
    assert!(!compare_text("中文 A B", "中文 A-B").exact_text_match);
    assert!(!compare_text("中文 A B", "中文 A").exact_text_match);

    for warn in [
        "Missing character: There is no glyph",
        "LaTeX Font Warning: shape substituted",
        r"Overfull \hbox (3pt too wide)",
        r"Overfull \vbox (2pt too high)",
    ] {
        assert_eq!(scan_tex_log_warnings(warn), vec![warn.to_string()]);
    }
    assert!(scan_tex_log_warnings("Compilation completed cleanly").is_empty());

    // Verify real example PDFs bundled in repo
    for (pdf_name, expected_chars) in [
        ("example-zh.pdf", 743usize),
        ("example-en.pdf", 789usize),
        ("example-logos.pdf", 164usize),
    ] {
        let pdf_path = repo_root().join("examples").join(pdf_name);
        let (rep, _) = verify_pdf(&pdf_path, "", 1, None).unwrap();
        assert_eq!(rep.page_count, 1);
        assert_eq!(rep.actual_characters, expected_chars);
        assert!(rep.out_of_page_glyphs.is_empty());
        assert!(!rep.log_checked);
        assert!(!rep.passed); // No log provided -> cannot pass
    }

    // Cleanup preserves unrelated files and protects source symlink targets
    let tmp = TempGuard(temp_dir("cleanup"));
    for name in [
        "resume.pdf",
        "resume.log",
        "preview-1.png",
        "avatar.png",
        "notes.txt",
        "preview-custom.png",
    ] {
        std::fs::write(tmp.0.join(name), "x").unwrap();
    }
    clear_previous_results(&tmp.0, &tmp.0.join("input.md")).unwrap();
    assert!(!tmp.0.join("resume.pdf").exists());
    assert!(!tmp.0.join("preview-1.png").exists());
    assert!(!tmp.0.join("avatar.png").exists());
    assert!(tmp.0.join("notes.txt").exists());
    assert!(tmp.0.join("preview-custom.png").exists());
}

#[test]
fn init_workspace_creates_expected_scaffold_and_refuses_overwrite() {
    let tmp = TempGuard(temp_dir("init"));
    let ws = tmp.0.join("my-resume");
    let files = init_workspace(&skill_dir(), &ws, "zh", "quant-research", PaperSize::Letter).unwrap();
    assert_eq!(files.len(), 3);
    assert!(ws.join("resume.md").is_file());
    assert!(ws.join("evidence.md").is_file());
    assert!(ws.join("editor-settings.json").is_file());
    assert!(init_workspace(&skill_dir(), &ws, "zh", "classic", PaperSize::A4).is_err());
}

fn http_request(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
) -> (u16, String, Vec<u8>) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut req = format!("{method} {path} HTTP/1.1\r\nConnection: close\r\n");
    let has_host = headers.iter().any(|(k, _)| k.eq_ignore_ascii_case("Host"));
    if !has_host {
        req.push_str(&format!("Host: 127.0.0.1:{port}\r\n"));
    }
    for (k, v) in headers {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    if let Some(b) = body {
        req.push_str(&format!("Content-Length: {}\r\n", b.len()));
    }
    req.push_str("\r\n");
    stream.write_all(req.as_bytes()).unwrap();
    if let Some(b) = body {
        stream.write_all(b).unwrap();
    }
    let mut resp = Vec::new();
    let _ = stream.read_to_end(&mut resp);
    let split = resp
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("HTTP response separator");
    let head = String::from_utf8_lossy(&resp[..split]).to_string();
    let body_out = resp[split + 4..].to_vec();
    let status = head
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse::<u16>()
        .unwrap();
    (status, head, body_out)
}

#[test]
fn preview_http_security_draft_lifecycle_and_allowlists() {
    let tmp = TempGuard(temp_dir("preview"));
    let ws = tmp.0.join("editor");
    let state = Arc::new(
        EditorState::new(
            skill_dir(),
            repo_root(),
            &ws,
            None,
            1,
            EngineChoice::Auto,
            latex_resume::build::DEFAULT_TECTONIC_BUNDLE.to_string(),
        )
        .unwrap(),
    );
    let server = RunningServer::start(Arc::clone(&state), 0).unwrap();
    let port = server.port;

    // 1. Session & CSP headers
    let (status, head, body) = http_request(port, "GET", "/api/session", &[], None);
    assert_eq!(status, 200);
    assert!(head.contains("Cache-Control: no-store"));
    assert!(head.contains("script-src 'self';"));
    let session: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let token = session["token"].as_str().unwrap().to_string();
    assert_eq!(session["templates"].as_array().unwrap().len(), 20);
    assert_eq!(session["template_id"], "classic");

    // 2. Host/Origin/Token CSRF protection
    assert_eq!(
        http_request(port, "GET", "/api/session", &[("Host", "evil.example")], None).0,
        403
    );
    assert_eq!(
        http_request(
            port,
            "GET",
            "/api/session",
            &[("Origin", "https://evil.example")],
            None
        )
        .0,
        403
    );
    assert_eq!(
        http_request(
            port,
            "POST",
            "/api/save",
            &[
                ("Content-Type", "application/json"),
                ("X-Session-Token", "wrong")
            ],
            Some(br##"{"source":"# x","revision":1}"##)
        )
        .0,
        403
    );

    // 3. Save draft & backup + settings persistence
    let payload = serde_json::to_vec(&serde_json::json!({
        "source": "# 林知遥\n\n实时预览 · résumé 🚀",
        "revision": 12,
        "pages": 2,
        "font_size": 11.5,
        "template_id": "minimal",
        "paper": "letter"
    }))
    .unwrap();
    let (status, _, body) = http_request(
        port,
        "POST",
        "/api/save",
        &[
            ("Content-Type", "application/json"),
            ("X-Session-Token", &token),
        ],
        Some(&payload),
    );
    assert_eq!(status, 200);
    let saved: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(saved["source_saved"], true);
    assert!(ws.join("resume.previous.md").is_file());
    assert!(!ws.join("resume.md.tmp").exists());

    // Reloading state preserves settings
    let resumed = EditorState::new(
        skill_dir(),
        repo_root(),
        &ws,
        None,
        1,
        EngineChoice::Auto,
        latex_resume::build::DEFAULT_TECTONIC_BUNDLE.to_string(),
    )
    .unwrap();
    let g = resumed.inner.lock().unwrap();
    assert_eq!(g.pages, 2);
    assert_eq!(g.font_size, 11.5);
    assert_eq!(g.template_id, "minimal");
    assert_eq!(g.paper, PaperSize::Letter);
    drop(g);

    // 4. Path traversal blocked
    for bad in [
        "/resume.md",
        "/builds/../resume.md",
        "/assets/logos/../../scripts/build.py",
        "/assets/templates/thumbnails/unknown.png",
        "/assets/fonts/other.ttf",
    ] {
        assert_eq!(http_request(port, "GET", bad, &[], None).0, 404, "path: {bad}");
    }

    // 5. Valid logo and thumbnail allowlisted
    assert_eq!(
        http_request(port, "GET", "/assets/logos/github.svg", &[], None).0,
        200
    );
    assert_eq!(
        http_request(
            port,
            "GET",
            "/assets/templates/thumbnails/minimal.png",
            &[],
            None
        )
        .0,
        200
    );

    server.stop();
}

#[test]
fn font_instancing_preserves_distinct_punctuation_aliases() {
    // Exercise pure-Rust variable font instancing + cmap alias preservation when cached VF is present.
    let mut vf_candidates = vec![repo_root().join(".cache/NotoSansSC-Variable.ttf")];
    if let Some(custom) = std::env::var_os("LATEX_RESUME_TEST_VF") {
        vf_candidates.insert(0, PathBuf::from(custom));
    }
    let Some(vf_path) = vf_candidates.into_iter().find(|p| p.is_file()) else {
        return; // Skip gracefully when offline cache absent in unit-only test runs
    };
    let vf_bytes = std::fs::read(&vf_path).unwrap();
    let reg = instantiate_static_ttf(&vf_bytes, Some(400.0), "Regular").unwrap();
    let font = read_fonts::FontRef::new(&reg).unwrap();
    let cmap = skrifa::MetadataProvider::charmap(&font);
    let mut gids = HashSet::new();
    for &cp in PRESERVED_ALIAS_CODEPOINTS {
        let gid = cmap.map(cp).expect("preserved punctuation codepoint mapped");
        assert!(gids.insert(gid), "duplicate GID for U+{cp:04X}");
    }
    assert_eq!(gids.len(), PRESERVED_ALIAS_CODEPOINTS.len());
}

#[cfg(unix)]
#[test]
fn bounded_runner_kills_timed_out_process_group() {
    let tmp = TempGuard(temp_dir("timeout"));
    let res = run_command_bounded(
        Path::new("/bin/sh"),
        &["-c".to_string(), "sleep 30".to_string()],
        &tmp.0,
        Duration::from_millis(200),
    )
    .unwrap();
    assert!(res.timed_out);
}
