use image::GrayImage;
use std::path::Path;

pub fn configure_fonts(opt: &mut usvg::Options) {
    let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("fonts");
    if bundled.is_dir() {
        opt.fontdb_mut().load_fonts_dir(&bundled);
    } else {
        opt.fontdb_mut().load_system_fonts();
    }
    opt.font_family = "Noto Sans CJK KR".to_string();
}

pub fn rasterize_png_white(svg: &str, w: u32, h: u32) -> Result<Vec<u8>, String> {
    let mut opt = usvg::Options::default();
    configure_fonts(&mut opt);
    let tree = usvg::Tree::from_str(svg, &opt).map_err(|e| e.to_string())?;
    let mut pixmap = tiny_skia::Pixmap::new(w, h).ok_or("pixmap")?;
    pixmap.fill(tiny_skia::Color::WHITE);
    let vb = tree.size();
    let sx = w as f32 / vb.width().max(1.0);
    let sy = h as f32 / vb.height().max(1.0);
    let scale = sx.min(sy);
    let tx = (w as f32 - vb.width() * scale) / 2.0;
    let ty = (h as f32 - vb.height() * scale) / 2.0;
    let tr = tiny_skia::Transform::from_translate(tx, ty).pre_scale(scale, scale);
    resvg::render(&tree, tr, &mut pixmap.as_mut());
    Ok(pixmap.take())
}

pub fn rasterize_png(svg: &str, w: u32, h: u32) -> Result<Vec<u8>, String> {
    rasterize_png_white(svg, w, h)
}

pub fn load_gray_png(path: &std::path::Path) -> Result<GrayImage, String> {
    image::open(path)
        .map_err(|e| e.to_string())
        .map(|i| i.to_luma8())
}

fn ink_bounds(img: &GrayImage) -> Option<(u32, u32, u32, u32)> {
    let (w, h) = (img.width(), img.height());
    let mut minx = w;
    let mut miny = h;
    let mut maxx = 0u32;
    let mut maxy = 0u32;
    for y in 0..h {
        for x in 0..w {
            if img.get_pixel(x, y).0[0] < 248 {
                minx = minx.min(x);
                miny = miny.min(y);
                maxx = maxx.max(x);
                maxy = maxy.max(y);
            }
        }
    }
    if maxx <= minx || maxy <= miny {
        return None;
    }
    Some((minx, miny, maxx, maxy))
}

pub fn content_crop(img: &GrayImage) -> GrayImage {
    let Some((minx, miny, maxx, maxy)) = ink_bounds(img) else {
        return img.clone();
    };
    image::imageops::crop_imm(img, minx, miny, maxx - minx + 1, maxy - miny + 1).to_image()
}

fn resize_to(img: &GrayImage, tw: u32, th: u32) -> GrayImage {
    image::imageops::resize(img, tw, th, image::imageops::FilterType::Triangle)
}

fn stroke_mask(img: &GrayImage) -> Vec<bool> {
    img.pixels().map(|p| p.0[0] < 215).collect()
}

fn centroid(mask: &[bool], w: u32, h: u32) -> (f64, f64) {
    let mut sx = 0.0;
    let mut sy = 0.0;
    let mut n = 0.0;
    for y in 0..h {
        for x in 0..w {
            if mask[(y * w + x) as usize] {
                sx += x as f64;
                sy += y as f64;
                n += 1.0;
            }
        }
    }
    if n == 0.0 {
        return (w as f64 / 2.0, h as f64 / 2.0);
    }
    (sx / n, sy / n)
}

fn shift(img: &GrayImage, dx: i32, dy: i32) -> GrayImage {
    let (w, h) = (img.width(), img.height());
    let mut out = GrayImage::new(w, h);
    out.fill(255);
    image::imageops::overlay(&mut out, img, dx.into(), dy.into());
    out
}

fn align_centroid(mut a: GrayImage, b: &GrayImage) -> GrayImage {
    let wa = a.width();
    let ha = a.height();
    let wb = b.width();
    let hb = b.height();
    let ma = stroke_mask(&a);
    let mb = stroke_mask(b);
    let (cax, cay) = centroid(&ma, wa, ha);
    let (cbx, cby) = centroid(&mb, wb, hb);
    let dx = (cbx - cax).round() as i32;
    let dy = (cby - cay).round() as i32;
    if dx != 0 || dy != 0 {
        a = shift(&a, dx, dy);
    }
    a
}

fn dilate(mask: &[bool], w: u32, h: u32, r: u32) -> Vec<bool> {
    let mut out = mask.to_vec();
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if !mask[i] {
                continue;
            }
            for dy in 0..=r {
                for dx in 0..=r {
                    let dist = ((dx * dx + dy * dy) as f64).sqrt();
                    if dist > r as f64 {
                        continue;
                    }
                    for (nx, ny) in [(x as i32 + dx as i32, y as i32 + dy as i32), (x as i32 - dx as i32, y as i32 + dy as i32), (x as i32 + dx as i32, y as i32 - dy as i32), (x as i32 - dx as i32, y as i32 - dy as i32)] {
                        if nx >= 0 && ny >= 0 && (nx as u32) < w && (ny as u32) < h {
                            out[(ny as u32 * w + nx as u32) as usize] = true;
                        }
                    }
                }
            }
        }
    }
    out
}

pub fn stroke_iou(a: &GrayImage, b: &GrayImage) -> f64 {
    let cb = content_crop(b);
    let ca = align_centroid(content_crop(a), &cb);
    let tw = ca.width().max(cb.width()).max(64);
    let th = ca.height().max(cb.height()).max(64);
    let ra = resize_to(&ca, tw, th);
    let rb = resize_to(&cb, tw, th);
    let ma = dilate(&stroke_mask(&ra), tw, th, 2);
    let mb = dilate(&stroke_mask(&rb), tw, th, 2);
    let mut inter = 0u64;
    let mut uni = 0u64;
    for i in 0..ma.len() {
        let va = ma[i];
        let vb = mb[i];
        if va || vb {
            uni += 1;
            if va && vb {
                inter += 1;
            }
        }
    }
    if uni == 0 {
        return 1.0;
    }
    inter as f64 / uni as f64
}

pub fn chamfer_stroke(a: &GrayImage, b: &GrayImage) -> f64 {
    let cb = content_crop(b);
    let ca = align_centroid(content_crop(a), &cb);
    let tw = ca.width().max(cb.width()).max(64);
    let th = ca.height().max(cb.height()).max(64);
    let ra = resize_to(&ca, tw, th);
    let rb = resize_to(&cb, tw, th);
    let ma = stroke_mask(&ra);
    let mb = stroke_mask(&rb);
    let mut pts_a = Vec::new();
    let mut pts_b = Vec::new();
    for y in 0..th {
        for x in 0..tw {
            let i = (y * tw + x) as usize;
            if ma[i] {
                pts_a.push((x, y));
            }
            if mb[i] {
                pts_b.push((x, y));
            }
        }
    }
    if pts_a.is_empty() || pts_b.is_empty() {
        return if pts_a.is_empty() && pts_b.is_empty() { 0.0 } else { 999.0 };
    }
    let d_ab = mean_min_dist(&pts_a, &pts_b);
    let d_ba = mean_min_dist(&pts_b, &pts_a);
    0.5 * (d_ab + d_ba)
}

fn mean_min_dist(from: &[(u32, u32)], to: &[(u32, u32)]) -> f64 {
    let mut sum = 0.0;
    for (x, y) in from {
        let mut best = f64::INFINITY;
        for (u, v) in to {
            let dx = *x as f64 - *u as f64;
            let dy = *y as f64 - *v as f64;
            best = best.min((dx * dx + dy * dy).sqrt());
        }
        sum += best;
    }
    sum / from.len() as f64
}

/// Diagnostic only — not used as a release pass criterion.
pub const VISUAL_IOU_THRESH: f64 = 0.38;
pub const VISUAL_CHAMFER_THRESH: f64 = 4.2;

pub fn visual_pass_diag(iou: f64, chamfer: f64) -> bool {
    iou >= VISUAL_IOU_THRESH || chamfer <= VISUAL_CHAMFER_THRESH
}

pub fn rgba_from_raw(rgba: &[u8], w: u32, h: u32) -> image::RgbaImage {
    image::RgbaImage::from_raw(w, h, rgba.to_vec()).unwrap_or_else(|| image::RgbaImage::new(w, h))
}