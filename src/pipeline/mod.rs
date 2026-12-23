pub mod caps;
pub mod gif;
pub mod video;

use std::path::Path;

use anyhow::{Context, Result};

use gifkino_core::Frame;
use gifkino_core::gif::{ESTIMATE_SAMPLES, Encodable, ExportSettings, estimate_size};

/// One entry point for everything openable. Existing GIFs go through the `gif`
/// crate, WebP and still images through `image`, everything else through
/// ffmpeg — so a PNG splices in on a build with no ffmpeg at all.
pub fn import_any(
    path: &Path,
    options: &video::ImportOptions,
    progress: &mut dyn FnMut(usize, Option<usize>) -> bool,
) -> Result<Vec<Frame>> {
    if needs_ffmpeg(path) {
        return video::import(path, options, progress);
    }
    if is_still_image(path) {
        let frame = decode_still(path)?;
        progress(1, Some(1));
        return Ok(vec![frame]);
    }
    if has_extension(path, "webp") {
        let bytes = std::fs::read(path).with_context(|| format!("opening {}", path.display()))?;
        return gifkino_core::webp::decode(bytes, progress);
    }
    gif::decode_path(path, progress)
}

/// What `import_any` hands to ffmpeg: everything that is not a GIF, a WebP or
/// a still image.
pub fn needs_ffmpeg(path: &Path) -> bool {
    !has_extension(path, "gif") && !has_extension(path, "webp") && !is_still_image(path)
}

/// A single still image as one frame. `delay_cs` is what a frame appended to
/// an empty document gets; a splice re-delays it from its neighbour.
pub fn decode_still(path: &Path) -> Result<Frame> {
    let pixels = image::open(path)
        .with_context(|| format!("decoding {}", path.display()))?
        .to_rgba8();
    Ok(Frame::new(pixels, STILL_DELAY_CS))
}

/// A still spliced into an empty document has no neighbour to take a delay
/// from: 10cs is the same default the frame list uses elsewhere.
const STILL_DELAY_CS: u16 = 10;

/// What `import_any` decodes with the `image` crate as one frame rather than
/// handing to ffmpeg. Formats that can animate — GIF, WebP, APNG — are not in
/// here: they go to a decoder that can see every frame.
pub fn is_still_image(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        matches!(
            e.to_ascii_lowercase().as_str(),
            "png"
                | "jpg"
                | "jpeg"
                | "bmp"
                | "tif"
                | "tiff"
                | "tga"
                | "ico"
                | "qoi"
                | "ppm"
                | "pgm"
                | "pbm"
                | "pnm"
        )
    })
}

fn has_extension(path: &Path, want: &str) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(want))
}

/// Measured GIF size for a file that has not been imported yet: sample it by
/// seeking, encode the sample for real, extrapolate to the plan's frame count.
/// Costs a few seconds and several ffmpeg spawns, so it belongs behind a button
/// and off the main thread.
pub fn estimate_gif_size(path: &Path, plan: &video::ImportPlan) -> Result<usize> {
    let samples = video::sample_frames(path, plan, ESTIMATE_SAMPLES)?;
    let delay = (100.0 / plan.playback_fps().max(1.0))
        .round()
        .clamp(1.0, u16::MAX as f64) as u16;
    let enc = Encodable {
        frames: samples.into_iter().map(|img| (img, delay)).collect(),
    };
    let total = plan.frames().unwrap_or(plan.cap);
    estimate_size(&enc, total, &ExportSettings::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Regression: the `image` dependency was built with no format features,
    /// so every still image failed to decode and "Add frame from image" could
    /// never add one. The formats `is_still_image` claims have to be formats
    /// that are actually compiled in.
    #[test]
    fn every_still_format_this_claims_actually_decodes() {
        // RGB rather than RGBA: JPEG has no alpha channel to encode, and what
        // is under test is the decoder being compiled in at all.
        let pixels = image::RgbImage::from_pixel(6, 4, image::Rgb([10, 20, 30]));
        for extension in ["png", "jpg", "bmp", "tiff", "tga", "qoi", "ppm"] {
            let path = std::env::temp_dir().join(format!("gifkino-still-test.{extension}"));
            pixels
                .save(&path)
                .unwrap_or_else(|e| panic!("encoding {extension}: {e}"));
            assert!(is_still_image(&path), "{extension} is claimed as a still");
            let frame = decode_still(&path).unwrap_or_else(|e| panic!("{extension}: {e}"));
            assert_eq!(frame.pixels.dimensions(), (6, 4), "{extension}");
            let _ = std::fs::remove_file(&path);
        }
    }

    /// A still image reaches the timeline through the same entry point as a
    /// GIF or a video, so a splice does not need a second decode path.
    #[test]
    fn import_any_reads_a_still_image_as_one_frame() {
        let path = std::env::temp_dir().join("gifkino-import-any-test.png");
        image::RgbaImage::from_pixel(9, 3, image::Rgba([1, 2, 3, 255]))
            .save(&path)
            .expect("encoding a png");
        let mut reported = Vec::new();
        let frames = import_any(
            &path,
            &video::ImportOptions::default(),
            &mut |done, total| {
                reported.push((done, total));
                true
            },
        )
        .expect("decoding a png");
        let _ = std::fs::remove_file(&path);
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].pixels.dimensions(), (9, 3));
        assert_eq!(reported, vec![(1, Some(1))], "one frame, and it is known");
    }

    /// Regression: WebP went to ffmpeg, which failed on an animated one.
    #[test]
    fn import_any_reads_an_animated_webp_without_ffmpeg() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/animated.webp");
        assert!(!needs_ffmpeg(&path));
        let frames = import_any(&path, &video::ImportOptions::default(), &mut |_, _| true).unwrap();
        assert_eq!(frames.len(), 5);
    }

    /// End to end over real files, the way "Add frames from file" runs: decode
    /// a GIF, decode a PNG that is a different size and shape, and splice the
    /// two together under each fit. The canvas has to stay uniform whichever
    /// one is picked, or every op that reads `Document::size()` off the first
    /// frame is reading a lie.
    #[test]
    fn a_png_splices_into_a_decoded_gif_under_every_fit() {
        use gifkino_core::{Document, FitMode, fit};

        let gif_path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/test-8-frames.gif");
        let frames = import_any(&gif_path, &video::ImportOptions::default(), &mut |_, _| {
            true
        })
        .expect("decoding the fixture gif");
        let document = Document::from_frames(frames);
        assert_eq!(document.size(), (160, 120), "the fixture's canvas");

        let still = std::env::temp_dir().join("gifkino-splice-test.png");
        image::RgbImage::from_pixel(64, 96, image::Rgb([200, 30, 30]))
            .save(&still)
            .expect("encoding a png");

        for mode in FitMode::ALL {
            let incoming = import_any(&still, &video::ImportOptions::default(), &mut |_, _| true)
                .expect("decoding the png");
            let mut spliced = document.clone();
            let at = spliced.frames.len();
            let added =
                fit::plan_splice(&spliced, at, incoming, mode, |_, _| {}).apply(&mut spliced);
            assert_eq!(added, 1, "{mode:?} added the one frame");
            assert_eq!(spliced.frames.len(), 9, "{mode:?}");
            let canvas = spliced.size();
            let expected = if mode.grows_canvas() {
                (64, 96)
            } else {
                (160, 120)
            };
            assert_eq!(canvas, expected, "{mode:?} canvas");
            for (i, frame) in spliced.frames.iter().enumerate() {
                assert_eq!(
                    frame.pixels.dimensions(),
                    canvas,
                    "{mode:?} left frame {i} off the canvas"
                );
            }
        }
        let _ = std::fs::remove_file(&still);
    }

    /// The pre-import estimate is only worth its button if it names the size
    /// the import-then-export would have produced: a video routed through
    /// `import_any`, exported whole, lands within a few percent of the figure
    /// quoted from eight seeked samples.
    #[test]
    fn the_pre_import_estimate_tracks_the_export_of_the_import() {
        if !caps::Caps::probe().can_import() {
            eprintln!("skipping: no ffmpeg");
            return;
        }
        let path =
            std::env::temp_dir().join(format!("gifkino-estimate-{}.mp4", std::process::id()));
        let status = std::process::Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
            .arg("testsrc=size=160x120:rate=10:duration=4")
            .args(["-pix_fmt", "yuv420p"])
            .arg(&path)
            .status()
            .expect("running ffmpeg");
        assert!(status.success(), "could not build the fixture clip");

        let options = video::ImportOptions::default();
        let plan = video::plan(&path, &options).unwrap();
        let estimate = estimate_gif_size(&path, &plan);
        let frames = import_any(&path, &options, &mut |_, _| true);
        let _ = std::fs::remove_file(&path);

        let estimate = estimate.unwrap();
        let document = gifkino_core::Document::from_frames(frames.unwrap());
        assert_eq!(
            Some(document.frames.len()),
            plan.frames(),
            "the plan was run"
        );
        let settings = ExportSettings::default();
        let actual = gifkino_core::gif::encoded_size(
            &Encodable::from_document(&document, &gifkino_core::render::no_text, &settings),
            &settings,
        )
        .unwrap();
        let error = (estimate as f64 / actual as f64 - 1.0).abs();
        assert!(
            error < 0.10,
            "estimate {estimate} vs actual {actual} ({:.1}%)",
            error * 100.0
        );
    }
}
