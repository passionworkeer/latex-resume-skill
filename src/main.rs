use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use latex_resume::init::init_workspace;
use latex_resume::logos::{add_custom_logo, known_logo_ids, load_catalogue};
use latex_resume::markdown::lint_markdown;
use latex_resume::skill::resolve_skill_dir;
use latex_resume::templates::{PaperSize, get_template, load_registry, sync_template_files};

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

    /// Regenerate all assets/templates/*.tex files from assets/templates/registry.json
    SyncTemplates,
}

fn run() -> Result<i32, String> {
    let cli = Cli::parse();
    let skill_dir = resolve_skill_dir(cli.skill_dir.as_deref())?;

    match cli.command {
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
                    "files": created.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>(),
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
            let paper = PaperSize::parse(&paper)?;
            let tpl = get_template(&skill_dir, &template)?;
            let logos = known_logo_ids(&skill_dir)?;
            let content = fs::read_to_string(&source)
                .map_err(|e| format!("Failed reading {}: {e}", source.display()))?;
            let report = lint_markdown(&content, &tpl, font_size, paper, &logos);
            println!("{}", serde_json::to_string_pretty(&report).unwrap());
            Ok(if report.valid { 0 } else { 1 })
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
            println!(
                "Successfully installed custom logo: {slug} -> {}",
                dest.display()
            );
            println!("You can now use ![logo:{slug}] in your resume Markdown.");
            Ok(0)
        }
        Commands::SyncTemplates => {
            let count = sync_template_files(&skill_dir)?;
            println!("Synced {count} LaTeX template files from registry.json.");
            Ok(0)
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code as u8),
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::from(1)
        }
    }
}
