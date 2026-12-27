use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::build::{EngineChoice, select_engine};
use crate::fonts::instantiate_static_ttf;
use crate::logos::{load_catalogue, load_university_sources, logo_dir, normalize_svg, sha256_hex};
use crate::templates::load_registry;

#[derive(Debug, Deserialize)]
struct DownloadAsset {
    url: String,
    sha256: String,
    #[serde(default)]
    filename: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DownloadsLock {
    fonts: BTreeMap<String, DownloadAsset>,
    tectonic: BTreeMap<String, DownloadAsset>,
}

#[derive(Debug, Serialize, Deserialize)]
struct FontStamp {
    source_sha256: String,
    recipe: u32,
    files: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
pub struct DoctorReport {
    pub ready: bool,
    pub runtime: &'static str,
    pub version: &'static str,
    pub skill_dir: String,
    pub workspace: String,
    pub engine: Option<String>,
    pub engine_path: Option<String>,
    pub fonts_ready: bool,
    pub templates_count: usize,
    pub logos_count: usize,
    pub missing: Vec<String>,
}

fn load_lock(skill_dir: &Path) -> Result<DownloadsLock, String> {
    let path = skill_dir.join("scripts/downloads.json");
    let raw = fs::read_to_string(&path)
        .map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("Invalid downloads.json: {e}"))
}

#[allow(deprecated)]
fn build_http_agent(timeout_secs: u64) -> ureq::Agent {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .root_certs(ureq::tls::RootCerts::WebPki)
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_global(Some(std::time::Duration::from_secs(timeout_secs)))
        .build()
        .new_agent()
}

fn download_verified(asset: &DownloadAsset, dest: &Path) -> Result<PathBuf, String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating cache dir {}: {e}", parent.display()))?;
    }
    if dest.is_file() {
        let existing = fs::read(dest).map_err(|e| format!("Failed reading cache: {e}"))?;
        if sha256_hex(&existing) == asset.sha256 {
            return Ok(dest.to_path_buf());
        }
    }
    eprintln!("Downloading {}", asset.url);
    let agent = build_http_agent(180);
    let mut response = agent
        .get(&asset.url)
        .header("User-Agent", "latex-resume-skill/0.7")
        .call()
        .map_err(|e| format!("Download failed ({}): {e}", asset.url))?;
    let mut data = Vec::new();
    response
        .body_mut()
        .as_reader()
        .read_to_end(&mut data)
        .map_err(|e| format!("Failed reading download body: {e}"))?;

    if sha256_hex(&data) != asset.sha256 {
        return Err(format!(
            "Download checksum mismatch: {}",
            dest.file_name().unwrap_or_default().to_string_lossy()
        ));
    }
    let tmp = dest.with_extension("part");
    fs::write(&tmp, &data).map_err(|e| format!("Failed writing download temp file: {e}"))?;
    fs::rename(&tmp, dest).map_err(|e| format!("Failed moving downloaded file: {e}"))?;
    Ok(dest.to_path_buf())
}

fn platform_key() -> String {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        other => other,
    };
    let arch = match std::env::consts::ARCH {
        "arm64" => "aarch64",
        "amd64" => "x86_64",
        other => other,
    };
    format!("{os}-{arch}")
}

pub fn ensure_engine(skill_dir: &Path, workspace: &Path) -> Result<PathBuf, String> {
    let (_, existing) = select_engine(workspace, EngineChoice::Auto);
    if let Some(found) = existing {
        return Ok(found);
    }

    let lock = load_lock(skill_dir)?;
    let key = platform_key();
    let Some(info) = lock.tectonic.get(&key) else {
        return Err(format!(
            "No portable engine for {key}. Install Tectonic or XeLaTeX using your platform package manager, then rerun setup."
        ));
    };
    let filename = info
        .filename
        .as_deref()
        .ok_or("Missing filename in downloads.json")?;
    let archive_path = download_verified(info, &workspace.join(".cache").join(filename))?;

    let target_name = if cfg!(windows) {
        "tectonic.exe"
    } else {
        "tectonic"
    };
    let target = workspace.join(".tools/bin").join(target_name);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating .tools/bin: {e}"))?;
    }

    let archive_bytes =
        fs::read(&archive_path).map_err(|e| format!("Failed reading archive: {e}"))?;
    let binary_bytes = if filename.ends_with(".zip") {
        let mut zip = zip::ZipArchive::new(Cursor::new(&archive_bytes))
            .map_err(|e| format!("Failed opening zip archive: {e}"))?;
        let mut matches = Vec::new();
        for i in 0..zip.len() {
            let entry = zip
                .by_index(i)
                .map_err(|e| format!("Failed reading zip entry: {e}"))?;
            if Path::new(entry.name()).file_name().and_then(|s| s.to_str()) == Some(target_name)
                && entry.is_file()
            {
                matches.push(i);
            }
        }
        if matches.len() != 1 {
            return Err("Unexpected engine archive structure".to_string());
        }
        let mut entry = zip
            .by_index(matches[0])
            .map_err(|e| format!("Failed reading zip binary: {e}"))?;
        let mut buf = Vec::new();
        entry
            .read_to_end(&mut buf)
            .map_err(|e| format!("Failed extracting zip binary: {e}"))?;
        buf
    } else {
        let gz = flate2::read::GzDecoder::new(Cursor::new(&archive_bytes));
        let mut tar = tar::Archive::new(gz);
        let mut found: Vec<Vec<u8>> = Vec::new();
        for entry_res in tar
            .entries()
            .map_err(|e| format!("Failed reading tar archive: {e}"))?
        {
            let mut entry = entry_res.map_err(|e| format!("Failed reading tar entry: {e}"))?;
            if entry.header().entry_type().is_file() {
                let path = entry
                    .path()
                    .map_err(|e| format!("Invalid tar path: {e}"))?;
                if path.file_name().and_then(|s| s.to_str()) == Some(target_name) {
                    let mut buf = Vec::new();
                    entry
                        .read_to_end(&mut buf)
                        .map_err(|e| format!("Failed extracting tar binary: {e}"))?;
                    found.push(buf);
                }
            }
        }
        if found.len() != 1 {
            return Err("Unexpected engine archive structure".to_string());
        }
        found.remove(0)
    };

    fs::write(&target, &binary_bytes)
        .map_err(|e| format!("Failed writing tectonic binary: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&target, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("Failed setting executable bit: {e}"))?;
    }
    Ok(target)
}

pub fn ensure_fonts(skill_dir: &Path, workspace: &Path) -> Result<(), String> {
    let lock = load_lock(skill_dir)?;
    let font_dir = skill_dir.join("assets/fonts");
    fs::create_dir_all(&font_dir)
        .map_err(|e| format!("Failed creating fonts dir {}: {e}", font_dir.display()))?;

    let ofl_asset = lock
        .fonts
        .get("OFL.txt")
        .ok_or("Missing OFL.txt in downloads.json")?;
    let vf_asset = lock
        .fonts
        .get("NotoSansSC-Variable.ttf")
        .ok_or("Missing NotoSansSC-Variable.ttf in downloads.json")?;

    let stamp_path = font_dir.join("build.json");
    // Accept existing valid fonts (recipe 2 from Python or recipe 3 from Rust) if hashes verify.
    if stamp_path.is_file()
        && let Ok(raw) = fs::read_to_string(&stamp_path)
        && let Ok(prev) = serde_json::from_str::<FontStamp>(&raw)
        && prev.source_sha256 == vf_asset.sha256
        && (prev.recipe == 2 || prev.recipe == 3)
        && prev.files.len() == 2
        && font_dir.join("OFL.txt").is_file()
        && prev.files.iter().all(|(name, hash)| {
            let p = font_dir.join(name);
            p.is_file() && fs::read(&p).map(|b| sha256_hex(&b) == *hash).unwrap_or(false)
        })
    {
        return Ok(());
    }

    let ofl_cached = download_verified(ofl_asset, &workspace.join(".cache/OFL.txt"))?;
    fs::copy(&ofl_cached, font_dir.join("OFL.txt"))
        .map_err(|e| format!("Failed copying OFL.txt: {e}"))?;

    let vf_cached =
        download_verified(vf_asset, &workspace.join(".cache/NotoSansSC-Variable.ttf"))?;
    let vf_bytes =
        fs::read(&vf_cached).map_err(|e| format!("Failed reading variable font: {e}"))?;

    let mut hashes = BTreeMap::new();
    for (weight, style) in [(400.0f32, "Regular"), (700.0f32, "Bold")] {
        eprintln!("Preparing static font in pure Rust: NotoSansSC-{style}.ttf");
        let static_ttf = instantiate_static_ttf(&vf_bytes, Some(weight), style)?;
        let filename = format!("NotoSansSC-{style}.ttf");
        let dest = font_dir.join(&filename);
        fs::write(&dest, &static_ttf)
            .map_err(|e| format!("Failed writing {}: {e}", dest.display()))?;
        hashes.insert(filename, sha256_hex(&static_ttf));
    }

    let stamp = FontStamp {
        source_sha256: vf_asset.sha256.clone(),
        recipe: 3,
        files: hashes,
    };
    let json = serde_json::to_string_pretty(&stamp)
        .map_err(|e| format!("Failed serializing font stamp: {e}"))?;
    fs::write(&stamp_path, format!("{json}\n"))
        .map_err(|e| format!("Failed writing build.json: {e}"))?;
    Ok(())
}

pub fn diagnose(skill_dir: &Path, workspace: &Path) -> DoctorReport {
    let mut missing = Vec::new();
    let (engine_name, engine_path) = select_engine(workspace, EngineChoice::Auto);
    if engine_path.is_none() {
        missing.push("Tectonic or XeLaTeX".to_string());
    }
    let font_dir = skill_dir.join("assets/fonts");
    let mut fonts_ready = true;
    for style in ["Regular", "Bold"] {
        if !font_dir.join(format!("NotoSansSC-{style}.ttf")).is_file() {
            fonts_ready = false;
            missing.push(format!("Noto Sans SC {style}"));
        }
    }
    let templates_count = load_registry(skill_dir).map(|v| v.len()).unwrap_or(0);
    if templates_count == 0 {
        missing.push("Template registry".to_string());
    }
    let logos_count = load_catalogue(skill_dir).map(|m| m.len()).unwrap_or(0);

    DoctorReport {
        ready: missing.is_empty(),
        runtime: "rust-native (zero Python/.venv/PyMuPDF)",
        version: env!("CARGO_PKG_VERSION"),
        skill_dir: skill_dir.to_string_lossy().to_string(),
        workspace: workspace.to_string_lossy().to_string(),
        engine: engine_path.as_ref().map(|_| engine_name),
        engine_path: engine_path.map(|p| p.to_string_lossy().to_string()),
        fonts_ready,
        templates_count,
        logos_count,
        missing,
    }
}

pub fn fetch_school_logos(
    skill_dir: &Path,
    school_id: Option<&str>,
    all: bool,
) -> Result<(usize, usize), String> {
    let schools = load_university_sources(skill_dir)?;
    let selected: Vec<_> = if all {
        schools
    } else if let Some(id) = school_id {
        let lower = id.to_ascii_lowercase();
        let found: Vec<_> = schools.into_iter().filter(|s| s.id == lower).collect();
        if found.is_empty() {
            return Err(
                "Unknown school; see university_sources in assets/logos/manifest.json".to_string(),
            );
        }
        found
    } else {
        return Err("Pass --school <id> or --all".to_string());
    };

    let dest_dir = logo_dir(skill_dir).join("local");
    fs::create_dir_all(&dest_dir)
        .map_err(|e| format!("Failed creating local logo dir: {e}"))?;
    if fs::symlink_metadata(&dest_dir)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
    {
        return Err("Local logo directory cannot be a symlink".to_string());
    }
    let manifest_path = dest_dir.join("manifest.json");
    let mut existing: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    if manifest_path.is_file()
        && let Ok(raw) = fs::read_to_string(&manifest_path)
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw)
        && let Some(arr) = val.get("icons").and_then(|v| v.as_array())
    {
        for item in arr {
            if let Some(id) = item.get("id").and_then(|v| v.as_str()) {
                existing.insert(id.to_string(), item.clone());
            }
        }
    }

    let agent = build_http_agent(40);

    let mut successes = 0usize;
    let mut failures = 0usize;
    for school in &selected {
        let fetched: Result<Vec<u8>, String> = (|| {
            let mut resp = agent
                .get(&school.source_svg_url)
                .header("User-Agent", "latex-resume-school-assets/2")
                .call()
                .map_err(|e| format!("HTTP error: {e}"))?;
            let mut raw = Vec::new();
            resp.body_mut()
                .as_reader()
                .take(500_001)
                .read_to_end(&mut raw)
                .map_err(|e| format!("Read error: {e}"))?;
            if sha256_hex(&raw) != school.source_svg_sha256 {
                return Err("Pinned source checksum mismatch".to_string());
            }
            normalize_svg(&raw)
        })();

        match fetched {
            Ok(safe) => {
                let file_name = format!("{}.svg", school.id);
                let out_path = dest_dir.join(&file_name);
                if fs::symlink_metadata(&out_path)
                    .map(|m| m.file_type().is_symlink())
                    .unwrap_or(false)
                {
                    return Err("Local logo file cannot be a symlink".to_string());
                }
                fs::write(&out_path, &safe)
                    .map_err(|e| format!("Failed writing school SVG: {e}"))?;
                let entry = serde_json::json!({
                    "id": school.id,
                    "name": school.name,
                    "english_name": school.english_name,
                    "aliases": school.aliases,
                    "file": file_name,
                    "category": "school",
                    "local": true,
                    "source": school.source_svg_url,
                    "source_sha256": school.source_svg_sha256,
                    "sha256": sha256_hex(&safe),
                    "source_commit": school.source_repository_commit,
                    "license": school.license_status,
                    "individual_license": null,
                    "brand_url": school.official_url,
                    "guidelines_url": school.official_url,
                    "rights_notice": "Local download only; no redistribution grant is represented. Follow institution identity rules; no endorsement implied."
                });
                existing.insert(school.id.clone(), entry);
                successes += 1;
                eprintln!("Downloaded locally: {}", school.id);
            }
            Err(err) => {
                failures += 1;
                eprintln!("Unavailable: {} - {err}", school.id);
            }
        }
    }

    if !existing.is_empty() {
        let payload = serde_json::json!({
            "schema_version": 1,
            "rights_notice": "Private local downloads, excluded from Git. Institution artwork rights remain with their owners.",
            "icons": existing.into_values().collect::<Vec<_>>()
        });
        let tmp = manifest_path.with_extension("json.tmp");
        fs::write(
            &tmp,
            format!("{}\n", serde_json::to_string_pretty(&payload).unwrap()),
        )
        .map_err(|e| format!("Failed writing local manifest: {e}"))?;
        fs::rename(&tmp, &manifest_path)
            .map_err(|e| format!("Failed replacing local manifest: {e}"))?;
    }

    if successes == 0 || (failures > 0 && !all) {
        return Err(format!(
            "{successes} local schools downloaded; {failures} rejected or failed."
        ));
    }
    Ok((successes, failures))
}
