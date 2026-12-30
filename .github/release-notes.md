<div align="center">

<p><img src="https://raw.githubusercontent.com/domknez/haze/main/assets/haze-icon-pack/png/haze-256.png" width="96" alt="haze icon"></p>

![Platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-ff6a3d?style=flat-square&labelColor=0e0e11) [![License: MIT](https://img.shields.io/badge/license-MIT-ff6a3d?style=flat-square&labelColor=0e0e11)](https://github.com/domknez/haze/blob/main/LICENSE) [![Ko-fi](https://img.shields.io/badge/support-Ko--fi-ff6a3d?style=flat-square&labelColor=0e0e11)](https://ko-fi.com/domknez)

[README](https://github.com/domknez/haze#readme) · [Guide](https://github.com/domknez/haze/blob/main/docs/guide.md) · [Changelog](https://github.com/domknez/haze/blob/main/CHANGELOG.md)

</div>

## Download

| Platform | File |
|---|---|
| **macOS** 11+ (Apple Silicon and Intel) | `haze-…-macos.dmg` |
| **Windows** 10/11 (x64) | `haze-…-windows-x64-setup.exe` (installer) or `haze-…-windows-x64.zip` (no installing) |
| **Linux** x86_64 | `haze-…-linux-x86_64.tar.gz` |
| **Linux** ARM64 | `haze-…-linux-aarch64.tar.gz` |

The other files are for haze's updater. `SHA256SUMS.txt` lists checksums of every file.

Bring your own playlist (M3U) or provider login (Xtream Codes), or start with the free
channels. If you already have haze, it installs new versions itself.

## Install

<details>
<summary><b>macOS</b>: allow the first launch</summary>

Open the DMG and drag haze to Applications. haze isn't notarized by Apple yet, so the first launch is blocked: open it once, then go to **System Settings → Privacy & Security** and click **Open Anyway**. ffmpeg is built in.

</details>

<details>
<summary><b>Windows</b>: the installer, and SmartScreen</summary>

Run the installer. It installs haze for you alone, no administrator needed; run it again to update or uninstall. It isn't signed yet: if SmartScreen says "Windows protected your PC", click **More info → Run anyway**. Without installing: unzip and run `haze.exe`, keeping the DLLs beside it (ffmpeg, LGPL builds from [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds)).

</details>

<details>
<summary><b>Linux</b>: libraries and menu entry</summary>

Unpack and run `./haze`. It uses the system's ffmpeg libraries, built against Ubuntu 24.04's (ffmpeg 6.1), plus ALSA and D-Bus. On Debian/Ubuntu:

```sh
sudo apt install libavcodec60 libavformat60 libswscale7 libswresample4 libasound2t64 libdbus-1-3
```

On other distributions build it from source (see the [README](https://github.com/domknez/haze#build)). For a menu entry, copy `haze` to `~/.local/bin`, `haze.desktop` to `~/.local/share/applications` and `haze.png` to `~/.local/share/icons`.

</details>

haze is free, with no ads and no tracking. If you'd like to support it: [Ko-fi](https://ko-fi.com/domknez).
