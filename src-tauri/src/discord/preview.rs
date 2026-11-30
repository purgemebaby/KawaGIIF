/* Previews of our memes for friends in a Discord call: a tiny JPEG of each meme's picture, small enough that two or
three fit in one lobby message (Discord carries only text, so they travel as base64). Transparent pictures are laid
on the app's dark surface first, since JPEG has no alpha. */
use base64::Engine;
use image::{Rgb, RgbImage};
use std::collections::HashMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/** Longest side of a preview, in pixels. */
const SIDE: u32 = 32;
/** JPEG quality: low, the picture is tiny and every byte comes out of the message budget. */
const QUALITY: u8 = 55;
/** `--kg-surface-2`, what transparent pixels sit on. */
const BACKDROP: [u8; 3] = [0x1d, 0x1f, 0x24];

/** The preview of the picture at `path`, as base64 JPEG. */
pub fn make(path: &Path) -> Option<String> {
    let picture = image::open(path).ok()?.thumbnail(SIDE, SIDE).to_rgba8();
    let mut flat = RgbImage::new(picture.width(), picture.height());
    for (x, y, pixel) in picture.enumerate_pixels() {
        let alpha = u16::from(pixel[3]);
        let mix = |channel: usize| ((u16::from(pixel[channel]) * alpha + u16::from(BACKDROP[channel]) * (255 - alpha)) / 255) as u8;
        flat.put_pixel(x, y, Rgb([mix(0), mix(1), mix(2)]));
    }
    let mut bytes = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(Cursor::new(&mut bytes), QUALITY);
    flat.write_with_encoder(encoder).ok()?;
    Some(base64::engine::general_purpose::STANDARD.encode(bytes))
}

/** Previews already made, by picture path and its modification time (a re-import gives a new file and a new preview). */
#[derive(Default)]
pub struct PreviewCache { made: HashMap<PathBuf, (Option<SystemTime>, Option<String>)> }
impl PreviewCache {
    pub fn get(&mut self, path: &Path) -> Option<String> {
        let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        if let Some((when, preview)) = self.made.get(path) {
            if *when == modified { return preview.clone(); }
        }
        let preview = make(path);
        self.made.insert(path.to_owned(), (modified, preview.clone()));
        preview
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn a_preview_is_tiny_and_fits_a_message_with_room_to_spare() {
        let dir = std::env::temp_dir().join(format!("kawagiif-preview-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("picture.png");
        let picture = RgbaImage::from_fn(640, 360, |x, y| Rgba([(x % 256) as u8, (y % 256) as u8, 128, if x < 320 { 255 } else { 0 }]));
        picture.save(&path).unwrap();
        let preview = make(&path).unwrap();
        assert!(preview.len() < 1300, "preview is {} chars", preview.len());
        let bytes = base64::engine::general_purpose::STANDARD.decode(&preview).unwrap();
        let back = image::load_from_memory(&bytes).unwrap();
        assert_eq!((back.width(), back.height()), (32, 18));
        let mut cache = PreviewCache::default();
        assert_eq!(cache.get(&path), Some(preview));
        assert_eq!(make(&dir.join("missing.png")), None);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
