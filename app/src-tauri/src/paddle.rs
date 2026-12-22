//! PaddleOCR (PP-OCRv5 Tamil) on the processor, through ONNX Runtime. From trials/paddle.
use crate::checks::Seen;
use image::{imageops::FilterType, RgbImage};
use ort::{session::Session, value::Tensor};
use std::path::Path;

fn fail<E: std::fmt::Display>(e: E) -> String {
    format!("OCR engine: {e}")
}

/// Pixel box: x0, y0, x1, y1 (right and bottom exclusive).
type Rect = [u32; 4];

fn run(session: &mut Session, shape: [usize; 4], data: Vec<f32>) -> Result<(Vec<usize>, Vec<f32>), String> {
    let input = Tensor::from_array((shape, data)).map_err(fail)?;
    let out = session.run(ort::inputs![input]).map_err(fail)?;
    let (shape, data) = out[0].try_extract_tensor::<f32>().map_err(fail)?;
    Ok((shape.iter().map(|&d| d as usize).collect(), data.to_vec()))
}

/// BGR, channels first, as the models were trained; `pad_w` columns, unused ones left at zero.
fn planes(img: &RgbImage, pad_w: usize, mean: [f32; 3], std: [f32; 3]) -> Vec<f32> {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let mut out = vec![0.0; 3 * pad_w * h];
    for (x, y, p) in img.enumerate_pixels() {
        for c in 0..3 {
            out[c * pad_w * h + y as usize * pad_w + x as usize] = (p.0[2 - c] as f32 / 255.0 - mean[c]) / std[c];
        }
    }
    debug_assert!(w <= pad_w);
    out
}

/// DB post-processing with upright boxes: threshold, connected regions, score, grow.
fn detect(det: &mut Session, page: &RgbImage) -> Result<Vec<Rect>, String> {
    let (pw, ph) = page.dimensions();
    let longest = pw.max(ph) as f32;
    let scale = if longest > 4000.0 { 4000.0 / longest } else { 1.0 };
    let side = |v: u32| (((v as f32 * scale / 32.0).round() as u32).max(1)) * 32;
    let (w, h) = (side(pw), side(ph));
    let small = image::imageops::resize(page, w, h, FilterType::Triangle);
    let (w, h) = (w as usize, h as usize);
    let data = planes(&small, w, [0.485, 0.456, 0.406], [0.229, 0.224, 0.225]);
    let (_, prob) = run(det, [1, 3, h, w], data)?;

    let mut seen = vec![false; w * h];
    let mut stack = Vec::new();
    let mut boxes = Vec::new();
    for start in 0..w * h {
        if seen[start] || prob[start] <= 0.3 {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let (mut x0, mut y0, mut x1, mut y1, mut sum, mut n) = (w, h, 0, 0, 0.0f32, 0u32);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            sum += prob[i];
            n += 1;
            for yy in y.saturating_sub(1)..(y + 2).min(h) {
                for xx in x.saturating_sub(1)..(x + 2).min(w) {
                    let j = yy * w + xx;
                    if !seen[j] && prob[j] > 0.3 {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        let (bw, bh) = ((x1 - x0) as f32, (y1 - y0) as f32);
        if bw < 3.0 || bh < 3.0 || sum / (n as f32) < 0.6 {
            continue;
        }
        let grow = bw * bh * 1.5 / (2.0 * (bw + bh));
        let (sx, sy) = (pw as f32 / w as f32, ph as f32 / h as f32);
        boxes.push([
            ((x0 as f32 - grow).max(0.0) * sx) as u32,
            ((y0 as f32 - grow).max(0.0) * sy) as u32,
            (((x1 as f32 + grow) * sx) as u32).min(pw),
            (((y1 as f32 + grow) * sy) as u32).min(ph),
        ]);
    }
    boxes.sort_by_key(|b| (b[1], b[0]));
    Ok(boxes)
}

/// Text and mean confidence of one line image (CTC: drop repeats and blanks).
fn recognise(rec: &mut Session, chars: &[String], crop: &RgbImage) -> Result<(String, f32), String> {
    let (cw, ch) = crop.dimensions();
    let w = ((48.0 * cw as f32 / ch as f32).ceil() as u32).clamp(1, 3200);
    let line = image::imageops::resize(crop, w, 48, FilterType::Triangle);
    let pad = (w as usize).max(320);
    let (shape, out) = run(rec, [1, 3, 48, pad], planes(&line, pad, [0.5; 3], [0.5; 3]))?;
    let classes = shape[2];
    if classes != chars.len() {
        return Err("the character list does not match the OCR model".into());
    }
    let (mut text, mut sum, mut n, mut last) = (String::new(), 0.0, 0u32, 0);
    for step in out.chunks(classes) {
        let (best, &p) = step.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).ok_or("empty model output")?;
        if best != 0 && best != last {
            text.push_str(&chars[best]);
            sum += p;
            n += 1;
        }
        last = best;
    }
    Ok((text, if n == 0 { 0.0 } else { sum / n as f32 }))
}


pub struct Paddle {
    det: Session,
    rec: Session,
    chars: Vec<String>,
}

impl Paddle {
    /// `models` holds det/ and rec/.
    pub fn load(models: &Path) -> Result<Paddle, String> {
        let session = |p: &Path| Session::builder().map_err(fail)?.commit_from_file(p).map_err(fail);
        let yml = std::fs::read_to_string(models.join("rec/inference.yml")).map_err(fail)?;
        let config: serde_yaml::Value = serde_yaml::from_str(&yml).map_err(fail)?;
        // index 0 is the CTC blank, and a space follows the last listed character
        let mut chars = vec![String::new()];
        for c in config["PostProcess"]["character_dict"].as_sequence().ok_or("no character list in the OCR model")? {
            chars.push(c.as_str().ok_or("bad character list")?.to_string());
        }
        chars.push(" ".to_string());
        Ok(Paddle { det: session(&models.join("det/inference.onnx"))?, rec: session(&models.join("rec/inference.onnx"))?, chars })
    }

    /// Lines of text on a page picture.
    pub fn read(&mut self, png: &[u8]) -> Result<Vec<Seen>, String> {
        let page = image::load_from_memory(png).map_err(fail)?.to_rgb8();
        let mut lines = Vec::new();
        for [x0, y0, x1, y1] in detect(&mut self.det, &page)? {
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            let crop = image::imageops::crop_imm(&page, x0, y0, x1 - x0, y1 - y0).to_image();
            let (t, conf) = recognise(&mut self.rec, &self.chars, &crop)?;
            if !t.trim().is_empty() {
                lines.push(Seen { rect: [x0 as f32, y0 as f32, x1 as f32, y1 as f32], t, conf });
            }
        }
        Ok(lines)
    }
}
