//! WebP on its way in: stills and animations alike. The ffmpeg builds the app
//! carries read a still WebP but not an animated one.

use std::io::Cursor;

use anyhow::{Context, Result, bail};
use image::codecs::webp::WebPDecoder;
use image::{AnimationDecoder, DynamicImage, ImageDecoder, Rgba};

use crate::Frame;

/// What a still's one frame is given, having no delay of its own.
const STILL_DELAY_CS: u16 = 10;

/// The extended header's flags: their place in the file and the two read here.
const FLAGS: usize = 20;
const ANIMATED: u8 = 0x02;
const ALPHA: u8 = 0x10;

/// Decode to full-canvas RGBA frames; a still is one. `progress` gets the
/// frame count as it grows, and returning false stops the decode there.
pub fn decode(
    mut bytes: Vec<u8>,
    progress: &mut dyn FnMut(usize, Option<usize>) -> bool,
) -> Result<Vec<Frame>> {
    // ffmpeg leaves the alpha flag out of the animations it writes. The decoder
    // believes the flag; the frames themselves say what is transparent.
    if bytes.get(12..16) == Some(b"VP8X")
        && let Some(flags) = bytes.get_mut(FLAGS)
        && *flags & ANIMATED != 0
    {
        *flags |= ALPHA;
    }
    let mut decoder = WebPDecoder::new(Cursor::new(bytes)).context("reading WebP header")?;
    if !decoder.has_animation() {
        let orientation = decoder.orientation().context("reading WebP orientation")?;
        let mut image = DynamicImage::from_decoder(decoder).context("decoding WebP")?;
        image.apply_orientation(orientation);
        progress(1, Some(1));
        return Ok(vec![Frame::new(image.to_rgba8(), STILL_DELAY_CS)]);
    }

    // Without a colour to clear to, the decoder leaves each frame under the next.
    decoder
        .set_background_color(Rgba([0; 4]))
        .context("reading WebP animation")?;
    let mut frames = Vec::new();
    // Delays are milliseconds in the file and centiseconds here: each frame
    // ends at the nearest one to its true end, so the rounding never adds up.
    let (mut end_ms, mut end_cs) = (0u64, 0u64);
    for frame in decoder.into_frames() {
        let frame = frame.context("reading WebP frame")?;
        let (numerator, denominator) = frame.delay().numer_denom_ms();
        end_ms += u64::from(numerator / denominator);
        let delay_cs = ((end_ms + 5) / 10)
            .saturating_sub(end_cs)
            .clamp(1, u16::MAX.into());
        end_cs += delay_cs;
        frames.push(Frame::new(frame.into_buffer(), delay_cs as u16));
        if !progress(frames.len(), None) {
            break;
        }
    }
    if frames.is_empty() {
        bail!("the file decoded to zero frames");
    }
    Ok(frames)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Five 48x32 frames at 30 fps: a red 8x32 bar on a transparent canvas,
    /// 8 pixels further right in each.
    /// ffmpeg wrote it, so its header lacks the alpha flag.
    const BAR: &[u8] = include_bytes!("../../../tests/fixtures/animated.webp");

    /// A bar left behind is a frame drawn without clearing the last one; an
    /// opaque background is the file's colour hint taken at its word.
    #[test]
    fn every_frame_of_an_animation_stands_alone() {
        let frames = decode(BAR.to_vec(), &mut |_, _| true).unwrap();
        assert_eq!(frames.len(), 5);
        for (i, frame) in frames.iter().enumerate() {
            assert_eq!(frame.pixels.dimensions(), (48, 32));
            for column in 0..6 {
                let pixel = frame.pixels.get_pixel(column * 8 + 4, 16);
                let in_bar = column as usize == i;
                assert_eq!(pixel[3], if in_bar { 255 } else { 0 }, "frame {i}");
                assert!(!in_bar || pixel[0] > 200, "frame {i} bar is red");
            }
        }
    }

    /// 33 ms is not a whole number of centiseconds; five frames of it must
    /// still take a sixth of a second.
    #[test]
    fn delays_keep_the_running_time() {
        let frames = decode(BAR.to_vec(), &mut |_, _| true).unwrap();
        let total: u32 = frames.iter().map(|f| u32::from(f.delay_cs)).sum();
        assert_eq!(total, 17);
    }

    #[test]
    fn returning_false_stops_the_decode() {
        let frames = decode(BAR.to_vec(), &mut |done, _| done < 2).unwrap();
        assert_eq!(frames.len(), 2);
    }

    #[test]
    fn a_still_is_one_frame_and_garbage_is_an_error() {
        let mut still = Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(6, 4, image::Rgba([10, 20, 30, 128]))
            .write_to(&mut still, image::ImageFormat::WebP)
            .unwrap();
        let frames = decode(still.into_inner(), &mut |_, _| true).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].pixels.get_pixel(3, 2).0, [10, 20, 30, 128]);
        assert!(decode(b"not a webp".to_vec(), &mut |_, _| true).is_err());
    }
}
