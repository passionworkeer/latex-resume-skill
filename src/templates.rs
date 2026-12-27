use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::markdown::format_pt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PaperSize {
    #[default]
    A4,
    Letter,
}

impl PaperSize {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "a4" | "a4paper" => Ok(Self::A4),
            "letter" | "us-letter" | "letterpaper" => Ok(Self::Letter),
            other => Err(format!("Unsupported paper size '{other}'; choose a4 or letter")),
        }
    }

    pub fn latex_option(self) -> &'static str {
        match self {
            Self::A4 => "a4paper",
            Self::Letter => "letterpaper",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::A4 => "a4",
            Self::Letter => "letter",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Margins {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Colors {
    pub bodygray: String,
    pub stronggray: String,
    #[serde(default = "default_muted_gray")]
    pub mutedgray: String,
    pub linkblue: String,
}

fn default_muted_gray() -> String {
    "#666666".to_string()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LayoutSpec {
    pub font_family: String,
    pub header_align: String,
    pub section_style: String,
    #[serde(default = "default_section_color")]
    pub section_color: String,
    pub entry_style: String,
    pub list_align: String,
    pub columns: u8,
    pub column_gap_mm: f64,
    pub margins: Margins,
    pub colors: Colors,
    pub name_size: f64,
    pub name_line: f64,
    pub section_size: f64,
    pub section_line: f64,
    pub section_before: f64,
    pub section_after: f64,
    pub entry_before: f64,
    #[serde(default = "default_item_sep")]
    pub item_sep: f64,
    #[serde(default = "default_emergency")]
    pub emergencystretch_em: f64,
    pub line_ratio: f64,
    pub tex_pt_px: f64,
}

fn default_section_color() -> String {
    "stronggray".to_string()
}
fn default_item_sep() -> f64 {
    1.5
}
fn default_emergency() -> f64 {
    3.0
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TemplateSpec {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub english_name: String,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default)]
    pub category_label: String,
    pub description: String,
    #[serde(default)]
    pub recommended_for: Vec<String>,
    pub filename: String,
    #[serde(default)]
    pub source: String,
    pub license: String,
    pub license_files: Vec<String>,
    #[serde(default)]
    pub header_comment: Vec<String>,
    pub layout: LayoutSpec,
}

fn default_category() -> String {
    "general".to_string()
}

#[derive(Debug, Clone, Deserialize)]
struct RegistryFile {
    templates: Vec<TemplateSpec>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplateApiItem {
    pub id: String,
    pub name: String,
    pub english_name: String,
    pub category: String,
    pub category_label: String,
    pub description: String,
    pub recommended_for: Vec<String>,
    pub filename: String,
    pub source: String,
    pub license: String,
    pub license_files: Vec<String>,
    pub thumbnail: String,
    pub thumbnails: BTreeMap<String, String>,
    pub layout: LayoutSpec,
}

impl TemplateSpec {
    pub fn to_api_item(&self) -> TemplateApiItem {
        let mut thumbnails = BTreeMap::new();
        thumbnails.insert("zh".to_string(), format!("{}.png", self.id));
        thumbnails.insert("en".to_string(), format!("{}-en.png", self.id));
        TemplateApiItem {
            id: self.id.clone(),
            name: self.name.clone(),
            english_name: self.english_name.clone(),
            category: self.category.clone(),
            category_label: self.category_label.clone(),
            description: self.description.clone(),
            recommended_for: self.recommended_for.clone(),
            filename: self.filename.clone(),
            source: self.source.clone(),
            license: self.license.clone(),
            license_files: self.license_files.clone(),
            thumbnail: format!("{}.png", self.id),
            thumbnails,
            layout: self.layout.clone(),
        }
    }
}

pub fn load_registry(skill_dir: &Path) -> Result<Vec<TemplateSpec>, String> {
    let path = skill_dir.join("assets/templates/registry.json");
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read template registry {}: {e}", path.display()))?;
    let parsed: RegistryFile = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid template registry {}: {e}", path.display()))?;
    if parsed.templates.is_empty() {
        return Err("Template registry is empty".to_string());
    }
    Ok(parsed.templates)
}

pub fn get_template(skill_dir: &Path, template_id: &str) -> Result<TemplateSpec, String> {
    let all = load_registry(skill_dir)?;
    if let Some(found) = all.iter().find(|t| t.id == template_id) {
        return Ok(found.clone());
    }
    let ids: Vec<&str> = all.iter().map(|t| t.id.as_str()).collect();
    Err(format!("Unknown template; choose {}", ids.join(", ")))
}

/// Choose a section boundary using visible non-whitespace Unicode characters.
/// Kept 100% equivalent to `frontend/layout.js` `columnSplit`.
pub fn column_split(weights: &[usize]) -> Option<usize> {
    if weights.len() < 2 {
        return None;
    }
    let total: f64 = weights.iter().sum::<usize>() as f64;
    let half = total / 2.0;
    let mut prefix = 0.0;
    let mut best_dist = f64::INFINITY;
    let mut best_idx = 1usize;
    for (idx, &w) in weights[..weights.len() - 1].iter().enumerate() {
        prefix += w as f64;
        let dist = (prefix - half).abs();
        if dist < best_dist {
            best_dist = dist;
            best_idx = idx + 1;
        }
    }
    Some(best_idx)
}

fn hex_digits(hex: &str) -> &str {
    hex.trim().trim_start_matches('#')
}

/// Render a clean, human-editable, self-contained LaTeX template from declarative tokens.
pub fn render_template_tex(spec: &TemplateSpec) -> String {
    let l = &spec.layout;
    let mut out = String::with_capacity(2800);

    if spec.header_comment.is_empty() {
        out.push_str("% Project-authored design; shared macros retain sb2nov/resume and resume-chinese MIT notices.\n");
        out.push_str("% Generated from skills/latex-resume/assets/templates/registry.json.\n");
    } else {
        for line in &spec.header_comment {
            out.push_str("% ");
            out.push_str(line);
            out.push('\n');
        }
    }
    out.push_str("% Fractional body sizes also reach minipage math struts; allow scalable CM sizes.\n");
    out.push_str("\\RequirePackage{fix-cm}\n");
    out.push_str("\\documentclass[%%PAPER_SIZE%%,10pt]{article}\n");

    let packages = if l.columns == 2 {
        "fontspec,xeCJK,xcolor,geometry,titlesec,enumitem,hyperref,graphicx,multicol"
    } else {
        "fontspec,xeCJK,xcolor,geometry,titlesec,enumitem,hyperref,graphicx"
    };
    out.push_str(&format!("\\usepackage{{{packages}}}\n"));

    if l.font_family == "serif" {
        out.push_str("\\setmainfont[Path=fonts/,Ligatures=NoCommon,Mapping=,BoldFont=texgyretermes-bold.otf]{texgyretermes-regular.otf}\n");
    } else {
        out.push_str("\\setmainfont[Path=fonts/,Ligatures=NoCommon,Mapping=,BoldFont=NotoSansSC-Bold.ttf]{NotoSansSC-Regular.ttf}\n");
    }
    out.push_str("\\setCJKmainfont[Path=fonts/,Ligatures=NoCommon,Mapping=,BoldFont=NotoSansSC-Bold.ttf]{NotoSansSC-Regular.ttf}\n");
    // Subtle CJK-Latin micro-spacing improves visual rhythm without injecting PDF space characters.
    out.push_str("\\CJKsetecglue{\\hskip 0.14em plus 0.06em minus 0.04em}\n");

    out.push_str(&format!(
        "\\geometry{{left={}mm,right={}mm,top={}mm,bottom={}mm,noheadfoot}}\n",
        format_pt(l.margins.left),
        format_pt(l.margins.right),
        format_pt(l.margins.top),
        format_pt(l.margins.bottom),
    ));

    out.push_str(&format!(
        "\\definecolor{{bodygray}}{{HTML}}{{{}}}\n",
        hex_digits(&l.colors.bodygray)
    ));
    out.push_str(&format!(
        "\\definecolor{{stronggray}}{{HTML}}{{{}}}\n",
        hex_digits(&l.colors.stronggray)
    ));
    out.push_str(&format!(
        "\\definecolor{{mutedgray}}{{HTML}}{{{}}}\n",
        hex_digits(&l.colors.mutedgray)
    ));
    out.push_str(&format!(
        "\\definecolor{{linkblue}}{{HTML}}{{{}}}\n",
        hex_digits(&l.colors.linkblue)
    ));

    out.push_str("\\hypersetup{colorlinks=true,urlcolor=linkblue,pdfborder={0 0 0},pdftitle={%%PDF_TITLE%%},pdfauthor={%%PDF_AUTHOR%%},pdfcreator={latex-resume-skill}}\n");
    out.push_str("\\pagestyle{empty}\n");
    out.push_str("\\setlength{\\parindent}{0pt}\n");
    out.push_str("\\setlength{\\parskip}{0pt}\n");

    let list_before = if l.list_align == "left" {
        "before=\\raggedright,"
    } else {
        ""
    };
    out.push_str(&format!(
        "\\setlist[itemize]{{{list_before}topsep=0pt,itemsep={}pt,parsep=0pt,leftmargin=1.35em,label=\\textbullet}}\n",
        format_pt(l.item_sep)
    ));

    let sec_color = &l.section_color;
    let sec_font = format!(
        "\\fontsize{{{}}}{{{}}}\\selectfont\\bfseries\\color{{{sec_color}}}",
        format_pt(l.section_size),
        format_pt(l.section_line)
    );
    match l.section_style.as_str() {
        "rule" => {
            out.push_str(&format!(
                "\\titleformat{{\\section}}{{{sec_font}}}{{}}{{0em}}{{}}[{{\\color{{{sec_color}}}\\titlerule[0.5pt]}}]\n"
            ));
        }
        "double" => {
            out.push_str(&format!(
                "\\titleformat{{\\section}}{{{sec_font}}}{{}}{{0em}}{{}}[{{\\color{{{sec_color}}}\\titlerule[0.85pt]\\vspace{{1.3pt}}{{\\color{{{sec_color}!65}}\\titlerule[0.35pt]}}}}]\n"
            ));
        }
        "band" => {
            out.push_str(&format!(
                "\\newcommand{{\\sectionband}}[1]{{\\begingroup\\setlength{{\\fboxsep}}{{0pt}}\\colorbox{{{sec_color}!8}}{{\\color{{{sec_color}}}\\vrule width 2.2pt\\hspace{{6pt}}\\parbox{{\\dimexpr\\linewidth-10.2pt\\relax}}{{\\vspace{{3pt}}\\strut #1\\vspace{{2pt}}}}}}\\endgroup}}\n"
            ));
            out.push_str(&format!(
                "\\titleformat{{\\section}}{{{sec_font}}}{{}}{{0em}}{{\\sectionband}}\n"
            ));
        }
        "accent" => {
            out.push_str(&format!(
                "\\titleformat{{\\section}}{{{sec_font}}}{{}}{{0em}}{{\\color{{{sec_color}}}\\rule[-1.5pt]{{2.2pt}}{{10.5pt}}\\hspace{{6pt}}}}\n"
            ));
        }
        _ => {
            // plain
            out.push_str(&format!(
                "\\titleformat{{\\section}}{{{sec_font}}}{{}}{{0em}}{{}}\n"
            ));
        }
    }

    out.push_str(&format!(
        "\\titlespacing*{{\\section}}{{0pt}}{{{}pt}}{{{}pt}}\n",
        format_pt(l.section_before),
        format_pt(l.section_after)
    ));

    out.push_str("\\let\\originaltextbf\\textbf\n");
    out.push_str("\\renewcommand{\\textbf}[1]{{\\color{stronggray}\\originaltextbf{#1}}}\n");

    let align_cmd = match l.header_align.as_str() {
        "left" => "\\raggedright",
        "right" => "\\raggedleft",
        _ => "\\centering",
    };
    let ns = format_pt(l.name_size);
    let nl = format_pt(l.name_line);

    out.push_str(&format!(
        "\\newcommand{{\\resumename}}[1]{{{{{align_cmd}\\fontsize{{{ns}}}{{{nl}}}\\selectfont\\bfseries\\color{{stronggray}}#1\\par}}\\vspace{{2pt}}}}\n"
    ));
    out.push_str(&format!(
        "\\newcommand{{\\contact}}[1]{{{{{align_cmd} #1\\par}}\\vspace{{2pt}}}}\n"
    ));
    out.push_str(&format!(
        "\\newcommand{{\\resumeheader}}[3][]{{%\n\
         \\if\\relax\\detokenize{{#1}}\\relax\n\
           {{{align_cmd}\\fontsize{{{ns}}}{{{nl}}}\\selectfont\\bfseries\\color{{stronggray}}#2\\par}}\\vspace{{2pt}}%\n\
           \\if\\relax\\detokenize{{#3}}\\relax\\else{{{align_cmd} #3\\par}}\\vspace{{2pt}}\\fi%\n\
         \\else\n\
           \\noindent\n\
           \\begin{{minipage}}[c]{{\\dimexpr\\textwidth-2.8cm\\relax}}\n\
             \\raggedright\n\
             {{\\fontsize{{{ns}}}{{{nl}}}\\selectfont\\bfseries\\color{{stronggray}}#2\\par}}\\vspace{{3pt}}%\n\
             \\if\\relax\\detokenize{{#3}}\\relax\\else #3\\par\\fi%\n\
           \\end{{minipage}}\\hfill\n\
           \\begin{{minipage}}[c]{{2.5cm}}\n\
             \\raggedleft\n\
             {{\\setlength{{\\fboxsep}}{{0pt}}\\setlength{{\\fboxrule}}{{0.4pt}}\\fcolorbox{{stronggray!20}}{{white}}{{\\includegraphics[width=2.4cm,height=3.0cm,keepaspectratio]{{#1}}}}}}\n\
           \\end{{minipage}}\\par\\vspace{{4pt}}%\n\
         \\fi\n\
         }}\n"
    ));

    let eb = format_pt(l.entry_before);
    match l.entry_style.as_str() {
        "inline" => {
            let gap = if spec.id == "classic" {
                "\\hspace{8pt}"
            } else {
                "\\enspace "
            };
            out.push_str(&format!(
                "\\newcommand{{\\entry}}[3]{{\\par\\vspace{{{eb}pt}}\\noindent\\textbf{{#1}}{gap}#2\\hfill {{\\color{{mutedgray}}#3}}\\par\\nopagebreak}}\n"
            ));
        }
        "ruled" => {
            out.push_str(&format!(
                "\\newcommand{{\\entry}}[3]{{\\par\\vspace{{{eb}pt}}\\noindent\\textbf{{#1}}\\par #2\\hfill {{\\color{{mutedgray}}#3}}\\par\\nopagebreak\\vspace{{1.5pt}}{{\\color{{stronggray!22}}\\hrule height 0.3pt}}\\vspace{{2pt}}}}\n"
            ));
        }
        "three-line" => {
            out.push_str(&format!(
                "\\newcommand{{\\entry}}[3]{{\\par\\vspace{{{eb}pt}}\\noindent\\textbf{{#1}}\\par #2\\par {{\\small\\color{{mutedgray}}#3}}\\par\\nopagebreak}}\n"
            ));
        }
        _ => {
            // stacked
            out.push_str(&format!(
                "\\newcommand{{\\entry}}[3]{{\\par\\vspace{{{eb}pt}}\\noindent\\textbf{{#1}}\\par #2\\hfill {{\\color{{mutedgray}}#3}}\\par\\nopagebreak}}\n"
            ));
        }
    }

    out.push_str("\\newcommand{\\resumeicon}[2][10.5]{\\raisebox{-1.5pt}{\\includegraphics[height=#1pt,width=\\dimexpr #1pt*8/3\\relax,keepaspectratio]{logos/#2.pdf}}\\hspace{3pt}}\n");
    out.push_str("\\hyphenpenalty=10000\n");
    out.push_str("\\exhyphenpenalty=10000\n");
    out.push_str(&format!(
        "\\emergencystretch={}em\n",
        format_pt(l.emergencystretch_em)
    ));

    if l.columns == 2 {
        out.push_str("\\raggedcolumns\n");
        out.push_str(&format!(
            "\\setlength{{\\columnsep}}{{{}mm}}\n",
            format_pt(l.column_gap_mm)
        ));
        out.push_str("\\setlength{\\columnseprule}{0.35pt}\n");
        out.push_str("\\def\\columnseprulecolor{\\color{stronggray!28}}\n");
    }

    out.push_str("\\begin{document}\n");
    out.push_str("\\color{bodygray}\\fontsize{%%FONT_SIZE%%}{%%LINE_HEIGHT%%}\\selectfont\n");
    out.push_str("%%BODY%%\n");
    out.push_str("\\end{document}\n");
    out
}

/// Regenerate all `.tex` files in `assets/templates/` from `registry.json`.
pub fn sync_template_files(skill_dir: &Path) -> Result<usize, String> {
    let templates = load_registry(skill_dir)?;
    let dir = skill_dir.join("assets/templates");
    for spec in &templates {
        let content = render_template_tex(spec);
        let dest = dir.join(&spec.filename);
        std::fs::write(&dest, content)
            .map_err(|e| format!("Failed writing {}: {e}", dest.display()))?;
    }
    Ok(templates.len())
}
