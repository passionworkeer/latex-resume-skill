use std::collections::BTreeMap;

use read_fonts::{FontRef, TableProvider, types::Tag};
use skrifa::MetadataProvider;
use skrifa::instance::Size;
use skrifa::outline::{DrawSettings, OutlinePen};

/// Punctuation codepoints that commonly share glyphs in Noto Sans SC.
/// Cloning each to its own GID ensures lossless PDF ToUnicode extraction in Tectonic / XeLaTeX.
pub const PRESERVED_ALIAS_CODEPOINTS: &[u32] = &[
    0x002D, // '-' HYPHEN-MINUS
    0x00AD, // SOFT HYPHEN
    0x2011, // NON-BREAKING HYPHEN
    0x00B7, // '·' MIDDLE DOT
    0x2022, // '•' BULLET
    0x2027, // '‧' HYPHENATION POINT
    0x30FB, // '・' KATAKANA MIDDLE DOT
];

#[derive(Debug, Clone, Copy)]
struct TtfPoint {
    x: i16,
    y: i16,
    on_curve: bool,
}

#[derive(Default)]
struct TtfOutlineCollector {
    contours: Vec<Vec<TtfPoint>>,
    current: Vec<TtfPoint>,
}

impl TtfOutlineCollector {
    fn finish_contour(&mut self) {
        if self.current.is_empty() {
            return;
        }
        // Drop redundant closing point if identical to contour start and both are on-curve.
        if self.current.len() > 1 {
            let first = self.current[0];
            let last = *self.current.last().unwrap();
            if first.on_curve && last.on_curve && first.x == last.x && first.y == last.y {
                self.current.pop();
            }
        }
        if !self.current.is_empty() {
            self.contours.push(std::mem::take(&mut self.current));
        }
    }
}

fn clamp_i16(v: f32) -> i16 {
    v.round().clamp(i16::MIN as f32, i16::MAX as f32) as i16
}

impl OutlinePen for TtfOutlineCollector {
    fn move_to(&mut self, x: f32, y: f32) {
        self.finish_contour();
        self.current.push(TtfPoint {
            x: clamp_i16(x),
            y: clamp_i16(y),
            on_curve: true,
        });
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let pt = TtfPoint {
            x: clamp_i16(x),
            y: clamp_i16(y),
            on_curve: true,
        };
        if let Some(prev) = self.current.last()
            && prev.on_curve
            && prev.x == pt.x
            && prev.y == pt.y
        {
            return;
        }
        self.current.push(pt);
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.current.push(TtfPoint {
            x: clamp_i16(cx0),
            y: clamp_i16(cy0),
            on_curve: false,
        });
        self.current.push(TtfPoint {
            x: clamp_i16(x),
            y: clamp_i16(y),
            on_curve: true,
        });
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        // TrueType glyf fonts do not emit cubics, but approximate safely if encountered.
        let mx = (cx0 + cx1) * 0.5;
        let my = (cy0 + cy1) * 0.5;
        self.quad_to(mx, my, x, y);
    }

    fn close(&mut self) {
        self.finish_contour();
    }
}

struct EncodedGlyph {
    bytes: Vec<u8>,
    bbox: Option<[i16; 4]>,
    points: u16,
    contours: u16,
}

fn encode_simple_glyph(contours: &[Vec<TtfPoint>]) -> EncodedGlyph {
    if contours.is_empty() {
        return EncodedGlyph {
            bytes: Vec::new(),
            bbox: None,
            points: 0,
            contours: 0,
        };
    }

    let mut x_min = i16::MAX;
    let mut y_min = i16::MAX;
    let mut x_max = i16::MIN;
    let mut y_max = i16::MIN;
    let mut end_pts: Vec<u16> = Vec::with_capacity(contours.len());
    let mut all_pts: Vec<TtfPoint> = Vec::new();

    for c in contours {
        for &pt in c {
            x_min = x_min.min(pt.x);
            y_min = y_min.min(pt.y);
            x_max = x_max.max(pt.x);
            y_max = y_max.max(pt.y);
            all_pts.push(pt);
        }
        end_pts.push((all_pts.len() - 1) as u16);
    }

    let mut out = Vec::with_capacity(12 + end_pts.len() * 2 + all_pts.len() * 4);
    out.extend_from_slice(&(contours.len() as i16).to_be_bytes());
    out.extend_from_slice(&x_min.to_be_bytes());
    out.extend_from_slice(&y_min.to_be_bytes());
    out.extend_from_slice(&x_max.to_be_bytes());
    out.extend_from_slice(&y_max.to_be_bytes());
    for end_pt in &end_pts {
        out.extend_from_slice(&end_pt.to_be_bytes());
    }
    // instructionLength = 0 (no stale variable hinting bytecode)
    out.extend_from_slice(&0u16.to_be_bytes());

    let mut flags = Vec::with_capacity(all_pts.len());
    let mut xs = Vec::with_capacity(all_pts.len() * 2);
    let mut ys = Vec::with_capacity(all_pts.len() * 2);

    let mut prev_x: i32 = 0;
    let mut prev_y: i32 = 0;
    for pt in &all_pts {
        let dx = pt.x as i32 - prev_x;
        let dy = pt.y as i32 - prev_y;
        prev_x = pt.x as i32;
        prev_y = pt.y as i32;

        let mut flag: u8 = if pt.on_curve { 0x01 } else { 0x00 };
        if dx == 0 {
            flag |= 0x10;
        } else if (-255..=255).contains(&dx) {
            flag |= 0x02;
            if dx > 0 {
                flag |= 0x10;
            }
            xs.push(dx.unsigned_abs() as u8);
        } else {
            xs.extend_from_slice(&(dx as i16).to_be_bytes());
        }

        if dy == 0 {
            flag |= 0x20;
        } else if (-255..=255).contains(&dy) {
            flag |= 0x04;
            if dy > 0 {
                flag |= 0x20;
            }
            ys.push(dy.unsigned_abs() as u8);
        } else {
            ys.extend_from_slice(&(dy as i16).to_be_bytes());
        }
        flags.push(flag);
    }

    // Run-length encode identical flags
    let mut i = 0;
    while i < flags.len() {
        let f = flags[i];
        let mut run = 1usize;
        while i + run < flags.len() && flags[i + run] == f && run < 256 {
            run += 1;
        }
        if run >= 3 {
            out.push(f | 0x08);
            out.push((run - 1) as u8);
        } else {
            for _ in 0..run {
                out.push(f);
            }
        }
        i += run;
    }

    out.extend_from_slice(&xs);
    out.extend_from_slice(&ys);

    // Pad glyph record to 4-byte boundary for clean long-loca alignment
    while out.len() % 4 != 0 {
        out.push(0);
    }

    EncodedGlyph {
        bytes: out,
        bbox: Some([x_min, y_min, x_max, y_max]),
        points: all_pts.len() as u16,
        contours: contours.len() as u16,
    }
}

/// Build a static TrueType font from a variable TTF at the given `wght` coordinate
/// (or patch an existing static TTF when `weight_opt` is `None`),
/// while assigning distinct glyph IDs to `PRESERVED_ALIAS_CODEPOINTS` so PDF ToUnicode is lossless.
pub fn instantiate_static_ttf(
    source_bytes: &[u8],
    weight_opt: Option<f32>,
    subfamily: &str,
) -> Result<Vec<u8>, String> {
    let font = FontRef::new(source_bytes).map_err(|e| format!("Invalid TTF font: {e}"))?;
    let orig_num_glyphs = font
        .maxp()
        .map_err(|e| format!("Missing maxp table: {e}"))?
        .num_glyphs() as usize;

    let location = match weight_opt {
        Some(w) => font.axes().location([("wght", w)]),
        None => font.axes().location::<[(&str, f32); 0]>([]),
    };
    let loc_ref: skrifa::instance::LocationRef<'_> = (&location).into();

    let outlines = font.outline_glyphs();
    let glyph_metrics = font.glyph_metrics(Size::unscaled(), loc_ref);

    // Read existing cmap mappings (Unicode codepoint -> GID)
    let charmap = font.charmap();
    let mut unicode_map: BTreeMap<u32, u32> = BTreeMap::new();
    for (cp, gid) in charmap.mappings() {
        unicode_map.insert(cp, gid.to_u32());
    }

    // Read original vmtx if present
    let orig_vmtx: Option<Vec<(u16, i16)>> = font.vmtx().ok().map(|vmtx| {
        let v_metrics = vmtx.v_metrics();
        let top_side = vmtx.top_side_bearings();
        let last_adv = v_metrics.last().map(|m| m.advance.get()).unwrap_or(1000);
        (0..orig_num_glyphs)
            .map(|gid| {
                if gid < v_metrics.len() {
                    (v_metrics[gid].advance.get(), v_metrics[gid].side_bearing.get())
                } else {
                    let tsb = top_side
                        .get(gid - v_metrics.len())
                        .map(|v| v.get())
                        .unwrap_or(0);
                    (last_adv, tsb)
                }
            })
            .collect()
    });

    // Encode all original glyphs at the target instance location
    let mut encoded_glyphs: Vec<EncodedGlyph> = Vec::with_capacity(orig_num_glyphs + 8);
    let mut h_metrics: Vec<(u16, i16)> = Vec::with_capacity(orig_num_glyphs + 8);
    let mut v_metrics: Option<Vec<(u16, i16)>> = orig_vmtx
        .as_ref()
        .map(|_| Vec::with_capacity(orig_num_glyphs + 8));

    let mut font_xmin = i16::MAX;
    let mut font_ymin = i16::MAX;
    let mut font_xmax = i16::MIN;
    let mut font_ymax = i16::MIN;
    let mut max_points: u16 = 0;
    let mut max_contours: u16 = 0;

    for gid_idx in 0..orig_num_glyphs {
        let gid = skrifa::GlyphId::new(gid_idx as u32);
        let mut collector = TtfOutlineCollector::default();
        if let Some(og) = outlines.get(gid) {
            let _ = og.draw(DrawSettings::unhinted(Size::unscaled(), loc_ref), &mut collector);
            collector.finish_contour();
        }
        let encoded = encode_simple_glyph(&collector.contours);
        if let Some([x0, y0, x1, y1]) = encoded.bbox {
            font_xmin = font_xmin.min(x0);
            font_ymin = font_ymin.min(y0);
            font_xmax = font_xmax.max(x1);
            font_ymax = font_ymax.max(y1);
        }
        max_points = max_points.max(encoded.points);
        max_contours = max_contours.max(encoded.contours);

        let adv = glyph_metrics
            .advance_width(gid)
            .unwrap_or(0.0)
            .round()
            .clamp(0.0, u16::MAX as f32) as u16;
        // TrueType glyf fonts with bit 1 of head.flags set derive LSB from instanced glyph xMin.
        let lsb = match encoded.bbox {
            Some(b) => b[0],
            None => glyph_metrics
                .left_side_bearing(gid)
                .unwrap_or(0.0)
                .round()
                .clamp(i16::MIN as f32, i16::MAX as f32) as i16,
        };
        h_metrics.push((adv, lsb));

        if let (Some(src_v), Some(dst_v)) = (orig_vmtx.as_ref(), v_metrics.as_mut()) {
            dst_v.push(src_v[gid_idx]);
        }
        encoded_glyphs.push(encoded);
    }

    // Clone preserved punctuation aliases to distinct new GIDs so ToUnicode is lossless.
    for &cp in PRESERVED_ALIAS_CODEPOINTS {
        if let Some(&orig_gid) = unicode_map.get(&cp) {
            let orig_idx = orig_gid as usize;
            if orig_idx < encoded_glyphs.len() {
                let new_gid = encoded_glyphs.len() as u32;
                let cloned = EncodedGlyph {
                    bytes: encoded_glyphs[orig_idx].bytes.clone(),
                    bbox: encoded_glyphs[orig_idx].bbox,
                    points: encoded_glyphs[orig_idx].points,
                    contours: encoded_glyphs[orig_idx].contours,
                };
                encoded_glyphs.push(cloned);
                h_metrics.push(h_metrics[orig_idx]);
                if let Some(dst_v) = v_metrics.as_mut() {
                    let entry = dst_v[orig_idx];
                    dst_v.push(entry);
                }
                unicode_map.insert(cp, new_gid);
            }
        }
    }

    let new_num_glyphs = encoded_glyphs.len() as u16;
    if font_xmin > font_xmax {
        font_xmin = 0;
        font_ymin = 0;
        font_xmax = 0;
        font_ymax = 0;
    }

    // Build `glyf` and long `loca`
    let mut glyf_table = Vec::new();
    let mut loca_table = Vec::with_capacity((new_num_glyphs as usize + 1) * 4);
    for g in &encoded_glyphs {
        loca_table.extend_from_slice(&(glyf_table.len() as u32).to_be_bytes());
        glyf_table.extend_from_slice(&g.bytes);
    }
    loca_table.extend_from_slice(&(glyf_table.len() as u32).to_be_bytes());

    // Build `hmtx`
    let mut hmtx_table = Vec::with_capacity(h_metrics.len() * 4);
    let mut max_adv_w: u16 = 0;
    for &(adv, lsb) in &h_metrics {
        max_adv_w = max_adv_w.max(adv);
        hmtx_table.extend_from_slice(&adv.to_be_bytes());
        hmtx_table.extend_from_slice(&lsb.to_be_bytes());
    }

    // Build `vmtx` if present
    let vmtx_table = v_metrics.as_ref().map(|vm| {
        let mut buf = Vec::with_capacity(vm.len() * 4);
        for &(adv, tsb) in vm {
            buf.extend_from_slice(&adv.to_be_bytes());
            buf.extend_from_slice(&tsb.to_be_bytes());
        }
        buf
    });

    // Update `head`
    let mut head_table = font
        .table_data(Tag::new(b"head"))
        .ok_or("Missing head table")?
        .as_bytes()
        .to_vec();
    if head_table.len() < 54 {
        return Err("Truncated head table".to_string());
    }
    // Zero checkSumAdjustment at bytes 8..12 before final checksum calculation
    head_table[8..12].copy_from_slice(&0u32.to_be_bytes());
    head_table[36..38].copy_from_slice(&font_xmin.to_be_bytes());
    head_table[38..40].copy_from_slice(&font_ymin.to_be_bytes());
    head_table[40..42].copy_from_slice(&font_xmax.to_be_bytes());
    head_table[42..44].copy_from_slice(&font_ymax.to_be_bytes());
    let is_bold = weight_opt.unwrap_or(400.0) >= 600.0 || subfamily.eq_ignore_ascii_case("Bold");
    let mut mac_style = u16::from_be_bytes([head_table[44], head_table[45]]);
    if is_bold {
        mac_style |= 0x0001;
    } else {
        mac_style &= !0x0001;
    }
    head_table[44..46].copy_from_slice(&mac_style.to_be_bytes());
    // indexToLocFormat = 1 (long 32-bit offsets)
    head_table[50..52].copy_from_slice(&1i16.to_be_bytes());

    // Update `hhea`
    let mut hhea_table = font
        .table_data(Tag::new(b"hhea"))
        .ok_or("Missing hhea table")?
        .as_bytes()
        .to_vec();
    if hhea_table.len() < 36 {
        return Err("Truncated hhea table".to_string());
    }
    hhea_table[10..12].copy_from_slice(&max_adv_w.to_be_bytes());
    hhea_table[34..36].copy_from_slice(&new_num_glyphs.to_be_bytes());

    // Update `vhea` if present
    let vhea_table = font.table_data(Tag::new(b"vhea")).map(|raw| {
        let mut buf = raw.as_bytes().to_vec();
        if buf.len() >= 36 {
            buf[34..36].copy_from_slice(&new_num_glyphs.to_be_bytes());
        }
        buf
    });

    // Build `maxp` v1.0 (32 bytes)
    let mut maxp_table = Vec::with_capacity(32);
    maxp_table.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    maxp_table.extend_from_slice(&new_num_glyphs.to_be_bytes());
    maxp_table.extend_from_slice(&max_points.to_be_bytes());
    maxp_table.extend_from_slice(&max_contours.to_be_bytes());
    maxp_table.extend_from_slice(&0u16.to_be_bytes()); // maxCompositePoints
    maxp_table.extend_from_slice(&0u16.to_be_bytes()); // maxCompositeContours
    maxp_table.extend_from_slice(&2u16.to_be_bytes()); // maxZones
    maxp_table.extend_from_slice(&0u16.to_be_bytes()); // maxTwilightPoints
    maxp_table.extend_from_slice(&0u16.to_be_bytes()); // maxStorage
    maxp_table.extend_from_slice(&0u16.to_be_bytes()); // maxFunctionDefs
    maxp_table.extend_from_slice(&0u16.to_be_bytes()); // maxInstructionDefs
    maxp_table.extend_from_slice(&0u16.to_be_bytes()); // maxStackElements
    maxp_table.extend_from_slice(&0u16.to_be_bytes()); // maxSizeOfInstructions
    maxp_table.extend_from_slice(&0u16.to_be_bytes()); // maxComponentElements
    maxp_table.extend_from_slice(&0u16.to_be_bytes()); // maxComponentDepth

    // Update `OS/2`
    let os2_table = font.table_data(Tag::new(b"OS/2")).map(|raw| {
        let mut buf = raw.as_bytes().to_vec();
        if buf.len() >= 64 {
            let weight_class = weight_opt.unwrap_or(400.0).round().clamp(100.0, 900.0) as u16;
            buf[4..6].copy_from_slice(&weight_class.to_be_bytes());
            let mut fs_sel = u16::from_be_bytes([buf[62], buf[63]]);
            // Clear BOLD (bit 5) and REGULAR (bit 6)
            fs_sel &= !(0x0020 | 0x0040);
            if is_bold {
                fs_sel |= 0x0020;
            } else {
                fs_sel |= 0x0040;
            }
            buf[62..64].copy_from_slice(&fs_sel.to_be_bytes());
        }
        buf
    });

    // Build clean format 3.0 `post` (32 bytes, preserves header metrics, no stale glyph names)
    let mut post_table = vec![0u8; 32];
    if let Some(orig_post) = font.table_data(Tag::new(b"post")) {
        let src = orig_post.as_bytes();
        let copy_len = src.len().min(32);
        post_table[..copy_len].copy_from_slice(&src[..copy_len]);
    }
    post_table[0..4].copy_from_slice(&0x0003_0000u32.to_be_bytes());

    // Build clean `cmap` (format 4 BMP + format 12 full Unicode)
    let cmap_table = build_cmap_table(&unicode_map);

    // Patch `name` table for Regular / Bold subfamily & PostScript name
    let name_table = build_patched_name_table(&font, subfamily);

    // Assemble tables
    let mut tables: BTreeMap<[u8; 4], Vec<u8>> = BTreeMap::new();
    // Copy untouched layout tables whose GIDs 0..orig_num_glyphs-1 remain identical;
    // instantiate GPOS VariationIndex kerning/positioning deltas in-place at the target weight.
    for tag_bytes in [b"BASE", b"GDEF", b"GSUB", b"gasp"] {
        if let Some(raw) = font.table_data(Tag::new(tag_bytes)) {
            tables.insert(*tag_bytes, raw.as_bytes().to_vec());
        }
    }
    if let Some(raw_gpos) = font.table_data(Tag::new(b"GPOS")) {
        let mut gpos_bytes = raw_gpos.as_bytes().to_vec();
        if weight_opt.is_some() {
            instantiate_gpos_in_place(&font, &mut gpos_bytes, loc_ref);
        }
        tables.insert(*b"GPOS", gpos_bytes);
    }
    tables.insert(*b"cmap", cmap_table);
    tables.insert(*b"glyf", glyf_table);
    tables.insert(*b"head", head_table);
    tables.insert(*b"hhea", hhea_table);
    tables.insert(*b"hmtx", hmtx_table);
    tables.insert(*b"loca", loca_table);
    tables.insert(*b"maxp", maxp_table);
    tables.insert(*b"name", name_table);
    tables.insert(*b"post", post_table);
    if let Some(os2) = os2_table {
        tables.insert(*b"OS/2", os2);
    }
    if let (Some(vhea), Some(vmtx)) = (vhea_table, vmtx_table) {
        tables.insert(*b"vhea", vhea);
        tables.insert(*b"vmtx", vmtx);
    }

    Ok(assemble_sfnt(tables))
}

fn build_cmap_format4(map: &BTreeMap<u32, u32>) -> Vec<u8> {
    // Group contiguous BMP mappings where delta is constant into segments.
    let bmp: Vec<(u16, u16)> = map
        .iter()
        .filter(|&(&cp, &gid)| cp <= 0xFFFE && gid <= 0xFFFF)
        .map(|(&cp, &gid)| (cp as u16, gid as u16))
        .collect();

    struct Seg {
        start: u16,
        end: u16,
        delta: i16,
    }
    let mut segs: Vec<Seg> = Vec::new();
    for (cp, gid) in bmp {
        let delta = gid.wrapping_sub(cp) as i16;
        if let Some(last) = segs.last_mut()
            && last.end.wrapping_add(1) == cp
            && last.delta == delta
        {
            last.end = cp;
            continue;
        }
        segs.push(Seg {
            start: cp,
            end: cp,
            delta,
        });
    }
    // Sentinel segment
    segs.push(Seg {
        start: 0xFFFF,
        end: 0xFFFF,
        delta: 1,
    });

    let seg_count = segs.len() as u16;
    let seg_count_x2 = seg_count * 2;
    let mut entry_selector: u16 = 0;
    let mut power: u16 = 1;
    while power * 2 <= seg_count {
        power *= 2;
        entry_selector += 1;
    }
    let search_range = power * 2;
    let range_shift = seg_count_x2 - search_range;

    let length = (16 + segs.len() * 8) as u16;
    let mut out = Vec::with_capacity(length as usize);
    out.extend_from_slice(&4u16.to_be_bytes());
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes()); // language
    out.extend_from_slice(&seg_count_x2.to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());
    for s in &segs {
        out.extend_from_slice(&s.end.to_be_bytes());
    }
    out.extend_from_slice(&0u16.to_be_bytes()); // reservedPad
    for s in &segs {
        out.extend_from_slice(&s.start.to_be_bytes());
    }
    for s in &segs {
        out.extend_from_slice(&s.delta.to_be_bytes());
    }
    for _ in &segs {
        out.extend_from_slice(&0u16.to_be_bytes()); // idRangeOffset = 0
    }
    out
}

fn build_cmap_format12(map: &BTreeMap<u32, u32>) -> Vec<u8> {
    struct Group {
        start_char: u32,
        end_char: u32,
        start_gid: u32,
    }
    let mut groups: Vec<Group> = Vec::new();
    for (&cp, &gid) in map {
        if let Some(last) = groups.last_mut()
            && last.end_char + 1 == cp
            && last.start_gid + (last.end_char - last.start_char) + 1 == gid
        {
            last.end_char = cp;
            continue;
        }
        groups.push(Group {
            start_char: cp,
            end_char: cp,
            start_gid: gid,
        });
    }
    let length = (16 + groups.len() * 12) as u32;
    let mut out = Vec::with_capacity(length as usize);
    out.extend_from_slice(&12u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes()); // reserved
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(&0u32.to_be_bytes()); // language
    out.extend_from_slice(&(groups.len() as u32).to_be_bytes());
    for g in &groups {
        out.extend_from_slice(&g.start_char.to_be_bytes());
        out.extend_from_slice(&g.end_char.to_be_bytes());
        out.extend_from_slice(&g.start_gid.to_be_bytes());
    }
    out
}

fn build_cmap_table(map: &BTreeMap<u32, u32>) -> Vec<u8> {
    let fmt4 = build_cmap_format4(map);
    let fmt12 = build_cmap_format12(map);

    // 4 encoding records sharing the 2 subtables:
    // (0, 3) -> fmt4, (0, 4) -> fmt12, (3, 1) -> fmt4, (3, 10) -> fmt12
    let header_len = 4 + 4 * 8;
    let fmt4_off = header_len as u32;
    let fmt12_off = (header_len + fmt4.len()) as u32;

    let mut out = Vec::with_capacity(header_len + fmt4.len() + fmt12.len());
    out.extend_from_slice(&0u16.to_be_bytes()); // version
    out.extend_from_slice(&4u16.to_be_bytes()); // numTables
    for (plat, enc, off) in [
        (0u16, 3u16, fmt4_off),
        (0u16, 4u16, fmt12_off),
        (3u16, 1u16, fmt4_off),
        (3u16, 10u16, fmt12_off),
    ] {
        out.extend_from_slice(&plat.to_be_bytes());
        out.extend_from_slice(&enc.to_be_bytes());
        out.extend_from_slice(&off.to_be_bytes());
    }
    out.extend_from_slice(&fmt4);
    out.extend_from_slice(&fmt12);
    out
}

fn build_patched_name_table(font: &FontRef<'_>, subfamily: &str) -> Vec<u8> {
    // Extract existing family name (nameID 1 or 16) so arbitrary fonts keep their family name.
    let family = font
        .name()
        .ok()
        .and_then(|name_tbl| {
            name_tbl
                .name_record()
                .iter()
                .find(|r| r.name_id().to_u16() == 1 && r.platform_id() == 3)
                .and_then(|r| r.string(name_tbl.string_data()).ok())
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "Noto Sans SC".to_string());

    let ps_family: String = family.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let full_name = format!("{family} {subfamily}");
    let ps_name = format!("{ps_family}-{subfamily}");
    let unique_id = format!("latex-resume:{ps_name}");

    let records_data: [(u16, &str); 7] = [
        (1, &family),
        (2, subfamily),
        (3, &unique_id),
        (4, &full_name),
        (5, "Version 2.004"),
        (6, &ps_name),
        (17, subfamily),
    ];

    let mut string_storage = Vec::new();
    let mut records: Vec<(u16, u16, u16, u16, u16, u16)> = Vec::new();
    for &(name_id, text) in &records_data {
        // Platform 3 (Windows), Encoding 1 (Unicode BMP), Language 0x0409 (en-US), UTF-16BE
        let offset = string_storage.len() as u16;
        for u in text.encode_utf16() {
            string_storage.extend_from_slice(&u.to_be_bytes());
        }
        let len = (string_storage.len() as u16) - offset;
        records.push((3, 1, 0x0409, name_id, len, offset));
    }

    let count = records.len() as u16;
    let string_offset = 6 + count * 12;
    let mut out = Vec::with_capacity(string_offset as usize + string_storage.len());
    out.extend_from_slice(&0u16.to_be_bytes()); // format 0
    out.extend_from_slice(&count.to_be_bytes());
    out.extend_from_slice(&string_offset.to_be_bytes());
    for (plat, enc, lang, nid, len, off) in records {
        out.extend_from_slice(&plat.to_be_bytes());
        out.extend_from_slice(&enc.to_be_bytes());
        out.extend_from_slice(&lang.to_be_bytes());
        out.extend_from_slice(&nid.to_be_bytes());
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(&off.to_be_bytes());
    }
    out.extend_from_slice(&string_storage);
    out
}

fn read_u16_be(buf: &[u8], off: usize) -> Option<u16> {
    let slice = buf.get(off..off + 2)?;
    Some(u16::from_be_bytes([slice[0], slice[1]]))
}

fn read_u32_be(buf: &[u8], off: usize) -> Option<u32> {
    let slice = buf.get(off..off + 4)?;
    Some(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_i16_be(buf: &[u8], off: usize) -> Option<i16> {
    let slice = buf.get(off..off + 2)?;
    Some(i16::from_be_bytes([slice[0], slice[1]]))
}

fn write_i16_be(buf: &mut [u8], off: usize, val: i16) {
    if let Some(slot) = buf.get_mut(off..off + 2) {
        slot.copy_from_slice(&val.to_be_bytes());
    }
}

fn write_u16_be(buf: &mut [u8], off: usize, val: u16) {
    if let Some(slot) = buf.get_mut(off..off + 2) {
        slot.copy_from_slice(&val.to_be_bytes());
    }
}

fn patch_value_record(
    gpos: &mut [u8],
    subtable_off: usize,
    rec_off: usize,
    value_format: u16,
    ivs: &read_fonts::tables::variations::ItemVariationStore<'_>,
    coords: &[read_fonts::types::F2Dot14],
) {
    // OpenType ValueFormat bits:
    // 0x01 XPlacement, 0x02 YPlacement, 0x04 XAdvance, 0x08 YAdvance,
    // 0x10 XPlaDevice, 0x20 YPlaDevice, 0x40 XAdvDevice, 0x80 YAdvDevice
    let mut offsets: [Option<usize>; 8] = [None; 8];
    let mut cur = rec_off;
    for (bit_idx, slot) in offsets.iter_mut().enumerate() {
        if (value_format & (1u16 << bit_idx)) != 0 {
            *slot = Some(cur);
            cur += 2;
        }
    }
    for (val_bit, dev_bit) in [(0usize, 4usize), (1, 5), (2, 6), (3, 7)] {
        if let Some(dev_field_off) = offsets[dev_bit]
            && let Some(dev_rel) = read_u16_be(gpos, dev_field_off)
            && dev_rel != 0
        {
            let dev_abs = subtable_off + dev_rel as usize;
            if let (Some(outer), Some(inner), Some(fmt)) = (
                read_u16_be(gpos, dev_abs),
                read_u16_be(gpos, dev_abs + 2),
                read_u16_be(gpos, dev_abs + 4),
            ) && fmt == 0x8000
            {
                let idx = read_fonts::tables::variations::DeltaSetIndex { outer, inner };
                if let Some(delta) = ivs.compute_delta(idx, coords)
                    && let Some(val_off) = offsets[val_bit]
                    && let Some(base) = read_i16_be(gpos, val_off)
                {
                    let delta_i32 = delta.to_f64().round() as i32;
                    let updated = (base as i32 + delta_i32).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
                    write_i16_be(gpos, val_off, updated);
                }
                // Clear variation device offset so static font never references stripped VarStore.
                write_u16_be(gpos, dev_field_off, 0);
            }
        }
    }
}

fn patch_gpos_subtable(
    gpos: &mut [u8],
    lookup_type: u16,
    sub_off: usize,
    ivs: &read_fonts::tables::variations::ItemVariationStore<'_>,
    coords: &[read_fonts::types::F2Dot14],
) {
    match lookup_type {
        1 => {
            // SinglePos
            let Some(fmt) = read_u16_be(gpos, sub_off) else { return };
            let Some(vf) = read_u16_be(gpos, sub_off + 4) else { return };
            if (vf & 0x00F0) == 0 {
                return;
            }
            if fmt == 1 {
                patch_value_record(gpos, sub_off, sub_off + 6, vf, ivs, coords);
            } else if fmt == 2
                && let Some(count) = read_u16_be(gpos, sub_off + 6)
            {
                let rec_len = (vf.count_ones() as usize) * 2;
                for i in 0..count as usize {
                    patch_value_record(gpos, sub_off, sub_off + 8 + i * rec_len, vf, ivs, coords);
                }
            }
        }
        2 => {
            // PairPos (kerning)
            let Some(fmt) = read_u16_be(gpos, sub_off) else { return };
            let Some(vf1) = read_u16_be(gpos, sub_off + 4) else { return };
            let Some(vf2) = read_u16_be(gpos, sub_off + 6) else { return };
            if ((vf1 | vf2) & 0x00F0) == 0 {
                return;
            }
            let len1 = (vf1.count_ones() as usize) * 2;
            let len2 = (vf2.count_ones() as usize) * 2;
            if fmt == 1
                && let Some(pair_set_count) = read_u16_be(gpos, sub_off + 8)
            {
                for ps_i in 0..pair_set_count as usize {
                    let Some(ps_rel) = read_u16_be(gpos, sub_off + 10 + ps_i * 2) else {
                        continue;
                    };
                    let ps_abs = sub_off + ps_rel as usize;
                    let Some(pvr_count) = read_u16_be(gpos, ps_abs) else {
                        continue;
                    };
                    let stride = 2 + len1 + len2;
                    for j in 0..pvr_count as usize {
                        let rec_base = ps_abs + 2 + j * stride + 2;
                        if (vf1 & 0x00F0) != 0 {
                            patch_value_record(gpos, sub_off, rec_base, vf1, ivs, coords);
                        }
                        if (vf2 & 0x00F0) != 0 {
                            patch_value_record(gpos, sub_off, rec_base + len1, vf2, ivs, coords);
                        }
                    }
                }
            } else if fmt == 2
                && let (Some(c1_count), Some(c2_count)) = (
                    read_u16_be(gpos, sub_off + 12),
                    read_u16_be(gpos, sub_off + 14),
                )
            {
                let stride = len1 + len2;
                let total = (c1_count as usize) * (c2_count as usize);
                for idx in 0..total {
                    let rec_base = sub_off + 16 + idx * stride;
                    if (vf1 & 0x00F0) != 0 {
                        patch_value_record(gpos, sub_off, rec_base, vf1, ivs, coords);
                    }
                    if (vf2 & 0x00F0) != 0 {
                        patch_value_record(gpos, sub_off, rec_base + len1, vf2, ivs, coords);
                    }
                }
            }
        }
        9 => {
            // ExtensionPos
            if let (Some(ext_type), Some(ext_rel)) = (
                read_u16_be(gpos, sub_off + 2),
                read_u32_be(gpos, sub_off + 4),
            ) {
                patch_gpos_subtable(gpos, ext_type, sub_off + ext_rel as usize, ivs, coords);
            }
        }
        _ => {}
    }
}

fn instantiate_gpos_in_place(
    font: &FontRef<'_>,
    gpos: &mut [u8],
    loc_ref: skrifa::instance::LocationRef<'_>,
) {
    let Ok(gdef) = font.gdef() else { return };
    let Some(Ok(ivs)) = gdef.item_var_store() else { return };
    let coords = loc_ref.coords();
    let Some(lookup_list_off) = read_u16_be(gpos, 8) else { return };
    let ll = lookup_list_off as usize;
    let Some(lookup_count) = read_u16_be(gpos, ll) else { return };
    for i in 0..lookup_count as usize {
        let Some(lookup_rel) = read_u16_be(gpos, ll + 2 + i * 2) else {
            continue;
        };
        let l_abs = ll + lookup_rel as usize;
        let Some(l_type) = read_u16_be(gpos, l_abs) else {
            continue;
        };
        let Some(sub_count) = read_u16_be(gpos, l_abs + 4) else {
            continue;
        };
        for j in 0..sub_count as usize {
            let Some(sub_rel) = read_u16_be(gpos, l_abs + 6 + j * 2) else {
                continue;
            };
            patch_gpos_subtable(gpos, l_type, l_abs + sub_rel as usize, &ivs, coords);
        }
    }
}

fn sfnt_checksum(data: &[u8]) -> u32 {
    let mut sum: u32 = 0;
    let (chunks, rem) = data.as_chunks::<4>();
    for c in chunks {
        sum = sum.wrapping_add(u32::from_be_bytes(*c));
    }
    if !rem.is_empty() {
        let mut padded = [0u8; 4];
        padded[..rem.len()].copy_from_slice(rem);
        sum = sum.wrapping_add(u32::from_be_bytes(padded));
    }
    sum
}

fn assemble_sfnt(tables: BTreeMap<[u8; 4], Vec<u8>>) -> Vec<u8> {
    let num_tables = tables.len() as u16;
    let mut entry_selector: u16 = 0;
    let mut max_pow2: u16 = 1;
    while max_pow2 * 2 <= num_tables {
        max_pow2 *= 2;
        entry_selector += 1;
    }
    let search_range = max_pow2 * 16;
    let range_shift = num_tables * 16 - search_range;

    let header_size = 12 + (num_tables as usize) * 16;
    let mut out = Vec::with_capacity(header_size + 1024);
    out.extend_from_slice(&0x0001_0000u32.to_be_bytes()); // TrueType sfntVersion
    out.extend_from_slice(&num_tables.to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());

    let mut current_offset = header_size;
    let mut head_offset_in_file: Option<usize> = None;
    let mut ordered: Vec<([u8; 4], Vec<u8>)> = tables.into_iter().collect();
    ordered.sort_by_key(|(tag, _)| *tag);

    for (tag, data) in &ordered {
        let checksum = sfnt_checksum(data);
        let length = data.len() as u32;
        if tag == b"head" {
            head_offset_in_file = Some(current_offset);
        }
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum.to_be_bytes());
        out.extend_from_slice(&(current_offset as u32).to_be_bytes());
        out.extend_from_slice(&length.to_be_bytes());
        let padded_len = (data.len() + 3) & !3;
        current_offset += padded_len;
    }

    for (_, data) in &ordered {
        out.extend_from_slice(data);
        while out.len() % 4 != 0 {
            out.push(0);
        }
    }

    if let Some(head_off) = head_offset_in_file {
        let whole_sum = sfnt_checksum(&out);
        let adjustment = 0xB1B0_AFBAu32.wrapping_sub(whole_sum);
        out[head_off + 8..head_off + 12].copy_from_slice(&adjustment.to_be_bytes());
    }
    out
}
