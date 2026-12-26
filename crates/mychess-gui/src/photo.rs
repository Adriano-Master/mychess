//! Player photos for the information window (spec M6-3, M6-3e): decoding and
//! the small cache of decoded pictures.
//!
//! The pixels are a drawing resource, not domain state: the application
//! hands over the bytes of the image file and this module (in the
//! front-end, off the UI thread) turns them into an [`iced`] image handle.

use std::io::Cursor;
use std::sync::Arc;

use iced::widget::image::Handle;
use image::{ImageReader, Limits};

/// Largest accepted side of a photo, in pixels (D4775).
const MAX_SIDE: u32 = 4096;
/// Most memory the decoder may allocate for a photo, in bytes (D4775). It is
/// a backstop behind [`MAX_SIDE`], not the usual bound: an ordinary 12 MP
/// camera photo (4000 x 3000) decodes with or without an alpha channel
/// (34 and 46 MiB), while 4096 x 4096 with one (64 MiB) does not. The limit
/// passes a buffer of exactly this size, so 4096 x 4096 RGB (48 MiB) is the
/// largest the side limit still allows.
const MAX_ALLOC: u64 = 48 * 1024 * 1024;
/// Widest a kept picture is, in pixels: twice the 160 px box (D4774, D4775).
const KEEP_WIDTH: u32 = 320;
/// Tallest a kept picture is, in pixels: twice the 200 px box (D4774, D4775).
const KEEP_HEIGHT: u32 = 400;
/// How many decoded photos the cache keeps (so that going back to a
/// previous player does not decode again). Each entry holds at most
/// 320 x 400 x 4 bytes of pixels, so a full cache is at most 16 MiB of
/// pixels. It must hold what is on screen at once, the two strips, the
/// information window, the report and the visible rows of a tournament
/// table ([`MAX_WANTED`]), or the decoding would go in circles (D4800).
pub(crate) const CAPACITY: usize = 32;
/// How many decodings may run at the same time (D4801): a table of 24 rows
/// would otherwise start 24 threads at once. The rest wait their turn; each
/// answer runs the shell's sync again, which starts the next ones.
pub(crate) const MAX_IN_FLIGHT: usize = 2;
/// The most photos the shell asks for at once: the cache can hold them all.
pub(crate) const MAX_WANTED: usize = CAPACITY;

/// The result of decoding one photo; sent back to the shell as a message.
#[derive(Debug, Clone)]
pub struct PhotoDecoded {
    /// The bytes that were decoded (their identity is the cache key).
    pub bytes: Arc<[u8]>,
    /// The picture, or `None` when it could not be decoded.
    pub handle: Option<Handle>,
}

/// Decodes the first frame of a GIF, PNG or JPEG file into RGBA pixels,
/// shrunk to fit [`KEEP_WIDTH`] x [`KEEP_HEIGHT`] (aspect ratio kept, never
/// enlarged), so the cache and the GPU texture stay small.
///
/// Any failure (corrupt bytes, a format this build does not decode, a side
/// above [`MAX_SIDE`], more than [`MAX_ALLOC`] bytes of memory) is `None`:
/// the photo is decoration, so the caller shows nothing and no message
/// (D4775, D4777). The format is the one the content says it is (D4779).
pub(crate) fn decode(bytes: &[u8]) -> Option<Handle> {
    let mut reader = match ImageReader::new(Cursor::new(bytes)).with_guessed_format() {
        Ok(reader) => reader,
        Err(error) => {
            tracing::warn!(%error, "a player photo could not be read");
            return None;
        }
    };
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_ALLOC);
    reader.limits(limits);
    match reader.decode() {
        Ok(picture) => {
            let picture = if picture.width() > KEEP_WIDTH || picture.height() > KEEP_HEIGHT {
                picture.thumbnail(KEEP_WIDTH, KEEP_HEIGHT)
            } else {
                picture
            };
            let rgba = picture.into_rgba8();
            let (width, height) = rgba.dimensions();
            Some(Handle::from_rgba(width, height, rgba.into_raw()))
        }
        Err(error) => {
            tracing::warn!(%error, "a player photo could not be decoded");
            None
        }
    }
}

#[derive(Debug)]
struct Entry {
    bytes: Arc<[u8]>,
    /// `None` while the decoding runs or when it failed.
    handle: Option<Handle>,
    /// Whether the decoding already answered.
    done: bool,
}

/// The decoded photos, keyed by the **content** of their bytes (D4773).
///
/// The key is the content and not the pointer because `photo_of` (in
/// `mychess-app`) rereads a loose photo file on every `Compute`, so the same
/// photo comes back as a brand new `Arc` each time the player is reopened. A
/// pointer-only key would never hit for those photos and would retry a broken
/// one forever. The pointer is still tried first, so with an unchanged photo
/// the lookup is O(1). A hit by content only (a new `Arc` with the same bytes)
/// is followed by [`PhotoCache::touch`], which swaps the stored `Arc` for the
/// current one: from then on the lookups, including the per-frame one of the
/// `view`, hit by pointer and the old buffer is freed. So the bytes are
/// compared (length first; at most `CAPACITY` comparisons of up to 4 MiB)
/// once per player opening, in `update`, never in `view`.
#[derive(Debug, Default)]
pub struct PhotoCache {
    entries: Vec<Entry>,
}

impl PhotoCache {
    /// Index of the entry for `bytes`: by pointer first, then by content.
    fn position(&self, bytes: &Arc<[u8]>) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| Arc::ptr_eq(&e.bytes, bytes))
            .or_else(|| {
                self.entries
                    .iter()
                    .position(|e| e.bytes.len() == bytes.len() && e.bytes[..] == bytes[..])
            })
    }

    /// Whether `bytes` is known (decoded, failed or being decoded).
    pub fn knows(&self, bytes: &Arc<[u8]>) -> bool {
        self.position(bytes).is_some()
    }

    /// Whether `bytes` is known and, if it is, makes the entry hold this very
    /// `Arc` (so the next lookups hit by pointer and the previous buffer is
    /// released). Needs `&mut self`: call it from `update`, not from `view`.
    pub fn touch(&mut self, bytes: &Arc<[u8]>) -> bool {
        match self.position(bytes) {
            Some(index) => {
                self.entries[index].bytes = Arc::clone(bytes);
                true
            }
            None => false,
        }
    }

    /// Records that the decoding of `bytes` started, evicting the oldest
    /// entry when the cache is full.
    #[cfg(test)]
    pub fn start(&mut self, bytes: &Arc<[u8]>) {
        self.start_keeping(bytes, &[]);
    }

    /// Records that the decoding of `bytes` started. A full cache evicts the
    /// oldest entry
    /// that is **not** in `keep` (what is on screen), and a finished one
    /// before one still being decoded, so the number of decodings in flight
    /// stays what [`PhotoCache::in_flight`] says.
    pub fn start_keeping(&mut self, bytes: &Arc<[u8]>, keep: &[Arc<[u8]>]) {
        if self.knows(bytes) {
            return;
        }
        if self.entries.len() >= CAPACITY {
            let kept = |e: &Entry| {
                keep.iter()
                    .any(|k| Arc::ptr_eq(k, &e.bytes) || k[..] == e.bytes[..])
            };
            let victim = self
                .entries
                .iter()
                .position(|e| e.done && !kept(e))
                .or_else(|| self.entries.iter().position(|e| !kept(e)))
                .unwrap_or(0);
            self.entries.remove(victim);
        }
        self.entries.push(Entry {
            bytes: Arc::clone(bytes),
            handle: None,
            done: false,
        });
    }

    /// Stores an answer. An answer for bytes that left the cache is dropped.
    pub fn finish(&mut self, decoded: PhotoDecoded) {
        if let Some(index) = self.position(&decoded.bytes) {
            let entry = &mut self.entries[index];
            entry.handle = decoded.handle;
            entry.done = true;
        }
    }

    /// How many decodings were started and have not answered yet.
    pub fn in_flight(&self) -> usize {
        self.entries.iter().filter(|e| !e.done).count()
    }

    /// The picture of `bytes`, when decoded.
    pub fn get(&self, bytes: &Arc<[u8]>) -> Option<&Handle> {
        self.position(bytes)
            .and_then(|i| self.entries[i].handle.as_ref())
    }

    /// Number of entries (tests).
    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether `bytes` is found by pointer, without the content fallback
    /// (tests).
    #[cfg(test)]
    fn is_pointer_hit(&self, bytes: &Arc<[u8]>) -> bool {
        self.entries.iter().any(|e| Arc::ptr_eq(&e.bytes, bytes))
    }

    /// Whether the decoding of `bytes` answered (tests).
    #[cfg(test)]
    fn is_done(&self, bytes: &Arc<[u8]>) -> bool {
        self.position(bytes).is_some_and(|i| self.entries[i].done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, RgbaImage};

    fn encoded(format: ImageFormat, width: u32, height: u32) -> Vec<u8> {
        let picture = image::DynamicImage::ImageRgba8(RgbaImage::from_pixel(
            width,
            height,
            image::Rgba([200, 30, 30, 255]),
        ));
        // JPEG has no alpha channel.
        let picture = if format == ImageFormat::Jpeg {
            image::DynamicImage::ImageRgb8(picture.to_rgb8())
        } else {
            picture
        };
        let mut out = Cursor::new(Vec::new());
        picture.write_to(&mut out, format).expect("encode");
        out.into_inner()
    }

    #[test]
    fn decodes_the_three_formats() {
        for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::Gif] {
            let bytes = encoded(format, 6, 4);
            assert!(decode(&bytes).is_some(), "{format:?}");
        }
    }

    #[test]
    fn corrupt_and_empty_bytes_are_none() {
        assert!(decode(&[]).is_none());
        assert!(decode(b"not an image at all").is_none());
        let mut png = encoded(ImageFormat::Png, 8, 8);
        png.truncate(png.len() / 2);
        assert!(decode(&png).is_none());
    }

    #[test]
    fn unsupported_format_is_none() {
        // A BMP signature: this build has no BMP codec.
        let mut bmp = b"BM".to_vec();
        bmp.extend_from_slice(&[0; 60]);
        assert!(decode(&bmp).is_none());
    }

    #[test]
    fn a_side_above_the_limit_is_none() {
        let bytes = encoded(ImageFormat::Png, MAX_SIDE + 1, 1);
        assert!(decode(&bytes).is_none());
        let ok = encoded(ImageFormat::Png, MAX_SIDE, 1);
        assert!(decode(&ok).is_some());
    }

    #[test]
    fn animated_gif_shows_the_first_frame() {
        use image::codecs::gif::GifEncoder;
        use image::{Delay, Frame};
        let mut out = Vec::new();
        {
            let mut encoder = GifEncoder::new(&mut out);
            for color in [[255, 0, 0, 255], [0, 0, 255, 255]] {
                let frame = Frame::from_parts(
                    RgbaImage::from_pixel(3, 2, image::Rgba(color)),
                    0,
                    0,
                    Delay::from_numer_denom_ms(100, 1),
                );
                encoder.encode_frame(frame).expect("frame");
            }
        }
        assert!(decode(&out).is_some());
    }

    #[test]
    fn touch_turns_a_content_hit_into_a_pointer_hit() {
        let first: Arc<[u8]> = Arc::from(vec![1u8, 2, 3]);
        let reread: Arc<[u8]> = Arc::from(vec![1u8, 2, 3]);
        let mut cache = PhotoCache::default();
        cache.start(&first);
        assert!(cache.knows(&reread) && !cache.is_pointer_hit(&reread));
        assert!(cache.touch(&reread));
        assert!(cache.is_pointer_hit(&reread));
        assert!(!cache.is_pointer_hit(&first));
        assert_eq!(cache.len(), 1);
        assert!(!cache.touch(&Arc::from(vec![9u8])));
    }

    /// The size of the picture `bytes` decodes to, or `None`.
    fn decoded_size(bytes: &[u8]) -> Option<(u32, u32)> {
        match decode(bytes)? {
            Handle::Rgba { width, height, .. } => Some((width, height)),
            _ => None,
        }
    }

    #[test]
    fn big_pictures_are_shrunk_keeping_the_ratio() {
        let bytes = encoded(ImageFormat::Png, 1000, 1000);
        let handle = decode(&bytes).expect("decodes");
        let Handle::Rgba { width, height, .. } = handle else {
            panic!("rgba handle expected");
        };
        assert_eq!((width, height), (320, 320));
        let small = decode(&encoded(ImageFormat::Png, 60, 40)).expect("decodes");
        let Handle::Rgba { width, height, .. } = small else {
            panic!("rgba handle expected");
        };
        assert_eq!((width, height), (60, 40));
    }

    #[test]
    fn a_picture_above_the_allocation_limit_is_none_even_at_the_side_limit() {
        // 4096 x 4096 with an alpha channel is 64 MiB of pixels: over
        // MAX_ALLOC, although neither side is over MAX_SIDE (D4775).
        let picture = image::DynamicImage::ImageRgba8(RgbaImage::new(MAX_SIDE, MAX_SIDE));
        let mut out = Cursor::new(Vec::new());
        picture
            .write_to(&mut out, ImageFormat::Png)
            .expect("encode");
        assert!(decode(&out.into_inner()).is_none());
    }

    #[test]
    fn a_rgb_picture_at_the_side_limit_is_decoded_and_shrunk() {
        // 4096 x 4096 RGB is 48 MiB: under MAX_ALLOC, so the side limit is
        // what bounds it. It comes back shrunk to the kept size (D4775).
        let picture = image::DynamicImage::ImageRgb8(image::RgbImage::new(MAX_SIDE, MAX_SIDE));
        let mut out = Cursor::new(Vec::new());
        picture
            .write_to(&mut out, ImageFormat::Png)
            .expect("encode");
        // A square fits the 320 x 400 box as 320 x 320.
        let (width, height) = decoded_size(&out.into_inner()).expect("a picture");
        assert_eq!((width, height), (KEEP_WIDTH, KEEP_WIDTH));
    }

    #[test]
    fn an_ordinary_camera_photo_is_decoded_and_shrunk() {
        // 4000 x 3000 (12 MP) RGB is 34 MiB: a plausible loose photo file,
        // which must not be refused in silence.
        let picture = image::DynamicImage::ImageRgb8(image::RgbImage::new(4000, 3000));
        let mut out = Cursor::new(Vec::new());
        picture
            .write_to(&mut out, ImageFormat::Png)
            .expect("encode");
        let (width, height) = decoded_size(&out.into_inner()).expect("a picture");
        assert_eq!((width, height), (KEEP_WIDTH, 240));
    }

    #[test]
    fn a_large_rgb_picture_within_the_limits_is_shrunk() {
        let picture = image::DynamicImage::ImageRgb8(image::RgbImage::new(3000, 2000));
        let mut out = Cursor::new(Vec::new());
        picture
            .write_to(&mut out, ImageFormat::Png)
            .expect("encode");
        let Some(Handle::Rgba { width, height, .. }) = decode(&out.into_inner()) else {
            panic!("a 3000 x 2000 RGB photo must decode");
        };
        assert!(width <= KEEP_WIDTH && height <= KEEP_HEIGHT);
        assert_eq!((width, height), (320, 213));
    }

    #[test]
    fn cache_is_keyed_by_content() {
        let a: Arc<[u8]> = Arc::from(vec![1u8, 2, 3]);
        let same_content: Arc<[u8]> = Arc::from(vec![1u8, 2, 3]);
        let mut cache = PhotoCache::default();
        assert!(!cache.knows(&a));
        cache.start(&a);
        assert!(cache.knows(&a));
        assert!(cache.knows(&same_content));
        assert!(!cache.knows(&Arc::from(vec![1u8, 2, 4])));
        assert!(!cache.knows(&Arc::from(vec![1u8, 2])));
        assert!(cache.get(&a).is_none());
        assert!(!cache.is_done(&a));
        cache.finish(PhotoDecoded {
            bytes: Arc::clone(&a),
            handle: Some(Handle::from_rgba(1, 1, vec![0, 0, 0, 255])),
        });
        assert!(cache.get(&a).is_some());
        assert!(cache.is_done(&a));
    }

    fn blob(n: usize) -> Arc<[u8]> {
        Arc::from(n.to_be_bytes().to_vec())
    }

    #[test]
    fn a_full_cache_evicts_what_is_not_on_screen_and_counts_the_decodings() {
        let mut cache = PhotoCache::default();
        let all: Vec<Arc<[u8]>> = (0..CAPACITY).map(blob).collect();
        for b in &all {
            cache.start(b);
        }
        assert_eq!(cache.in_flight(), CAPACITY);
        // The first ones finish; the oldest one is on screen.
        for b in all.iter().take(4) {
            cache.finish(PhotoDecoded {
                bytes: Arc::clone(b),
                handle: None,
            });
        }
        assert_eq!(cache.in_flight(), CAPACITY - 4);
        let newcomer = blob(1000);
        cache.start_keeping(&newcomer, &all[..1]);
        assert_eq!(cache.len(), CAPACITY);
        assert!(cache.knows(&all[0]), "on screen, kept");
        assert!(!cache.knows(&all[1]), "the oldest finished one left");
        assert!(cache.knows(&newcomer));
        // Nothing finished and nothing kept but the newcomer's rivals: the
        // oldest decoding going on is the one dropped.
        let mut busy = PhotoCache::default();
        for n in 0..CAPACITY {
            busy.start(&blob(n));
        }
        busy.start_keeping(&blob(5000), &[]);
        assert_eq!(busy.len(), CAPACITY);
        assert!(!busy.knows(&blob(0)));
    }

    #[test]
    fn the_wanted_photos_fit_the_cache() {
        const { assert!(MAX_WANTED <= CAPACITY && MAX_IN_FLIGHT >= 1) };
    }

    #[test]
    fn failure_is_remembered_and_the_oldest_leaves() {
        let first: Arc<[u8]> = Arc::from(vec![0u8]);
        let mut cache = PhotoCache::default();
        cache.start(&first);
        cache.finish(PhotoDecoded {
            bytes: Arc::clone(&first),
            handle: None,
        });
        assert!(cache.knows(&first) && cache.is_done(&first));
        for n in 1..=CAPACITY {
            let more: Arc<[u8]> = Arc::from(vec![u8::try_from(n).unwrap_or(0)]);
            cache.start(&more);
        }
        assert_eq!(cache.len(), CAPACITY);
        assert!(!cache.knows(&first));
        // A late answer for an evicted entry is dropped.
        cache.finish(PhotoDecoded {
            bytes: first,
            handle: None,
        });
        assert_eq!(cache.len(), CAPACITY);
    }
}
