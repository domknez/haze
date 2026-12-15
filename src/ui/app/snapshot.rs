//! A still of what plays, saved as a PNG in the system's pictures folder.

use super::App;
use super::record::{file_name, picture_file};
use crate::iptv::time;
use std::path::{Path, PathBuf};

impl App {
    /// Save the picture showing now (the channel in focus, in multiview).
    pub(super) fn save_picture(&mut self) {
        let Some(frame) = self.session.player.as_ref().and_then(|p| p.frame().1) else {
            return self.show_toast("There's no picture to save yet");
        };
        let Some(folder) = pictures_folder() else {
            return self.show_toast("There's no folder to save pictures in");
        };
        let path = picture_file(&folder, &self.playing_name(), time::now());
        let (w, h, rgb) = frame.to_rgb();
        match write_png(&path, w, h, &rgb) {
            Ok(()) => self.show_toast(&format!("Picture saved in {}: {}", file_name(&folder), file_name(&path))),
            Err(e) => {
                log_warn!("saving a picture to {}: {e}", path.display());
                self.show_toast(&format!("Couldn't save the picture: {e}"));
            }
        }
    }
}

/// The system's folder for pictures (`Pictures` in the home folder), else the home
/// folder itself.
fn pictures_folder() -> Option<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)?;
    let pictures = home.join("Pictures");
    Some(if pictures.is_dir() { pictures } else { home })
}

/// RGB pixels, `w` × `h`, into a PNG file at `path`.
fn write_png(path: &Path, w: u32, h: u32, rgb: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgb).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_png_that_reads_back() {
        let dir = std::env::temp_dir().join(format!("haze-snapshot-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("still.png");
        let rgb: Vec<u8> = (0..4 * 3 * 3).map(|i| i as u8 * 7).collect();
        write_png(&path, 4, 3, &rgb).unwrap();
        let decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&path).unwrap()));
        let mut reader = decoder.read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut buf).unwrap();
        assert_eq!((info.width, info.height, info.color_type), (4, 3, png::ColorType::Rgb));
        assert_eq!(&buf[..info.buffer_size()], &rgb[..]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
