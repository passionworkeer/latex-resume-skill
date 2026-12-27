use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use latex_resume::build::{
    BuildOptions, DEFAULT_BUILD_TIMEOUT_SECS, DEFAULT_PREVIEW_DPI, DEFAULT_TECTONIC_BUNDLE,
    EngineChoice, build_resume,
};
use latex_resume::init::init_workspace;
use latex_resume::logos::{add_custom_logo, known_logo_ids, load_catalogue};
use latex_resume::markdown::{convert_markdown, lint_markdown};
use latex_resume::preview::run_preview_server;
use latex_resume::setup::{diagnose, ensure_engine, ensure_fonts, fetch_school_logos};
use latex_resume::skill::resolve_skill_dir;
use latex_resume::templates::{PaperSize, get_template, load_registry, sync_template_files};
use latex_resume::verify::{render_pdf_thumbnail, render_pdf_to_pngs, verify_pdf};

#[derive(Parser)]
#[command(
    name = "latex-resume",
    version,
    about = "Lightweight pure-Rust core for evidence-based LaTeX resume compilation, verification, rendering, and live preview."
)]
struct Cli {
    /// Path to the latex-resume skill directory (auto-detected if omitted)
    #[arg(long, global = true)]
    skill_dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Diagnose environment readiness (engine, fonts, templates, logos) as JSON
    Doctor {
        #[arg(long, default_value = ".")]
        workspace: PathBuf,
    },

    /// Install/verify portable Tectonic engine and prepare static Noto Sans SC fonts in pure Rust
    Setup {
        #[arg(long, default_value = ".")]
        workspace: PathBuf,
        /// Read-only dependency check (alias for doctor)
        #[arg(long)]
        check: bool,
        /// Only prepare fonts
        #[arg(long, hide = true)]
        fonts_only: bool,
    },

    /// Scaffold a private resume workspace with starter Markdown and STAR/XYZ evidence ledger
    Init {
        /// Target workspace directory (recommended under private/)
        #[arg(long)]
        dir: PathBuf,
        /// Starter example language: zh, en, quant-zh, quant
        #[arg(long, default_value = "zh")]
        lang: String,
        /// Initial template ID
        #[arg(long, default_value = "classic")]
        template: String,
        /// Paper size: a4 or letter
        #[arg(long, default_value = "a4")]
        paper: String,
    },

    /// Statically validate resume Markdown syntax, logos, and density before TeX compilation
    Lint {
        #[arg(long)]
        source: PathBuf,
        #[arg(long, default_value = "classic")]
        template: String,
        #[arg(long, default_value_t = 10.5)]
        font_size: f64,
        #[arg(long, default_value = "a4")]
        paper: String,
    },

    /// Compile Markdown resume into LaTeX, PDF, verification report, and PNG previews
    Build {
        #[arg(long)]
        source: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value = "auto")]
        engine: String,
        #[arg(long, default_value_t = 1)]
        pages: usize,
        #[arg(long, default_value_t = 10.5)]
        font_size: f64,
        #[arg(long, default_value = "classic")]
        template: String,
        #[arg(long, default_value = "a4")]
        paper: String,
        #[arg(long)]
        avatar: Option<PathBuf>,
        #[arg(long)]
        only_cached: bool,
        #[arg(long, default_value = DEFAULT_TECTONIC_BUNDLE)]
        bundle: String,
        #[arg(long, default_value_t = DEFAULT_PREVIEW_DPI)]
        dpi: f32,
        #[arg(long, default_value_t = DEFAULT_BUILD_TIMEOUT_SECS)]
        timeout: u64,
        #[arg(long, default_value = ".")]
        workspace: PathBuf,
    },

    /// Verify a compiled PDF against expected text, page count, glyph bounds, and TeX log; render PNGs
    Verify {
        #[arg(long)]
        pdf: PathBuf,
        #[arg(long, conflicts_with = "source")]
        expected: Option<PathBuf>,
        #[arg(long, conflicts_with = "expected")]
        source: Option<PathBuf>,
        #[arg(long, default_value_t = 1)]
        pages: usize,
        #[arg(long)]
        log: Option<PathBuf>,
        #[arg(long)]
        report: Option<PathBuf>,
        #[arg(long)]
        render: Option<PathBuf>,
        #[arg(long, default_value_t = DEFAULT_PREVIEW_DPI)]
        dpi: f32,
        /// Fail if the PDF contains any embedded raster images (used for image-reconstruction verification)
        #[arg(long)]
        forbid_raster_images: bool,
    },

    /// Launch the local visual Tiptap resume editor backed by in-process Rust build & verification
    Preview {
        #[arg(long, default_value = "private/editor")]
        workspace: PathBuf,
        #[arg(long)]
        source: Option<PathBuf>,
        #[arg(long, default_value_t = 1)]
        pages: usize,
        #[arg(long, default_value_t = 8765)]
        port: u16,
        #[arg(long)]
        no_open: bool,
        #[arg(long, default_value = "auto")]
        engine: String,
        #[arg(long, default_value = ".")]
        tool_workspace: PathBuf,
    },

    /// List registered resume templates (text or JSON)
    Templates {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        category: Option<String>,
    },

    /// List bundled, school, local, and custom SVG logos (text or JSON)
    Logos {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        query: Option<String>,
    },

    /// Validate and install a custom SVG logo into assets/logos/custom/
    AddLogo {
        #[arg(long)]
        file: PathBuf,
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        name: Option<String>,
    },

    /// Download optional pinned Chinese university SVGs into ignored assets/logos/local/
    FetchSchoolLogos {
        #[arg(long, conflicts_with = "all")]
        school: Option<String>,
        #[arg(long, conflicts_with = "school")]
        all: bool,
    },

    /// Regenerate all assets/templates/*.tex files from assets/templates/registry.json
    SyncTemplates,

    /// Render page 1 of a PDF to a fixed-width PNG thumbnail
    Thumbnail {
        #[arg(long)]
        pdf: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value_t = 320.0)]
        width: f32,
    },
}

fn run() -> Result<i32, String> {
    let cli = Cli::parse();
    let skill_dir = resolve_skill_dir(cli.skill_dir.as_deref())?;

    match cli.command {
        Commands::Doctor { workspace } => {
            let ws = workspace.canonicalize().unwrap_or(workspace);
            let report = diagnose(&skill_dir, &ws);
            println!("{}", serde_json::to_string_pretty(&report).unwrap());
            Ok(if report.ready { 0 } else { 1 })
        }
        Commands::Setup {
            workspace,
            check,
            fonts_only,
        } => {
            fs::create_dir_all(&workspace)
                .map_err(|e| format!("Failed creating workspace: {e}"))?;
            let ws = workspace
                .canonicalize()
                .map_err(|e| format!("Failed resolving workspace: {e}"))?;
            if check {
                let report = diagnose(&skill_dir, &ws);
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
                return Ok(if report.ready { 0 } else { 1 });
            }
            if fonts_only {
                ensure_fonts(&skill_dir, &ws)?;
                return Ok(0);
            }
            let engine_path = ensure_engine(&skill_dir, &ws)?;
            eprintln!("TeX engine ready: {}", engine_path.display());
            ensure_fonts(&skill_dir, &ws)?;
            println!(
                "Ready. Pure-Rust core active (zero Python/.venv/PyMuPDF). Engine: {}",
                engine_path.display()
            );
            Ok(0)
        }
        Commands::Init {
            dir,
            lang,
            template,
            paper,
        } => {
            let paper = PaperSize::parse(&paper)?;
            let created = init_workspace(&skill_dir, &dir, &lang, &template, paper)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "ok": true,
                    "workspace": dir.to_string_lossy(),
                    "template": template,
                    "paper": paper.name(),
                    "files": created.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>()
                }))
                .unwrap()
            );
            Ok(0)
        }
        Commands::Lint {
            source,
            template,
            font_size,
            paper,
        } => {
            let text = fs::read_to_string(&source)
                .map_err(|e| format!("Failed reading {}: {e}", source.display()))?;
            let tpl = get_template(&skill_dir, &template)?;
            let paper = PaperSize::parse(&paper)?;
            let logos = known_logo_ids(&skill_dir)?;
            let report = lint_markdown(&text, &tpl, font_size, paper, &logos);
            println!("{}", serde_json::to_string_pretty(&report).unwrap());
            Ok(if report.valid { 0 } else { 1 })
        }
        Commands::Build {
            source,
            output,
            engine,
            pages,
            font_size,
            template,
            paper,
            avatar,
            only_cached,
            bundle,
            dpi,
            timeout,
            workspace,
        } => {
            let ws = workspace.canonicalize().unwrap_or(workspace);
            let opts = BuildOptions {
                skill_dir,
                workspace: ws,
                source,
                output,
                engine: EngineChoice::parse(&engine)?,
                pages,
                font_size,
                template_id: template,
                paper: PaperSize::parse(&paper)?,
                avatar,
                only_cached,
                bundle,
                dpi,
                timeout_secs: timeout,
            };
            let outcome = build_resume(&opts)?;
            println!("{}", serde_json::to_string_pretty(&outcome.report).unwrap());
            Ok(if outcome.report.passed { 0 } else { 1 })
        }
        Commands::Verify {
            pdf,
            expected,
            source,
            pages,
            log,
            report,
            render,
            dpi,
            forbid_raster_images,
        } => {
            let expected_text = if let Some(src_path) = source {
                let raw = fs::read_to_string(&src_path)
                    .map_err(|e| format!("Failed reading source: {e}"))?;
                let tpl = get_template(&skill_dir, "classic")?;
                let logos = known_logo_ids(&skill_dir)?;
                convert_markdown(&raw, &tpl, 10.5, PaperSize::A4, None, &logos)?.expected_text
            } else if let Some(exp_path) = expected {
                fs::read_to_string(&exp_path)
                    .map_err(|e| format!("Failed reading expected text: {e}"))?
            } else {
                return Err("Provide either --expected or --source".to_string());
            };

            let (mut rep, actual) = verify_pdf(&pdf, &expected_text, pages, log.as_deref())?;
            if forbid_raster_images && rep.embedded_raster_images > 0 {
                rep.passed = false;
            }
            if let Some(prefix) = render {
                let pngs = render_pdf_to_pngs(&pdf, &prefix, dpi)?;
                rep.previews = Some(
                    pngs.iter()
                        .map(|p| p.to_string_lossy().to_string())
                        .collect(),
                );
            }
            let target = report.unwrap_or_else(|| pdf.with_extension("verification.json"));
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed creating report dir: {e}"))?;
            }
            let json = serde_json::to_string_pretty(&rep).unwrap();
            fs::write(&target, format!("{json}\n"))
                .map_err(|e| format!("Failed writing report: {e}"))?;
            fs::write(target.with_extension("extracted.txt"), &actual)
                .map_err(|e| format!("Failed writing extracted text: {e}"))?;
            println!("{json}");
            Ok(if rep.passed { 0 } else { 1 })
        }
        Commands::Preview {
            workspace,
            source,
            pages,
            port,
            no_open,
            engine,
            tool_workspace,
        } => {
            let tool_ws = tool_workspace.canonicalize().unwrap_or(tool_workspace);
            run_preview_server(
                skill_dir,
                tool_ws,
                &workspace,
                source.as_deref(),
                pages,
                port,
                no_open,
                EngineChoice::parse(&engine)?,
                None,
            )?;
            Ok(0)
        }
        Commands::Templates { json, category } => {
            let mut list = load_registry(&skill_dir)?;
            if let Some(cat) = category {
                let lower = cat.to_ascii_lowercase();
                list.retain(|t| t.category.to_ascii_lowercase() == lower);
            }
            if json {
                let api: Vec<_> = list.iter().map(|t| t.to_api_item()).collect();
                println!("{}", serde_json::to_string_pretty(&api).unwrap());
            } else {
                for t in list {
                    println!(
                        "{:<20} {:<10} [{}] {}",
                        t.id, t.name, t.category_label, t.description
                    );
                }
            }
            Ok(0)
        }
        Commands::Logos { json, query } => {
            let cat = load_catalogue(&skill_dir)?;
            let q = query.map(|s| s.to_ascii_lowercase());
            let items: Vec<_> = cat
                .into_values()
                .filter(|item| match &q {
                    None => true,
                    Some(needle) => {
                        let hay = format!(
                            "{} {} {} {}",
                            item.id,
                            item.name,
                            item.english_name.as_deref().unwrap_or(""),
                            item.aliases.join(" ")
                        )
                        .to_ascii_lowercase();
                        hay.contains(needle)
                    }
                })
                .collect();
            if json {
                println!("{}", serde_json::to_string_pretty(&items).unwrap());
            } else {
                for item in items {
                    println!("{:<20} {:<18} [{}]", item.id, item.name, item.storage);
                }
            }
            Ok(0)
        }
        Commands::AddLogo { file, id, name: _ } => {
            let (slug, dest) = add_custom_logo(&skill_dir, &file, id.as_deref())?;
            println!("Successfully installed custom logo: {slug} -> {}", dest.display());
            println!("You can now use ![logo:{slug}] in your resume Markdown.");
            Ok(0)
        }
        Commands::FetchSchoolLogos { school, all } => {
            let (ok, failed) = fetch_school_logos(&skill_dir, school.as_deref(), all)?;
            println!("{ok} local schools downloaded; {failed} rejected or failed.");
            Ok(0)
        }
        Commands::SyncTemplates => {
            let count = sync_template_files(&skill_dir)?;
            println!("Synced {count} LaTeX template files from registry.json.");
            Ok(0)
        }
        Commands::Thumbnail { pdf, output, width } => {
            render_pdf_thumbnail(&pdf, &output, width)?;
            println!("Rendered thumbnail: {}", output.display());
            Ok(0)
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code as u8),
        Err(msg) => {
            eprintln!("Error: {msg}");
            ExitCode::from(1)
        }
    }
}
