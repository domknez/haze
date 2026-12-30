<div align="center">

<img src="../assets/haze-icon-pack/png/haze-128.png" width="96" alt="haze icon">

# Using haze

Everything haze does, in detail. To install it, see the [README](../README.md#install).
To build it or work on it, see [Build](../README.md#build).

**Start:** [Sources](#sources)

**Watching:** [Channels](#channels) · [Guide and catch-up](#guide-and-catch-up) · [Movies and series](#movies-and-series) · [Watching](#watching) · [Recording](#recording)

**More:** [Listening anywhere](#listening-anywhere) · [The app](#the-app) · [On a Mac](#on-a-mac) · [Light on the machine](#light-on-the-machine)<br>
[Settings](#settings) · [Privacy](#privacy) · [Shortcuts](#shortcuts)

</div>

## Sources

Add as many as you like and switch between them from the top bar. Each is checked
(its channels loaded) before it's saved.

| | |
|---|---|
| **M3U link** | a playlist URL (`.m3u` / `.m3u8`), with the guide it names (`url-tvg`) or one you give. An Xtream panel's link (`…/get.php?username=…&password=…`) signs in to the panel instead, for posters, ratings, plots and seasons, and its password moves to the keychain |
| **M3U file** | a playlist on disk, or drop the file on the window |
| **Xtream Codes** | server, user name and password: live channels, the guide, the archive, movies and series from one login. Account status and expiry are in the source menu |
| **Free TV** | free-to-air channels to start with, from the lists the [Free-TV](https://github.com/Free-TV/IPTV) project keeps: only channels their broadcasters offer free to everyone, nothing paid. By country (yours first, from the computer's region or time zone) or by topic (news, documentaries, music). Also on the first screen, as *Try free channels*. Some only play in their own country, and most have no guide |

Playlists that carry a video library too are sorted out on their own: movies go to
*Movies*, episodes are gathered into series and seasons under *Series*, and only the
channels stay in the channel list. Xtream panels' `m3u_plus` links say what each entry
is (`…/movie/…`, `…/series/…`). In other playlists a group goes where most of it looks
like it belongs: episode tags (`S1 E2`, `1x02`, `Season 1 Episode 2`) make it series,
years (`Dune (2021)`) and video files make it movies. Where that guesses wrong,
right-click the group: *Show as channels / movies / series*, remembered for the source.

Passwords are kept in the OS keychain (macOS Keychain, Windows Credential Manager,
Secret Service), never in the settings files.

**Move to another computer** (Settings → Sources, *Export* / *Import*): sources,
favourites, progress, reminders and settings in one file, without passwords.

## Channels

- **Channel list:** logos, numbers, what's on now and how far along it is. Groups,
  search, **favourites** (right-click a channel, or the star. Drag them into the order
  you like, or move them from their right-click menu) and **recently watched**
- **Hidden groups:** right-click a group you never watch to hide it from lists, search
  and zapping, behind a PIN if you like (Settings → Hidden groups)
- **Zapping:** ↑ ↓ (or Page Up / Down) through the list on screen. The last channel
  comes back on the next start
- **Channel numbers,** as on a TV remote: type one (0–9) and its channel plays a
  moment later, or at once with Enter. Backspace takes a digit back, or with none
  typed goes back to the channel watched before. A playlist without numbers gets them
  in its order. Channels in hidden groups can't be dialled while they're hidden
- **Live channels reconnect** by themselves when the provider drops the stream

## Guide and catch-up

- **Guide:** XMLTV (gzipped or not, read as a stream so huge provider guides stay
  light), the programme on now with its progress and a strip of what's next
- **Full guide** (G): the channels of any group, or the favourites, against the time,
  half a day back and a day ahead, to play a channel or a programme from the archive
- **Search the guide** (⌘F while it's open) for a programme by name on every channel
- **Reminders:** click a programme still to come, and a minute before it starts a
  notice offers to watch it. The bell in the guide lists those set
- **Record from the guide:** right-click a programme on now or still to come (see
  [Recording](#recording))
- **Guide times** (Settings → Sources): when a guide is in the wrong time zone and
  programmes start early or late, move it in half hours. It moves at once, catch-up and
  reminders with it. A playlist's own `tvg-shift` (for the whole list or a channel) is
  taken as it says
- **Catch-up:** watch a programme that already aired from the strip, or the one on now
  *from the start*: Xtream archives, and M3U `catchup` (`default`, `append`, `shift`,
  `flussonic`, with `catchup-source` templates)

## Movies and series

- The provider's video library by category, with posters. Open a series for its
  episodes in season order, and the next one starts when an episode ends
- Movies and episodes **carry on where you left them**, with a bar for how much of each
  you've seen and a tick on the ones you finished
- **Continue watching** among the categories gathers the movies and series you're in the
  middle of. Picking a series there plays its episode you were on
- Seek bar, ← → to skip 10 seconds

<p>
  <img src="../assets/screenshots/movies.png" width="49%" alt="The movie library by category">
  <img src="../assets/screenshots/series.png" width="49%" alt="Series in the light theme">
</p>

## Watching

- **Cinema look:** the picture fills the window. The top bar, the channel list and the
  bottom panel float over it as glass and fade out when the pointer is still. Dark and
  light themes (or follow the system)
- **Timeshift:** a live channel is kept on disk as it plays (the last hour of it, in
  the temporary folder), so Space pauses it and it carries on where it paused. ← → go
  back and forth 10 seconds, and a click on the programme's bar goes back to that
  moment. How far behind live it plays shows by the title. *Go live* (or End) catches
  up. Changing channels lets it go
- **Speed** (< >, or the button by the controls): films, episodes, recordings and
  archive programmes at 0.75× to 2×, voices at their own pitch
- **Audio tracks and subtitles:** pick the language when a channel has several.
  Subtitles from the stream, text (SubRip, ASS, WebVTT, MP4 text) or pictures (DVB,
  Blu-ray PGS, DVD), or drop an `.srt` on the window (UTF-8 or Windows-1250). Teletext
  subtitles aren't shown
- **Multiview:** up to four live channels at once (the button on a channel in the list
  while another plays, ⌘-click / Ctrl+click, or right-click, *Watch alongside*). A
  click on one gives it the sound, a double-click watches it alone. Side by side, or
  picture in picture: the one with the sound big and the others small in its corner
  (V, or the button by the mini player's, switches). Each channel is a stream of its
  own: haze keeps to what the provider allows
- **Mini player** (P): the picture alone in a small window that stays above the others.
  Drag it anywhere. P, Esc or a double-click bring the full window back
- **Fill the window** (Z): the picture covers the window, its edges cut, instead of
  black bars. A sets the shape (16:9, 4:3) of a stream that has it wrong
- **Full screen:** F or a double-click on the picture
- **Stream info** (I): the picture (codec, size, frame rate, interlaced or not),
  whether it's decoded on the GPU or the CPU, the sound, how the stream comes and its
  bitrate as measured, frames shown and dropped, and where the sound plays: to tell a
  weak stream from a weak connection or a busy computer
- **Save the picture** (S): a still of what plays, as a PNG in Pictures
- **Night mode** (N, or the sound button): loud scenes come down and speech comes up,
  so nothing startles at a volume where voices are still clear
- **Sleep timer** (the moon by the volume): playing stops in 15 minutes to an hour and
  a half, or when the programme on ends, the sound fading out first

## Recording

- **The channel playing** (R, or the dot by the channel buttons): pick a folder (the
  one used last comes up first) and the live channel goes into a Matroska file there,
  named after it and the time, as it comes: nothing encoded again and no second
  connection to the provider
- R, the square or the red *REC* badge in the corner stops it, and so does picking
  another channel. When the provider drops the stream, the recording carries on in a
  new file once it's back
- **Programmes from the guide** (right-click one on now or still to come, *Record*) are
  recorded in the background on a connection of their own, whatever plays meanwhile,
  from a minute before they start to two minutes after they end. When the provider
  allows no more streams at once, watching stops for the recording
- The dot in the guide lists them. The computer doesn't sleep while one is recorded
- Settings → Recording picks the folder. haze has to be running to record

## Listening anywhere

- **AirPlay 2 and AirPlay 1** output: automatic discovery and a *Play sound on* picker
  showing each speaker's model: HomePod, Sonos, Apple TV, AirPort Express,
  shairport-sync and most AirPlay speakers
- **Lip sync on a speaker:** an AirPlay speaker plays sound about two seconds after it
  gets it. haze shows each frame when the speaker plays its sound, so picture and sound
  stay together. If lips still move before the sound, delay the picture more (]),
  after it, less ([). The delay is kept for each output (Settings → Picture, or the
  *Play sound on* picker)
- **The speaker's buttons work** (volume, play/pause, next/previous channel), and so
  do media keys and the system's Now Playing controls
- **Phone remote** (Settings → Phone remote): scan the QR code and change channels,
  pause and set the volume from a phone on the same Wi-Fi. Only the home network, and
  only with the key in the link

## The app

- **Always fresh:** the channels and the guide load again in the background every six
  hours (⌘R, or Refresh now in the source menu, does it at once), without stopping
  what plays
- **The display stays on** while a picture plays, on macOS, Windows and the Linux
  desktops (KDE, GNOME, Xfce and others that let apps keep the screen from blanking)
- **Updates** install themselves (see the [README](../README.md#updates))
- **About** (Settings → About): haze's version, updates, *Support haze* (Ko-fi), links
  to the website, the source code, this version's release notes, issues and the
  license, and the log file

### On a Mac

- **Menus at the top of the screen** (File, Edit, View, Playback, Window, Help), and a
  **Dock menu** with play/pause, next and previous channel, back to live and mute
- **Closing the window** (the red button or ⌘W) stops what plays, and haze stays in the
  Dock with its sources and guide loaded. The Dock icon or ⌘N brings it back, ⌘Q quits.
  A recording of the channel that played is finished, and programmes recorded from the
  guide go on
- The window opens where it was, as big as it was
- **Open With haze** in Finder (or a playlist dropped on the Dock icon) opens the form to
  add an M3U playlist as a source
- **VoiceOver** reads and works the controls. With *Reduce motion* on, nothing slides or
  fades

## Light on the machine

- Decoding on the GPU (VideoToolbox on macOS, D3D11 on Windows, VA-API on Linux), with
  software decoding as the fallback
- Pictures go to the screen as YUV and are turned into colour by a shader: a third of
  the memory traffic of RGB, no colour conversion on the CPU
- HLS playlists open their best quality directly instead of probing every quality
- Packets wait compressed, not decoded, while the picture waits for a speaker
- Logos are shrunk to the size they're shown at and kept within a small budget

## Settings

⌘, (Ctrl+, on Windows and Linux) opens them, Esc closes them.

| Page | What's there |
|---|---|
| **Appearance** | theme (dark, light or the system's) |
| **Picture** | fill the window, the shape of the picture, night mode, the picture delay for the output in use |
| **Recording** | the folder recordings go to |
| **Sources** | your sources, *Export* / *Import*, refreshing the channels and guide, guide times, the Xtream account |
| **Hidden groups** | showing hidden groups, and the PIN |
| **Keyboard** | the shortcuts |
| **Phone remote** | turning it on, and the QR code |
| **About** | version and updates, support, links, the log file |

### Where haze keeps things

Settings live in `~/Library/Application Support/haze/` (macOS), `%APPDATA%\haze\`
(Windows) or `~/.config/haze/` (Linux): `settings.conf`, `sources.json`, `marks.json`,
`progress.json`, `reminders.json`, `recordings.json`. The log is
`~/Library/Logs/haze/haze.log` on macOS (Settings → About → Log file shows it on every
system).

## Privacy

haze collects nothing: no usage data, no crash reports, no identifiers, no account.
It only talks to

- the sources you add (playlists, Xtream panels, guides, channel logos) and the
  AirPlay speakers you pick
- GitHub, for the Free TV lists when you browse them, and to look for a new release
  (Settings → About: with *Update automatically* off it only asks when you press
  *Check now*)

Your settings, sources and recordings stay on your computer. Xtream passwords are kept
in the system keychain.

## Shortcuts

| | macOS | Windows and Linux |
|---|---|---|
| Pause / play | <kbd>Space</kbd> | <kbd>Space</kbd> |
| Previous / next channel | <kbd>↑</kbd> / <kbd>↓</kbd> (or <kbd>Page Up</kbd> / <kbd>Page Down</kbd>) | <kbd>↑</kbd> / <kbd>↓</kbd> (or <kbd>Page Up</kbd> / <kbd>Page Down</kbd>) |
| Back / ahead 10 seconds | <kbd>←</kbd> / <kbd>→</kbd> | <kbd>←</kbd> / <kbd>→</kbd> |
| Back to live | <kbd>End</kbd> | <kbd>End</kbd> |
| A channel by its number (<kbd>Enter</kbd> plays it at once) | <kbd>0</kbd> to <kbd>9</kbd> | <kbd>0</kbd> to <kbd>9</kbd> |
| The channel watched before (or a digit back while typing a number) | <kbd>Backspace</kbd> | <kbd>Backspace</kbd> |
| Slower / faster | <kbd><</kbd> / <kbd>></kbd> | <kbd><</kbd> / <kbd>></kbd> |
| Mute | <kbd>M</kbd> | <kbd>M</kbd> |
| Night mode | <kbd>N</kbd> | <kbd>N</kbd> |
| Picture earlier / later | <kbd>[</kbd> / <kbd>]</kbd> | <kbd>[</kbd> / <kbd>]</kbd> |
| Record / stop recording | <kbd>R</kbd> | <kbd>R</kbd> |
| Full screen | <kbd>F</kbd> | <kbd>F</kbd> |
| Mini player | <kbd>P</kbd> | <kbd>P</kbd> |
| Fill the window | <kbd>Z</kbd> | <kbd>Z</kbd> |
| Picture shape | <kbd>A</kbd> | <kbd>A</kbd> |
| Save the picture | <kbd>S</kbd> | <kbd>S</kbd> |
| Multiview: picture in picture / side by side | <kbd>V</kbd> | <kbd>V</kbd> |
| Stream info | <kbd>I</kbd> | <kbd>I</kbd> |
| Channel list | <kbd>L</kbd> or <kbd>⌘</kbd> <kbd>L</kbd> | <kbd>L</kbd> or <kbd>Ctrl</kbd> <kbd>L</kbd> |
| Guide | <kbd>G</kbd> | <kbd>G</kbd> |
| Search (the guide too, while it's open) | <kbd>⌘</kbd> <kbd>F</kbd> | <kbd>Ctrl</kbd> <kbd>F</kbd> |
| Live, Favorites, Recent, Movies, Series | <kbd>⌘</kbd> <kbd>1</kbd> to <kbd>5</kbd> | <kbd>Ctrl</kbd> <kbd>1</kbd> to <kbd>5</kbd> |
| Refresh the channels and guide | <kbd>⌘</kbd> <kbd>R</kbd> | <kbd>Ctrl</kbd> <kbd>R</kbd> |
| Settings | <kbd>⌘</kbd> <kbd>,</kbd> | <kbd>Ctrl</kbd> <kbd>,</kbd> |
| Full screen (macOS menu) | <kbd>⌃</kbd> <kbd>⌘</kbd> <kbd>F</kbd> | |
| Close the window / bring it back | <kbd>⌘</kbd> <kbd>W</kbd> / <kbd>⌘</kbd> <kbd>N</kbd> | |
| Minimize | <kbd>⌘</kbd> <kbd>M</kbd> | |
| Close what's on top (a number being typed, a menu, settings, the guide, the mini player, full screen) | <kbd>Esc</kbd> | <kbd>Esc</kbd> |

With the mouse:

- Double-click the picture: full screen.
- ⌘-click (Ctrl+click) a channel: watch it alongside the one playing (multiview).
- Right-click a channel: favourite, *Watch alongside*, moving a favourite.
- Right-click a group: hide it, or *Show as channels / movies / series*.
- Right-click a programme in the guide on now or still to come: *Record*. Click one
  still to come: a reminder.
- Drop a playlist file on the window to add it, or an `.srt` / `.vtt` for subtitles.
