//! Subtitles: cues decoded from the stream's subtitle track or read from an `.srt`
//! file, and the ones on screen at a moment. A cue is text, or a picture: DVB
//! broadcasts, Blu-rays (PGS) and DVDs carry their subtitles as pictures.

use ffmpeg_next as ffmpeg;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    /// Stream time, in seconds.
    pub start: f64,
    pub end: f64,
    pub look: Look,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Look {
    Text(String),
    Picture(Arc<Picture>),
}

/// A subtitle drawn as a picture, placed on a canvas that stands for the whole
/// video picture.
#[derive(Debug, PartialEq)]
pub struct Picture {
    /// Its top left corner on the canvas, in the canvas's pixels.
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    /// The canvas's size.
    pub canvas: (u32, u32),
    /// Its pixels, row after row, RGBA (not premultiplied).
    pub rgba: Vec<u8>,
}

/// The cues of the track shown, in time order.
#[derive(Default)]
pub struct Cues {
    cues: Vec<Cue>,
}

/// Cues kept from a track as it plays (about an hour of dialogue); a file's are all
/// kept.
const KEPT: usize = 1500;
/// How long a cue without an end stays up.
const UNENDING: f64 = 5.0;
/// How long a picture without an end stays up, unless the next one replaces it:
/// they come with an end, or with the next (maybe empty) picture.
const UNENDING_PICTURE: f64 = 60.0;
/// How long pictures are kept after they're gone, in seconds of the stream: they
/// take room, and what's been seen is read again after a seek.
const PICTURES_KEPT: f64 = 120.0;

impl Cues {
    pub fn add(&mut self, cue: Cue) {
        let at = self.cues.partition_point(|c| c.start <= cue.start);
        if self.cues.get(at.wrapping_sub(1)).is_some_and(|c| *c == cue) {
            return;
        }
        let picture = matches!(cue.look, Look::Picture(_));
        let since = cue.start - PICTURES_KEPT;
        self.cues.insert(at, cue);
        if self.cues.len() > KEPT {
            self.cues.remove(0);
        }
        if picture {
            self.cues.retain(|c| !matches!(c.look, Look::Picture(_)) || c.end >= since);
        }
    }

    /// The pictures still up at `t` come down then: what comes next replaces them.
    pub fn end_pictures(&mut self, t: f64) {
        for c in &mut self.cues {
            if matches!(c.look, Look::Picture(_)) && c.start < t && t < c.end {
                c.end = t;
            }
        }
    }

    pub fn replace(&mut self, mut cues: Vec<Cue>) {
        cues.sort_by(|a, b| a.start.total_cmp(&b.start));
        self.cues = cues;
    }

    pub fn clear(&mut self) {
        self.cues.clear();
    }

    /// The cues showing at `t`, the most recent last.
    fn on(&self, t: f64) -> impl Iterator<Item = &Cue> {
        let upto = self.cues.partition_point(|c| c.start <= t);
        let mut on: Vec<&Cue> = self.cues[..upto].iter().rev().take(8).filter(|c| t < c.end).collect();
        on.reverse();
        on.into_iter()
    }

    /// The text on screen at `t`: every cue showing then, one per line.
    pub fn at(&self, t: f64) -> Option<String> {
        let on: Vec<&str> = self
            .on(t)
            .filter_map(|c| match &c.look {
                Look::Text(text) => Some(text.as_str()),
                Look::Picture(_) => None,
            })
            .collect();
        (!on.is_empty()).then(|| on.join("\n"))
    }

    /// The pictures on screen at `t`.
    pub fn pictures_at(&self, t: f64) -> Vec<Arc<Picture>> {
        self.on(t)
            .filter_map(|c| match &c.look {
                Look::Picture(p) => Some(p.clone()),
                Look::Text(_) => None,
            })
            .collect()
    }
}

/// Subtitle codecs there are cues in: text, or pictures (DVB, Blu-ray, DVD).
/// Teletext isn't among them: its decoder needs a library haze is built without.
pub fn can_show(id: ffmpeg::codec::Id) -> bool {
    use ffmpeg::codec::Id;
    is_picture(id)
        || matches!(id, Id::SUBRIP | Id::SRT | Id::ASS | Id::SSA | Id::MOV_TEXT | Id::WEBVTT | Id::TEXT | Id::SUBVIEWER | Id::MICRODVD)
}

/// Subtitle codecs that carry pictures, each one replacing those before.
pub fn is_picture(id: ffmpeg::codec::Id) -> bool {
    use ffmpeg::codec::Id;
    matches!(id, Id::DVB_SUBTITLE | Id::HDMV_PGS_SUBTITLE | Id::DVD_SUBTITLE | Id::XSUB)
}

/// The cues in a decoded subtitle that arrived in a packet at `pts` seconds;
/// pictures are placed on a `canvas` of that size.
pub fn cues(sub: &ffmpeg::Subtitle, pts: f64, duration: Option<f64>, canvas: (u32, u32)) -> Vec<Cue> {
    let start = pts + f64::from(sub.start()) / 1000.0;
    let unending = |longest: f64| pts + duration.filter(|d| *d > 0.0).unwrap_or(longest);
    let end = |longest| match sub.end() {
        0 | u32::MAX => unending(longest),
        e => pts + f64::from(e) / 1000.0,
    };
    sub.rects()
        .filter_map(|r| match r {
            ffmpeg::subtitle::Rect::Text(t) => text_cue(t.get()),
            ffmpeg::subtitle::Rect::Ass(a) => text_cue(&ass_text(a.get())),
            // SAFETY: the rect is a bitmap, whose data ffmpeg filled in.
            ffmpeg::subtitle::Rect::Bitmap(b) => unsafe { picture(&*b.as_ptr(), canvas) }.map(|p| Look::Picture(Arc::new(p))),
            ffmpeg::subtitle::Rect::None(_) => None,
        })
        .map(|look| {
            let end = end(if matches!(look, Look::Picture(_)) { UNENDING_PICTURE } else { UNENDING });
            Cue { start, end, look }
        })
        .collect()
}

fn text_cue(text: &str) -> Option<Look> {
    let text = text.trim();
    (!text.is_empty()).then(|| Look::Text(text.to_string()))
}

/// A bitmap subtitle's picture: its pixels are indices into a palette of
/// `0xAARRGGBB` colours.
///
/// # Safety
/// `rect` is a bitmap rect ffmpeg decoded: `data[0]` holds `h` rows of `linesize[0]`
/// bytes, `data[1]` its `nb_colors` colours.
unsafe fn picture(rect: &ffmpeg::ffi::AVSubtitleRect, canvas: (u32, u32)) -> Option<Picture> {
    let (w, h) = (usize::try_from(rect.w).ok()?, usize::try_from(rect.h).ok()?);
    let (stride, colors) = (usize::try_from(rect.linesize[0]).ok()?, usize::try_from(rect.nb_colors).ok()?);
    if w == 0 || h == 0 || stride < w || rect.data[0].is_null() || rect.data[1].is_null() {
        return None;
    }
    // SAFETY: as the caller says.
    let (pixels, palette) = unsafe {
        (std::slice::from_raw_parts(rect.data[0], stride * h), std::slice::from_raw_parts(rect.data[1].cast::<u32>(), colors.min(256)))
    };
    let rgba = paint(pixels, stride, w, palette);
    // Fully see-through: nothing to show (a clear).
    if rgba.chunks_exact(4).all(|p| p[3] == 0) {
        return None;
    }
    Some(Picture { x: u32::try_from(rect.x).ok()?, y: u32::try_from(rect.y).ok()?, width: w as u32, height: h as u32, canvas, rgba })
}

/// The RGBA pixels of `w`-wide rows of palette indices, `stride` bytes apart.
fn paint(pixels: &[u8], stride: usize, w: usize, palette: &[u32]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(pixels.len() / stride * w * 4);
    for row in pixels.chunks(stride) {
        for &i in &row[..w] {
            let c = palette.get(usize::from(i)).copied().unwrap_or(0);
            rgba.extend_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, (c >> 24) as u8]);
        }
    }
    rgba
}

/// The words of an ASS event as ffmpeg gives it
/// (`ReadOrder,Layer,Style,Name,MarginL,MarginR,MarginV,Effect,Text`), without its
/// `{\…}` styling.
fn ass_text(event: &str) -> String {
    let event = event.strip_prefix("Dialogue:").unwrap_or(event);
    let text = event.splitn(9, ',').nth(8).unwrap_or(event);
    let mut out = String::with_capacity(text.len());
    let mut styling = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => styling = true,
            '}' if styling => styling = false,
            _ if styling => {}
            '\\' => match chars.peek() {
                Some('N' | 'n') => {
                    out.push('\n');
                    chars.next();
                }
                Some('h') => {
                    out.push(' ');
                    chars.next();
                }
                _ => out.push(c),
            },
            _ => out.push(c),
        }
    }
    out
}

/// A subtitle file's text: UTF-8, or else Windows-1250, in which Central European
/// subtitles (č ć đ š ž) are often saved; its upper half covers Western letters too.
pub fn decode_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes.iter().map(|&b| if b < 0x80 { b as char } else { CP1250[usize::from(b - 0x80)] }).collect(),
    }
}

#[rustfmt::skip]
const CP1250: [char; 128] = [
    '€', '?', '‚', '?', '„', '…', '†', '‡', '?', '‰', 'Š', '‹', 'Ś', 'Ť', 'Ž', 'Ź',
    '?', '‘', '’', '“', '”', '•', '–', '—', '?', '™', 'š', '›', 'ś', 'ť', 'ž', 'ź',
    '\u{a0}', 'ˇ', '˘', 'Ł', '¤', 'Ą', '¦', '§', '¨', '©', 'Ş', '«', '¬', '\u{ad}', '®', 'Ż',
    '°', '±', '˛', 'ł', '´', 'µ', '¶', '·', '¸', 'ą', 'ş', '»', 'Ľ', '˝', 'ľ', 'ż',
    'Ŕ', 'Á', 'Â', 'Ă', 'Ä', 'Ĺ', 'Ć', 'Ç', 'Č', 'É', 'Ę', 'Ë', 'Ě', 'Í', 'Î', 'Ď',
    'Đ', 'Ń', 'Ň', 'Ó', 'Ô', 'Ő', 'Ö', '×', 'Ř', 'Ů', 'Ú', 'Ű', 'Ü', 'Ý', 'Ţ', 'ß',
    'ŕ', 'á', 'â', 'ă', 'ä', 'ĺ', 'ć', 'ç', 'č', 'é', 'ę', 'ë', 'ě', 'í', 'î', 'ď',
    'đ', 'ń', 'ň', 'ó', 'ô', 'ő', 'ö', '÷', 'ř', 'ů', 'ú', 'ű', 'ü', 'ý', 'ţ', '˙',
];

/// The cues of an `.srt` (or WebVTT) file, with their times from the start.
pub fn parse_srt(text: &str) -> Vec<Cue> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let mut cues = Vec::new();
    for block in text.split("\n\n") {
        let mut lines = block.lines().skip_while(|l| !l.contains("-->"));
        let Some(timing) = lines.next() else { continue };
        let Some((from, to)) = timing.split_once("-->") else { continue };
        let (Some(start), Some(end)) = (srt_time(from), srt_time(to.split_whitespace().next().unwrap_or(""))) else { continue };
        let words = lines.map(strip_tags).collect::<Vec<_>>().join("\n");
        if !words.trim().is_empty() {
            cues.push(Cue { start, end, look: Look::Text(words.trim().to_string()) });
        }
    }
    cues
}

/// `00:01:02,500` (or `01:02.500`) in seconds.
fn srt_time(s: &str) -> Option<f64> {
    let s = s.trim().replace(',', ".");
    let parts: Vec<&str> = s.split(':').collect();
    let (h, m, sec) = match parts.as_slice() {
        [h, m, s] => (h.parse::<f64>().ok()?, m.parse::<f64>().ok()?, s.parse::<f64>().ok()?),
        [m, s] => (0.0, m.parse::<f64>().ok()?, s.parse::<f64>().ok()?),
        _ => return None,
    };
    Some(h * 3600.0 + m * 60.0 + sec)
}

/// `<i>`, `<font …>` and the like left out.
fn strip_tags(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut tag = false;
    for c in line.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => tag = false,
            _ if !tag => out.push(c),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(start: f64, end: f64, text: &str) -> Cue {
        Cue { start, end, look: Look::Text(text.into()) }
    }

    fn picture(start: f64, end: f64, x: u32) -> Cue {
        let p = Picture { x, y: 500, width: 1, height: 1, canvas: (720, 576), rgba: vec![255; 4] };
        Cue { start, end, look: Look::Picture(Arc::new(p)) }
    }

    #[test]
    fn paints_palette_pixels() {
        // Two rows of two, padded to four bytes each.
        let pixels = [0, 1, 9, 9, 1, 0, 9, 9];
        let palette = [0x0000_0000, 0x80FF_2010];
        assert_eq!(paint(&pixels, 4, 2, &palette), [0, 0, 0, 0, 255, 32, 16, 128, 255, 32, 16, 128, 0, 0, 0, 0]);
        // An index past the palette is see-through.
        assert_eq!(paint(&[5], 1, 1, &palette), [0, 0, 0, 0]);
    }

    #[test]
    fn a_picture_stays_until_the_next_comes() {
        let mut c = Cues::default();
        c.add(picture(10.0, 70.0, 1));
        c.add(cue(11.0, 12.0, "words"));
        assert_eq!(c.pictures_at(11.0).len(), 1);
        assert_eq!(c.at(11.0).as_deref(), Some("words"), "pictures aren't text");
        c.end_pictures(15.0);
        c.add(picture(15.0, 70.0, 2));
        let on = c.pictures_at(16.0);
        assert_eq!(on.iter().map(|p| p.x).collect::<Vec<_>>(), [2]);
        // A clear (no picture) just ends the one up.
        c.end_pictures(20.0);
        assert!(c.pictures_at(21.0).is_empty());
        assert_eq!(c.pictures_at(12.0).len(), 1, "the first one, before the second");
    }

    #[test]
    fn keeps_only_recent_pictures() {
        let mut c = Cues::default();
        c.add(picture(0.0, 5.0, 1));
        c.add(cue(1.0, 2.0, "old words stay"));
        c.add(picture(500.0, 505.0, 2));
        assert!(c.pictures_at(1.0).is_empty());
        assert_eq!(c.at(1.5).as_deref(), Some("old words stay"));
    }

    #[test]
    fn shows_the_cues_on_at_a_moment() {
        let mut c = Cues::default();
        c.add(cue(10.0, 12.0, "second"));
        c.add(cue(5.0, 8.0, "first"));
        c.add(cue(11.0, 13.0, "overlap"));
        c.add(cue(5.0, 8.0, "first"));
        assert_eq!(c.at(4.0), None);
        assert_eq!(c.at(6.0).as_deref(), Some("first"));
        assert_eq!(c.at(9.0), None);
        assert_eq!(c.at(11.5).as_deref(), Some("second\noverlap"));
    }

    #[test]
    fn reads_ass_events() {
        assert_eq!(ass_text(r"0,0,Default,,0,0,0,,{\i1}Hello,{\i0} there\Nfriend"), "Hello, there\nfriend");
        assert_eq!(ass_text(r"Dialogue: 0,0,Default,,0,0,0,,A\hB"), "A B");
    }

    #[test]
    fn reads_central_european_files() {
        assert_eq!(decode_text(b"\xe8a\xe6a \xf0ak \x9aum \x9eir \xc8"), "čaća đak šum žir Č");
        assert_eq!(decode_text("već".as_bytes()), "već");
    }

    #[test]
    fn reads_srt_files() {
        let srt = "\u{feff}1\r\n00:00:01,000 --> 00:00:02,500\r\n<i>Hello</i>\r\nthere\r\n\r\n2\r\n00:01:00,000 --> 00:01:03,000 X1:0\r\nAgain\r\n";
        assert_eq!(parse_srt(srt), [cue(1.0, 2.5, "Hello\nthere"), cue(60.0, 63.0, "Again")]);
        let vtt = "WEBVTT\n\n00:05.000 --> 00:06.000\nShort\n";
        assert_eq!(parse_srt(vtt), [cue(5.0, 6.0, "Short")]);
    }
}
