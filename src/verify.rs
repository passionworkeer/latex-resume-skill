use std::path::{Path, PathBuf};
use std::sync::Arc;

use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::vello_cpu::kurbo::Shape;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};
use hayro_cmap::BfString;
use hayro_interpret::font::GlyphRun;
use hayro_interpret::util::TransformExt;
use hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, SoftMask, interpret_page,
};
use hayro_syntax::Pdf;
use kurbo::{BezPath, Rect};
use serde::Serialize;
use similar::{ChangeTag, TextDiff};

use crate::logos::sha256_hex;

pub fn normalize_text(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '•' | '‧' | '∙' | '●'))
        .collect()
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TextDifference {
    pub kind: &'static str,
    pub expected: String,
    pub actual: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TextComparison {
    pub exact_text_match: bool,
    pub expected_characters: usize,
    pub actual_characters: usize,
    pub differences: Vec<TextDifference>,
}

pub fn compare_text(expected: &str, actual: &str) -> TextComparison {
    let a = normalize_text(expected);
    let b = normalize_text(actual);
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();

    if a == b {
        return TextComparison {
            exact_text_match: true,
            expected_characters: a_chars.len(),
            actual_characters: b_chars.len(),
            differences: Vec::new(),
        };
    }

    let diff = TextDiff::from_chars(&a, &b);
    let mut differences = Vec::new();
    for op in diff.ops() {
        let mut del_buf = String::new();
        let mut ins_buf = String::new();
        for change in diff.iter_changes(op) {
            match change.tag() {
                ChangeTag::Delete => del_buf.push_str(change.value()),
                ChangeTag::Insert => ins_buf.push_str(change.value()),
                ChangeTag::Equal => {}
            }
        }
        if !del_buf.is_empty() && !ins_buf.is_empty() {
            differences.push(TextDifference {
                kind: "replace",
                expected: del_buf,
                actual: ins_buf,
            });
        } else if !del_buf.is_empty() {
            differences.push(TextDifference {
                kind: "delete",
                expected: del_buf,
                actual: String::new(),
            });
        } else if !ins_buf.is_empty() {
            differences.push(TextDifference {
                kind: "insert",
                expected: String::new(),
                actual: ins_buf,
            });
        }
    }

    TextComparison {
        exact_text_match: false,
        expected_characters: a_chars.len(),
        actual_characters: b_chars.len(),
        differences,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PageSizeInfo {
    pub page: usize,
    pub width_pt: f64,
    pub height_pt: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct OutOfBoundsGlyph {
    pub page: usize,
    pub text: String,
    #[serde(rename = "box")]
    pub bbox: [f64; 4],
}

#[derive(Debug, Clone, Serialize)]
pub struct VerificationReport {
    pub exact_text_match: bool,
    pub expected_characters: usize,
    pub actual_characters: usize,
    pub differences: Vec<TextDifference>,
    pub pdf_sha256: String,
    pub expected_text_sha256: String,
    pub log_sha256: Option<String>,
    pub page_count: usize,
    pub expected_pages: usize,
    pub page_sizes: Vec<PageSizeInfo>,
    pub out_of_page_glyphs: Vec<OutOfBoundsGlyph>,
    pub font_and_overflow_warnings: Vec<String>,
    pub log_checked: bool,
    pub embedded_raster_images: usize,
    pub visual_check_required: bool,
    pub visual_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previews: Option<Vec<String>>,
    pub passed: bool,
}

struct PageExtractor {
    page_num: usize,
    page_w: f64,
    page_h: f64,
    text: String,
    out_of_bounds: Vec<OutOfBoundsGlyph>,
    raster_images: usize,
}

impl Device<'_> for PageExtractor {
    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'_>, _: &DrawMode) {}
    fn push_clip_path(&mut self, _: &ClipPath) {}
    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'_>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}
    fn draw_image(&mut self, _: Image<'_, '_>, _: ImageDrawProps<'_>) {
        self.raster_images += 1;
    }

    fn draw_glyph_run(
        &mut self,
        glyph_run: &GlyphRun<'_, '_>,
        props: DrawProps<'_>,
        _draw_mode: &DrawMode,
    ) {
        for glyph in glyph_run.glyphs() {
            if let Some(u) = glyph.as_unicode() {
                let s = match u {
                    BfString::Char(c) => c.to_string(),
                    BfString::String(st) => st,
                };
                self.text.push_str(&s);
                if !s.trim().is_empty()
                    && let hayro_interpret::font::Glyph::Outline(og) = &**glyph
                {
                    let mut outline = og.outline();
                    let combined = props.transform * glyph.transform();
                    outline.apply_affine(combined);
                    let bbox = outline.bounding_box();
                    if (bbox.width() > 0.0 || bbox.height() > 0.0)
                        && (bbox.x0 < -0.5
                            || bbox.x1 > self.page_w + 0.5
                            || bbox.y0 < -0.5
                            || bbox.y1 > self.page_h + 0.5)
                    {
                        self.out_of_bounds.push(OutOfBoundsGlyph {
                            page: self.page_num,
                            text: s,
                            bbox: [bbox.x0, bbox.y0, bbox.x1, bbox.y1],
                        });
                    }
                }
            }
        }
    }
}

pub fn scan_tex_log_warnings(log: &str) -> Vec<String> {
    let mut warnings = Vec::new();
    for line in log.lines() {
        let lower = line.to_ascii_lowercase();
        let is_missing_char = lower.contains("missing character");
        let is_font_warn = lower.contains("font warning");
        let is_font_sub = lower.contains("font")
            && (lower.contains("not found") || lower.contains("substitut"));
        let is_overfull = lower.contains(r"overfull \hbox") || lower.contains(r"overfull \vbox");
        if is_missing_char || is_font_warn || is_font_sub || is_overfull {
            warnings.push(line.to_string());
        }
    }
    warnings
}

pub fn verify_pdf(
    pdf_path: &Path,
    expected: &str,
    expected_pages: usize,
    log_path: Option<&Path>,
) -> Result<(VerificationReport, String), String> {
    if expected_pages < 1 {
        return Err("--pages must be positive".to_string());
    }
    let pdf_bytes = std::fs::read(pdf_path)
        .map_err(|e| format!("Failed reading PDF {}: {e}", pdf_path.display()))?;
    let pdf_sha256 = sha256_hex(&pdf_bytes);
    let pdf = Pdf::new(Arc::new(pdf_bytes))
        .map_err(|e| format!("Failed parsing PDF {}: {e:?}", pdf_path.display()))?;

    let interp_settings = InterpreterSettings::default();
    let interp_cache = InterpreterCache::new();

    let mut actual_text = String::new();
    let mut page_sizes = Vec::new();
    let mut bounds = Vec::new();
    let mut raster_images = 0usize;

    let pages = pdf.pages();
    for (idx, page) in pages.iter().enumerate() {
        let page_num = idx + 1;
        let (w, h) = page.render_dimensions();
        page_sizes.push(PageSizeInfo {
            page: page_num,
            width_pt: (w as f64 * 100.0).round() / 100.0,
            height_pt: (h as f64 * 100.0).round() / 100.0,
        });
        let mut extractor = PageExtractor {
            page_num,
            page_w: w as f64,
            page_h: h as f64,
            text: String::new(),
            out_of_bounds: Vec::new(),
            raster_images: 0,
        };
        let mut ctx = Context::new(
            page.initial_transform(true).to_kurbo(),
            Rect::new(0.0, 0.0, w as f64, h as f64),
            &interp_cache,
            page.xref(),
            interp_settings.clone(),
        );
        interpret_page(page, &mut ctx, &mut extractor);
        actual_text.push_str(&extractor.text);
        bounds.extend(extractor.out_of_bounds);
        raster_images += extractor.raster_images;
    }

    let log_content = match log_path {
        Some(lp) => {
            if !lp.is_file() {
                return Err(format!(
                    "Requested compilation log is missing or empty: {}",
                    lp.display()
                ));
            }
            let bytes = std::fs::read(lp)
                .map_err(|e| format!("Failed reading log {}: {e}", lp.display()))?;
            if bytes.is_empty() {
                return Err(format!(
                    "Requested compilation log is missing or empty: {}",
                    lp.display()
                ));
            }
            String::from_utf8_lossy(&bytes).into_owned()
        }
        None => String::new(),
    };

    let warnings = scan_tex_log_warnings(&log_content);
    let cmp = compare_text(expected, &actual_text);
    let log_checked = !log_content.is_empty();
    let log_sha256 = if log_checked {
        Some(sha256_hex(log_content.as_bytes()))
    } else {
        None
    };

    let passed = cmp.exact_text_match
        && pages.len() == expected_pages
        && bounds.is_empty()
        && warnings.is_empty()
        && log_checked;

    let report = VerificationReport {
        exact_text_match: cmp.exact_text_match,
        expected_characters: cmp.expected_characters,
        actual_characters: cmp.actual_characters,
        differences: cmp.differences,
        pdf_sha256,
        expected_text_sha256: sha256_hex(expected.as_bytes()),
        log_sha256,
        page_count: pages.len(),
        expected_pages,
        page_sizes,
        out_of_page_glyphs: bounds,
        font_and_overflow_warnings: warnings,
        log_checked,
        embedded_raster_images: raster_images,
        visual_check_required: true,
        visual_status: "PENDING: inspect every rendered page before delivery".to_string(),
        previews: None,
        passed,
    };
    Ok((report, actual_text))
}

/// Pure-Rust PDF -> PNG rendering via `hayro`. Removes stale `<prefix>-*.png` first.
pub fn render_pdf_to_pngs(
    pdf_path: &Path,
    prefix: &Path,
    dpi: f32,
) -> Result<Vec<PathBuf>, String> {
    let parent = prefix.parent().unwrap_or_else(|| Path::new("."));
    let stem = prefix
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("Invalid preview output prefix")?;
    std::fs::create_dir_all(parent)
        .map_err(|e| format!("Failed creating preview dir {}: {e}", parent.display()))?;

    // Remove stale `<stem>-*.png` files
    if let Ok(entries) = std::fs::read_dir(parent) {
        let match_prefix = format!("{stem}-");
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file()
                && let Some(name) = p.file_name().and_then(|s| s.to_str())
                && name.starts_with(&match_prefix)
                && name.ends_with(".png")
            {
                let _ = std::fs::remove_file(&p);
            }
        }
    }

    let pdf_bytes = std::fs::read(pdf_path)
        .map_err(|e| format!("Failed reading PDF {}: {e}", pdf_path.display()))?;
    let pdf = Pdf::new(Arc::new(pdf_bytes))
        .map_err(|e| format!("Failed parsing PDF {}: {e:?}", pdf_path.display()))?;

    let scale = dpi / 72.0;
    let interp_settings = InterpreterSettings::default();
    let render_cache = RenderCache::new();
    let render_settings = RenderSettings::default();
    let pixmap_settings = PixmapSettings {
        x_scale: scale,
        y_scale: scale,
        bg_color: WHITE,
    };

    let mut generated = Vec::new();
    for (idx, page) in pdf.pages().iter().enumerate() {
        let pixmap = render(
            page,
            &render_cache,
            &interp_settings,
            &render_settings,
            &pixmap_settings,
        );
        let out_path = parent.join(format!("{stem}-{}.png", idx + 1));
        write_pixmap_png(&out_path, pixmap.width() as u32, pixmap.height() as u32, pixmap.data_as_u8_slice())?;
        generated.push(out_path);
    }
    Ok(generated)
}

/// Render page 1 of a PDF to a fixed pixel width thumbnail PNG.
pub fn render_pdf_thumbnail(pdf_path: &Path, dest_png: &Path, target_width_px: f32) -> Result<(), String> {
    let pdf_bytes = std::fs::read(pdf_path)
        .map_err(|e| format!("Failed reading PDF {}: {e}", pdf_path.display()))?;
    let pdf = Pdf::new(Arc::new(pdf_bytes))
        .map_err(|e| format!("Failed parsing PDF {}: {e:?}", pdf_path.display()))?;
    let page = pdf
        .pages()
        .first()
        .ok_or("PDF contains no pages for thumbnail")?;
    let (w, _h) = page.render_dimensions();
    let scale = target_width_px / w;
    let interp_settings = InterpreterSettings::default();
    let render_cache = RenderCache::new();
    let render_settings = RenderSettings::default();
    let pixmap_settings = PixmapSettings {
        x_scale: scale,
        y_scale: scale,
        bg_color: WHITE,
    };
    let pixmap = render(
        page,
        &render_cache,
        &interp_settings,
        &render_settings,
        &pixmap_settings,
    );
    if let Some(parent) = dest_png.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating thumbnail dir: {e}"))?;
    }
    write_pixmap_png(dest_png, pixmap.width() as u32, pixmap.height() as u32, pixmap.data_as_u8_slice())
}

fn write_pixmap_png(dest: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(dest)
        .map_err(|e| format!("Failed creating PNG {}: {e}", dest.display()))?;
    let w = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("Failed writing PNG header: {e}"))?;
    writer
        .write_image_data(rgba)
        .map_err(|e| format!("Failed writing PNG data: {e}"))?;
    Ok(())
}

/// Validate an avatar asset (PNG, JPEG, or PDF) in pure Rust without PyMuPDF/Pillow.
pub fn validate_avatar_asset(path: &Path) -> Result<String, String> {
    if !path.is_file() {
        return Err(format!("Avatar image not found: {}", path.display()));
    }
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| format!(".{}", s.to_ascii_lowercase()))
        .unwrap_or_default();
    if !matches!(ext.as_str(), ".png" | ".jpg" | ".jpeg" | ".pdf") {
        return Err(format!(
            "Unsupported avatar format: {ext}; use PNG, JPG, or PDF"
        ));
    }
    let meta = std::fs::metadata(path).map_err(|e| format!("Failed stat avatar: {e}"))?;
    if meta.len() > 15_000_000 {
        return Err("Avatar file exceeds maximum size limit (15 MB)".to_string());
    }
    let bytes = std::fs::read(path).map_err(|e| format!("Failed reading avatar: {e}"))?;
    match ext.as_str() {
        ".png" => {
            let decoder = png::Decoder::new(std::io::Cursor::new(&bytes));
            let reader = decoder
                .read_info()
                .map_err(|e| format!("Invalid or unreadable avatar image: {e}"))?;
            let info = reader.info();
            if info.width == 0 || info.height == 0 {
                return Err("Avatar image or PDF is empty".to_string());
            }
        }
        ".jpg" | ".jpeg" => {
            let mut decoder = zune_jpeg::JpegDecoder::new(std::io::Cursor::new(&bytes));
            decoder
                .decode_headers()
                .map_err(|e| format!("Invalid or unreadable avatar image: {e:?}"))?;
            let dims = decoder
                .dimensions()
                .ok_or("Avatar image or PDF is empty")?;
            if dims.0 == 0 || dims.1 == 0 {
                return Err("Avatar image or PDF is empty".to_string());
            }
        }
        ".pdf" => {
            let pdf = Pdf::new(Arc::new(bytes))
                .map_err(|e| format!("Invalid or unreadable avatar image: {e:?}"))?;
            if pdf.pages().is_empty() {
                return Err("Avatar image or PDF is empty".to_string());
            }
        }
        _ => unreachable!(),
    }
    Ok(ext)
}

/// Check if a PDF page has any embedded PDF form XObjects or images (used in avatar tests).
pub fn pdf_page_count(pdf_path: &Path) -> Result<usize, String> {
    let bytes = std::fs::read(pdf_path).map_err(|e| format!("Failed reading PDF: {e}"))?;
    let pdf = Pdf::new(Arc::new(bytes)).map_err(|e| format!("Invalid PDF: {e:?}"))?;
    Ok(pdf.pages().len())
}
