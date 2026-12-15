//! Decoded pictures as the screen takes them: Y, U and V planes (or Y and
//! interleaved UV), converted to colour on the GPU. That's 1.5 bytes a pixel to copy
//! and upload instead of 4, and no colour conversion on the CPU — except for a
//! picture saved to a file, which [`VideoFrame::to_rgb`] converts.

use ffmpeg::format::Pixel;
use ffmpeg::util::frame::Video;
use ffmpeg_next as ffmpeg;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// Three planes: Y at full size, U and V at half width and height.
    I420,
    /// Y, then U and V interleaved at half size (what hardware decoders give).
    Nv12,
}

pub struct VideoFrame {
    pub width: u32,
    pub height: u32,
    pub layout: Layout,
    /// Tightly packed planes (no row padding).
    pub planes: Vec<Vec<u8>>,
    /// BT.709 colours (HD) rather than BT.601 (SD).
    pub bt709: bool,
    /// Full 0–255 range rather than TV range 16–235.
    pub full_range: bool,
    /// Width / height as shown (pixels aren't always square).
    pub aspect: f32,
    /// Presentation time, seconds.
    pub pts: f64,
}

impl VideoFrame {
    /// Copies a decoded frame in a layout the screen takes as it is; none for other
    /// pixel formats (convert those to I420 first).
    pub fn from_decoded(f: &Video, pts: f64) -> Option<VideoFrame> {
        let (layout, full_range) = match f.format() {
            Pixel::YUV420P => (Layout::I420, f.color_range() == ffmpeg::color::Range::JPEG),
            Pixel::YUVJ420P => (Layout::I420, true),
            Pixel::NV12 => (Layout::Nv12, f.color_range() == ffmpeg::color::Range::JPEG),
            _ => return None,
        };
        let (w, h) = (f.width() as usize, f.height() as usize);
        let (cw, ch) = (w.div_ceil(2), h.div_ceil(2));
        let plane = |i: usize, row_bytes: usize, rows: usize| {
            let (data, stride) = (f.data(i), f.stride(i));
            let mut out = Vec::with_capacity(row_bytes * rows);
            for r in 0..rows {
                out.extend_from_slice(&data[r * stride..r * stride + row_bytes]);
            }
            out
        };
        let planes = match layout {
            Layout::I420 => vec![plane(0, w, h), plane(1, cw, ch), plane(2, cw, ch)],
            Layout::Nv12 => vec![plane(0, w, h), plane(1, cw * 2, ch)],
        };
        let sar = f.aspect_ratio();
        let sar = if sar.numerator() > 0 && sar.denominator() > 0 { sar.numerator() as f32 / sar.denominator() as f32 } else { 1.0 };
        let bt709 = match f.color_space() {
            ffmpeg::color::Space::BT709 => true,
            ffmpeg::color::Space::BT470BG | ffmpeg::color::Space::SMPTE170M => false,
            _ => h >= 720,
        };
        Some(VideoFrame {
            width: w as u32,
            height: h as u32,
            layout,
            planes,
            bt709,
            full_range,
            aspect: w as f32 * sar / h.max(1) as f32,
            pts,
        })
    }
}

impl VideoFrame {
    /// The picture as 8-bit RGB, three bytes a pixel, row after row, at the shape it
    /// shows in: a picture of pixels that aren't square (720×576 shown 16:9) comes
    /// out widened (1024×576). Returns its width and height too.
    pub fn to_rgb(&self) -> (u32, u32, Vec<u8>) {
        let (w, h) = (self.width as usize, self.height as usize);
        let cw = w.div_ceil(2);
        // Y′CbCr to R′G′B′: the chroma weights for the colour standard, and the
        // scale for the range.
        let (rv, gu, gv, bu) = if self.bt709 { (1.5748, 0.187_324, 0.468_124, 1.8556) } else { (1.402, 0.344_136, 0.714_136, 1.772) };
        let (y0, ys, cs) = if self.full_range { (0.0, 1.0, 1.0) } else { (16.0, 255.0 / 219.0, 255.0 / 224.0) };
        let chroma = |x: usize, y: usize| -> (f32, f32) {
            let (cx, cy) = (x / 2, y / 2);
            let (u, v) = match self.layout {
                Layout::I420 => (self.planes[1][cy * cw + cx], self.planes[2][cy * cw + cx]),
                Layout::Nv12 => (self.planes[1][cy * cw * 2 + cx * 2], self.planes[1][cy * cw * 2 + cx * 2 + 1]),
            };
            ((f32::from(u) - 128.0) * cs, (f32::from(v) - 128.0) * cs)
        };
        let byte = |x: f32| x.round().clamp(0.0, 255.0) as u8;
        let mut rgb = Vec::with_capacity(w * h * 3);
        for y in 0..h {
            for x in 0..w {
                let l = (f32::from(self.planes[0][y * w + x]) - y0) * ys;
                let (u, v) = chroma(x, y);
                rgb.extend_from_slice(&[byte(l + rv * v), byte(l - gu * u - gv * v), byte(l + bu * u)]);
            }
        }
        let shown = ((h as f32 * self.aspect).round() as usize).max(1);
        if shown.abs_diff(w) <= 1 {
            return (w as u32, h as u32, rgb);
        }
        (shown as u32, h as u32, widen(&rgb, w, h, shown))
    }
}

/// RGB rows `w` pixels wide stretched (or squeezed) to `to` pixels, each new pixel
/// mixed from the two it falls between.
fn widen(rgb: &[u8], w: usize, h: usize, to: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(to * h * 3);
    let step = w as f32 / to as f32;
    for row in rgb.chunks_exact(w * 3).take(h) {
        for x in 0..to {
            let at = ((x as f32 + 0.5) * step - 0.5).clamp(0.0, (w - 1) as f32);
            let (a, t) = (at.floor() as usize, at.fract());
            let b = (a + 1).min(w - 1);
            for c in 0..3 {
                let mix = f32::from(row[a * 3 + c]) * (1.0 - t) + f32::from(row[b * 3 + c]) * t;
                out.push(mix.round() as u8);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture of one colour, given as Y, U and V.
    fn plain(layout: Layout, w: u32, h: u32, (y, u, v): (u8, u8, u8), bt709: bool, aspect: f32) -> VideoFrame {
        let (n, c) = ((w * h) as usize, (w.div_ceil(2) * h.div_ceil(2)) as usize);
        let planes = match layout {
            Layout::I420 => vec![vec![y; n], vec![u; c], vec![v; c]],
            Layout::Nv12 => vec![vec![y; n], [u, v].repeat(c)],
        };
        VideoFrame { width: w, height: h, layout, planes, bt709, full_range: false, aspect, pts: 0.0 }
    }

    fn close(a: &[u8], b: [u8; 3]) -> bool {
        a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 2)
    }

    #[test]
    fn turns_tv_colours_into_rgb() {
        // Red, white and black in TV range, BT.601 and BT.709.
        let red = plain(Layout::I420, 4, 2, (81, 90, 240), false, 2.0).to_rgb().2;
        assert!(close(&red[..3], [255, 0, 0]), "{:?}", &red[..3]);
        let red = plain(Layout::Nv12, 4, 2, (63, 102, 240), true, 2.0).to_rgb().2;
        assert!(close(&red[..3], [255, 0, 0]), "{:?}", &red[..3]);
        let white = plain(Layout::I420, 4, 2, (235, 128, 128), true, 2.0).to_rgb().2;
        assert!(close(&white[..3], [255, 255, 255]));
        let black = plain(Layout::I420, 4, 2, (16, 128, 128), true, 2.0).to_rgb().2;
        assert!(close(&black[..3], [0, 0, 0]));
    }

    #[test]
    fn widens_a_picture_of_narrow_pixels() {
        let f = plain(Layout::I420, 720, 576, (126, 128, 128), false, 16.0 / 9.0);
        let (w, h, rgb) = f.to_rgb();
        assert_eq!((w, h, rgb.len()), (1024, 576, 1024 * 576 * 3));
        let square = plain(Layout::I420, 1280, 720, (126, 128, 128), true, 16.0 / 9.0);
        assert_eq!(square.to_rgb().0, 1280, "square pixels stay as they are");
    }
}
