use std::fs;
use std::path::{Path, PathBuf};

use crate::templates::{PaperSize, get_template};

pub fn init_workspace(
    skill_dir: &Path,
    target_dir: &Path,
    lang: &str,
    template_id: &str,
    paper: PaperSize,
) -> Result<Vec<PathBuf>, String> {
    get_template(skill_dir, template_id)?;
    let example_file = match lang.to_ascii_lowercase().as_str() {
        "zh" | "cn" | "zh-cn" => "example-zh.md",
        "en" | "en-us" => "example-en.md",
        "quant-zh" => "example-quant-zh.md",
        "quant" | "quant-en" => "example-quant.md",
        other => {
            return Err(format!(
                "Unsupported init language '{other}'; choose zh, en, quant-zh, or quant"
            ));
        }
    };

    if target_dir.join("resume.md").exists() {
        return Err(format!(
            "Workspace already contains {}; choose a new directory or edit the existing draft.",
            target_dir.join("resume.md").display()
        ));
    }

    fs::create_dir_all(target_dir)
        .map_err(|e| format!("Failed creating workspace {}: {e}", target_dir.display()))?;
    fs::create_dir_all(target_dir.join("reference"))
        .map_err(|e| format!("Failed creating reference dir: {e}"))?;

    let src = skill_dir.join("assets/templates").join(example_file);
    let resume_dest = target_dir.join("resume.md");
    fs::copy(&src, &resume_dest)
        .map_err(|e| format!("Failed copying starter template {}: {e}", src.display()))?;

    let settings_dest = target_dir.join("editor-settings.json");
    let settings = serde_json::json!({
        "pages": 1,
        "font_size": 10.5,
        "template_id": template_id,
        "paper": paper.name()
    });
    fs::write(
        &settings_dest,
        format!("{}\n", serde_json::to_string_pretty(&settings).unwrap()),
    )
    .map_err(|e| format!("Failed writing editor-settings.json: {e}"))?;

    let evidence_dest = target_dir.join("evidence.md");
    let evidence_scaffold = "# Evidence & Interview Ledger (Private)\n\n\
        > Keep this file in a Git-ignored workspace (`private/`). Record factual basis, measurement conditions, and unresolved questions before editing `resume.md`.\n\n\
        ## Target Role & JD Signals\n\n\
        - **Target Role:** \n\
        - **Must-Have Skills:** \n\
        - **Scale / Performance Constraints:** \n\n\
        ## Claim Verification Ledger\n\n\
        | Claim / Bullet | Source / Evidence | Measurement Condition | Open Question |\n\
        | --- | --- | --- | --- |\n\
        | (example) Reduced P99 latency | Benchmark / PR / user note | Workload, QPS, baseline | Any team vs personal split? |\n";
    fs::write(&evidence_dest, evidence_scaffold)
        .map_err(|e| format!("Failed writing evidence.md: {e}"))?;

    Ok(vec![resume_dest, settings_dest, evidence_dest])
}
