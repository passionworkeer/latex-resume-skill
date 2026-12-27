use std::path::{Path, PathBuf};

/// Locate the `skills/latex-resume` directory cleanly across repo checkout, installed skill, or explicit override.
pub fn resolve_skill_dir(explicit: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(dir) = explicit {
        return validate_skill_dir(dir);
    }
    if let Ok(env_dir) = std::env::var("LATEX_RESUME_SKILL_DIR")
        && !env_dir.trim().is_empty()
    {
        return validate_skill_dir(Path::new(&env_dir));
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("skills/latex-resume"));
        candidates.push(cwd.clone());
        for ancestor in cwd.ancestors().skip(1) {
            candidates.push(ancestor.join("skills/latex-resume"));
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().skip(1) {
            candidates.push(ancestor.join("skills/latex-resume"));
            candidates.push(ancestor.to_path_buf());
        }
    }

    for candidate in candidates {
        if is_skill_dir(&candidate) {
            return candidate
                .canonicalize()
                .map_err(|e| format!("Failed resolving skill directory: {e}"));
        }
    }
    Err(
        "Could not locate latex-resume skill directory (expected SKILL.md and assets/templates/registry.json). Pass --skill-dir or set LATEX_RESUME_SKILL_DIR."
            .to_string(),
    )
}

fn is_skill_dir(path: &Path) -> bool {
    path.join("SKILL.md").is_file() && path.join("assets/templates/registry.json").is_file()
}

fn validate_skill_dir(path: &Path) -> Result<PathBuf, String> {
    if is_skill_dir(path) {
        return path
            .canonicalize()
            .map_err(|e| format!("Failed resolving skill directory: {e}"));
    }
    let nested = path.join("skills/latex-resume");
    if is_skill_dir(&nested) {
        return nested
            .canonicalize()
            .map_err(|e| format!("Failed resolving skill directory: {e}"));
    }
    Err(format!(
        "Invalid skill directory '{}': missing SKILL.md or assets/templates/registry.json",
        path.display()
    ))
}
