use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tiny_http::{Header, Method, Request, Response, Server};

use crate::build::{
    BuildOptions, DEFAULT_BUILD_TIMEOUT_SECS, DEFAULT_PREVIEW_DPI, DEFAULT_TECTONIC_BUNDLE,
    EngineChoice, build_resume,
};
use crate::logos::{load_catalogue, resolve_logo_path, svg_aspect_ratio};
use crate::markdown::validate_font_size;
use crate::templates::{PaperSize, get_template, load_registry};

const MAX_SOURCE_BYTES: usize = 200_000;
const MAX_REQUEST_BYTES: usize = MAX_SOURCE_BYTES * 6 + 2000;
const CSP_HEADER: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorSettings {
    pub pages: usize,
    pub font_size: f64,
    #[serde(default = "default_template_id")]
    pub template_id: String,
    #[serde(default = "default_paper_name")]
    pub paper: String,
}

fn default_template_id() -> String {
    "classic".to_string()
}

fn default_paper_name() -> String {
    "a4".to_string()
}

pub fn validate_pages(pages: usize) -> Result<usize, String> {
    if !(1..=20).contains(&pages) {
        return Err("Expected page count must be 1–20".to_string());
    }
    Ok(pages)
}

fn random_hex(num_bytes: usize) -> String {
    let mut buf = vec![0u8; num_bytes];
    getrandom::fill(&mut buf).expect("OS CSPRNG unavailable");
    let mut out = String::with_capacity(num_bytes * 2);
    for b in buf {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn find_header_avatar(source: &str) -> Option<(usize, usize, String)> {
    let mut offset = 0usize;
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim();
        let line_start = offset;
        let line_end = offset + line.trim_end_matches(['\r', '\n']).len();
        offset += line.len();
        if let Some(rest) = trimmed.strip_prefix("![avatar:")
            && let Some(inner) = rest.strip_suffix(']')
            && !inner.contains(']')
            && !inner.trim().is_empty()
        {
            return Some((line_start, line_end, inner.trim().to_string()));
        }
        if let Some(rest) = trimmed.strip_prefix("![avatar](")
            && let Some(inner) = rest.strip_suffix(')')
            && !inner.contains(')')
            && !inner.trim().is_empty()
        {
            return Some((line_start, line_end, inner.trim().to_string()));
        }
    }
    None
}

pub struct EditorState {
    pub skill_dir: PathBuf,
    pub tool_workspace: PathBuf,
    pub workspace: PathBuf,
    pub draft: PathBuf,
    pub settings_file: PathBuf,
    pub builds: PathBuf,
    pub token: String,
    pub engine: EngineChoice,
    pub bundle: String,
    pub inner: Mutex<EditorInner>,
}

pub struct EditorInner {
    pub pages: usize,
    pub font_size: f64,
    pub template_id: String,
    pub paper: PaperSize,
}

impl EditorState {
    pub fn new(
        skill_dir: PathBuf,
        tool_workspace: PathBuf,
        workspace: &Path,
        source: Option<&Path>,
        pages: usize,
        engine: EngineChoice,
        bundle: String,
    ) -> Result<Self, String> {
        validate_pages(pages)?;
        fs::create_dir_all(workspace)
            .map_err(|e| format!("Failed creating workspace {}: {e}", workspace.display()))?;
        let workspace = workspace
            .canonicalize()
            .map_err(|e| format!("Failed resolving workspace: {e}"))?;
        let draft = workspace.join("resume.md");

        if let Some(src) = source {
            let src_path = src
                .canonicalize()
                .map_err(|e| format!("Source file not found {}: {e}", src.display()))?;
            let mut incoming = fs::read_to_string(&src_path)
                .map_err(|e| format!("Failed reading imported source: {e}"))?;
            let mut avatar_copy: Option<(PathBuf, PathBuf)> = None;
            if let Some((start, end, reference)) = find_header_avatar(&incoming) {
                let mut photo = PathBuf::from(&reference);
                if !photo.is_absolute()
                    && let Some(parent) = src_path.parent()
                {
                    photo = parent.join(photo);
                }
                if !photo.is_file() {
                    return Err(format!(
                        "Avatar image not found beside imported source: {reference}"
                    ));
                }
                let ext = photo
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| format!(".{}", s.to_ascii_lowercase()))
                    .unwrap_or_default();
                if !matches!(ext.as_str(), ".png" | ".jpg" | ".jpeg" | ".pdf") {
                    return Err("Unsupported avatar format; use PNG, JPG, or PDF".to_string());
                }
                let meta = fs::metadata(&photo)
                    .map_err(|e| format!("Failed reading avatar metadata: {e}"))?;
                if meta.len() > 15_000_000 {
                    return Err("Avatar file exceeds maximum size limit (15 MB)".to_string());
                }
                let target_name = format!("avatar{ext}");
                let target = workspace.join(&target_name);
                incoming.replace_range(start..end, &format!("![avatar:{target_name}]"));
                avatar_copy = Some((photo, target));
            }
            if draft.exists() {
                let existing = fs::read_to_string(&draft)
                    .map_err(|e| format!("Failed reading existing draft: {e}"))?;
                if existing != incoming {
                    return Err(
                        "Workspace already has a different draft. Omit --source to resume it, or choose a new --workspace."
                            .to_string(),
                    );
                }
            }
            if let Some((src_photo, dst_photo)) = avatar_copy {
                let same = src_photo.canonicalize().ok() == dst_photo.canonicalize().ok();
                if !same {
                    fs::copy(&src_photo, &dst_photo)
                        .map_err(|e| format!("Failed copying avatar to workspace: {e}"))?;
                }
            }
            fs::write(&draft, incoming.as_bytes())
                .map_err(|e| format!("Failed writing draft: {e}"))?;
        } else if !draft.exists() {
            let default_example = skill_dir.join("assets/templates/example-zh.md");
            fs::copy(&default_example, &draft)
                .map_err(|e| format!("Failed copying starter example: {e}"))?;
        }

        let settings_file = workspace.join("editor-settings.json");
        let mut init_pages = pages;
        let mut init_font_size = 10.5;
        let mut init_template_id = "classic".to_string();
        let mut init_paper = PaperSize::A4;

        if settings_file.is_file() {
            let raw = fs::read_to_string(&settings_file)
                .map_err(|e| format!("Failed reading editor-settings.json: {e}"))?;
            let parsed: EditorSettings = serde_json::from_str(&raw)
                .map_err(|e| format!("Invalid editor-settings.json: {e}"))?;
            init_pages = validate_pages(parsed.pages)?;
            init_font_size = validate_font_size(parsed.font_size)?;
            get_template(&skill_dir, &parsed.template_id)?;
            init_template_id = parsed.template_id;
            init_paper = PaperSize::parse(&parsed.paper)?;
        }

        let builds = workspace.join("builds");
        fs::create_dir_all(&builds).map_err(|e| format!("Failed creating builds dir: {e}"))?;

        Ok(Self {
            skill_dir,
            tool_workspace,
            workspace,
            draft,
            settings_file,
            builds,
            token: random_hex(32),
            engine,
            bundle,
            inner: Mutex::new(EditorInner {
                pages: init_pages,
                font_size: init_font_size,
                template_id: init_template_id,
                paper: init_paper,
            }),
        })
    }

    pub fn logos_for_api(&self) -> Result<Vec<serde_json::Value>, String> {
        let cat = load_catalogue(&self.skill_dir)?;
        let mut out = Vec::with_capacity(cat.len());
        for entry in cat.values() {
            let (_, raw) = resolve_logo_path(&self.skill_dir, &entry.file)?;
            let ratio = svg_aspect_ratio(&raw);
            let mut val = serde_json::to_value(entry)
                .map_err(|e| format!("Failed serializing logo entry: {e}"))?;
            if let Some(obj) = val.as_object_mut() {
                obj.insert("aspect_ratio".to_string(), serde_json::json!(ratio));
            }
            out.push(val);
        }
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    fn save_locked(
        &self,
        guard: &mut EditorInner,
        source: &str,
        revision: u64,
        pages: Option<usize>,
        font_size: Option<f64>,
        template_id: Option<&str>,
        paper: Option<PaperSize>,
    ) -> Result<serde_json::Value, String> {
        let next_pages = match pages {
            Some(p) => validate_pages(p)?,
            None => guard.pages,
        };
        let next_font_size = match font_size {
            Some(f) => validate_font_size(f)?,
            None => guard.font_size,
        };
        let next_template = match template_id {
            Some(t) => {
                get_template(&self.skill_dir, t)?;
                t.to_string()
            }
            None => guard.template_id.clone(),
        };
        let next_paper = paper.unwrap_or(guard.paper);

        if self.draft.exists() {
            let prev = fs::read(&self.draft).unwrap_or_default();
            if prev != source.as_bytes() {
                fs::copy(&self.draft, self.workspace.join("resume.previous.md"))
                    .map_err(|e| format!("Failed writing backup draft: {e}"))?;
            }
        }
        let tmp_draft = self.workspace.join("resume.md.tmp");
        fs::write(&tmp_draft, source.as_bytes())
            .map_err(|e| format!("Failed writing temp draft: {e}"))?;
        fs::rename(&tmp_draft, &self.draft)
            .map_err(|e| format!("Failed replacing draft: {e}"))?;

        let settings = EditorSettings {
            pages: next_pages,
            font_size: next_font_size,
            template_id: next_template.clone(),
            paper: next_paper.name().to_string(),
        };
        let tmp_settings = self.settings_file.with_extension("json.tmp");
        fs::write(
            &tmp_settings,
            serde_json::to_string(&settings).unwrap().as_bytes(),
        )
        .map_err(|e| format!("Failed writing temp settings: {e}"))?;
        fs::rename(&tmp_settings, &self.settings_file)
            .map_err(|e| format!("Failed replacing settings: {e}"))?;

        guard.pages = next_pages;
        guard.font_size = next_font_size;
        guard.template_id = next_template;
        guard.paper = next_paper;

        Ok(serde_json::json!({
            "ok": true,
            "source_saved": true,
            "revision": revision
        }))
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_locked(
        &self,
        guard: &mut EditorInner,
        source: &str,
        pages: usize,
        revision: u64,
        font_size: f64,
        template_id: &str,
        paper: PaperSize,
    ) -> Result<(u16, serde_json::Value), String> {
        self.save_locked(
            guard,
            source,
            revision,
            Some(pages),
            Some(font_size),
            Some(template_id),
            Some(paper),
        )?;

        let build_id = random_hex(16);
        let output = self.builds.join(&build_id);
        let snapshots = self.workspace.join("snapshots");
        fs::create_dir_all(&snapshots)
            .map_err(|e| format!("Failed creating snapshots dir: {e}"))?;
        let snapshot = snapshots.join(format!("{build_id}.md"));
        fs::write(&snapshot, source.as_bytes())
            .map_err(|e| format!("Failed writing snapshot: {e}"))?;

        let mut opts = BuildOptions {
            skill_dir: self.skill_dir.clone(),
            workspace: self.tool_workspace.clone(),
            source: snapshot,
            output: output.clone(),
            engine: self.engine,
            pages,
            font_size,
            template_id: template_id.to_string(),
            paper,
            avatar: None,
            only_cached: true,
            bundle: self.bundle.clone(),
            dpi: DEFAULT_PREVIEW_DPI,
            timeout_secs: DEFAULT_BUILD_TIMEOUT_SECS,
        };

        let mut res = build_resume(&opts);
        if let Err(ref err) = res {
            let log_content = fs::read_to_string(output.join("build.log")).unwrap_or_default();
            let diag = format!("{err}\n{log_content}").to_ascii_lowercase();
            let missing_cache = [
                "isn't cached",
                "not cached",
                "not found in cache",
                "not available in cache",
                "couldn't open",
                "could not find",
                "failed to open",
                "failed to load the format",
            ]
            .iter()
            .any(|m| diag.contains(m));
            if missing_cache {
                opts.only_cached = false;
                res = build_resume(&opts);
            }
        }

        match res {
            Ok(outcome) => {
                let success = outcome.report.passed;
                let mut report_val = serde_json::to_value(&outcome.report).unwrap();
                if let Some(obj) = report_val.as_object_mut() {
                    obj.remove("previews");
                }
                let mut preview_urls: Vec<String> = outcome
                    .previews
                    .iter()
                    .filter_map(|p| p.file_name().and_then(|s| s.to_str()))
                    .map(|name| format!("/builds/{build_id}/{name}"))
                    .collect();
                preview_urls.sort_by_key(|u| extract_preview_number(u));

                if success {
                    Ok((
                        200,
                        serde_json::json!({
                            "ok": true,
                            "revision": revision,
                            "build_id": build_id,
                            "source_saved": true,
                            "template_id": template_id,
                            "paper": paper.name(),
                            "report": report_val,
                            "previews": preview_urls,
                            "pdf_url": format!("/builds/{build_id}/resume.pdf")
                        }),
                    ))
                } else {
                    let logfile = fs::read_to_string(output.join("build.log")).unwrap_or_default();
                    let tail: String = logfile
                        .chars()
                        .rev()
                        .take(16_000)
                        .collect::<String>()
                        .chars()
                        .rev()
                        .collect();
                    Ok((
                        400,
                        serde_json::json!({
                            "ok": false,
                            "revision": revision,
                            "build_id": build_id,
                            "source_saved": true,
                            "template_id": template_id,
                            "paper": paper.name(),
                            "report": report_val,
                            "previews": preview_urls,
                            "pdf_url": null,
                            "error": "生成或验证未通过；草稿已保存。请按下方信息修改后重试。",
                            "log": tail
                        }),
                    ))
                }
            }
            Err(err) => {
                let logfile = fs::read_to_string(output.join("build.log")).unwrap_or_default();
                let combined = if logfile.is_empty() {
                    err.clone()
                } else {
                    format!("{err}\n{logfile}")
                };
                let tail: String = combined
                    .chars()
                    .rev()
                    .take(16_000)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect();
                let error_msg = if err.contains("timed out") {
                    "编译超过 600 秒，已停止本次编译进程，草稿已保存。首次生成可能需要几分钟下载排版资源；请先在终端完成 setup 和样例编译，再重试。"
                } else {
                    "生成或验证未通过；草稿已保存。请按下方信息修改后重试。"
                };
                Ok((
                    400,
                    serde_json::json!({
                        "ok": false,
                        "revision": revision,
                        "build_id": build_id,
                        "source_saved": true,
                        "template_id": template_id,
                        "paper": paper.name(),
                        "report": {},
                        "previews": [],
                        "pdf_url": null,
                        "error": error_msg,
                        "log": tail
                    }),
                ))
            }
        }
    }
}

fn extract_preview_number(path_or_name: &str) -> usize {
    path_or_name
        .rsplit('/')
        .next()
        .unwrap_or(path_or_name)
        .strip_prefix("preview-")
        .and_then(|s| s.strip_suffix(".png"))
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(usize::MAX)
}

fn header_value<'a>(req: &'a Request, name: &str) -> Option<&'a str> {
    req.headers()
        .iter()
        .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|h| h.value.as_str())
}

fn is_trusted_request(req: &Request, port: u16) -> bool {
    let Some(host) = header_value(req, "Host") else {
        return false;
    };
    let expected_ip = format!("127.0.0.1:{port}");
    let expected_lh = format!("localhost:{port}");
    if host != expected_ip && host != expected_lh {
        return false;
    }
    match header_value(req, "Origin") {
        None => true,
        Some(origin) => origin == format!("http://{host}"),
    }
}

fn build_response(
    status: u16,
    data: Vec<u8>,
    content_type: &str,
    attachment: Option<&str>,
) -> Response<Cursor<Vec<u8>>> {
    let mut resp = Response::from_data(data)
        .with_status_code(status)
        .with_chunked_threshold(usize::MAX);
    let add = |r: Response<Cursor<Vec<u8>>>, k: &str, v: &str| {
        if let Ok(h) = Header::from_bytes(k.as_bytes(), v.as_bytes()) {
            r.with_header(h)
        } else {
            r
        }
    };
    resp = add(resp, "Content-Type", content_type);
    resp = add(resp, "Cache-Control", "no-store");
    resp = add(resp, "X-Content-Type-Options", "nosniff");
    resp = add(resp, "Referrer-Policy", "no-referrer");
    resp = add(resp, "Content-Security-Policy", CSP_HEADER);
    if let Some(filename) = attachment {
        resp = add(
            resp,
            "Content-Disposition",
            &format!("attachment; filename=\"{filename}\""),
        );
    }
    resp
}

fn json_response(status: u16, value: &serde_json::Value) -> Response<Cursor<Vec<u8>>> {
    let body = serde_json::to_vec(value).unwrap_or_else(|_| b"{}".to_vec());
    build_response(status, body, "application/json; charset=utf-8", None)
}

fn mime_for_path(path: &Path) -> &'static str {
    match path.extension().and_then(|s| s.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "pdf" => "application/pdf",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "md" => "text/markdown; charset=utf-8",
        "zip" => "application/zip",
        _ => "application/octet-stream",
    }
}

fn serve_file(path: &Path, attachment: Option<&str>) -> Response<Cursor<Vec<u8>>> {
    if !path.is_file() {
        return json_response(404, &serde_json::json!({"error": "Not found"}));
    }
    match fs::read(path) {
        Ok(bytes) => build_response(200, bytes, mime_for_path(path), attachment),
        Err(_) => json_response(404, &serde_json::json!({"error": "Not found"})),
    }
}

fn parse_build_route(path: &str) -> Option<(&str, &str)> {
    let rest = path.strip_prefix("/builds/")?;
    let (build_id, file) = rest.split_once('/')?;
    if build_id.len() != 32 || !build_id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    if file == "resume.pdf" || file == "previews.zip" {
        return Some((build_id, file));
    }
    if let Some(inner) = file.strip_prefix("preview-").and_then(|s| s.strip_suffix(".png"))
        && !inner.is_empty()
        && inner.bytes().all(|b| b.is_ascii_digit())
    {
        return Some((build_id, file));
    }
    None
}

fn handle_request(mut req: Request, state: &EditorState, port: u16) {
    if !is_trusted_request(&req, port) {
        let _ = req.respond(json_response(
            403,
            &serde_json::json!({"error": "Only this local editor origin is allowed"}),
        ));
        return;
    }

    let url = req.url().to_string();
    let (path, query) = match url.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (url.as_str(), None),
    };

    let response = match req.method() {
        Method::Get => handle_get(path, query, state),
        Method::Post => handle_post(&mut req, path, state),
        _ => json_response(405, &serde_json::json!({"error": "Method not allowed"})),
    };
    let _ = req.respond(response);
}

fn handle_get(path: &str, query: Option<&str>, state: &EditorState) -> Response<Cursor<Vec<u8>>> {
    if path == "/api/session" {
        let guard = state.inner.lock().unwrap();
        let source = fs::read_to_string(&state.draft).unwrap_or_default();
        let templates: Vec<_> = load_registry(&state.skill_dir)
            .map(|list| list.into_iter().map(|t| t.to_api_item()).collect())
            .unwrap_or_default();
        let logos = state.logos_for_api().unwrap_or_default();
        return json_response(
            200,
            &serde_json::json!({
                "token": state.token,
                "source": source,
                "source_name": "resume.md",
                "default_pages": guard.pages,
                "font_size": guard.font_size,
                "logos": logos,
                "templates": templates,
                "template_id": guard.template_id,
                "paper": guard.paper.name()
            }),
        );
    }

    if path == "/api/draft" {
        return serve_file(&state.draft, Some("resume.md"));
    }

    if matches!(
        path,
        "/" | "/index.html"
            | "/editor/styles.css"
            | "/editor/bundle.js"
            | "/editor/bundle.css"
            | "/editor/resume.css"
    ) {
        let fname = if path == "/" {
            "index.html"
        } else {
            path.rsplit('/').next().unwrap()
        };
        return serve_file(&state.skill_dir.join("assets/editor").join(fname), None);
    }

    if matches!(
        path,
        "/assets/serif-fonts/texgyretermes-regular.otf"
            | "/assets/serif-fonts/texgyretermes-bold.otf"
    ) {
        let fname = path.rsplit('/').next().unwrap();
        return serve_file(&state.skill_dir.join("assets/serif-fonts").join(fname), None);
    }

    if matches!(
        path,
        "/assets/fonts/NotoSansSC-Regular.ttf" | "/assets/fonts/NotoSansSC-Bold.ttf"
    ) {
        let fname = path.rsplit('/').next().unwrap();
        return serve_file(&state.skill_dir.join("assets/fonts").join(fname), None);
    }

    if let Some(thumb) = path.strip_prefix("/assets/templates/thumbnails/") {
        if let Ok(templates) = load_registry(&state.skill_dir) {
            let allowed = templates.iter().any(|t| {
                let api = t.to_api_item();
                api.thumbnails.values().any(|v| v == thumb)
            });
            if allowed {
                return serve_file(
                    &state
                        .skill_dir
                        .join("assets/templates/thumbnails")
                        .join(thumb),
                    None,
                );
            }
        }
        return json_response(404, &serde_json::json!({"error": "Unknown template thumbnail"}));
    }

    if let Some(name) = path.strip_prefix("/assets/logos/") {
        if name.contains('/') || name.contains('\\') || name.contains("..") {
            return json_response(404, &serde_json::json!({"error": "Unknown logo"}));
        }
        return match resolve_logo_path(&state.skill_dir, name) {
            Ok((_p, bytes)) => build_response(200, bytes, "image/svg+xml", None),
            Err(_) => json_response(404, &serde_json::json!({"error": "Unknown logo"})),
        };
    }

    if let Some((build_id, file)) = parse_build_route(path) {
        let dir = state.builds.join(build_id);
        if file == "previews.zip" {
            let mut previews: Vec<PathBuf> = fs::read_dir(&dir)
                .ok()
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.is_file()
                        && p.file_name()
                            .and_then(|s| s.to_str())
                            .is_some_and(|n| {
                                n.strip_prefix("preview-")
                                    .and_then(|r| r.strip_suffix(".png"))
                                    .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
                            })
                })
                .collect();
            if previews.is_empty() {
                return json_response(404, &serde_json::json!({"error": "Not found"}));
            }
            previews.sort_by_key(|p| extract_preview_number(&p.to_string_lossy()));
            let mut cursor = Cursor::new(Vec::new());
            {
                let mut zip = zip::ZipWriter::new(&mut cursor);
                let opts = zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated);
                for p in previews {
                    if let (Some(name), Ok(bytes)) =
                        (p.file_name().and_then(|s| s.to_str()), fs::read(&p))
                        && zip.start_file(name, opts).is_ok()
                    {
                        let _ = zip.write_all(&bytes);
                    }
                }
                let _ = zip.finish();
            }
            return build_response(
                200,
                cursor.into_inner(),
                "application/zip",
                Some("resume-previews.zip"),
            );
        }
        let force_download = query
            .map(|q| q.split('&').any(|pair| pair == "download=1"))
            .unwrap_or(false);
        let attachment = if file == "resume.pdf" || force_download {
            Some(file)
        } else {
            None
        };
        return serve_file(&dir.join(file), attachment);
    }

    json_response(404, &serde_json::json!({"error": "Not found"}))
}

fn handle_post(req: &mut Request, path: &str, state: &EditorState) -> Response<Cursor<Vec<u8>>> {
    let token_hdr = header_value(req, "X-Session-Token").unwrap_or("");
    if !constant_time_eq(token_hdr.as_bytes(), state.token.as_bytes()) {
        return json_response(
            403,
            &serde_json::json!({"error": "Invalid local editor session"}),
        );
    }
    if path != "/api/build" && path != "/api/save" {
        return json_response(404, &serde_json::json!({"error": "Not found"}));
    }
    let content_type = header_value(req, "Content-Type")
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .trim();
    if content_type != "application/json" {
        return json_response(415, &serde_json::json!({"error": "Expected JSON"}));
    }

    let length = req.body_length().unwrap_or(0);
    if !(1..=MAX_REQUEST_BYTES).contains(&length) {
        return json_response(
            400,
            &serde_json::json!({"error": "Request is too large or empty"}),
        );
    }
    let mut body_bytes = Vec::with_capacity(length.min(MAX_REQUEST_BYTES));
    if req
        .as_reader()
        .take((MAX_REQUEST_BYTES + 1) as u64)
        .read_to_end(&mut body_bytes)
        .is_err()
        || body_bytes.len() > MAX_REQUEST_BYTES
    {
        return json_response(
            400,
            &serde_json::json!({"error": "Request is too large or empty"}),
        );
    }

    let parsed: serde_json::Value = match serde_json::from_slice(&body_bytes) {
        Ok(v) => v,
        Err(e) => return json_response(400, &serde_json::json!({"error": format!("{e}")})),
    };
    let Some(obj) = parsed.as_object() else {
        return json_response(400, &serde_json::json!({"error": "Expected JSON object"}));
    };

    let Some(source) = obj.get("source").and_then(|v| v.as_str()) else {
        return json_response(400, &serde_json::json!({"error": "Missing or invalid source"}));
    };
    if source.len() > MAX_SOURCE_BYTES {
        return json_response(
            400,
            &serde_json::json!({"error": "Draft must contain at most 200000 UTF-8 bytes"}),
        );
    }
    let Some(revision_val) = obj.get("revision") else {
        return json_response(400, &serde_json::json!({"error": "Invalid draft revision"}));
    };
    if revision_val.is_boolean() || !revision_val.is_u64() {
        return json_response(400, &serde_json::json!({"error": "Invalid draft revision"}));
    }
    let revision = revision_val.as_u64().unwrap();

    let template_id_opt = match obj.get("template_id") {
        None => None,
        Some(v) => match v.as_str() {
            Some(s) => {
                if let Err(e) = get_template(&state.skill_dir, s) {
                    return json_response(400, &serde_json::json!({"error": e}));
                }
                Some(s.to_string())
            }
            None => {
                return json_response(400, &serde_json::json!({"error": "Invalid template ID"}));
            }
        },
    };

    let pages_opt = match obj.get("pages") {
        None => None,
        Some(v) => {
            if v.is_boolean() {
                return json_response(
                    400,
                    &serde_json::json!({"error": "Expected page count must be 1–20"}),
                );
            }
            match v.as_u64() {
                Some(n) => match validate_pages(n as usize) {
                    Ok(valid) => Some(valid),
                    Err(e) => return json_response(400, &serde_json::json!({"error": e})),
                },
                None => {
                    return json_response(
                        400,
                        &serde_json::json!({"error": "Expected page count must be 1–20"}),
                    );
                }
            }
        }
    };

    let font_size_opt = match obj.get("font_size") {
        None => None,
        Some(v) => {
            if v.is_boolean() {
                return json_response(
                    400,
                    &serde_json::json!({"error": "Font size must be 8–18 in steps of 0.5"}),
                );
            }
            match v.as_f64() {
                Some(f) => match validate_font_size(f) {
                    Ok(valid) => Some(valid),
                    Err(e) => return json_response(400, &serde_json::json!({"error": e})),
                },
                None => {
                    return json_response(
                        400,
                        &serde_json::json!({"error": "Font size must be 8–18 in steps of 0.5"}),
                    );
                }
            }
        }
    };

    let paper_opt = match obj.get("paper") {
        None => None,
        Some(v) => match v.as_str() {
            Some(s) => match PaperSize::parse(s) {
                Ok(p) => Some(p),
                Err(e) => return json_response(400, &serde_json::json!({"error": e})),
            },
            None => {
                return json_response(400, &serde_json::json!({"error": "Invalid paper size"}));
            }
        },
    };

    if path == "/api/build" {
        if source.trim().is_empty() {
            return json_response(
                400,
                &serde_json::json!({"error": "Draft must contain 1–200000 UTF-8 bytes"}),
            );
        }
        if pages_opt.is_none() {
            return json_response(
                400,
                &serde_json::json!({"error": "Expected page count must be 1–20"}),
            );
        }
    }

    let Ok(mut guard) = state.inner.try_lock() else {
        return json_response(
            409,
            &serde_json::json!({"error": "A save or build is running; try again when it finishes"}),
        );
    };

    let chosen_template = template_id_opt
        .clone()
        .unwrap_or_else(|| guard.template_id.clone());
    let chosen_paper = paper_opt.unwrap_or(guard.paper);

    if path == "/api/save" {
        match state.save_locked(
            &mut guard,
            source,
            revision,
            pages_opt,
            font_size_opt,
            Some(&chosen_template),
            Some(chosen_paper),
        ) {
            Ok(val) => json_response(200, &val),
            Err(e) => json_response(
                500,
                &serde_json::json!({
                    "ok": false,
                    "revision": revision,
                    "source_saved": false,
                    "template_id": chosen_template,
                    "error": e
                }),
            ),
        }
    } else {
        let pages = pages_opt.unwrap();
        let font_size = font_size_opt.unwrap_or(10.5);
        match state.compile_locked(
            &mut guard,
            source,
            pages,
            revision,
            font_size,
            &chosen_template,
            chosen_paper,
        ) {
            Ok((status, val)) => json_response(status, &val),
            Err(e) => {
                let saved = fs::read_to_string(&state.draft)
                    .map(|s| s == source)
                    .unwrap_or(false);
                json_response(
                    500,
                    &serde_json::json!({
                        "ok": false,
                        "revision": revision,
                        "source_saved": saved,
                        "template_id": chosen_template,
                        "error": e
                    }),
                )
            }
        }
    }
}

pub fn open_system_browser(url: &str) {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
}

pub struct RunningServer {
    pub port: u16,
    pub state: Arc<EditorState>,
    server: Arc<Server>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl RunningServer {
    pub fn start(state: Arc<EditorState>, port: u16) -> Result<Self, String> {
        let server = Server::http(("127.0.0.1", port))
            .map_err(|e| format!("Failed binding local preview server on 127.0.0.1:{port}: {e}"))?;
        let actual_port = server
            .server_addr()
            .to_ip()
            .map(|a| a.port())
            .unwrap_or(port);
        let server = Arc::new(server);
        let srv_clone = Arc::clone(&server);
        let state_clone = Arc::clone(&state);
        let handle = std::thread::spawn(move || {
            for request in srv_clone.incoming_requests() {
                let st = Arc::clone(&state_clone);
                std::thread::spawn(move || {
                    handle_request(request, &st, actual_port);
                });
            }
        });
        Ok(Self {
            port: actual_port,
            state,
            server,
            handle: Some(handle),
        })
    }

    pub fn stop(mut self) {
        self.server.unblock();
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn run_preview_server(
    skill_dir: PathBuf,
    tool_workspace: PathBuf,
    workspace: &Path,
    source: Option<&Path>,
    pages: usize,
    port: u16,
    no_open: bool,
    engine: EngineChoice,
    bundle: Option<String>,
) -> Result<(), String> {
    let state = Arc::new(EditorState::new(
        skill_dir,
        tool_workspace,
        workspace,
        source,
        pages,
        engine,
        bundle.unwrap_or_else(|| DEFAULT_TECTONIC_BUNDLE.to_string()),
    )?);
    let server = Server::http(("127.0.0.1", port))
        .map_err(|e| format!("Failed binding local preview server on 127.0.0.1:{port}: {e}"))?;
    let actual_port = server
        .server_addr()
        .to_ip()
        .map(|a| a.port())
        .unwrap_or(port);
    let url = format!("http://127.0.0.1:{actual_port}/");
    println!("Resume editor: {url}");
    println!("Saved draft: {}", state.draft.display());
    println!("Press Ctrl+C to stop. Only the local computer can connect.");
    if !no_open {
        open_system_browser(&url);
    }
    for request in server.incoming_requests() {
        let st = Arc::clone(&state);
        std::thread::spawn(move || {
            handle_request(request, &st, actual_port);
        });
    }
    Ok(())
}
