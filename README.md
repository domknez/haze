<p align="center"><img src="assets/haze-icon-pack/png/haze-128.png" width="128" alt="haze icon"></p>

# haze

**A free and open source, ultra-lightweight desktop IPTV player written in Rust — M3U
playlists and Xtream Codes logins, a guide with catch-up, and AirPlay 2 sound built in.**

The controls float over the picture like haze over a screen, fading away while you
watch.

![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)
[![Ko-fi](https://img.shields.io/badge/support-Ko--fi-ff5e5b.svg)](https://ko-fi.com/domknez)
![Platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-lightgrey.svg)

![haze playing a channel, with the channel list and the guide over the picture](assets/screenshots/live-dark.png)

No ads, no telemetry, no account with us: bring your own playlist or provider.

A single native process and a binary measured in megabytes, decoding through the
system's ffmpeg libraries — no browser engine, and no idle CPU: the window only
redraws when something on it changes.

## Sources

Add as many as you like and switch between them from the top bar. Each is checked
(its channels loaded) before it's saved.

| | |
|---|---|
| **M3U link** | a playlist URL (`.m3u` / `.m3u8`), with the guide it names (`url-tvg`) or one you give. An Xtream panel's link (`…/get.php?username=…&password=…`) signs in to the panel instead, for posters, ratings, plots and seasons, and its password moves to the keychain |
| **M3U file** | a playlist on disk — or drop the file on the window |
| **Xtream Codes** | server, user name and password: live channels, the guide, the archive, movies and series from one login; account status and expiry in the source menu |
| **Free TV** | free-to-air channels to start with, from the lists the [Free-TV](https://github.com/Free-TV/IPTV) project keeps: only channels their broadcasters offer free to everyone, nothing paid. By country (yours first, from the computer's region or time zone) or by topic (news, documentaries, music). Also on the first screen, as *Try free channels*. Some only play in their own country, and most have no guide |

Playlists that carry a video library too are sorted out on their own: movies go to
*Movies*, episodes are gathered into series and seasons under *Series*, and only the
channels stay in the channel list. Xtream panels' `m3u_plus` links say what each entry
is (`…/movie/…`, `…/series/…`); in other playlists a group goes where most of it
looks like it belongs — episode tags (`S1 E2`, `1x02`, `Season 1 Episode 2`) make it
series, years (`Dune (2021)`) and video files make it movies. Where that guesses
wrong, right-click the group: *Show as channels / movies / series*, remembered for
the source.

Passwords are kept in the OS keychain (macOS Keychain, Windows Credential Manager,
Secret Service), never in the settings files.

## Features

**Watching**

- **Cinema look:** the picture fills the window; the top bar, the channel list and the
  bottom panel float over it as glass and fade out when the pointer is still. Dark and
  light themes (or follow the system)
- **Channel list:** logos, numbers, what's on now and how far along it is; groups,
  search, **favourites** (right-click a channel, or the star; drag them into the order
  you like, or move them from their right-click menu) and **recently watched**;
  hide the groups you never watch (right-click one), out of lists, search and zapping,
  behind a PIN if you like
- **Guide:** XMLTV (gzipped or not, read as a stream so huge provider guides stay
  light), the programme on now with its progress and a strip of what's next, and the
  **full guide** (G): the channels of any group, or the favourites, against the time,
  half a day back and a day ahead, to play a channel or a programme from the archive;
  **search the guide** (⌘F while it's open) for a programme by name on every channel;
  click a programme still to come for a **reminder**: a minute before it starts, a
  notice offers to watch it (the bell in the guide lists those set); right-click one
  on now or still to come to **record** it (see Recording)
- **Guide times** (Settings → Sources): when a guide is in the wrong time zone and
  programmes start early or late, move it in half hours; it moves at once, catch-up
  and reminders with it. A playlist's own `tvg-shift` (for the whole list or a
  channel) is taken as it says
- **Catch-up:** watch a programme that already aired from the strip, or the one on now
  *from the start* — Xtream archives, and M3U `catchup` (`default`, `append`, `shift`,
  `flussonic`, with `catchup-source` templates)
- **Movies and series:** the provider's video library by category, with posters;
  open a series for its episodes in season order, and the next one starts when an
  episode ends. Movies and episodes **carry on where you left them**, with a bar for how
  much of each you've seen and a tick on the ones you finished; **Continue watching**
  among the categories gathers the movies and series you're in the middle of, and
  picking a series there plays its episode you were on. Seek bar, ← → to skip 10 seconds
- **Zapping:** ↑ ↓ (or Page Up / Down) through the list on screen; the last channel
  comes back on the next start
- **Channel numbers,** as on a TV remote: type one (0–9) and its channel plays a
  moment later, or at once with Enter; Backspace takes a digit back, or with none
  typed goes back to the channel watched before. A playlist without numbers gets
  them in its order. Channels in hidden groups can't be dialled while they're hidden
- **Live channels reconnect** by themselves when the provider drops the stream
- **Always fresh:** the channels and the guide load again in the background every six
  hours (⌘R, or Refresh now in the source menu, does it at once), without stopping
  what plays
- **The display stays on** while a picture plays, on macOS, Windows and the Linux
  desktops (KDE, GNOME, Xfce and others that let apps keep the screen from blanking)
- **Audio tracks and subtitles:** pick the language when a channel has several;
  subtitles from the stream, text (SubRip, ASS, WebVTT, MP4 text) or pictures (DVB,
  Blu-ray PGS, DVD), or drop an `.srt` on the window (UTF-8 or Windows-1250).
  Teletext subtitles aren't shown
- **Timeshift:** a live channel is kept on disk as it plays (the last hour of it, in
  the temporary folder), so Space pauses it and it carries on where it paused, ← →
  go back and forth 10 seconds, and a click on the programme's bar goes back to that
  moment. How far behind live it plays shows by the title; *Go live* (or End)
  catches up. Changing channels lets it go
- **Speed** (< >, or the button by the controls): films, episodes, recordings and
  archive programmes at 0.75× to 2×, voices at their own pitch
- **Phone remote** (Settings → *Phone remote*): scan the QR code and change
  channels, pause and set the volume from a phone on the same Wi-Fi. Only the
  home network, and only with the key in the link
- **About** (Settings → *About*): haze's version, updates, *Support haze* (Ko-fi),
  links to the website, the source code, this version's release notes, issues and
  the license, and the log file
- **Move to another computer** (Settings → Sources, *Export* / *Import*): sources,
  favourites, progress, reminders and settings in one file, without passwords
- **Stream info** (I): the picture (codec, size, frame rate, interlaced or not),
  whether it's decoded on the GPU or the CPU, the sound, how the stream comes and
  its bitrate as measured, frames shown and dropped, and where the sound plays: to
  tell a weak stream from a weak connection or a busy computer
- **Save the picture** (S): a still of what plays, as a PNG in Pictures
- **Night mode** (N, or the sound button): loud scenes come down and speech comes
  up, so nothing startles at a volume where voices are still clear
- **Sleep timer** (the moon by the volume): playing stops in 15 minutes to an hour
  and a half, or when the programme on ends, the sound fading out first
- **Multiview:** up to four live channels at once (the button on a channel in the
  list while another plays, ⌘-click / Ctrl+click, or right-click, *Watch
  alongside*); a click on one gives it the sound, a double-click watches it alone.
  Side by side, or picture in picture: the one with the sound big and the others
  small in its corner (V, or the button by the mini player's, switches). Each
  channel is a stream of its own: haze keeps to what the provider allows
- **Recording** (R, or the dot by the channel buttons): pick a folder (the one used
  last comes up first) and the live channel goes into a Matroska file there, named
  after it and the time, as it comes, nothing encoded again and no second connection
  to the provider. R, the square or the red *REC* badge in the corner stops it, and so
  does picking another channel; when the provider drops the stream, the recording
  carries on in a new file once it's back. **Programmes from the guide** (right-click
  one on now or still to come, *Record*) are recorded in the background on a
  connection of their own, whatever plays meanwhile, from a minute before they start
  to two minutes after they end; when the provider allows no more streams at once,
  watching stops for the recording. The dot in the guide lists them; the computer
  doesn't sleep while one is recorded. Settings › Recording picks the folder. haze has
  to be running to record
- **Mini player** (P): the picture alone in a small window that stays above the
  others; drag it anywhere, P, Esc or a double-click bring the full window back
- **Fill the window** (Z): the picture covers the window, its edges cut, instead of
  black bars; A sets the shape (16:9, 4:3) of a stream that has it wrong
- Full screen (F or double-click), Space to pause, M to mute, L for the channel list,
  G for the guide, R to record, 0–9 for a channel number, Backspace for the channel before, I for stream info,
  ⌘F to search, ⌘1–5 for the tabs, ⌘, for settings, ⌘R to refresh (Ctrl on Windows and Linux)

**Listening anywhere**

- **AirPlay 2 and AirPlay 1** output: automatic discovery and a *Play sound
  on* picker showing each speaker's model — HomePod, Sonos, Apple TV, AirPort Express,
  shairport-sync and most AirPlay speakers
- **Lip sync on a speaker:** an AirPlay speaker plays sound about two seconds after it
  gets it; haze shows each frame when the speaker plays its sound, so picture and sound
  stay together
- **The speaker's buttons work** (volume, play/pause, next/previous channel), and so
  do media keys and the system's Now Playing controls

**Light on the machine**

- Decoding on the GPU (VideoToolbox on macOS, D3D11 on Windows, VA-API on Linux), with
  software decoding as the fallback
- Pictures go to the screen as YUV and are turned into colour by a shader: a third of
  the memory traffic of RGB, no colour conversion on the CPU
- HLS playlists open their best quality directly instead of probing every quality
- Packets wait compressed, not decoded, while the picture waits for a speaker
- Logos are shrunk to the size they're shown at and kept within a small budget

<p>
  <img src="assets/screenshots/movies.png" width="49%" alt="The movie library by category">
  <img src="assets/screenshots/series.png" width="49%" alt="Series in the light theme">
</p>

![The light theme](assets/screenshots/live-light.png)

<sub>Screenshots use a made-up demo playlist; the picture is
[Big Buck Bunny](https://peach.blender.org/) (© Blender Foundation, CC BY 3.0).</sub>

## Privacy

haze collects nothing: no usage data, no crash reports, no identifiers, no account.
It only talks to

- the sources you add (playlists, Xtream panels, guides, channel logos) and the
  AirPlay speakers you pick;
- GitHub, for the Free TV lists when you browse them, and to look for a new release
  (Settings → About: with *Update automatically* off it only asks when you press
  *Check now*).

Your settings, sources and recordings stay on your computer; Xtream passwords are kept
in the system keychain.

## Install

Downloads for macOS (Apple Silicon and Intel, ffmpeg built in), Windows and Linux are
on the [releases page](https://github.com/domknez/haze/releases).

Later versions install themselves: haze looks for one every few hours (Settings ›
About), downloads and verifies it in the background, then offers *Restart to update*
in the top bar; an update left waiting installs when haze quits. On Windows and Linux
that needs haze's folder to be writable by you (e.g. `~/.local/bin`); otherwise the
button opens the download page.

### From source

haze links against ffmpeg's libraries (libavcodec, libavformat, libswscale,
libswresample) for demuxing and decoding.

```sh
# macOS
brew install ffmpeg pkg-config
# Debian / Ubuntu
sudo apt install libavcodec-dev libavformat-dev libswscale-dev libswresample-dev libavutil-dev \
  libasound2-dev libdbus-1-dev pkg-config clang

cargo build --release
./target/release/haze
```

For a binary with ffmpeg linked in (as the macOS release is), build the small static
ffmpeg first: `scripts/build-ffmpeg.sh target/ffmpeg`, then
`PKG_CONFIG_PATH=target/ffmpeg/lib/pkgconfig cargo build --release --features static-ffmpeg`.

### Releases

- **Merging a pull request into `main` releases it.** The Auto release workflow bumps
  the minor version, moves the CHANGELOG's *Unreleased* notes under it (or uses the PR
  title), commits, and tags; the tag starts the Release workflow. PR labels:
  `release:patch`, `release:major`, or `no-release` to merge without releasing.
- **Direct pushes to `main` don't release.** To release by hand:
  `scripts/bump-version.py minor` (or `patch`, `major`, `0.5.0`), commit, then
  `git tag v<version> && git push origin main v<version>`.

The Release workflow builds every platform, signs `SHA256SUMS.txt` with the
`UPDATE_SIGNING_KEY` secret (made once with `scripts/make-signing-key.sh`; the
self-updater installs only what that key signed) and publishes the GitHub Release; run it by
hand from the Actions tab for a dry run that publishes nothing. Adding the Apple secrets
listed in `.github/workflows/release.yml` makes it sign with a Developer ID and notarize.

## Under the hood

```
src/
  iptv/      playlists (m3u), provider logins (xtream), guides (xmltv), HTTP, time
  library/   sources, catch-up URLs, favourites, recents, progress, reminders and
             recordings to be made
  media/     playback: demux → audio (drives the clock) and video (waits for it),
             recording what's read, and recording in the background
  output/    local sound card and AirPlay 1/2
  ui/        egui: the stage, glass panels, menus, the add-source dialog, GPU video
```

- **One clock, set by the sound.** The audio thread feeds the output as fast as it
  takes it and works out which moment is being *heard* (what was written, minus what the
  output still holds and its latency). The video thread decodes each frame just in time
  and shows it when the clock reaches it.
- **Settings** live in `~/Library/Application Support/haze/` (macOS),
  `%APPDATA%\haze\` (Windows) or `~/.config/haze/` (Linux): `settings.conf`,
  `sources.json`, `marks.json`, `progress.json`, `reminders.json`, `recordings.json`. The log is `~/Library/Logs/haze/haze.log` on macOS.
- `haze probe <url> [seconds] [from]` plays a stream (a recording from `from` seconds in) without the window and reports what it is
  and how it plays, with its subtitles if it has any (`HAZE_LOG=trace` adds ffmpeg's
  own messages);
  `HAZE_NO_HWACCEL=1` decodes in software.

## Support

haze is free and stays free, with no ads and no tracking. If it makes your evenings
better, you can buy me a coffee on [Ko-fi](https://ko-fi.com/domknez): it buys time for
new features and fixes. Never expected, always appreciated.

## License

[MIT](LICENSE). Fonts: Manrope, JetBrains Mono, Inter and a Noto Sans Symbols 2 subset,
all under the SIL Open Font License (`assets/fonts/OFL-*.txt`).
