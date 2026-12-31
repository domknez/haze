<div align="center">

<img src="assets/haze-icon-pack/png/haze-256.png" width="128" alt="haze icon">

# haze

**A free and open source, ultra-lightweight desktop IPTV player written in Rust, for M3U
playlists and Xtream Codes logins, with a guide, catch-up and AirPlay 2 sound built in.**

[![CI](https://img.shields.io/github/actions/workflow/status/domknez/haze/ci.yml?branch=main&label=CI&style=flat-square&labelColor=0e0e11)](https://github.com/domknez/haze/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-ff6a3d?style=flat-square&labelColor=0e0e11)](LICENSE)
![Free and open source](https://img.shields.io/badge/free%20%26%20open%20source-yes-ff6a3d?style=flat-square&labelColor=0e0e11)
![Platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-ff6a3d?style=flat-square&labelColor=0e0e11)
[![Ko-fi](https://img.shields.io/badge/support-Ko--fi-ff6a3d?style=flat-square&labelColor=0e0e11)](https://ko-fi.com/domknez)

[Features](#features) · [Install](#install) · [Build](#build) · [Guide][guide] · [Releases](https://github.com/domknez/haze/releases/latest)

<p>
<picture>
  <source media="(prefers-color-scheme: light)" srcset="assets/screenshots/live-light.png">
  <img src="assets/screenshots/live-dark.png" width="100%" alt="haze playing a channel, with the channel list and the guide over the picture">
</picture>
</p>

</div>

The controls float over the picture like haze over a screen, fading away while you
watch.

haze is free software: free to use, study, modify and share under the [MIT license](LICENSE).
No ads, no telemetry, no account with us: bring your own playlist or provider.

A single native process and a binary measured in megabytes, decoding through ffmpeg's
libraries: no browser engine, and no idle CPU. The window only redraws when something on
it changes.

## Features

<table>
<tr>
<td width="50%" valign="top">

**[Sources][sources]**<br>
M3U links and files, Xtream Codes logins and free-to-air channels, as many as you like

</td>
<td width="50%" valign="top">

**[Channels][channels]**<br>
Logos, groups, search, favourites, recently watched, and channel numbers as on a TV remote

</td>
</tr>
<tr>
<td width="50%" valign="top">

**[Guide and catch-up][guide-section]**<br>
The full guide against the time, reminders, programmes from the archive, guide times that can be moved

</td>
<td width="50%" valign="top">

**[Movies and series][library]**<br>
The provider's video library with posters, carrying on where you left off

</td>
</tr>
<tr>
<td width="50%" valign="top">

**[Watching][watching]**<br>
Timeshift, speed, audio tracks and subtitles, multiview, a mini player and stream info

</td>
<td width="50%" valign="top">

**[Recording][recording]**<br>
The channel playing, or programmes from the guide in the background

</td>
</tr>
<tr>
<td width="50%" valign="top">

**[Listening anywhere][anywhere]**<br>
AirPlay 2 and AirPlay 1 with lip sync, media keys and a phone remote

</td>
<td width="50%" valign="top">

**[Light on the machine][light]**<br>
Decoding on the GPU, pictures turned into colour by a shader

</td>
</tr>
</table>

[The guide][guide] describes them all, with [settings][settings], [privacy][privacy]
and [shortcuts][shortcuts].

[guide]: docs/guide.md
[sources]: docs/guide.md#sources
[channels]: docs/guide.md#channels
[guide-section]: docs/guide.md#guide-and-catch-up
[library]: docs/guide.md#movies-and-series
[watching]: docs/guide.md#watching
[recording]: docs/guide.md#recording
[anywhere]: docs/guide.md#listening-anywhere
[light]: docs/guide.md#light-on-the-machine
[settings]: docs/guide.md#settings
[privacy]: docs/guide.md#privacy
[shortcuts]: docs/guide.md#shortcuts

## Install

Download the latest version for your platform from
[Releases](https://github.com/domknez/haze/releases/latest): a DMG for macOS 11+ (Apple
Silicon and Intel, ffmpeg built in), an installer (or a zip) for Windows 10/11, and tarballs for Linux
x86_64 and ARM64. You need an M3U playlist or an Xtream Codes login, or start with the
free channels.

<details>
<summary><b>macOS</b>: allow the first launch</summary>

Open the DMG and drag haze to Applications. Releases aren't notarized by Apple yet, so
the first launch is blocked: open haze once, then click **Open Anyway** under System
Settings → Privacy & Security.

</details>

<details>
<summary><b>Windows</b>: the installer, and SmartScreen</summary>

Run `haze-…-windows-x64-setup.exe`. It installs haze for you alone (no administrator
needed) in `%LOCALAPPDATA%\Programs\haze`, with a Start menu entry and, if you like, one
on the desktop. Uninstall it from Windows' *Installed apps*, or run the installer again;
your settings, sources and recordings stay. On a SmartScreen warning choose **More info →
Run anyway**.

To run haze without installing it, take the zip instead, unzip it and run `haze.exe`.
Keep the DLLs beside it: they are ffmpeg (LGPL builds from
[BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds)).

</details>

<details>
<summary><b>Linux</b>: what it needs</summary>

Unpack and run `./haze`. It uses the system's ffmpeg libraries (built against Ubuntu
24.04's, ffmpeg 6.1), ALSA and D-Bus. On Debian/Ubuntu:

```sh
sudo apt install libavcodec60 libavformat60 libswscale7 libswresample4 libasound2t64 libdbus-1-3
```

On other distributions, [build it](#build). For a menu entry, copy `haze` to
`~/.local/bin`, `haze.desktop` to `~/.local/share/applications` and `haze.png` to
`~/.local/share/icons`.

</details>

### Updates

Later versions install themselves. haze looks for one every few hours (Settings →
About), downloads and verifies it in the background, then offers *Restart to update* in
the top bar. An update left waiting installs when haze quits. On Windows and Linux that
needs haze's folder to be writable by you (e.g. `~/.local/bin`). Otherwise the button
opens the download page.

## Build

haze links against ffmpeg's libraries (libavcodec, libavformat, libswscale,
libswresample) for demuxing and decoding.

```sh
# macOS
brew install ffmpeg pkg-config
# Debian / Ubuntu
sudo apt install libavcodec-dev libavformat-dev libswscale-dev libswresample-dev libavutil-dev \
  libasound2-dev libdbus-1-dev pkg-config clang
```

Then, on every system:

```sh
cargo build --release
./target/release/haze
```

For a binary with ffmpeg linked in (as the macOS release is), build the small static
ffmpeg first: `scripts/build-ffmpeg.sh target/ffmpeg`, then
`PKG_CONFIG_PATH=target/ffmpeg/lib/pkgconfig cargo build --release --features static-ffmpeg`.
`scripts/bundle-macos.sh` builds the universal `haze.app` and DMG.

### Releases

- **Merging a pull request into `main` releases it.** The Auto release workflow bumps
  the minor version, moves the CHANGELOG's *Unreleased* notes under it (or uses the PR
  title), commits, and tags. The tag starts the Release workflow. PR labels:
  `release:patch`, `release:major`, or `no-release` to merge without releasing.
- **`main` takes changes only through pull requests.** To release by hand:
  `scripts/bump-version.py minor` (or `patch`, `major`, `0.5.0`) on a branch, merge it
  with `no-release`, then `git tag v<version> && git push origin v<version>`.

The Release workflow builds every platform, signs `SHA256SUMS.txt` with the
`UPDATE_SIGNING_KEY` secret (made once with `scripts/make-signing-key.sh`: the
self-updater installs only what that key signed) and publishes the GitHub Release. Run it
by hand from the Actions tab for a dry run that publishes nothing. Adding the Apple
secrets listed in `.github/workflows/release.yml` makes it sign with a Developer ID and
notarize.

## Troubleshooting

`HAZE_LOG=debug` (or `info`, `trace`) prints diagnostics to the terminal. `trace` adds
ffmpeg's own messages. The log file is in Settings → About.

`HAZE_NO_HWACCEL=1` decodes in software, to tell a GPU decoding problem from a stream
problem.

`haze probe <url> [seconds] [from]` plays a stream (a recording from `from` seconds in)
without the window and reports what it is and how it plays, with its subtitles if it has
any.

## Project structure

<details>
<summary>What's in <code>src/</code></summary>

```
src/
├── iptv/      playlists (m3u), provider logins (xtream), guides (xmltv), HTTP, time
├── library/   sources, catch-up URLs, favourites, recents, progress, reminders and
│              recordings to be made
├── media/     playback: demux → audio (drives the clock) and video (waits for it),
│              recording what's read, and recording in the background
├── output/    local sound card and AirPlay 1/2
├── ui/        egui: the stage, glass panels, menus, the add-source dialog, GPU video
├── install.rs installing and uninstalling on Windows
└── setup.rs   the Windows installer, a program of its own (haze-setup), since haze.exe
               needs ffmpeg's DLLs
```

</details>

- **One clock, set by the sound.** The audio thread feeds the output as fast as it
  takes it and works out which moment is being *heard* (what was written, minus what the
  output still holds and its latency). The video thread decodes each frame just in time
  and shows it when the clock reaches it.
- `cargo test` covers playlists, guides and provider logins, playback and recording,
  the AirPlay protocol and much of the app's own logic.

## Support

haze is free and stays free, with no ads and no tracking. If it makes your evenings
better, you can buy me a coffee on [Ko-fi](https://ko-fi.com/domknez): it buys time for
new features and fixes. Never expected, always appreciated.

## Maintainer and contributors

<div align="center">

<a href="https://github.com/domknez"><img src="https://images.weserv.nl/?url=avatars.githubusercontent.com/domknez&w=192&h=192&fit=cover&mask=circle&output=png" width="96" alt="Domagoj Knez" title="Domagoj Knez"></a><br>
[![Maintainer: Domagoj Knez](https://img.shields.io/badge/maintainer-Domagoj%20Knez-ff6a3d?style=flat-square&labelColor=0e0e11)](https://github.com/domknez)

<p>
<!-- contributors:start (scripts/bump-version.py rewrites these at each release) -->
<!-- contributors:end -->
<a href="https://github.com/domknez/haze/graphs/contributors"><img src="https://img.shields.io/badge/contributors-see%20all-ff6a3d?style=flat-square&labelColor=0e0e11" alt="Contributors: see all"></a>
</p>

</div>

## Credits

- Typefaces, all under the SIL Open Font License (`assets/fonts/OFL-*.txt`): Manrope,
  JetBrains Mono, Inter and a Noto Sans Symbols 2 subset.
- Built with [egui](https://github.com/emilk/egui), [ffmpeg](https://ffmpeg.org) through
  [ffmpeg-next](https://github.com/zmwangx/rust-ffmpeg),
  [cpal](https://github.com/RustAudio/cpal) and
  [souvlaki](https://github.com/Sinono3/souvlaki).
- The free channels come from the lists the [Free-TV](https://github.com/Free-TV/IPTV)
  project keeps.
- Screenshots use a made-up demo playlist. The picture is
  [Big Buck Bunny](https://peach.blender.org/) (© Blender Foundation, CC BY 3.0).

## License

haze is free and open source software, released under the [MIT license](LICENSE).
Contributions are welcome.

## Disclaimer

> [!NOTE]
> haze is a player: it comes with no channels of its own, besides links to the
> free-to-air lists Free-TV keeps. You bring the playlists and provider logins, and you
> are responsible for having the right to watch what they carry.
