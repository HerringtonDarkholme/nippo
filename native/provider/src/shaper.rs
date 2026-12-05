//! `native.Shaper`: one line of text through Parley.

use std::ffi::c_void;

use parley::{FontContext, LayoutContext, PositionedLayoutItem, StyleProperty};

use crate::{bytes, instance, release, shared, text, BAD_INPUT, SHORT};

struct Shaper {
    fonts: FontContext,
    layouts: LayoutContext<()>,
}

#[no_mangle]
pub extern "C" fn shaper_create() -> *mut c_void {
    instance(Shaper { fonts: FontContext::new(), layouts: LayoutContext::new() })
}

#[no_mangle]
pub unsafe extern "C" fn shaper_destroy(this: *mut c_void) {
    release::<Shaper>(this)
}

/// Writes `ascent, descent, width`, then `font, glyph, x, y, advance, byte`
/// for each glyph, and returns the number of glyphs.
#[no_mangle]
pub unsafe extern "C" fn shaper_shape(
    this: *mut c_void,
    family: *const u8,
    family_len: usize,
    size: f32,
    weight: f32,
    t: *const u8,
    t_len: usize,
    out: *mut f32,
    out_len: usize,
) -> i32 {
    let shaper = &mut *(this as *mut Shaper);
    let (family, content) = (text(family, family_len), text(t, t_len));
    if out.is_null() || out_len < 3 {
        return SHORT;
    }
    let out = std::slice::from_raw_parts_mut(out, out_len);
    let mut builder = shaper.layouts.ranged_builder(&mut shaper.fonts, content, 1.0, true);
    builder.push_default(StyleProperty::FontSize(size));
    builder.push_default(StyleProperty::FontWeight(parley::FontWeight::new(weight)));
    builder.push_default(StyleProperty::FontFamily(parley::FontFamily::Source(family.into())));
    let mut layout: parley::Layout<()> = builder.build(content);
    layout.break_all_lines(None);

    let mut shared = shared();
    let (mut ascent, mut descent, mut count) = (0.0f32, 0.0f32, 0usize);
    for line in layout.lines() {
        let metrics = line.metrics();
        ascent = ascent.max(metrics.baseline);
        descent = descent.max(metrics.line_height - metrics.baseline);
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(glyph_run) = item else { continue };
            let run = glyph_run.run();
            let coords: Vec<i16> = run.normalized_coords().iter().map(|c| c.to_bits()).collect();
            let font = run.font().clone();
            let key = (font.data.id(), font.index, coords.clone());
            let next = shared.fonts.len() as u32;
            let id = *shared.font_ids.entry(key).or_insert(next);
            if id == next {
                shared.fonts.push((font, coords));
            }
            let mut x = glyph_run.offset();
            for cluster in run.visual_clusters() {
                let byte = cluster.text_range().start as f32;
                for glyph in cluster.glyphs() {
                    let at = 3 + count * 6;
                    if at + 6 > out.len() {
                        return SHORT;
                    }
                    out[at..at + 6].copy_from_slice(&[id as f32, glyph.id as f32, x + glyph.x, -glyph.y, glyph.advance, byte]);
                    x += glyph.advance;
                    count += 1;
                }
            }
        }
    }
    out[0] = ascent;
    out[1] = descent;
    out[2] = layout.width();
    count as i32
}

/// Writes glyph `glyph` of font `font` (an id `shaper_shape` gave) at
/// `size` as path commands, y down: `0 x y` move, `1 x y` line,
/// `2 x1 y1 x y` quad, `3 x1 y1 x2 y2 x y` cubic, `4` close. Returns the
/// number of floats written.
#[no_mangle]
pub unsafe extern "C" fn shaper_outline(_this: *mut c_void, font: u32, glyph: u32, size: f32, out: *mut f32, out_len: usize) -> i32 {
    use skrifa::outline::{DrawSettings, OutlinePen};
    use skrifa::{instance::Size, MetadataProvider};

    struct Pen(Vec<f32>);
    impl OutlinePen for Pen {
        fn move_to(&mut self, x: f32, y: f32) { self.0.extend([0.0, x, -y]) }
        fn line_to(&mut self, x: f32, y: f32) { self.0.extend([1.0, x, -y]) }
        fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) { self.0.extend([2.0, x1, -y1, x, -y]) }
        fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) { self.0.extend([3.0, x1, -y1, x2, -y2, x, -y]) }
        fn close(&mut self) { self.0.push(4.0) }
    }

    let shared = shared();
    let Some((data, coords)) = shared.fonts.get(font as usize) else { return -1 };
    let Ok(font_ref) = skrifa::FontRef::from_index(data.data.data(), data.index) else { return -1 };
    let Some(glyph) = font_ref.outline_glyphs().get(skrifa::GlyphId::new(glyph)) else { return 0 };
    let coords: Vec<skrifa::instance::NormalizedCoord> = coords.iter().map(|&c| skrifa::instance::NormalizedCoord::from_bits(c)).collect();
    let location = skrifa::instance::LocationRef::new(&coords);
    let mut pen = Pen(Vec::new());
    if glyph.draw(DrawSettings::unhinted(Size::new(size), location), &mut pen).is_err() {
        return -1;
    }
    if out.is_null() || pen.0.len() > out_len {
        return SHORT;
    }
    std::slice::from_raw_parts_mut(out, out_len)[..pen.0.len()].copy_from_slice(&pen.0);
    pen.0.len() as i32
}

/// Adds the faces of a font file to the shaper's collection, so `shape`
/// finds them by family name ahead of system fonts of the same name.
#[no_mangle]
pub unsafe extern "C" fn shaper_register(this: *mut c_void, data: *const u8, data_len: usize) -> i32 {
    let shaper = &mut *(this as *mut Shaper);
    let blob = parley::fontique::Blob::new(std::sync::Arc::new(bytes(data, data_len).to_vec()));
    let added: usize = shaper.fonts.collection.register_fonts(blob, None).iter().map(|(_, faces)| faces.len()).sum();
    if added == 0 { BAD_INPUT } else { added as i32 }
}
