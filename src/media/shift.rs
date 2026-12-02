//! Timeshift: what a live channel sends is kept on disk as it comes, the last hour
//! of it, so it can be paused, gone back in, and caught up with. The packets are
//! written as they are (nothing decoded) into files of their own, a few at a time;
//! the oldest file goes once the hour (or the room) is full.

use ffmpeg_next as ffmpeg;
use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime};

/// How far back what was sent is kept, in seconds of the stream …
const LONGEST: f64 = 3600.0;
/// … and in bytes (a 6 Mbit/s channel fills this in a bit over an hour).
const LARGEST: u64 = 3 << 30;
/// How much goes into one file.
const CHUNK: u64 = 64 << 20;
/// A folder left behind this long ago (by a haze that crashed) is cleared away.
const STALE: Duration = Duration::from_secs(12 * 3600);

/// The packets kept, in the order they came, numbered from the first one ever
/// kept: a number stays the packet's while it's kept.
pub struct Buffer {
    dir: PathBuf,
    chunks: VecDeque<Chunk>,
    entries: VecDeque<Entry>,
    /// The number of `entries[0]`.
    first: u64,
    bytes: u64,
    limits: Limits,
}

/// How much is kept: seconds of the stream and bytes, in files of `chunk` bytes.
#[derive(Clone, Copy)]
struct Limits {
    longest: f64,
    largest: u64,
    chunk: u64,
}

struct Chunk {
    number: u32,
    writer: File,
    reader: File,
    len: u64,
}

/// Where a packet is kept, and what's needed to make it again.
#[derive(Clone, Copy, Debug)]
struct Entry {
    stream: usize,
    pts: Option<i64>,
    dts: Option<i64>,
    duration: i64,
    key: bool,
    /// Its time in the stream, in seconds, when it has one.
    time: Option<f64>,
    chunk: u32,
    offset: u64,
    len: u32,
}

impl Buffer {
    /// A buffer in a folder of its own in the system's temporary folder.
    pub fn new() -> io::Result<Buffer> {
        Buffer::with(Limits { longest: LONGEST, largest: LARGEST, chunk: CHUNK })
    }

    fn with(limits: Limits) -> io::Result<Buffer> {
        clear_stale(&std::env::temp_dir());
        static MADE: AtomicU32 = AtomicU32::new(0);
        let n = MADE.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("haze-timeshift-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        Ok(Buffer { dir, chunks: VecDeque::new(), entries: VecDeque::new(), first: 0, bytes: 0, limits })
    }

    /// The number of the oldest packet kept.
    pub fn first(&self) -> u64 {
        self.first
    }

    /// The number the next packet kept will have.
    pub fn end(&self) -> u64 {
        self.first + self.entries.len() as u64
    }

    /// Keep `packet`, at `time` seconds in the stream.
    pub fn push(&mut self, packet: &ffmpeg::Packet, time: Option<f64>) -> io::Result<()> {
        let data = packet.data().unwrap_or_default();
        if self.chunks.back().is_none_or(|c| c.len > 0 && c.len + data.len() as u64 > self.limits.chunk) {
            self.start_chunk()?;
        }
        let Some(chunk) = self.chunks.back_mut() else { return Ok(()) };
        chunk.writer.write_all(data)?;
        self.entries.push_back(Entry {
            stream: packet.stream(),
            pts: packet.pts(),
            dts: packet.dts(),
            duration: packet.duration(),
            key: packet.is_key(),
            time,
            chunk: chunk.number,
            offset: chunk.len,
            len: data.len() as u32,
        });
        chunk.len += data.len() as u64;
        self.bytes += data.len() as u64;
        self.trim();
        Ok(())
    }

    fn start_chunk(&mut self) -> io::Result<()> {
        let number = self.chunks.back().map_or(0, |c| c.number + 1);
        let path = self.dir.join(format!("{number}.bin"));
        let writer = File::create(&path)?;
        let reader = File::open(&path)?;
        self.chunks.push_back(Chunk { number, writer, reader, len: 0 });
        Ok(())
    }

    /// Let the oldest file go while there's more than an hour, or more than the
    /// room, kept (the newest file always stays).
    fn trim(&mut self) {
        let Limits { longest, largest, .. } = self.limits;
        while self.chunks.len() > 1 && (self.bytes > largest || self.span().is_some_and(|(from, to)| to - from > longest)) {
            let Some(oldest) = self.chunks.pop_front() else { break };
            while self.entries.front().is_some_and(|e| e.chunk == oldest.number) {
                self.entries.pop_front();
                self.first += 1;
            }
            self.bytes -= oldest.len;
            let number = oldest.number;
            drop(oldest);
            let _ = std::fs::remove_file(self.dir.join(format!("{number}.bin")));
        }
    }

    /// Packet number `n` again, if it's still kept.
    pub fn get(&mut self, n: u64) -> io::Result<Option<ffmpeg::Packet>> {
        let Some(e) = n.checked_sub(self.first).and_then(|i| self.entries.get(i as usize)).copied() else { return Ok(None) };
        let Some(chunk) = self.chunks.iter_mut().find(|c| c.number == e.chunk) else { return Ok(None) };
        let mut data = vec![0; e.len as usize];
        chunk.reader.seek(SeekFrom::Start(e.offset))?;
        chunk.reader.read_exact(&mut data)?;
        let mut packet = ffmpeg::Packet::copy(&data);
        packet.set_stream(e.stream);
        packet.set_pts(e.pts);
        packet.set_dts(e.dts);
        packet.set_duration(e.duration);
        if e.key {
            packet.set_flags(ffmpeg::packet::Flags::KEY);
        }
        Ok(Some(packet))
    }

    /// The stream times of the oldest and the newest packets kept.
    pub fn span(&self) -> Option<(f64, f64)> {
        let from = self.entries.iter().find_map(|e| e.time)?;
        let to = self.entries.iter().rev().find_map(|e| e.time)?;
        Some((from, to))
    }

    /// Where to play from to get to `t` seconds in: the last packet of `stream` at
    /// or before `t` that a picture can start from (any packet of it, unless it's
    /// `pictures`); the oldest one when `t` is before them all.
    pub fn find(&self, t: f64, stream: usize, pictures: bool) -> u64 {
        let start = |e: &Entry| e.stream == stream && (e.key || !pictures) && e.time.is_some();
        let at = self.entries.iter().rposition(|e| start(e) && e.time.is_some_and(|et| et <= t));
        let at = at.or_else(|| self.entries.iter().position(start)).unwrap_or(0);
        self.first + at as u64
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        self.chunks.clear();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Clear away timeshift folders in `temp` left behind long ago.
fn clear_stale(temp: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(temp) else { return };
    let old =
        |m: std::fs::Metadata| m.modified().ok().and_then(|t| SystemTime::now().duration_since(t).ok()).is_some_and(|age| age > STALE);
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with("haze-timeshift-") && entry.metadata().is_ok_and(old) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(stream: usize, pts: i64, key: bool, size: usize) -> ffmpeg::Packet {
        let mut p = ffmpeg::Packet::copy(&vec![pts as u8; size]);
        p.set_stream(stream);
        p.set_pts(Some(pts));
        p.set_dts(Some(pts));
        p.set_duration(1);
        if key {
            p.set_flags(ffmpeg::packet::Flags::KEY);
        }
        p
    }

    #[test]
    fn gives_back_what_was_kept() {
        let mut b = Buffer::new().unwrap();
        let dir = b.dir.clone();
        for i in 0..10 {
            b.push(&packet(i % 2, i as i64, i % 4 == 0, 100 + i), Some(i as f64)).unwrap();
        }
        assert_eq!((b.first(), b.end()), (0, 10));
        let p = b.get(7).unwrap().unwrap();
        assert_eq!((p.stream(), p.pts(), p.size(), p.is_key()), (1, Some(7), 107, false));
        assert_eq!(p.data().unwrap()[0], 7);
        assert!(b.get(4).unwrap().unwrap().is_key());
        assert!(b.get(10).unwrap().is_none());
        assert_eq!(b.span(), Some((0.0, 9.0)));
        drop(b);
        assert!(!dir.exists(), "its folder goes with it");
    }

    #[test]
    fn finds_where_a_picture_starts() {
        let mut b = Buffer::new().unwrap();
        // Video (0) starts a picture every fourth packet; sound (1) in between.
        for i in 0..12 {
            let stream = if i % 2 == 0 { 0 } else { 1 };
            b.push(&packet(stream, i, i % 4 == 0, 10), Some(i as f64)).unwrap();
        }
        assert_eq!(b.find(6.5, 0, true), 4);
        assert_eq!(b.find(8.0, 0, true), 8);
        assert_eq!(b.find(100.0, 0, true), 8, "past the end: the last one");
        assert_eq!(b.find(-5.0, 0, true), 0, "before the start: the first one");
        assert_eq!(b.find(6.5, 1, false), 5, "sound starts anywhere");
    }

    #[test]
    fn lets_the_oldest_go_after_an_hour() {
        let mut b = Buffer::with(Limits { longest: LONGEST, largest: 1 << 20, chunk: 1000 }).unwrap();
        // A packet a minute, each filling half a file: a file every two minutes.
        for minute in 0..70 {
            b.push(&packet(0, minute, true, 500), Some(minute as f64 * 60.0)).unwrap();
        }
        let (from, to) = b.span().unwrap();
        assert!(to - from <= LONGEST && to - from >= LONGEST - 120.0, "{from}..{to}");
        assert_eq!(to, 69.0 * 60.0);
        assert!(b.first() > 0 && b.get(0).unwrap().is_none());
        assert_eq!(b.get(b.first()).unwrap().unwrap().pts(), Some(b.first() as i64));
        let files = std::fs::read_dir(&b.dir).unwrap().count();
        assert_eq!(files, b.chunks.len(), "the files let go are gone");
    }

    #[test]
    fn lets_the_oldest_go_when_the_room_is_full() {
        let mut b = Buffer::with(Limits { longest: LONGEST, largest: 10_000, chunk: 1000 }).unwrap();
        for i in 0..100 {
            b.push(&packet(0, i, true, 250), Some(i as f64)).unwrap();
        }
        assert!(b.bytes <= 10_000, "{}", b.bytes);
        assert!(b.bytes > 9_000, "{}", b.bytes);
        assert_eq!(b.end(), 100);
    }
}
