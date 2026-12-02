use image::GrayImage;

pub fn rasterize_png(svg: &str, w: u32, h: u32) -> Result<Vec<u8>, String> {
    let mut opt = usvg::Options::default();
    opt.font_family = "serif".to_string();
    let tree = usvg::Tree::from_str(svg, &opt).map_err(|e| e.to_string())?;
    let mut pixmap = tiny_skia::Pixmap::new(w, h).ok_or("pixmap")?;
    let vb = tree.size();
    let sx = w as f32 / vb.width().max(1.0);
    let sy = h as f32 / vb.height().max(1.0);
    let scale = sx.min(sy);
    let tr = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, tr, &mut pixmap.as_mut());
    Ok(pixmap.take())
}

pub fn load_gray_png(path: &std::path::Path) -> Result<GrayImage, String> {
    image::open(path)
        .map_err(|e| e.to_string())
        .map(|i| i.to_luma8())
}

fn content_crop(img: &GrayImage) -> GrayImage {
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
        return img.clone();
    }
    image::imageops::crop_imm(img, minx, miny, maxx - minx + 1, maxy - miny + 1).to_image()
}

fn resize_to(img: &GrayImage, tw: u32, th: u32) -> GrayImage {
    image::imageops::resize(img, tw, th, image::imageops::FilterType::Triangle)
}

pub fn stroke_iou(a: &GrayImage, b: &GrayImage) -> f64 {
    let ca = content_crop(a);
    let cb = content_crop(b);
    let tw = ca.width().max(cb.width()).max(64);
    let th = ca.height().max(cb.height()).max(64);
    let ra = resize_to(&ca, tw, th);
    let rb = resize_to(&cb, tw, th);
    let mut inter = 0u64;
    let mut uni = 0u64;
    for y in 0..th {
        for x in 0..tw {
            let va = ra.get_pixel(x, y).0[0] < 215;
            let vb = rb.get_pixel(x, y).0[0] < 215;
            if va || vb {
                uni += 1;
                if va && vb {
                    inter += 1;
                }
            }
        }
    }
    if uni == 0 {
        return 1.0;
    }
    inter as f64 / uni as f64
}

pub fn rgba_from_raw(rgba: &[u8], w: u32, h: u32) -> image::RgbaImage {
    image::RgbaImage::from_raw(w, h, rgba.to_vec()).unwrap_or_else(|| image::RgbaImage::new(w, h))
}