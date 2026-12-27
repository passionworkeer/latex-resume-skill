use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::markdown::is_valid_logo_slug;

const MAX_SVG_BYTES: usize = 500_000;

const ALLOWED_SVG_ELEMENTS: &[&str] = &[
    "svg",
    "title",
    "desc",
    "path",
    "g",
    "circle",
    "rect",
    "ellipse",
    "line",
    "polyline",
    "polygon",
];

const ALLOWED_PRESENTATION_PROPS: &[&str] = &[
    "fill",
    "fill-rule",
    "fill-opacity",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-opacity",
    "stroke-miterlimit",
    "opacity",
    "clip-rule",
];

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LogoEntry {
    pub id: String,
    pub name: String,
    pub file: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default = "default_storage")]
    pub storage: String,
    #[serde(default)]
    pub local: bool,
    #[serde(default)]
    pub custom: bool,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub english_name: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub individual_license: Option<String>,
    #[serde(default)]
    pub brand_url: Option<String>,
    #[serde(default)]
    pub guidelines_url: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

fn default_storage() -> String {
    "bundled".to_string()
}

#[derive(Debug, Deserialize)]
struct ManifestFile {
    icons: Vec<LogoEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UniversitySourceEntry {
    pub id: String,
    pub name: String,
    pub english_name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub source_svg_url: String,
    pub source_svg_sha256: String,
    pub source_repository_commit: String,
    pub license_status: String,
    pub official_url: String,
}

#[derive(Debug, Deserialize)]
struct UniversitySourcesWrapper {
    entries: Vec<UniversitySourceEntry>,
}

#[derive(Debug, Deserialize)]
struct FullManifestFile {
    university_sources: Option<UniversitySourcesWrapper>,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn contains_forbidden_attr_value(val: &str) -> bool {
    let lower = val.to_ascii_lowercase();
    if lower.contains("javascript:")
        || lower.contains("http:")
        || lower.contains("https:")
        || lower.contains("file:")
        || lower.contains("data:")
        || lower.contains("@import")
    {
        return true;
    }
    // Check `url\s*(`
    let bytes = lower.as_bytes();
    let mut idx = 0;
    while let Some(pos) = lower[idx..].find("url") {
        let abs = idx + pos + 3;
        let rest = lower[abs..].trim_start();
        if rest.starts_with('(') {
            return true;
        }
        idx = abs;
    }
    let _ = bytes;
    false
}

/// Strict XML allowlist validation for SVGs (rejects DTDs, entities, scripts, external links, CSS styles).
pub fn validate_svg(data: &[u8]) -> Result<(), String> {
    if data.len() > MAX_SVG_BYTES {
        return Err("SVG is too large or contains a DTD/entity".to_string());
    }
    let text = std::str::from_utf8(data).map_err(|_| "SVG must be valid UTF-8".to_string())?;
    let upper = text.to_ascii_uppercase();
    if upper.contains("<!DOCTYPE") || upper.contains("<!ENTITY") {
        return Err("SVG is too large or contains a DTD/entity".to_string());
    }
    let doc = roxmltree::Document::parse(text).map_err(|e| format!("Invalid SVG XML: {e}"))?;
    let root = doc.root_element();
    if root.tag_name().name() != "svg" {
        return Err("Expected an SVG root".to_string());
    }
    for node in doc.descendants().filter(|n| n.is_element()) {
        let tag = node.tag_name().name();
        if !ALLOWED_SVG_ELEMENTS.contains(&tag) {
            return Err(format!("Unsupported SVG element: {tag}"));
        }
        for attr in node.attributes() {
            let key = attr.name().to_ascii_lowercase();
            let value = attr.value();
            if key.starts_with("on")
                || matches!(key.as_str(), "href" | "src" | "style")
                || contains_forbidden_attr_value(value)
            {
                return Err("SVG active content or external references are not allowed".to_string());
            }
        }
    }
    Ok(())
}

/// Expand plain inline presentation `style="..."` declarations to equivalent SVG attributes.
pub fn normalize_svg(raw: &[u8]) -> Result<Vec<u8>, String> {
    if validate_svg(raw).is_ok() {
        return Ok(raw.to_vec());
    }
    if raw.len() > MAX_SVG_BYTES {
        return Err("SVG is too large or contains a DTD/entity".to_string());
    }
    let text = std::str::from_utf8(raw).map_err(|_| "SVG must be valid UTF-8".to_string())?;
    let upper = text.to_ascii_uppercase();
    if upper.contains("<!DOCTYPE") || upper.contains("<!ENTITY") {
        return Err("SVG is too large or contains a DTD/entity".to_string());
    }
    let doc = roxmltree::Document::parse(text).map_err(|e| format!("Invalid SVG XML: {e}"))?;
    let root = doc.root_element();
    if root.tag_name().name() != "svg" {
        return Err("Expected an SVG root".to_string());
    }
    let mut out = String::with_capacity(text.len());
    serialize_normalized_node(root, true, &mut out)?;
    let bytes = out.into_bytes();
    validate_svg(&bytes)?;
    Ok(bytes)
}

fn escape_xml_attr(val: &str) -> String {
    val.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_xml_text(val: &str) -> String {
    val.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn serialize_normalized_node(
    node: roxmltree::Node<'_, '_>,
    is_root: bool,
    out: &mut String,
) -> Result<(), String> {
    let tag = node.tag_name().name();
    if !ALLOWED_SVG_ELEMENTS.contains(&tag) {
        return Err(format!("Unsupported SVG element: {tag}"));
    }
    out.push('<');
    out.push_str(tag);
    if is_root {
        let ns = node
            .tag_name()
            .namespace()
            .unwrap_or("http://www.w3.org/2000/svg");
        out.push_str(" xmlns=\"");
        out.push_str(&escape_xml_attr(ns));
        out.push('"');
    }
    let mut attrs: BTreeMap<String, String> = BTreeMap::new();
    for attr in node.attributes() {
        let key = attr.name();
        let val = attr.value();
        if key.eq_ignore_ascii_case("style") {
            for decl in val.split(';') {
                let decl = decl.trim();
                if decl.is_empty() {
                    continue;
                }
                let Some((k, v)) = decl.split_once(':') else {
                    return Err("Unsupported inline SVG presentation style".to_string());
                };
                let k = k.trim();
                let v = v.trim();
                if !ALLOWED_PRESENTATION_PROPS.contains(&k)
                    || v.is_empty()
                    || contains_forbidden_attr_value(v)
                    || v.contains('@')
                    || v.contains('{')
                    || v.contains('}')
                {
                    return Err("Unsupported inline SVG presentation style".to_string());
                }
                attrs.insert(k.to_string(), v.to_string());
            }
        } else {
            attrs.insert(key.to_string(), val.to_string());
        }
    }
    for (k, v) in &attrs {
        out.push(' ');
        out.push_str(k);
        out.push_str("=\"");
        out.push_str(&escape_xml_attr(v));
        out.push('"');
    }
    let mut has_children = false;
    for child in node.children() {
        if child.is_element() || (child.is_text() && !child.text().unwrap_or("").trim().is_empty())
        {
            if !has_children {
                out.push('>');
                has_children = true;
            }
            if child.is_element() {
                serialize_normalized_node(child, false, out)?;
            } else if let Some(t) = child.text() {
                out.push_str(&escape_xml_text(t));
            }
        }
    }
    if has_children {
        out.push_str("</");
        out.push_str(tag);
        out.push('>');
    } else {
        out.push_str("/>");
    }
    Ok(())
}

pub fn svg_aspect_ratio(data: &[u8]) -> f64 {
    let Ok(text) = std::str::from_utf8(data) else {
        return 1.0;
    };
    let Ok(doc) = roxmltree::Document::parse(text) else {
        return 1.0;
    };
    let root = doc.root_element();
    if let Some(vb) = root.attribute("viewBox") {
        let nums: Vec<f64> = vb
            .replace(',', " ")
            .split_whitespace()
            .filter_map(|p| p.parse::<f64>().ok())
            .collect();
        if nums.len() == 4 && nums[3] > 0.0 && nums[2] > 0.0 {
            return nums[2] / nums[3];
        }
    }
    1.0
}

pub fn logo_dir(skill_dir: &Path) -> PathBuf {
    skill_dir.join("assets/logos")
}

fn is_symlink(path: &Path) -> bool {
    std::fs::symlink_metadata(path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

pub fn load_catalogue(skill_dir: &Path) -> Result<BTreeMap<String, LogoEntry>, String> {
    let dir = logo_dir(skill_dir);
    let manifest_raw = std::fs::read_to_string(dir.join("manifest.json"))
        .map_err(|e| format!("Failed reading logo manifest: {e}"))?;
    let mut items: Vec<LogoEntry> = serde_json::from_str::<ManifestFile>(&manifest_raw)
        .map_err(|e| format!("Invalid logo manifest: {e}"))?
        .icons;

    let local_dir = dir.join("local");
    if is_symlink(&local_dir) {
        return Err("Local logo directory cannot be a symlink".to_string());
    }
    let local_manifest = local_dir.join("manifest.json");
    if local_manifest.exists() {
        if is_symlink(&local_manifest) {
            return Err("Local logo manifest cannot be a symlink".to_string());
        }
        let raw = std::fs::read_to_string(&local_manifest)
            .map_err(|e| format!("Failed reading local logo manifest: {e}"))?;
        let local_items = serde_json::from_str::<ManifestFile>(&raw)
            .map_err(|e| format!("Invalid local logo manifest: {e}"))?
            .icons;
        for mut entry in local_items {
            entry.local = true;
            entry.storage = "local".to_string();
            items.push(entry);
        }
    }

    let custom_dir = dir.join("custom");
    if custom_dir.is_dir() && !is_symlink(&custom_dir) {
        let mut custom_paths: Vec<PathBuf> = std::fs::read_dir(&custom_dir)
            .map_err(|e| format!("Failed reading custom logo dir: {e}"))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("svg"))
            .collect();
        custom_paths.sort();
        for path in custom_paths {
            if is_symlink(&path) {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let slug = stem.to_ascii_lowercase();
            if !is_valid_logo_slug(&slug) {
                continue;
            }
            let Ok(raw) = std::fs::read(&path) else {
                continue;
            };
            if validate_svg(&raw).is_err() {
                continue;
            }
            let display_name = slug
                .split('-')
                .map(|part| {
                    let mut chars = part.chars();
                    match chars.next() {
                        Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            let filename = path.file_name().unwrap().to_string_lossy().to_string();
            items.push(LogoEntry {
                id: slug,
                name: display_name,
                file: filename,
                sha256: sha256_hex(&raw),
                category: Some("custom".to_string()),
                storage: "custom".to_string(),
                local: true,
                custom: true,
                aliases: Vec::new(),
                english_name: None,
                source: None,
                license: None,
                individual_license: None,
                brand_url: None,
                guidelines_url: None,
                color: None,
                extra: BTreeMap::new(),
            });
        }
    }

    let mut result: BTreeMap<String, LogoEntry> = BTreeMap::new();
    for item in items {
        if !is_valid_logo_slug(&item.id) || item.file != format!("{}.svg", item.id) {
            return Err("Invalid logo catalogue entry".to_string());
        }
        if !matches!(item.storage.as_str(), "bundled" | "schools" | "local" | "custom") {
            return Err("Invalid logo storage".to_string());
        }
        if let Some(existing) = result.get(&item.id) {
            if item.local && !existing.local {
                continue; // Published material wins over a legacy private download.
            }
            return Err("Duplicate logo catalogue entry".to_string());
        }
        result.insert(item.id.clone(), item);
    }
    Ok(result)
}

pub fn known_logo_ids(skill_dir: &Path) -> Result<HashSet<String>, String> {
    Ok(load_catalogue(skill_dir)?.into_keys().collect())
}

pub fn resolve_logo_path(skill_dir: &Path, filename: &str) -> Result<(PathBuf, Vec<u8>), String> {
    let dir = logo_dir(skill_dir);
    let catalogue = load_catalogue(skill_dir)?;
    for item in catalogue.values() {
        if item.file == filename {
            let storage = if item.storage.is_empty() {
                if item.local { "local" } else { "bundled" }
            } else {
                item.storage.as_str()
            };
            let storage_dir = if storage == "bundled" {
                dir.clone()
            } else {
                dir.join(storage)
            };
            let path = storage_dir.join(filename);
            if is_symlink(&storage_dir) || is_symlink(&path) {
                return Err("Logo path escapes its catalogue".to_string());
            }
            let resolved_dir = storage_dir
                .canonicalize()
                .map_err(|_| "Logo path escapes its catalogue".to_string())?;
            let resolved_path = path
                .canonicalize()
                .map_err(|_| "Logo path escapes its catalogue".to_string())?;
            if resolved_path.parent() != Some(resolved_dir.as_path()) {
                return Err("Logo path escapes its catalogue".to_string());
            }
            let raw = std::fs::read(&path).map_err(|e| format!("Failed reading logo: {e}"))?;
            if sha256_hex(&raw) != item.sha256 {
                return Err("Logo checksum mismatch".to_string());
            }
            validate_svg(&raw)?;
            return Ok((path, raw));
        }
    }
    Err("Unknown logo file".to_string())
}

/// Pure-Rust vector SVG -> single-page PDF conversion via `svg2pdf`.
pub fn svg_to_pdf_bytes(svg_data: &[u8]) -> Result<Vec<u8>, String> {
    validate_svg(svg_data)?;
    let tree = svg2pdf::usvg::Tree::from_data(svg_data, &svg2pdf::usvg::Options::default())
        .map_err(|e| format!("Failed parsing SVG vector tree: {e}"))?;
    svg2pdf::to_pdf(
        &tree,
        svg2pdf::ConversionOptions::default(),
        svg2pdf::PageOptions::default(),
    )
    .map_err(|e| format!("Failed converting SVG to vector PDF: {e}"))
}

pub fn prepare_logos(skill_dir: &Path, slugs: &[String], output_dir: &Path) -> Result<(), String> {
    if slugs.is_empty() {
        return Ok(());
    }
    let dir = logo_dir(skill_dir);
    let entries = load_catalogue(skill_dir)?;
    let target = output_dir.join("logos");
    std::fs::create_dir_all(&target).map_err(|e| format!("Failed creating logos dir: {e}"))?;

    let mut unique: Vec<String> = slugs.to_vec();
    unique.sort();
    unique.dedup();

    let mut used: Vec<LogoEntry> = Vec::new();
    for slug in &unique {
        let Some(item) = entries.get(slug) else {
            return Err(format!("Unknown logo: {slug}; see references/logos.md"));
        };
        let (_, data) = resolve_logo_path(skill_dir, &item.file)?;
        if sha256_hex(&data) != item.sha256 {
            return Err(format!("Logo checksum mismatch: {slug}"));
        }
        let pdf_bytes = svg_to_pdf_bytes(&data)?;
        std::fs::write(target.join(format!("{slug}.pdf")), &pdf_bytes)
            .map_err(|e| format!("Failed writing logo PDF: {e}"))?;
        std::fs::write(target.join(&item.file), &data)
            .map_err(|e| format!("Failed writing logo SVG: {e}"))?;
        used.push(item.clone());
    }

    for notice in ["LICENSE.simple-icons.md", "DISCLAIMER.simple-icons.md"] {
        let src = dir.join(notice);
        if src.is_file() {
            std::fs::copy(&src, target.join(notice))
                .map_err(|e| format!("Failed copying {notice}: {e}"))?;
        }
    }
    if used.iter().any(|u| u.storage == "schools") {
        for name in ["SOURCES.json", "RIGHTS.md", "LICENSE.upstream-collection.txt"] {
            let src = dir.join("schools").join(name);
            if src.is_file() {
                std::fs::copy(&src, target.join(format!("SCHOOL-{name}")))
                    .map_err(|e| format!("Failed copying school notice {name}: {e}"))?;
            }
        }
    }
    let sources_json = serde_json::to_string_pretty(&used)
        .map_err(|e| format!("Failed serializing logo sources: {e}"))?;
    std::fs::write(target.join("SOURCES.json"), format!("{sources_json}\n"))
        .map_err(|e| format!("Failed writing SOURCES.json: {e}"))?;
    Ok(())
}

pub fn add_custom_logo(
    skill_dir: &Path,
    svg_file: &Path,
    id_opt: Option<&str>,
) -> Result<(String, PathBuf), String> {
    if !svg_file.is_file() {
        return Err(format!("File not found: {}", svg_file.display()));
    }
    let raw = std::fs::read(svg_file).map_err(|e| format!("Failed reading SVG: {e}"))?;
    validate_svg(&raw)?;

    let raw_slug = match id_opt {
        Some(id) => id.to_ascii_lowercase(),
        None => svg_file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase(),
    };
    let slug: String = raw_slug
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug.trim_matches('-').to_string();
    if !is_valid_logo_slug(&slug) {
        return Err(
            "Logo ID must be 1–64 characters of lowercase alphanumeric and hyphens".to_string(),
        );
    }
    let dest_dir = logo_dir(skill_dir).join("custom");
    std::fs::create_dir_all(&dest_dir)
        .map_err(|e| format!("Failed creating custom logo dir: {e}"))?;
    let dest_file = dest_dir.join(format!("{slug}.svg"));
    std::fs::write(&dest_file, &raw)
        .map_err(|e| format!("Failed saving custom logo: {e}"))?;
    Ok((slug, dest_file))
}

pub fn load_university_sources(skill_dir: &Path) -> Result<Vec<UniversitySourceEntry>, String> {
    let raw = std::fs::read_to_string(logo_dir(skill_dir).join("manifest.json"))
        .map_err(|e| format!("Failed reading logo manifest: {e}"))?;
    let parsed: FullManifestFile =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid logo manifest: {e}"))?;
    Ok(parsed
        .university_sources
        .map(|w| w.entries)
        .unwrap_or_default())
}
