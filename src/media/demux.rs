//! Opening a stream and handing its packets to the audio and video threads.

use super::record::Recorder;
use super::{AudioCmd, DemuxCmd, Error, Recording, Shared, Status, StreamInfo, Track, audio, codec_label, shift, subtitle, video};
use crate::sync::Lock;
use ffmpeg::media::Type;
use ffmpeg_next as ffmpeg;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Once};
use std::thread::JoinHandle;

/// Packets that may wait for the video thread. The picture waits for the sound,
/// which is two seconds behind on an AirPlay speaker, so this must hold more than
/// that (at 60 fps, plus slack for streams that interleave loosely).
const VIDEO_QUEUE: usize = 1024;
const AUDIO_QUEUE: usize = 1024;

/// What the decoding threads are sent. Data and the end carry the seek epoch they
/// were read in: what was queued before a seek is dropped undecoded.
pub enum Packet {
    Data(ffmpeg::Packet, u64),
    /// Drop what's decoded and queued (after a seek).
    Flush,
    /// Switch to another audio track.
    Decoder(ffmpeg::decoder::Audio, ffmpeg::Rational),
    End(u64),
}

pub(super) fn init() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        if let Err(e) = ffmpeg::init() {
            log_error!("ffmpeg: {e}");
        }
        ffmpeg::util::log::set_level(if crate::log::enabled(crate::log::Level::Trace) {
            ffmpeg::util::log::Level::Info
        } else {
            ffmpeg::util::log::Level::Fatal
        });
    });
}

pub fn run(shared: Arc<Shared>, request: super::Request, audio: audio::Settings, commands: Receiver<DemuxCmd>) {
    init();
    if let Err(e) = play(&shared, &request, audio, &commands)
        && !shared.stopped()
    {
        shared.set_status(Status::Failed(e));
    }
}

fn options(request: &super::Request) -> ffmpeg::Dictionary<'static> {
    let mut o = ffmpeg::Dictionary::new();
    o.set("user_agent", request.user_agent.as_deref().unwrap_or(crate::iptv::http::USER_AGENT));
    if let Some(r) = &request.referrer {
        o.set("referer", r);
    }
    // Give up on a silent connection after 15 s (in microseconds).
    o.set("rw_timeout", "15000000");
    o.set("reconnect", "1");
    o.set("reconnect_on_network_error", "1");
    o.set("reconnect_delay_max", "4");
    if request.live {
        o.set("reconnect_streamed", "1");
        // Start quickly: a live stream is probed for 1.5 s, not the default 5.
        o.set("analyzeduration", "1500000");
        o.set("probesize", "2000000");
    }
    o
}

/// The subtitle track shown.
struct SubtitleTrack {
    index: usize,
    decoder: ffmpeg::decoder::Subtitle,
    time_base: ffmpeg::Rational,
    /// Its cues are pictures, each replacing those before.
    pictures: bool,
}

/// A live channel kept on disk as it comes (see [`shift`]), and where it plays from.
struct Shift {
    buffer: shift::Buffer,
    /// The number of the next packet to play.
    head: u64,
    /// The packet at `head`, when it's at hand: the decoders had no room for it yet,
    /// or it has just come in.
    waiting: Option<ffmpeg::Packet>,
    /// The connection ended: once everything kept has played, so does the stream.
    input_ended: bool,
    /// The decoders were told the stream ended.
    ended_sent: bool,
    /// Gone to this moment: the sound starts there, and the picture (which starts
    /// from a picture before it) catches up with it.
    sound_from: Option<f64>,
}

/// What became of a packet handed to the decoders.
enum Delivery {
    Taken,
    /// Its queue is full: here it is back.
    Full(ffmpeg::Packet),
    /// The decoder is gone.
    Gone,
}

/// An open stream being read: which of its streams play, and where their packets go.
struct Demuxer<'a> {
    shared: &'a Arc<Shared>,
    live: bool,
    input: ffmpeg::format::context::Input,
    video_index: Option<usize>,
    audio_index: Option<usize>,
    video_tx: Option<SyncSender<Packet>>,
    audio_tx: Option<SyncSender<Packet>>,
    /// Output commands when there's no sound to take them.
    unheard: Option<Receiver<AudioCmd>>,
    subtitles: Option<SubtitleTrack>,
    /// The file what plays is recorded into, if it is.
    recorder: Option<Recorder>,
    /// A live channel's timeshift: it plays from what's kept rather than as it comes.
    shift: Option<Shift>,
    /// Read to the end; waiting for a seek or the stop.
    ended: bool,
    /// The decoding threads, which end once their packets stop coming.
    threads: Vec<JoinHandle<()>>,
}

impl Drop for Demuxer<'_> {
    /// Let the decoding threads go and wait for them: the player counts as stopped
    /// once its output is closed.
    fn drop(&mut self) {
        (self.video_tx, self.audio_tx) = (None, None);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

fn play(shared: &Arc<Shared>, request: &super::Request, settings: audio::Settings, commands: &Receiver<DemuxCmd>) -> Result<(), Error> {
    let Some(mut demuxer) = Demuxer::open(shared, request)? else { return Ok(()) };
    demuxer.start(settings)?;
    if let Some(at) = request.start_at {
        demuxer.seek(demuxer.info_start() + at);
    }
    let result = demuxer.pump(commands);
    // Say so before the demuxer waits for its threads on the way out: the app
    // reconnects on it.
    if let Err(e) = &result
        && !shared.stopped()
    {
        shared.set_status(Status::Failed(e.clone()));
    }
    result
}

impl<'a> Demuxer<'a> {
    /// Open the stream and pick what plays; None when stopped meanwhile.
    fn open(shared: &'a Arc<Shared>, request: &super::Request) -> Result<Option<Self>, Error> {
        let stop = shared.clone();
        let Some(mut input) = open_input(request, move || stop.stopped())? else { return Ok(None) };
        let video_index = best_video(&input);
        let audio_index = best_audio(&mut input, video_index);
        if video_index.is_none() && audio_index.is_none() {
            return Err(Error::Empty);
        }
        // Leave out every other stream: an HLS playlist offers each quality as streams of
        // its own, and the ones left in are all downloaded.
        for i in 0..input.nb_streams() as usize {
            set_discard(&mut input, i, Some(i) != video_index && Some(i) != audio_index);
        }
        let shift = if request.live && request.timeshift {
            match shift::Buffer::new() {
                Ok(buffer) => Some(Shift { buffer, head: 0, waiting: None, input_ended: false, ended_sent: false, sound_from: None }),
                Err(e) => {
                    log_warn!("timeshift: couldn't make room for it: {e}");
                    None
                }
            }
        } else {
            None
        };
        Ok(Some(Demuxer {
            shared,
            live: request.live,
            input,
            video_index,
            audio_index,
            video_tx: None,
            audio_tx: None,
            unheard: None,
            subtitles: None,
            recorder: None,
            shift,
            ended: false,
            threads: Vec::new(),
        }))
    }

    /// Start the decoding threads and say what the stream is.
    fn start(&mut self, settings: audio::Settings) -> Result<(), Error> {
        let mut info = self.describe_streams();
        info.format = Some(format_label(self.input.format().name()));
        if let Some(stream) = self.video_index.and_then(|i| self.input.stream(i)) {
            let decoder = video_decoder(&stream)?;
            info.video_codec = decoder.codec().map(|c| codec_label(c.name()));
            (info.width, info.height) = (decoder.width(), decoder.height());
            let fps = stream.avg_frame_rate();
            info.fps = (fps.numerator() > 0 && fps.denominator() > 0).then(|| fps.numerator() as f32 / fps.denominator() as f32);
            let (tx, rx) = sync_channel(VIDEO_QUEUE);
            let (s, tb, has_audio) = (self.shared.clone(), stream.time_base(), self.audio_index.is_some());
            self.threads.push(spawn("video", move || video::run(s, decoder, tb, rx, has_audio))?);
            self.video_tx = Some(tx);
        }
        match self.audio_index.and_then(|i| self.input.stream(i)) {
            Some(stream) => {
                let decoder = audio_decoder(&stream)?;
                info.audio_codec = decoder.codec().map(|c| codec_label(c.name()));
                info.audio_channels = decoder.channels();
                info.audio_rate = decoder.rate();
                let (tx, rx) = sync_channel(AUDIO_QUEUE);
                let (s, tb) = (self.shared.clone(), stream.time_base());
                self.threads.push(spawn("audio", move || audio::run(s, decoder, tb, rx, settings))?);
                self.audio_tx = Some(tx);
            }
            None => self.unheard = Some(settings.commands),
        }
        *self.shared.info.locked() = info;
        self.shared.set_status(Status::Buffering);
        Ok(())
    }

    /// Read and pass on packets, and obey commands, until stopped.
    fn pump(&mut self, commands: &Receiver<DemuxCmd>) -> Result<(), Error> {
        while !self.shared.stopped() {
            self.drop_unheard();
            if let Some(command) = self.next_command(commands) {
                self.obey(command);
            }
            if !self.feed() {
                break;
            }
            if self.ended {
                std::thread::sleep(std::time::Duration::from_millis(if self.shift.is_some() { 20 } else { 50 }));
            } else if !self.read_packet()? {
                break;
            }
        }
        Ok(())
    }

    /// The length and the audio and subtitle tracks there are to pick from.
    fn describe_streams(&self) -> StreamInfo {
        let tracks = |medium: Type, usable: &dyn Fn(&ffmpeg::Stream) -> bool| -> Vec<Track> {
            self.input
                .streams()
                .filter(|s| s.parameters().medium() == medium && usable(s))
                .enumerate()
                .map(|(n, s)| Track { stream: s.index(), label: track_label(&s, n) })
                .collect()
        };
        let duration = self.input.duration();
        // SAFETY: plain read of a field of the open input.
        let start = unsafe { (*self.input.as_ptr()).start_time };
        let audio_tracks = tracks(Type::Audio, &|_| true);
        StreamInfo {
            duration: (duration > 0).then(|| duration as f64 / f64::from(ffmpeg::ffi::AV_TIME_BASE)),
            start: (start != ffmpeg::ffi::AV_NOPTS_VALUE).then(|| start as f64 / f64::from(ffmpeg::ffi::AV_TIME_BASE)),
            audio_track: audio_tracks.iter().position(|t| Some(t.stream) == self.audio_index),
            audio_tracks,
            subtitle_tracks: tracks(Type::Subtitle, &|s| subtitle::can_show(s.parameters().id())),
            ..StreamInfo::default()
        }
    }

    /// The stream time the stream starts at (0 when it doesn't say).
    fn info_start(&self) -> f64 {
        self.shared.info.locked().start.unwrap_or(0.0)
    }

    /// With no sound, commands for the output have nowhere to go.
    fn drop_unheard(&self) {
        if let Some(rx) = &self.unheard {
            while rx.try_recv().is_ok() {}
        }
    }

    fn next_command(&self, commands: &Receiver<DemuxCmd>) -> Option<DemuxCmd> {
        // A speaker that threw its buffer away on pause: carry on from where it paused.
        let resume = self.shared.resume_at.locked().take();
        match resume {
            Some(t) if !self.live || self.shift.is_some() => Some(DemuxCmd::Seek(t)),
            _ => commands.try_recv().ok(),
        }
    }

    fn obey(&mut self, command: DemuxCmd) {
        match command {
            DemuxCmd::Seek(t) => {
                // A track's cues come again from where it's read; a file's stay.
                let done = if self.shift.is_some() { self.shift_seek(t) } else { self.seek(t) };
                if done && self.subtitles.is_some() {
                    self.shared.cues.locked().clear();
                }
            }
            DemuxCmd::AudioTrack(i) => self.switch_audio(i),
            DemuxCmd::Subtitles(track) => self.show_subtitles(track),
            DemuxCmd::Record(path) => self.record(path),
        }
    }

    /// Record the picture and the sound into a new file at `path`, or stop recording.
    fn record(&mut self, path: Option<PathBuf>) {
        // The file before is finished first.
        self.recorder = None;
        let Some(path) = path else { return };
        let streams: Vec<usize> = self.video_index.into_iter().chain(self.audio_index).collect();
        match Recorder::start(&path, &self.input, &streams, self.video_index) {
            Ok(recorder) => {
                log_info!("recording started");
                self.recorder = Some(recorder);
            }
            Err(e) => self.recording_failed(&format!("couldn't create the file: {e}")),
        }
    }

    fn recording_failed(&mut self, why: &str) {
        log_warn!("recording: {why}");
        self.recorder = None;
        *self.shared.recording.locked() = Recording::Failed(why.to_string());
        (self.shared.repaint)();
    }

    /// Go to `t` seconds in; false when the stream can't.
    fn seek(&mut self, t: f64) -> bool {
        let done = seek(&mut self.input, t, self.shared, [&self.video_tx, &self.audio_tx]);
        if done {
            self.ended = false;
        }
        done
    }

    /// Play what's kept from `t` seconds in (from where a picture starts at or
    /// before it); false when nothing is kept.
    fn shift_seek(&mut self, t: f64) -> bool {
        let (video, audio) = (self.video_index, self.audio_index);
        let (Some(shift), Some(stream)) = (&mut self.shift, video.or(audio)) else { return false };
        shift.head = shift.buffer.find(t, stream, video.is_some());
        shift.waiting = None;
        shift.ended_sent = false;
        shift.sound_from = Some(t.min(shift.buffer.span().map_or(t, |(_, live)| live)));
        flush(self.shared, [&self.video_tx, &self.audio_tx]);
        true
    }

    /// Hand the decoders what's kept, from where it plays, while they have room.
    /// False when they're gone.
    fn feed(&mut self) -> bool {
        loop {
            let Some(shift) = &mut self.shift else { return true };
            let packet = match shift.waiting.take() {
                Some(packet) => packet,
                None => {
                    // What was let go (after a long pause) can't be played.
                    shift.head = shift.head.max(shift.buffer.first());
                    if shift.head >= shift.buffer.end() {
                        if shift.input_ended && !shift.ended_sent {
                            shift.ended_sent = true;
                            self.end();
                        }
                        return true;
                    }
                    match shift.buffer.get(shift.head) {
                        Ok(Some(packet)) => packet,
                        Ok(None) => {
                            shift.head += 1;
                            continue;
                        }
                        Err(e) => {
                            log_warn!("timeshift: couldn't read back what was kept: {e}");
                            shift.head += 1;
                            continue;
                        }
                    }
                }
            };
            if self.sound_skipped(&packet) {
                if let Some(shift) = &mut self.shift {
                    shift.head += 1;
                }
                continue;
            }
            match self.deliver(packet, false) {
                Delivery::Taken => {
                    if let Some(shift) = &mut self.shift {
                        shift.head += 1;
                    }
                }
                Delivery::Full(packet) => {
                    if let Some(shift) = &mut self.shift {
                        shift.waiting = Some(packet);
                    }
                    return true;
                }
                Delivery::Gone => return false,
            }
        }
    }

    /// Whether `packet` is sound from before the moment gone to, which is left out.
    fn sound_skipped(&mut self, packet: &ffmpeg::Packet) -> bool {
        let Some(shift) = &mut self.shift else { return false };
        let (Some(from), true) = (shift.sound_from, Some(packet.stream()) == self.audio_index) else { return false };
        let time_base = self.input.stream(packet.stream()).map(|s| s.time_base());
        let time = packet.pts().zip(time_base).map(|(t, tb)| t as f64 * f64::from(tb));
        if time.is_some_and(|t| t < from) {
            return true;
        }
        shift.sound_from = None;
        false
    }

    /// Keep `packet` for the timeshift; it plays once its turn comes.
    fn keep(&mut self, packet: ffmpeg::Packet) {
        let index = packet.stream();
        let played = [self.video_index, self.audio_index, self.subtitles.as_ref().map(|t| t.index)].contains(&Some(index));
        let Some(shift) = &mut self.shift else { return };
        if !played {
            return;
        }
        let time_base = self.input.stream(index).map(|s| s.time_base());
        let time = packet.pts().or(packet.dts()).zip(time_base).map(|(t, tb)| t as f64 * f64::from(tb));
        let number = shift.buffer.end();
        if let Err(e) = shift.buffer.push(&packet, time) {
            log_warn!("timeshift: couldn't keep what comes: {e}");
            return;
        }
        // Just in, and next to play: no need to read it back.
        if shift.head == number && shift.waiting.is_none() {
            shift.waiting = Some(packet);
        }
        *self.shared.timeshift.locked() = shift.buffer.span();
    }

    fn switch_audio(&mut self, i: usize) {
        let Some(tx) = &self.audio_tx else { return };
        let Some(stream) = self.input.stream(i).filter(|s| s.parameters().medium() == Type::Audio) else { return };
        match audio_decoder(&stream) {
            Ok(d) => {
                let _ = tx.send(Packet::Decoder(d, stream.time_base()));
                // A track being recorded is still read, for the recording.
                if let Some(old) = self.audio_index.filter(|_| self.recorder.is_none()) {
                    set_discard(&mut self.input, old, true);
                }
                set_discard(&mut self.input, i, false);
                self.audio_index = Some(i);
                let mut info = self.shared.info.locked();
                info.audio_track = info.audio_tracks.iter().position(|t| t.stream == i);
            }
            Err(e) => log_warn!("audio track {i}: {e}"),
        }
    }

    fn show_subtitles(&mut self, track: Option<usize>) {
        if let Some(old) = self.subtitles.take() {
            set_discard(&mut self.input, old.index, true);
            self.shared.cues.locked().clear();
        }
        if let Some((i, stream)) = track.and_then(|i| Some((i, self.input.stream(i)?))) {
            match ffmpeg::codec::Context::from_parameters(stream.parameters()).and_then(|c| c.decoder().subtitle()) {
                Ok(decoder) => {
                    let (time_base, pictures) = (stream.time_base(), subtitle::is_picture(stream.parameters().id()));
                    set_discard(&mut self.input, i, false);
                    self.subtitles = Some(SubtitleTrack { index: i, decoder, time_base, pictures });
                    // What's been read ahead went by without its subtitles: read it
                    // again from what's playing.
                    if !self.live
                        && let Some(t) = self.shared.clock.now()
                    {
                        self.seek(t);
                    }
                }
                Err(e) => log_warn!("subtitle track {i}: {e}"),
            }
        }
        let shown = self.subtitles.as_ref().map(|t| t.index);
        let mut info = self.shared.info.locked();
        info.subtitle_track = shown.and_then(|i| info.subtitle_tracks.iter().position(|t| t.stream == i));
        (self.shared.repaint)();
    }

    /// Read a packet and pass it on; false when the decoders are gone.
    fn read_packet(&mut self) -> Result<bool, Error> {
        let mut packet = ffmpeg::Packet::empty();
        match packet.read(&mut self.input) {
            Ok(()) => {
                self.shared.bytes.fetch_add(packet.size() as u64, Ordering::Relaxed);
                Ok(self.pass_on(packet))
            }
            Err(ffmpeg::Error::Eof) => {
                match &mut self.shift {
                    // What's kept plays on to its end.
                    Some(shift) => {
                        shift.input_ended = true;
                        self.ended = true;
                    }
                    None => self.end(),
                }
                Ok(true)
            }
            Err(ffmpeg::Error::Other { errno }) if errno == ffmpeg::util::error::EAGAIN => Ok(true),
            Err(_) if self.shared.stopped() => Ok(false),
            Err(e) => Err(e.into()),
        }
    }

    /// A packet read: into the recording, if there's one, and on to be played, or
    /// kept to be played later. False when a decoder is gone.
    fn pass_on(&mut self, packet: ffmpeg::Packet) -> bool {
        let subtitle = self.subtitles.as_ref().is_some_and(|t| t.index == packet.stream());
        if !subtitle
            && let Some(recorder) = &mut self.recorder
            && let Err(e) = recorder.write(&packet)
        {
            self.recording_failed(&format!("couldn't write to the file: {e}"));
        }
        if self.shift.is_some() {
            self.keep(packet);
            return true;
        }
        !matches!(self.deliver(packet, true), Delivery::Gone)
    }

    /// Subtitles become cues here; sound and picture go to their threads. With
    /// `wait`, this blocks while a queue is full: that's how a stream that isn't
    /// kept is paced.
    fn deliver(&mut self, packet: ffmpeg::Packet, wait: bool) -> Delivery {
        let index = packet.stream();
        if let Some(track) = &mut self.subtitles
            && track.index == index
        {
            let mut sub = ffmpeg::Subtitle::new();
            if let (Some(pts), Ok(true)) = (packet.pts(), track.decoder.decode(&packet, &mut sub)) {
                let seconds = |t: i64| t as f64 * f64::from(track.time_base);
                let duration = (packet.duration() > 0).then(|| seconds(packet.duration()));
                let canvas = canvas(track, &self.shared.info.locked());
                let start = seconds(pts) + f64::from(sub.start()) / 1000.0;
                let mut cues = self.shared.cues.locked();
                if track.pictures {
                    cues.end_pictures(start);
                }
                for cue in subtitle::cues(&sub, seconds(pts), duration, canvas) {
                    cues.add(cue);
                }
            }
            return Delivery::Taken;
        }
        let target = if Some(index) == self.video_index {
            &self.video_tx
        } else if Some(index) == self.audio_index {
            &self.audio_tx
        } else {
            return Delivery::Taken;
        };
        let Some(tx) = target else { return Delivery::Taken };
        let packet = Packet::Data(packet, self.shared.epoch.load(Ordering::Relaxed));
        if wait {
            return if tx.send(packet).is_ok() { Delivery::Taken } else { Delivery::Gone };
        }
        match tx.try_send(packet) {
            Ok(()) => Delivery::Taken,
            Err(TrySendError::Full(Packet::Data(packet, _))) => Delivery::Full(packet),
            Err(TrySendError::Full(_)) => Delivery::Taken,
            Err(TrySendError::Disconnected(_)) => Delivery::Gone,
        }
    }

    /// The decoding threads play out what's queued; the last one to get to the end
    /// marks the stream ended.
    fn end(&mut self) {
        let consumers: Vec<_> = [&self.video_tx, &self.audio_tx].into_iter().flatten().collect();
        self.shared.finishing.store(consumers.len() as u8, Ordering::Release);
        let epoch = self.shared.epoch.load(Ordering::Relaxed);
        for tx in consumers {
            let _ = tx.send(Packet::End(epoch));
        }
        self.ended = true;
    }
}

/// Open the stream of `request` (the best quality of an HLS playlist, a DASH manifest
/// from where it was redirected); None when `stop` says so before it's open. `stop`
/// is asked again while waiting on the network, and gives up the connection.
pub(super) fn open_input(
    request: &super::Request,
    stop: impl Fn() -> bool + Send + 'static,
) -> Result<Option<ffmpeg::format::context::Input>, Error> {
    let user_agent = request.user_agent.as_deref().unwrap_or(crate::iptv::http::USER_AGENT);
    let url = super::manifest::location(&request.url, user_agent, request.referrer.as_deref());
    if stop() {
        return Ok(None);
    }
    Ok(Some(ffmpeg::format::input_with_interrupt_and_dictionary(&url, stop, options(request))?))
}

fn spawn(name: &str, f: impl FnOnce() + Send + 'static) -> Result<JoinHandle<()>, Error> {
    std::thread::Builder::new().name(name.into()).spawn(f).map_err(|e| Error::Start(e.to_string()))
}

/// Go to `t` seconds in and drop what the decoders have queued; false when the
/// stream can't seek there.
fn seek(input: &mut ffmpeg::format::context::Input, t: f64, shared: &Shared, decoders: [&Option<SyncSender<Packet>>; 2]) -> bool {
    let ts = (t * f64::from(ffmpeg::ffi::AV_TIME_BASE)) as i64;
    if let Err(e) = input.seek(ts, ..ts) {
        log_warn!("seek to {t:.1}s: {e}");
        return false;
    }
    flush(shared, decoders);
    true
}

/// Have the decoders drop what they have queued and decoded (after a seek). A
/// decoder with a full queue (paused) isn't waited for: it drops what it decoded
/// once the first packet after the seek comes.
fn flush(shared: &Shared, decoders: [&Option<SyncSender<Packet>>; 2]) {
    shared.epoch.fetch_add(1, Ordering::Relaxed);
    shared.clock.reset();
    for tx in decoders.into_iter().flatten() {
        let _ = tx.try_send(Packet::Flush);
    }
}

/// The picture to show: of an HLS playlist's qualities, the best one.
pub(super) fn best_video(input: &ffmpeg::format::context::Input) -> Option<usize> {
    let bitrate = |s: &ffmpeg::Stream| s.metadata().get("variant_bitrate").and_then(|b| b.parse::<u64>().ok()).unwrap_or(0);
    input
        .streams()
        .filter(|s| s.parameters().medium() == Type::Video && !s.disposition().contains(ffmpeg::format::stream::Disposition::ATTACHED_PIC))
        .max_by_key(|s| {
            // SAFETY: the parameters belong to a stream of this open input.
            let (w, h) = unsafe { ((*s.parameters().as_ptr()).width, (*s.parameters().as_ptr()).height) };
            (bitrate(s), i64::from(w) * i64::from(h))
        })
        .map(|s| s.index())
}

/// The size of the canvas a subtitle track's pictures are placed on: the one its
/// decoder found in the stream, else the video's (DVB's is 720×576 unless it says
/// otherwise).
fn canvas(track: &SubtitleTrack, info: &StreamInfo) -> (u32, u32) {
    // SAFETY: plain reads of fields of the open decoder.
    let (w, h) = unsafe { ((*track.decoder.as_ptr()).width, (*track.decoder.as_ptr()).height) };
    match track.decoder.id() {
        _ if w > 0 && h > 0 => (w as u32, h as u32),
        ffmpeg::codec::Id::DVB_SUBTITLE => (720, 576),
        _ if info.width > 0 && info.height > 0 => (info.width, info.height),
        _ => (720, 576),
    }
}

/// The sound that goes with `video` (in the same program), as ffmpeg judges it.
fn best_audio(input: &mut ffmpeg::format::context::Input, video: Option<usize>) -> Option<usize> {
    let related = video.map_or(-1, |v| v as i32);
    // SAFETY: plain query on the open input.
    let i = unsafe {
        ffmpeg::ffi::av_find_best_stream(
            input.as_mut_ptr(),
            ffmpeg::ffi::AVMediaType::AVMEDIA_TYPE_AUDIO,
            -1,
            related,
            std::ptr::null_mut(),
            0,
        )
    };
    (i >= 0).then_some(i as usize)
}

pub(super) fn set_discard(input: &mut ffmpeg::format::context::Input, index: usize, discard: bool) {
    // SAFETY: index is below nb_streams; only the discard field is written.
    unsafe {
        let ctx = input.as_mut_ptr();
        if index < (*ctx).nb_streams as usize {
            let stream = *(*ctx).streams.add(index);
            (*stream).discard = if discard { ffmpeg::ffi::AVDiscard::AVDISCARD_ALL } else { ffmpeg::ffi::AVDiscard::AVDISCARD_DEFAULT };
        }
    }
}

/// A container's name as people know it (ffmpeg's lists several, comma-separated).
fn format_label(name: &str) -> String {
    match name.split(',').next().unwrap_or(name) {
        "hls" => "HLS".into(),
        "mpegts" => "MPEG-TS".into(),
        "mov" => "MP4".into(),
        "matroska" => "Matroska".into(),
        "flv" => "FLV".into(),
        "dash" => "DASH".into(),
        "rtsp" => "RTSP".into(),
        other => other.to_ascii_uppercase(),
    }
}

fn video_decoder(stream: &ffmpeg::Stream) -> Result<ffmpeg::decoder::Video, Error> {
    let mut ctx = ffmpeg::codec::Context::from_parameters(stream.parameters()).map_err(|e| Error::Decode(format!("the picture: {e}")))?;
    if !super::hwaccel::attach(&mut ctx) {
        // In software, a few frame threads: 1080p50 H.264 on one core is too much for
        // older machines, and every thread holds frames of its own.
        ctx.set_threading(ffmpeg::codec::threading::Config { kind: ffmpeg::codec::threading::Type::Frame, count: 4 });
    }
    ctx.decoder().video().map_err(|e| Error::Decode(format!("the picture: {e}")))
}

fn audio_decoder(stream: &ffmpeg::Stream) -> Result<ffmpeg::decoder::Audio, Error> {
    let ctx = ffmpeg::codec::Context::from_parameters(stream.parameters()).map_err(|e| Error::Decode(format!("the sound: {e}")))?;
    ctx.decoder().audio().map_err(|e| Error::Decode(format!("the sound: {e}")))
}

fn track_label(stream: &ffmpeg::Stream, n: usize) -> String {
    let meta = stream.metadata();
    let lang = meta.get("language").filter(|l| !l.is_empty() && *l != "und");
    let title = meta.get("title").filter(|t| !t.is_empty());
    match (title, lang) {
        (Some(t), Some(l)) => format!("{t} ({})", l.to_ascii_uppercase()),
        (Some(t), None) => t.to_string(),
        (None, Some(l)) => l.to_ascii_uppercase(),
        (None, None) => format!("Track {}", n + 1),
    }
}
