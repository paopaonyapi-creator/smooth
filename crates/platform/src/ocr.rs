//! Reading the text in a picture, with the reader Windows already keeps for itself.
//! Nothing leaves the computer.
use crate::image::Pixels;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::{DataWriter, IBuffer};

/// The lines of text in the picture, top to bottom, or nothing when there is none.
pub fn read(p: &Pixels) -> Option<String> {
    if p.w == 0 || p.h == 0 {
        return None;
    }
    // The reader takes at most this many pixels on the long side.
    let max = OcrEngine::MaxImageDimension().ok().filter(|m| *m > 0).unwrap_or(2000);
    let p = if p.w.max(p.h) > max {
        let f = max as f32 / p.w.max(p.h) as f32;
        p.shrink((p.w as f32 * f) as u32, (p.h as f32 * f) as u32)
    } else {
        p.clone()
    };
    // It takes the picture as bytes, in its own order and without transparency.
    let mut rgba = Vec::with_capacity((p.w * p.h * 4) as usize);
    for q in p.bgra.as_chunks::<4>().0 {
        rgba.extend([q[2], q[1], q[0], 255]);
    }
    let w = DataWriter::new().ok()?;
    w.WriteBytes(&rgba).ok()?;
    let buffer: IBuffer = w.DetachBuffer().ok()?;
    let bitmap = SoftwareBitmap::CreateCopyFromBuffer(&buffer, BitmapPixelFormat::Bgra8, p.w as i32, p.h as i32).ok()?;
    let engine = OcrEngine::TryCreateFromUserProfileLanguages().ok()?;
    let result = engine.RecognizeAsync(&bitmap).ok()?.join().ok()?;
    let lines = result.Lines().ok()?;
    let mut out = String::new();
    for line in lines {
        if let Ok(t) = line.Text() {
            let t = t.to_string();
            if !t.trim().is_empty() {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(t.trim());
            }
        }
    }
    (!out.is_empty()).then_some(out)
}
