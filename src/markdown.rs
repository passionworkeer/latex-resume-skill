use std::collections::HashSet;

use serde::Serialize;

use crate::templates::{PaperSize, TemplateSpec, column_split, render_template_tex};

pub const MAX_INLINE_DEPTH: usize = 16;

pub fn is_ascii_punctuation(c: char) -> bool {
    c.is_ascii_punctuation()
}

pub fn escape_latex(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    for c in text.chars() {
        match c {
            '\\' => out.push_str(r"\textbackslash{}"),
            '{' => out.push_str(r"\{"),
            '}' => out.push_str(r"\}"),
            '&' => out.push_str(r"\&"),
            '%' => out.push_str(r"\%"),
            '$' => out.push_str(r"\$"),
            '#' => out.push_str(r"\#"),
            '_' => out.push_str(r"\_"),
            '~' => out.push_str(r"\textasciitilde{}"),
            '^' => out.push_str(r"\textasciicircum{}"),
            _ => out.push(c),
        }
    }
    out
}

pub fn sanitize_pdf_meta(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\\' | '{' | '}' | '%' | '#' | '$' | '&' | '_' | '~' | '^' | '\r' | '\n'))
        .collect::<String>()
        .trim()
        .to_string()
}

pub fn format_pt(value: f64) -> String {
    if (value - value.round()).abs() < 1e-9 {
        format!("{}", value.round() as i64)
    } else {
        let s = format!("{value:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn line_height_for(font_size: f64) -> String {
    let raw = format!("{:.2}", font_size * (13.8 / 10.5));
    raw.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn validate_font_size(value: f64) -> Result<f64, String> {
    if !value.is_finite() || !(8.0..=18.0).contains(&value) || (value * 2.0).fract() != 0.0 {
        return Err("Font size must be 8–18 in steps of 0.5".to_string());
    }
    Ok(value)
}

pub fn parse_dimension(value: &str, minimum: f64, maximum: f64) -> Result<String, String> {
    if value.is_empty() {
        return Err("Invalid inline size".to_string());
    }
    let mut seen_dot = false;
    let mut digits_before = 0usize;
    let mut digits_after = 0usize;
    for ch in value.chars() {
        if ch.is_ascii_digit() {
            if seen_dot {
                digits_after += 1;
            } else {
                digits_before += 1;
            }
        } else if ch == '.' && !seen_dot {
            seen_dot = true;
        } else {
            return Err("Invalid inline size".to_string());
        }
    }
    if digits_before == 0 || (seen_dot && digits_after == 0) {
        return Err("Invalid inline size".to_string());
    }
    let number: f64 = value.parse().map_err(|_| "Invalid inline size".to_string())?;
    if !number.is_finite()
        || number < minimum
        || number > maximum
        || (number * 2.0).fract() != 0.0
    {
        return Err(format!(
            "Inline size must be {}–{} in steps of 0.5",
            format_pt(minimum),
            format_pt(maximum)
        ));
    }
    Ok(format_pt(number))
}

pub fn split_entry(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut fields = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() && (bytes[i + 1] as char).is_ascii_punctuation()
        {
            i += 2;
            continue;
        }
        if bytes[i] == b'|' {
            fields.push(text[start..i].to_string());
            start = i + 1;
        }
        i += 1;
    }
    fields.push(text[start..].to_string());
    fields
}

#[derive(Debug, Clone)]
pub struct InlineResult {
    pub tex: String,
    pub plain: String,
    pub used_logos: Vec<String>,
    pub link_count: usize,
}

fn parse_logo_token(rest: &str) -> Option<(String, Option<String>, usize)> {
    // Matches `![logo:<id>(@<size>)?]` at byte 0 of `rest`
    let after_prefix = rest.strip_prefix("![logo:")?;
    let close = after_prefix.find(']')?;
    let inner = &after_prefix[..close];
    let (slug, size_opt) = match inner.split_once('@') {
        Some((s, sz)) => (s, Some(sz.to_string())),
        None => (inner, None),
    };
    if !is_valid_logo_slug(slug) {
        return None;
    }
    Some((slug.to_string(), size_opt, "![logo:".len() + close + 1))
}

pub fn is_valid_logo_slug(slug: &str) -> bool {
    let bytes = slug.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 {
        return false;
    }
    if !(bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit()) {
        return false;
    }
    bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

pub fn parse_inline(
    text: &str,
    known_logos: &HashSet<String>,
) -> Result<InlineResult, String> {
    let mut used_logos = Vec::new();
    let mut link_count = 0usize;
    let (tex, plain, _) = parse_inline_rec(
        text,
        0,
        None,
        0,
        true,
        known_logos,
        &mut used_logos,
        &mut link_count,
    )?;
    Ok(InlineResult {
        tex,
        plain,
        used_logos,
        link_count,
    })
}

#[allow(clippy::too_many_arguments)]
fn parse_inline_rec(
    text: &str,
    start: usize,
    stop: Option<&str>,
    depth: usize,
    allow_links: bool,
    known_logos: &HashSet<String>,
    used_logos: &mut Vec<String>,
    link_count: &mut usize,
) -> Result<(String, String, usize), String> {
    if depth > MAX_INLINE_DEPTH {
        return Err("Inline nesting exceeds 16 levels".to_string());
    }
    let mut tex = String::new();
    let mut plain = String::new();
    let mut i = start;
    while i < text.len() {
        let rest = &text[i..];
        if let Some(stop_tok) = stop
            && rest.starts_with(stop_tok)
        {
            if tex.is_empty() {
                return Err("Empty inline span".to_string());
            }
            return Ok((tex, plain, i + stop_tok.len()));
        }

        let ch = rest.chars().next().unwrap();
        if ch == '\\' {
            let after = &rest[1..];
            if let Some(next_ch) = after.chars().next()
                && is_ascii_punctuation(next_ch)
            {
                tex.push_str(&escape_latex(&next_ch.to_string()));
                plain.push(next_ch);
                i += 1 + next_ch.len_utf8();
                continue;
            }
        }

        if rest.starts_with("![logo:") {
            let Some((slug, size_raw, consumed)) = parse_logo_token(rest) else {
                return Err("Unknown or malformed logo; see references/logos.md".to_string());
            };
            if !known_logos.contains(&slug) {
                return Err("Unknown or malformed logo; see references/logos.md".to_string());
            }
            let size = match size_raw {
                Some(raw) => Some(parse_dimension(&raw, 8.0, 48.0)?),
                None => None,
            };
            tex.push_str(r"\resumeicon");
            if let Some(sz) = size {
                tex.push('[');
                tex.push_str(&sz);
                tex.push(']');
            }
            tex.push('{');
            tex.push_str(&slug);
            tex.push('}');
            used_logos.push(slug);
            i += consumed;
            continue;
        }

        if rest.starts_with("**") {
            let (value, visible, next_i) = parse_inline_rec(
                text,
                i + 2,
                Some("**"),
                depth + 1,
                allow_links,
                known_logos,
                used_logos,
                link_count,
            )?;
            tex.push_str(r"\textbf{");
            tex.push_str(&value);
            tex.push('}');
            plain.push_str(&visible);
            i = next_i;
            continue;
        }

        if let Some(after) = rest.strip_prefix("<size:") {
            let Some(gt) = after.find('>') else {
                return Err("Malformed size span".to_string());
            };
            let raw_size = &after[..gt];
            if raw_size.is_empty() || raw_size.contains('<') {
                return Err("Malformed size span".to_string());
            }
            let size_str = parse_dimension(raw_size, 8.0, 32.0)?;
            let size_val: f64 = size_str.parse().unwrap();
            let lh = line_height_for(size_val);
            let inner_start = i + "<size:".len() + gt + 1;
            let (value, visible, next_i) = parse_inline_rec(
                text,
                inner_start,
                Some("</size>"),
                depth + 1,
                allow_links,
                known_logos,
                used_logos,
                link_count,
            )?;
            tex.push_str(r"{\fontsize{");
            tex.push_str(&size_str);
            tex.push_str("}{");
            tex.push_str(&lh);
            tex.push_str(r"}\selectfont ");
            tex.push_str(&value);
            tex.push('}');
            plain.push_str(&visible);
            i = next_i;
            continue;
        }

        if ch == '[' && allow_links {
            let mut end = i + 1;
            let mut found_mid = false;
            while end < text.len() {
                let slice = &text[end..];
                if let Some(after_bs) = slice.strip_prefix('\\')
                    && let Some(esc) = after_bs.chars().next()
                    && is_ascii_punctuation(esc)
                {
                    end += 1 + esc.len_utf8();
                    continue;
                }
                if slice.starts_with("](") {
                    found_mid = true;
                    break;
                }
                end += slice.chars().next().unwrap().len_utf8();
            }
            if !found_mid {
                return Err("Links must use HTTP(S) or mailto URLs".to_string());
            }
            let url_start = end + 2;
            let mut cursor = url_start;
            let mut url = String::new();
            let mut closed = false;
            while cursor < text.len() {
                let slice = &text[cursor..];
                let c = slice.chars().next().unwrap();
                if c == ')' {
                    closed = true;
                    break;
                }
                if c == '\\' {
                    let after_bs = &slice[1..];
                    if let Some(esc) = after_bs.chars().next()
                        && is_ascii_punctuation(esc)
                    {
                        if esc.is_whitespace() || matches!(esc, '{' | '}' | '\\') {
                            return Err("Unsupported URL character".to_string());
                        }
                        url.push(esc);
                        cursor += 1 + esc.len_utf8();
                        continue;
                    }
                } else if c == '(' {
                    return Err("URL parentheses must be escaped".to_string());
                }
                if c.is_whitespace() || matches!(c, '{' | '}' | '\\') {
                    return Err("Unsupported URL character".to_string());
                }
                url.push(c);
                cursor += c.len_utf8();
            }
            let lower_url = url.to_ascii_lowercase();
            let valid_scheme = (lower_url.starts_with("http://") && url.len() > 7)
                || (lower_url.starts_with("https://") && url.len() > 8)
                || (lower_url.starts_with("mailto:") && url.len() > 7);
            if !closed || !valid_scheme {
                return Err("Links must use HTTP(S) or mailto URLs".to_string());
            }
            let label = &text[i + 1..end];
            if label.is_empty() {
                return Err("Empty link label".to_string());
            }
            let (label_tex, label_plain, _) = parse_inline_rec(
                label,
                0,
                None,
                depth + 1,
                false,
                known_logos,
                used_logos,
                link_count,
            )?;
            tex.push_str(r"\href{");
            tex.push_str(&escape_latex(&url));
            tex.push_str("}{");
            tex.push_str(&label_tex);
            tex.push('}');
            plain.push_str(&label_plain);
            *link_count += 1;
            i = cursor + 1;
            continue;
        }

        if matches!(ch, '*' | ']' | '`' | '<' | '>' | '[') || rest.starts_with("![") {
            return Err("Unsupported or mismatched inline syntax".to_string());
        }

        tex.push_str(&escape_latex(&ch.to_string()));
        plain.push(ch);
        i += ch.len_utf8();
    }

    if stop.is_some() {
        return Err("Unclosed inline span".to_string());
    }
    Ok((tex, plain, i))
}

fn parse_avatar_line(line: &str) -> Option<String> {
    if let Some(rest) = line.strip_prefix("![avatar:") {
        let inner = rest.strip_suffix(']')?;
        if inner.contains(']') || inner.trim().is_empty() {
            return None;
        }
        return Some(inner.trim().to_string());
    }
    if let Some(rest) = line.strip_prefix("![avatar](") {
        let inner = rest.strip_suffix(')')?;
        if inner.contains(')') || inner.trim().is_empty() {
            return None;
        }
        return Some(inner.trim().to_string());
    }
    None
}

fn starts_with_indented_block_marker(line: &str) -> bool {
    if line.starts_with("```") || line.starts_with(":::") || line.starts_with('|') {
        return true;
    }
    if line.starts_with("- ") || line.starts_with("+ ") || line.starts_with("* ") || line.starts_with("> ") {
        return true;
    }
    // 1 to 6 '#' followed by whitespace
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes)
        && line[hashes..]
            .chars()
            .next()
            .is_some_and(|c| c.is_whitespace())
    {
        return true;
    }
    // ordered list: \d+[.)]\s
    let digits = line.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 {
        let after = &line[digits..];
        if (after.starts_with('.') || after.starts_with(')'))
            && after[1..]
                .chars()
                .next()
                .is_some_and(|c| c.is_whitespace())
        {
            return true;
        }
    }
    false
}

fn starts_with_unsupported_block(line: &str) -> bool {
    if line.starts_with('#')
        || line.starts_with(":::")
        || line.starts_with("---")
        || line.starts_with('|')
        || line.starts_with("- ")
        || line.starts_with("+ ")
        || line.starts_with("> ")
    {
        return true;
    }
    let digits = line.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 {
        let after = &line[digits..];
        if (after.starts_with('.') || after.starts_with(')'))
            && after[1..]
                .chars()
                .next()
                .is_some_and(|c| c.is_whitespace())
        {
            return true;
        }
    }
    false
}

#[derive(Debug, Clone)]
pub struct ConvertedResume {
    pub tex: String,
    pub expected_text: String,
    pub avatar: Option<String>,
    pub used_logos: Vec<String>,
    pub candidate_name: String,
    pub section_count: usize,
    pub entry_count: usize,
    pub bullet_count: usize,
    pub link_count: usize,
    pub visible_chars: usize,
}

pub fn convert_markdown(
    source: &str,
    template: &TemplateSpec,
    font_size: f64,
    paper: PaperSize,
    avatar_override: Option<&str>,
    known_logos: &HashSet<String>,
) -> Result<ConvertedResume, String> {
    let font_size = validate_font_size(font_size)?;
    let mut body: Vec<String> = Vec::new();
    let mut expected: Vec<String> = Vec::new();
    let mut section_starts: Vec<usize> = Vec::new();
    let mut section_weights: Vec<usize> = Vec::new();
    let mut used_logos: Vec<String> = Vec::new();

    let mut in_list = false;
    let mut seen_name = false;
    let mut seen_section = false;
    let mut name_tex = String::new();
    let mut name_plain = String::new();
    let mut contacts: Vec<String> = Vec::new();
    let mut detected_avatar: Option<String> = avatar_override.map(|s| s.to_string());
    let mut entry_count = 0usize;
    let mut bullet_count = 0usize;
    let mut link_count = 0usize;

    for (idx, raw) in source.lines().enumerate() {
        let number = idx + 1;
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let line_res: Result<(), String> = (|| {
            if raw != raw.trim_start() && starts_with_indented_block_marker(line) {
                return Err("Indented or nested blocks are unsupported".to_string());
            }
            if in_list && !line.starts_with("- ") {
                body.push(r"\end{itemize}".to_string());
                in_list = false;
            }
            let visible: String;
            if let Some(rest) = line.strip_prefix("# ") {
                if seen_name || !body.is_empty() || !contacts.is_empty() {
                    return Err("Exactly one name heading must appear first".to_string());
                }
                let res = parse_inline(rest, known_logos)?;
                name_tex = res.tex;
                name_plain = res.plain.clone();
                used_logos.extend(res.used_logos);
                link_count += res.link_count;
                visible = res.plain;
                seen_name = true;
            } else if !seen_name {
                return Err("Start with # Name".to_string());
            } else if let Some(av) = parse_avatar_line(line) {
                if seen_section {
                    return Err(
                        "Avatar must appear in the header section before entries".to_string()
                    );
                }
                if avatar_override.is_none() {
                    detected_avatar = Some(av);
                }
                return Ok(());
            } else if let Some(rest) = line.strip_prefix("## ") {
                if !seen_section {
                    emit_header(&mut body, &name_tex, &contacts, detected_avatar.as_deref());
                    seen_section = true;
                }
                let res = parse_inline(rest, known_logos)?;
                section_starts.push(body.len());
                section_weights.push(0);
                body.push(format!(r"\section{{{}}}", res.tex));
                used_logos.extend(res.used_logos);
                link_count += res.link_count;
                visible = res.plain;
            } else if let Some(rest) = line.strip_prefix("### ") {
                if !seen_section {
                    return Err("Entry headings require a section".to_string());
                }
                let fields = split_entry(rest);
                if fields.len() != 3 || fields.iter().any(|f| f.trim().is_empty()) {
                    return Err("Entry heading must be ### Title | Role | Date".to_string());
                }
                let mut parsed_tex = Vec::with_capacity(3);
                let mut parsed_plain = Vec::with_capacity(3);
                for f in &fields {
                    let r = parse_inline(f.trim(), known_logos)?;
                    parsed_tex.push(r.tex);
                    parsed_plain.push(r.plain);
                    used_logos.extend(r.used_logos);
                    link_count += r.link_count;
                }
                body.push(format!(
                    r"\entry{{{}}}{{{}}}{{{}}}",
                    parsed_tex[0], parsed_tex[1], parsed_tex[2]
                ));
                visible = parsed_plain.join(" ");
                entry_count += 1;
            } else if let Some(rest) = line.strip_prefix("- ") {
                if !seen_section {
                    return Err("Bullets require a section".to_string());
                }
                let res = parse_inline(rest, known_logos)?;
                if !in_list {
                    body.push(r"\begin{itemize}".to_string());
                    in_list = true;
                }
                body.push(format!(r"\item {}", res.tex));
                used_logos.extend(res.used_logos);
                link_count += res.link_count;
                visible = res.plain;
                bullet_count += 1;
            } else {
                if starts_with_unsupported_block(line) {
                    return Err("Unsupported block syntax".to_string());
                }
                let res = parse_inline(line, known_logos)?;
                if !seen_section {
                    contacts.push(res.tex);
                } else {
                    body.push(format!(r"{}\par", res.tex));
                }
                used_logos.extend(res.used_logos);
                link_count += res.link_count;
                visible = res.plain;
            }

            if visible.trim().is_empty() {
                return Err("Empty content".to_string());
            }
            let weight: usize = visible.chars().filter(|c| !c.is_whitespace()).count();
            expected.push(visible);
            if let Some(last_w) = section_weights.last_mut() {
                *last_w += weight;
            }
            Ok(())
        })();
        if let Err(msg) = line_res {
            return Err(format!("Line {number}: {msg}"));
        }
    }

    if !seen_name {
        return Err("Start with # Name".to_string());
    }
    if !seen_section {
        emit_header(&mut body, &name_tex, &contacts, detected_avatar.as_deref());
    }
    if in_list {
        body.push(r"\end{itemize}".to_string());
    }

    if template.layout.columns == 2 {
        let first_section = body
            .iter()
            .position(|l| l.starts_with(r"\section{"))
            .unwrap_or(body.len());
        if first_section < body.len() && section_weights.len() > 1 {
            if let Some(split) = column_split(&section_weights) {
                body.insert(section_starts[split], r"\columnbreak".to_string());
            }
            body.insert(first_section, r"\begin{multicols}{2}".to_string());
            body.push(r"\end{multicols}".to_string());
        }
    }

    let safe_meta = sanitize_pdf_meta(&name_plain);
    let template_tex = render_template_tex(template);
    let tex = template_tex
        .replace("%%PAPER_SIZE%%", paper.latex_option())
        .replace("%%PDF_TITLE%%", &safe_meta)
        .replace("%%PDF_AUTHOR%%", &safe_meta)
        .replace("%%FONT_SIZE%%", &format_pt(font_size))
        .replace("%%LINE_HEIGHT%%", &line_height_for(font_size))
        .replace("%%BODY%%", &body.join("\n"));

    let expected_text = format!("{}\n", expected.join("\n"));
    let visible_chars = expected_text.chars().filter(|c| !c.is_whitespace()).count();

    Ok(ConvertedResume {
        tex,
        expected_text,
        avatar: detected_avatar,
        used_logos,
        candidate_name: name_plain,
        section_count: section_weights.len(),
        entry_count,
        bullet_count,
        link_count,
        visible_chars,
    })
}

fn emit_header(body: &mut Vec<String>, name_tex: &str, contacts: &[String], avatar: Option<&str>) {
    if let Some(av) = avatar {
        body.push(format!(
            r"\resumeheader[{}]{{{}}}{{{}}}",
            av,
            name_tex,
            contacts.join(r" \par ")
        ));
    } else {
        body.push(format!(r"\resumename{{{name_tex}}}"));
        for c in contacts {
            body.push(format!(r"\contact{{{c}}}"));
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct LintIssue {
    pub severity: &'static str,
    pub code: &'static str,
    pub line: Option<usize>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LintReport {
    pub valid: bool,
    pub errors: Vec<LintIssue>,
    pub warnings: Vec<LintIssue>,
    pub stats: LintStats,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct LintStats {
    pub sections: usize,
    pub entries: usize,
    pub bullets: usize,
    pub links: usize,
    pub logos: usize,
    pub visible_chars: usize,
    pub has_avatar: bool,
}

pub fn lint_markdown(
    source: &str,
    template: &TemplateSpec,
    font_size: f64,
    paper: PaperSize,
    known_logos: &HashSet<String>,
) -> LintReport {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    match convert_markdown(source, template, font_size, paper, None, known_logos) {
        Err(err) => {
            let line = err
                .strip_prefix("Line ")
                .and_then(|s| s.split(':').next())
                .and_then(|n| n.parse::<usize>().ok());
            errors.push(LintIssue {
                severity: "error",
                code: "SYNTAX_ERROR",
                line,
                message: err,
            });
            LintReport {
                valid: false,
                errors,
                warnings,
                stats: LintStats::default(),
            }
        }
        Ok(converted) => {
            if converted.section_count == 0 {
                warnings.push(LintIssue {
                    severity: "warning",
                    code: "NO_SECTIONS",
                    line: None,
                    message: "Resume has no ## sections yet.".to_string(),
                });
            }
            if converted.visible_chars > 1800 {
                warnings.push(LintIssue {
                    severity: "warning",
                    code: "HIGH_DENSITY",
                    line: None,
                    message: format!(
                        "High character density ({} non-whitespace chars); may exceed 1 page at {}pt.",
                        converted.visible_chars,
                        format_pt(font_size)
                    ),
                });
            }
            let placeholders = [
                "填写本人电话",
                "example@example.com",
                "虚构示例",
                "TODO",
                "TBD",
                "待补充",
            ];
            for (idx, line) in source.lines().enumerate() {
                let line_no = idx + 1;
                for pat in placeholders {
                    if line.contains(pat) {
                        warnings.push(LintIssue {
                            severity: "warning",
                            code: "PLACEHOLDER_TEXT",
                            line: Some(line_no),
                            message: format!(
                                "Found placeholder or example text '{pat}'; replace before delivery."
                            ),
                        });
                    }
                }
                let trimmed = line.trim();
                if let Some(bullet) = trimmed.strip_prefix("- ") {
                    let chars = bullet.chars().count();
                    if chars > 180 {
                        warnings.push(LintIssue {
                            severity: "warning",
                            code: "LONG_BULLET",
                            line: Some(line_no),
                            message: format!(
                                "Long bullet ({chars} chars); consider splitting or tightening for 6-second readability."
                            ),
                        });
                    }
                }
            }
            let stats = LintStats {
                sections: converted.section_count,
                entries: converted.entry_count,
                bullets: converted.bullet_count,
                links: converted.link_count,
                logos: converted.used_logos.len(),
                visible_chars: converted.visible_chars,
                has_avatar: converted.avatar.is_some(),
            };
            LintReport {
                valid: true,
                errors,
                warnings,
                stats,
            }
        }
    }
}
