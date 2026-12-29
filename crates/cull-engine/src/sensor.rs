//! Sensor diagnostics are computed before white balance, demosaicing and tone mapping.
use flashraw::{DecodeOptions, FlashRaw, OutputFormat, RawFormat};
use image::{DynamicImage, Rgba, RgbaImage};
use std::path::Path;

const FULL: Rgba<u8> = Rgba([255, 0, 0, 255]);
const PARTIAL: Rgba<u8> = Rgba([255, 255, 0, 255]);
const BLACK: Rgba<u8> = Rgba([0, 0, 255, 255]);

// CR3's compression header gives the storage maximum. Canon's ColorData
// supplies the specular white level for this exposure. It may be in CMT3
// or a TIFF maker note in the first timed metadata sample.
fn canon_white(bytes: &[u8]) -> Option<u32> {
    use flashraw::low_level::{
        core::tiff::Tiff,
        formats::canon::{
            cr3::container::{Cr3, Media},
            makernote::CanonMakernote,
        },
    };
    fn white(tiff: &[u8]) -> Option<u32> {
        let t = Tiff::parse(tiff).ok()?;
        CanonMakernote::parse(t.ifds.first()?).color?.specular_white.map(u32::from)
    }
    fn records(mut data: &[u8], header: usize) -> impl Iterator<Item = &[u8]> {
        std::iter::from_fn(move || {
            let len = u32::from_le_bytes(data.get(..4)?.try_into().ok()?) as usize;
            if len < header {
                return None;
            }
            let (item, rest) = data.split_at_checked(len)?;
            data = rest;
            Some(item)
        })
    }
    let cr = Cr3::parse(bytes).ok()?;
    if let Some(w) = cr.cmt[2].and_then(white) {
        return Some(w);
    }
    for track in cr.tracks.iter().filter(|t| t.media == Media::TimedMetadata) {
        let (offset, size) = track.sample(0)?;
        let sample = bytes.get(usize::try_from(offset).ok()?..)?.get(..usize::try_from(size).ok()?)?;
        for record in records(sample, 12) {
            if !matches!(u16::from_le_bytes([record[4], record[5]]), 7 | 8) {
                continue;
            }
            for item in records(&record[12..], 8) {
                if item[4..8] == 0x927cu32.to_le_bytes() {
                    if let Some(w) = white(&item[8..]) {
                        return Some(w);
                    }
                }
            }
        }
    }
    None
}

fn classify(values: [u16; 4], black: [f32; 4], white: [u32; 4]) -> Rgba<u8> {
    let high = (0..4).filter(|&i| u32::from(values[i]) >= white[i]).count();
    match high {
        4 => FULL,
        1..=3 => PARTIAL,
        _ if (0..4).all(|i| f32::from(values[i]) <= black[i]) => BLACK,
        _ => Rgba([0; 4]),
    }
}

fn open(bytes: &[u8]) -> flashraw::Result<FlashRaw<'_>> {
    let limits = flashraw::Limits::default().with_max_samples(160_000_000).with_max_memory(2 * 1024 * 1024 * 1024);
    FlashRaw::open_with(bytes, limits)
}

fn mask(bytes: &[u8]) -> Option<DynamicImage> {
    let raw = open(bytes).ok()?;
    let f = raw.decode(DecodeOptions::new(OutputFormat::RawU16)).ok()?;
    if f.cpp != 1 || !f.cfa.as_ref()?.is_bayer() || !f.warnings.is_empty() || f.black_level.values.is_empty() {
        return None;
    }
    let rect = f.crop;
    let x = rect.x;
    let y = rect.y;
    if rect.width < 2
        || rect.height < 2
        || x.checked_add(rect.width)? > f.width
        || y.checked_add(rect.height)? > f.height
    {
        return None;
    }
    let mut white = [0; 4];
    for (i, w) in white.iter_mut().enumerate() {
        let c = f.color_at(x + i as u32 % 2, y + i as u32 / 2)?;
        *w = f.white_level.at(c as usize);
    }
    if f.metadata.format == Some(RawFormat::Cr3) {
        let threshold = canon_white(bytes)?;
        if threshold > f.white_level.max() {
            return None;
        }
        white.fill(threshold);
    }
    if white
        .iter()
        .any(|&w| w == 0 || w > 65535 || f.black_level.values.iter().any(|&b| !b.is_finite() || b >= w as f32))
    {
        return None;
    }
    let data = f.as_u16()?;
    let stride = f.width as usize;
    // Most cameras repeat one black-level tile per Bayer cell. Avoid
    // looking up the same four levels millions of times on these files.
    let levels = &f.black_level;
    let black_at = |left: usize, top: usize| std::array::from_fn(|i| levels.at(left + i % 2, top + i / 2, 0));
    let fixed = (matches!(levels.rows, 1 | 2)
        && matches!(levels.cols, 1 | 2)
        && levels.row_deltas.is_empty()
        && levels.col_deltas.is_empty())
    .then(|| black_at(x as usize, y as usize));
    let mut out = RgbaImage::new(rect.width / 2, rect.height / 2);
    for (col, row, pixel) in out.enumerate_pixels_mut() {
        let left = (x + 2 * col) as usize;
        let top = (y + 2 * row) as usize;
        let start = top * stride + left;
        let black = fixed.unwrap_or_else(|| black_at(left, top));
        *pixel = classify([data[start], data[start + 1], data[start + stride], data[start + stride + 1]], black, white);
    }
    let mut result = DynamicImage::ImageRgba8(out);
    result.apply_orientation(image::metadata::Orientation::from_exif(f.orientation.exif() as u8)?);
    Some(result)
}

pub(super) fn render(input: &Path, output: &Path, sensor: bool) -> crate::Result<()> {
    let unavailable = || crate::EngineError::io(input, std::io::Error::other("RAW data unavailable"));
    let file = std::fs::File::open(input).map_err(|e| crate::EngineError::io(input, e))?;
    use std::io::Read;
    const LIMIT: u64 = 512 * 1024 * 1024;
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes).map_err(|e| crate::EngineError::io(input, e))?;
    if bytes.len() as u64 > LIMIT {
        return Err(unavailable());
    }
    let image = if sensor {
        mask(&bytes).ok_or_else(unavailable)?
    } else {
        let raw = open(bytes.as_slice()).map_err(|_| unavailable())?;
        let f = raw.decode(DecodeOptions::new(OutputFormat::Rgba8)).map_err(|_| unavailable())?;
        let flashraw::RawPixelData::U8(v) = f.data else { return Err(unavailable()) };
        let rgba = RgbaImage::from_raw(f.width, f.height, v).ok_or_else(unavailable)?;
        DynamicImage::ImageRgba8(rgba).thumbnail(2560, 2560).into_rgb8().into()
    };
    let mut encoded = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut encoded, if sensor { image::ImageFormat::Png } else { image::ImageFormat::Jpeg })
        .map_err(|_| unavailable())?;
    std::fs::write(output, encoded.into_inner()).map_err(|e| crate::EngineError::io(output, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bayer_thresholds() {
        let check = |v| classify(v, [10., 11., 12., 13.], [100, 110, 120, 130]);
        assert_eq!(check([100, 110, 120, 130]), FULL);
        assert_eq!(check([99, 110, 120, 130]), PARTIAL);
        assert_eq!(check([99, 109, 119, 129]), Rgba([0; 4]));
        assert_eq!(check([10, 11, 12, 13]), BLACK);
        assert_eq!(check([10, 11, 12, 14]), Rgba([0; 4]));
        assert!(mask(b"invalid").is_none());
    }

    #[test]
    #[ignore = "requires a local EOS R6 CR3 fixture"]
    fn r6() {
        let p = std::path::PathBuf::from(std::env::var_os("PELLI_R6").unwrap());
        let bytes = std::fs::read(&p).unwrap();
        assert_eq!(canon_white(&bytes), Some(14888));
        let dir = tempfile::tempdir().unwrap();
        for sensor in [true, false] {
            let path = dir.path().join(if sensor { "test.png" } else { "test.jpg" });
            let start = std::time::Instant::now();
            render(&p, &path, sensor).unwrap();
            println!("sensor={sensor} elapsed={:?}", start.elapsed());
            let image = image::open(path).unwrap();
            if sensor {
                assert_eq!((image.width(), image.height()), (1824, 2736));
                for colour in [FULL, PARTIAL, BLACK] {
                    let count = image.as_rgba8().unwrap().pixels().filter(|p| **p == colour).count();
                    println!("{colour:?} {count}");
                }
            } else {
                assert_eq!(image.height(), 2560)
            }
        }
    }
}
