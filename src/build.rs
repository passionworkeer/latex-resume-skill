use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::logos::{known_logo_ids, prepare_logos};
use crate::markdown::{convert_markdown, validate_font_size};
use crate::templates::{PaperSize, get_template};
use crate::verify::{VerificationReport, render_pdf_to_pngs, validate_avatar_asset, verify_pdf};

pub const DEFAULT_TECTONIC_BUNDLE: &str =
    "https://data1b.fullyjustified.net/tlextras-2022.0r0.tar";
pub const DEFAULT_BUILD_TIMEOUT_SECS: u64 = 600;
pub const DEFAULT_PREVIEW_DPI: f32 = 120.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineChoice {
    Auto,
    Tectonic,
    XeLaTeX,
}

impl EngineChoice {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "tectonic" => Ok(Self::Tectonic),
            "xelatex" => Ok(Self::XeLaTeX),
            other => Err(format!(
                "Invalid engine '{other}'; choose auto, tectonic, or xelatex"
            )),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BuildOptions {
    pub skill_dir: PathBuf,
    pub workspace: PathBuf,
    pub source: PathBuf,
    pub output: PathBuf,
    pub engine: EngineChoice,
    pub pages: usize,
    pub font_size: f64,
    pub template_id: String,
    pub paper: PaperSize,
    pub avatar: Option<PathBuf>,
    pub only_cached: bool,
    pub bundle: String,
    pub dpi: f32,
    pub timeout_secs: u64,
}

#[derive(Debug, Clone)]
pub struct BuildOutcome {
    pub report: VerificationReport,
    pub previews: Vec<PathBuf>,
    pub pdf_path: PathBuf,
    pub tex_path: PathBuf,
    pub build_log: String,
    pub engine_used: String,
}

pub fn find_in_path(program: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(program);
        if candidate.is_file() {
            return Some(candidate);
        }
        #[cfg(windows)]
        {
            let with_exe = dir.join(format!("{program}.exe"));
            if with_exe.is_file() {
                return Some(with_exe);
            }
        }
    }
    None
}

pub fn select_engine(workspace: &Path, choice: EngineChoice) -> (String, Option<PathBuf>) {
    let bin_name = if cfg!(windows) {
        "tectonic.exe"
    } else {
        "tectonic"
    };
    let local_tectonic = workspace.join(".tools/bin").join(bin_name);
    let tectonic = if local_tectonic.is_file() {
        Some(local_tectonic)
    } else {
        find_in_path("tectonic")
    };
    let xelatex = find_in_path("xelatex");

    match choice {
        EngineChoice::Auto => {
            if tectonic.is_some() {
                ("tectonic".to_string(), tectonic)
            } else {
                ("xelatex".to_string(), xelatex)
            }
        }
        EngineChoice::Tectonic => ("tectonic".to_string(), tectonic),
        EngineChoice::XeLaTeX => ("xelatex".to_string(), xelatex),
    }
}

fn is_preview_png(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("preview-") else {
        return false;
    };
    let Some(digits) = rest.strip_suffix(".png") else {
        return false;
    };
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

fn is_avatar_artifact(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "avatar.png" | "avatar.jpg" | "avatar.jpeg" | "avatar.pdf"
    )
}

/// Invalidate only this builder's known outputs before any fallible work.
/// Never removes unrelated files, source files, or symlink targets.
pub fn clear_previous_results(out: &Path, source: &Path) -> Result<(), String> {
    let fixed_names = [
        "resume.pdf",
        "resume.log",
        "build.log",
        "verification.json",
        "verification.extracted.txt",
        "resume.tex",
        "expected-text.txt",
        "resume.aux",
        "resume.out",
        "resume.xdv",
    ];
    let mut candidates: Vec<PathBuf> = fixed_names.iter().map(|n| out.join(n)).collect();
    if let Ok(entries) = fs::read_dir(out) {
        for entry in entries.flatten() {
            let p = entry.path();
            if let Some(name) = p.file_name().and_then(|s| s.to_str())
                && (is_preview_png(name) || is_avatar_artifact(name))
            {
                candidates.push(p);
            }
        }
    }

    let source_canonical = source
        .canonicalize()
        .unwrap_or_else(|_| source.to_path_buf());

    for p in &candidates {
        if let Ok(meta) = fs::symlink_metadata(p) {
            if meta.is_dir() {
                return Err("A generated output path is occupied by a directory".to_string());
            }
            if let Ok(resolved) = p.canonicalize()
                && resolved == source_canonical
            {
                return Err("Source must not be a generated output file".to_string());
            }
        }
    }

    for p in &candidates {
        if fs::symlink_metadata(p).is_ok() {
            fs::remove_file(p)
                .map_err(|e| format!("Failed removing stale artifact {}: {e}", p.display()))?;
        }
    }
    Ok(())
}

fn copy_dir_contents(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst)
        .map_err(|e| format!("Failed creating directory {}: {e}", dst.display()))?;
    for entry in fs::read_dir(src)
        .map_err(|e| format!("Failed reading directory {}: {e}", src.display()))?
    {
        let entry = entry.map_err(|e| format!("Failed reading dir entry: {e}"))?;
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_contents(&path, &target)?;
        } else if path.is_file() {
            fs::copy(&path, &target)
                .map_err(|e| format!("Failed copying {} -> {}: {e}", path.display(), target.display()))?;
        }
    }
    Ok(())
}

pub struct ProcessResult {
    pub exit_code: i32,
    pub output: String,
    pub timed_out: bool,
}

/// Run a child command with bounded timeout and process-group cleanup.
pub fn run_command_bounded(
    program: &Path,
    args: &[String],
    cwd: &Path,
    timeout: Duration,
) -> Result<ProcessResult, String> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed spawning {}: {e}", program.display()))?;
    let pid = child.id();

    let mut stdout_handle = child.stdout.take();
    let mut stderr_handle = child.stderr.take();
    let out_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut r) = stdout_handle {
            let _ = r.read_to_end(&mut buf);
        }
        buf
    });
    let err_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut r) = stderr_handle {
            let _ = r.read_to_end(&mut buf);
        }
        buf
    });

    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) => {
                if start.elapsed() >= timeout {
                    timed_out = true;
                    terminate_process_tree(pid, &mut child);
                    break child.wait().ok();
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(e) => {
                terminate_process_tree(pid, &mut child);
                return Err(format!("Failed waiting for compiler process: {e}"));
            }
        }
    };

    let stdout_bytes = out_thread.join().unwrap_or_default();
    let stderr_bytes = err_thread.join().unwrap_or_default();
    let mut combined = String::from_utf8_lossy(&stdout_bytes).into_owned();
    combined.push_str(&String::from_utf8_lossy(&stderr_bytes));

    let exit_code = status.and_then(|s| s.code()).unwrap_or(-1);
    Ok(ProcessResult {
        exit_code,
        output: combined,
        timed_out,
    })
}

fn terminate_process_tree(pid: u32, child: &mut std::process::Child) {
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-9", &format!("-{pid}")])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = child.kill();
}

fn resolve_avatar_source(
    avatar_ref: &str,
    source_path: &Path,
    skill_dir: &Path,
    workspace: &Path,
) -> Result<PathBuf, String> {
    let raw_path = Path::new(avatar_ref);
    if raw_path.is_absolute() {
        if raw_path.is_file() {
            return Ok(raw_path.to_path_buf());
        }
        return Err(format!("Avatar image not found: {avatar_ref}"));
    }
    let mut candidates = Vec::new();
    if let Some(p) = source_path.parent() {
        candidates.push(p.join(raw_path));
        if let Some(pp) = p.parent() {
            candidates.push(pp.join(raw_path));
        }
    }
    candidates.push(workspace.join(raw_path));
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join(raw_path));
    }
    candidates.push(skill_dir.join("assets").join(raw_path));

    for cand in candidates {
        if cand.is_file() {
            return Ok(cand.canonicalize().unwrap_or(cand));
        }
    }
    Err(format!("Avatar image not found: {avatar_ref}"))
}

pub fn build_resume(opts: &BuildOptions) -> Result<BuildOutcome, String> {
    validate_font_size(opts.font_size)?;
    if opts.pages < 1 {
        return Err("--pages must be positive".to_string());
    }

    let skill_dir = opts
        .skill_dir
        .canonicalize()
        .map_err(|e| format!("Invalid skill directory: {e}"))?;
    let source_path = opts
        .source
        .canonicalize()
        .map_err(|e| format!("Source file not found {}: {e}", opts.source.display()))?;

    fs::create_dir_all(&opts.output)
        .map_err(|e| format!("Failed creating output dir {}: {e}", opts.output.display()))?;
    let out = opts
        .output
        .canonicalize()
        .map_err(|e| format!("Failed resolving output dir: {e}"))?;

    if out == skill_dir
        || out.starts_with(&skill_dir)
        || source_path.parent() == Some(out.as_path())
        || source_path == out.join("resume.tex")
        || source_path == out.join("expected-text.txt")
        || source_path == out.join("resume.pdf")
    {
        return Err(
            "Use a dedicated output directory outside the installed skill and source directory"
                .to_string(),
        );
    }

    clear_previous_results(&out, &source_path)?;

    let source_text = fs::read_to_string(&source_path)
        .map_err(|e| format!("Failed reading source {}: {e}", source_path.display()))?;
    let template = get_template(&skill_dir, &opts.template_id)?;
    let known_logos = known_logo_ids(&skill_dir)?;
    let avatar_override = opts
        .avatar
        .as_ref()
        .map(|p| p.to_string_lossy().to_string());

    let mut converted = convert_markdown(
        &source_text,
        &template,
        opts.font_size,
        opts.paper,
        avatar_override.as_deref(),
        &known_logos,
    )?;

    if let Some(ref avatar_ref) = converted.avatar {
        let avatar_src =
            resolve_avatar_source(avatar_ref, &source_path, &skill_dir, &opts.workspace)?;
        let ext = validate_avatar_asset(&avatar_src)?;
        let safe_name = format!("avatar{ext}");
        let dest_avatar = out.join(&safe_name);
        if avatar_src != dest_avatar {
            fs::copy(&avatar_src, &dest_avatar)
                .map_err(|e| format!("Failed staging avatar: {e}"))?;
        }
        converted.tex = converted
            .tex
            .replace(&format!("[{avatar_ref}]"), &format!("[{safe_name}]"));
    }

    let tex_path = out.join("resume.tex");
    let expected_path = out.join("expected-text.txt");
    fs::write(&tex_path, &converted.tex)
        .map_err(|e| format!("Failed writing resume.tex: {e}"))?;
    fs::write(&expected_path, &converted.expected_text)
        .map_err(|e| format!("Failed writing expected-text.txt: {e}"))?;

    // Stage fonts
    let fonts_dir = skill_dir.join("assets/fonts");
    for font_name in ["NotoSansSC-Regular.ttf", "NotoSansSC-Bold.ttf"] {
        let fp = fonts_dir.join(font_name);
        if !fp.is_file() {
            return Err(format!("Missing fonts; run setup first: {}", fp.display()));
        }
    }
    let out_fonts = out.join("fonts");
    copy_dir_contents(&fonts_dir, &out_fonts)?;
    let serif_dir = skill_dir.join("assets/serif-fonts");
    if serif_dir.is_dir() {
        copy_dir_contents(&serif_dir, &out_fonts)?;
    }

    // Stage template license notices
    let mut license_parts = Vec::new();
    for lic in &template.license_files {
        let p = skill_dir.join("assets/templates").join(lic);
        let text = fs::read_to_string(&p)
            .map_err(|e| format!("Missing template license {}: {e}", p.display()))?;
        license_parts.push(text);
    }
    fs::write(out.join("TEMPLATE-LICENSE.txt"), license_parts.join("\n\n"))
        .map_err(|e| format!("Failed writing TEMPLATE-LICENSE.txt: {e}"))?;

    // Prepare vector PDF logos in pure Rust via svg2pdf
    prepare_logos(&skill_dir, &converted.used_logos, &out)?;

    // Run TeX engine
    let (engine_name, executable_opt) = select_engine(&opts.workspace, opts.engine);
    let executable = executable_opt
        .ok_or_else(|| "No requested TeX engine available; run setup first".to_string())?;

    let mut args: Vec<String> = if engine_name == "tectonic" {
        let mut a = vec![
            "--untrusted".to_string(),
            "--keep-logs".to_string(),
            "--keep-intermediates".to_string(),
            "--bundle".to_string(),
            opts.bundle.clone(),
            "resume.tex".to_string(),
        ];
        if opts.only_cached {
            a.insert(0, "-C".to_string());
        }
        a
    } else {
        vec![
            "-no-shell-escape".to_string(),
            "-halt-on-error".to_string(),
            "-file-line-error".to_string(),
            "-interaction=nonstopmode".to_string(),
            "resume.tex".to_string(),
        ]
    };
    let _ = &mut args;

    let proc_res = run_command_bounded(
        &executable,
        &args,
        &out,
        Duration::from_secs(opts.timeout_secs),
    )?;
    let build_log_path = out.join("build.log");
    fs::write(&build_log_path, &proc_res.output)
        .map_err(|e| format!("Failed writing build.log: {e}"))?;

    if proc_res.timed_out {
        return Err(format!(
            "Compilation timed out after {}s; inspect {}",
            opts.timeout_secs,
            build_log_path.display()
        ));
    }

    let pdf_path = out.join("resume.pdf");
    if proc_res.exit_code != 0 || !pdf_path.is_file() {
        return Err(format!(
            "Compilation failed; inspect {}",
            build_log_path.display()
        ));
    }

    // In-process pure-Rust verification and PNG rendering
    let log_path = out.join("resume.log");
    let (mut report, extracted) = verify_pdf(
        &pdf_path,
        &converted.expected_text,
        opts.pages,
        Some(&log_path),
    )?;
    let previews = render_pdf_to_pngs(&pdf_path, &out.join("preview"), opts.dpi)?;
    report.previews = Some(
        previews
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
    );

    let report_json = serde_json::to_string_pretty(&report)
        .map_err(|e| format!("Failed serializing verification report: {e}"))?;
    fs::write(out.join("verification.json"), format!("{report_json}\n"))
        .map_err(|e| format!("Failed writing verification.json: {e}"))?;
    fs::write(out.join("verification.extracted.txt"), &extracted)
        .map_err(|e| format!("Failed writing verification.extracted.txt: {e}"))?;

    Ok(BuildOutcome {
        report,
        previews,
        pdf_path,
        tex_path,
        build_log: proc_res.output,
        engine_used: engine_name,
    })
}
