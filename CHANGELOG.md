# Changelog

## Unreleased

## 0.1.26 (2026-12-31)

- Windows: an installer, `haze-…-windows-x64-setup.exe`. It installs haze for the
  current user, with a Start menu entry, an optional desktop shortcut and an entry in
  Windows' list of installed apps, and offers to update or uninstall a haze that's
  there. Uninstalling keeps settings, sources, logins and recordings. The zip stays,
  for a copy that needs no installing

## 0.1.25 (2026-12-31)

- macOS: menus at the top of the screen: haze (About, Settings, Check for Updates),
  File, Edit, View, Playback, Window and Help, and a Dock menu with play/pause, next
  and previous channel, back to live and mute. `⌃⌘F` makes the window full screen,
  `⌘M` minimizes it
- macOS: the red button (and `⌘W`) closes the window and stops what plays, and haze
  stays in the Dock with its sources and guide loaded, as Mac video players do; the
  Dock icon (or `⌘N`) brings the window back, `⌘Q` quits. A recording of the channel
  that played is finished; programmes recorded from the guide go on
- macOS: the window opens where it was and as big as it was, and the Dock icon is
  sharp at any size
- macOS: M3U playlists open with haze from Finder (*Open With*, or dropped on the Dock
  icon): the source form opens on them
- macOS: VoiceOver reads and works haze's controls: buttons, channels, groups, menus,
  settings, and the volume and position, which it moves in steps. With *Reduce motion*
  on in System Settings, nothing slides or fades
- Fixed: `⌘1` to `⌘5` did nothing on a French keyboard, where those keys type other
  characters. They now pick their tab on such layouts too (Ctrl on Windows and Linux)

## 0.1.24 (2026-12-24)

- Guide times (Settings → Sources): move a source's guide in half hours when its
  programmes start early or late; catch-up and reminders follow. A playlist's own
  `tvg-shift` (for the whole list or a channel) is used
- Stream info (I): codec, size, frame rate and whether the picture is interlaced;
  GPU or CPU decoding; the sound; the stream's format and measured bitrate; frames
  shown and dropped; where the sound plays

## 0.1.23 (2026-12-24)

- Channel numbers as on a TV remote: type one and its channel plays a moment later
  (or at once with Enter), the number and the channel's name showing meanwhile;
  Backspace goes back to the channel watched before. Playlists without numbers get
  them in their order

## 0.1.22 (2026-12-23)

- Settings → *About* (was *Updates*) shows haze's logo and version, updates, and
  links to the website, the source code, this version's release notes, issues and
  the license, and the log file
- *Support haze* in Settings → *About* and the README: a tip on Ko-fi, if you like
- *Download*, for an update haze can't install itself, opens the release page;
  it did nothing before

## 0.1.21 (2026-12-15)

- Phone remote (Settings → Phone remote): haze serves a small page on the home
  network, opened by scanning a QR code, for changing channels (with search and
  favourites), pausing, seeking, going live, the volume and mute. Only devices on
  the local network with the link's key get in; New link retires an old one.
  Hidden groups stay off the phone

## 0.1.20 (2026-12-15)

- Move to another computer (Settings → Sources): Export writes the sources,
  favourites, what was watched, reminders and settings to one file, Import takes
  such a file in, adding to what's there. No passwords in it: Xtream logins ask
  for theirs again

## 0.1.19 (2026-12-15)

- Speed for films, episodes, recordings and archive programmes: 0.75× to 2×, from
  the speed button by the controls or < and >, the voices at their own pitch

## 0.1.18 (2026-12-15)

- Save the picture (S, or the camera by the mini player's button): what shows now
  goes into Pictures as a PNG named after the channel and the time, at the shape
  it shows in

## 0.1.17 (2026-12-15)

- Night mode (N, the sound button, or Settings → Picture): loud scenes are brought
  down and quiet sound, most of all speech, up, for late or low listening; on
  AirPlay speakers too. The sound button is always there now, lit while it's on

## 0.1.16 (2026-12-10)

- Multiview picture in picture: the channel in focus fills the window and the
  others play small in its bottom-right corner; a click on a small one swaps it in,
  with its sound. V, or the button by the mini player's, switches between that and
  side by side, and the choice is remembered
- Multiview is easier to find: while a channel plays, the pointer over another one
  in the list shows a button to watch it alongside, and ⌘-click (Ctrl+click) on a
  channel does the same

## 0.1.15 (2026-12-02)

- Timeshift: a live channel is kept on disk as it plays (its last hour), so it can
  be paused and carried on where it paused, gone back in with ← → or a click on the
  programme's bar, and caught up with by *Go live* (or End); how far behind live it
  plays shows in place of *LIVE*
- Seeking no longer leaves a picture from before the seek on screen for a while

## 0.1.14 (2026-12-01)

- Picture subtitles: DVB subtitles of broadcast channels, Blu-ray (PGS) and DVD ones
  show in the sound and subtitles menu along with text ones, drawn where the
  broadcaster placed them, kept clear of the controls

## 0.1.13 (2026-11-25)

- Record from the guide: right-click a programme on now or still to come, *Record*,
  and it's recorded in the background, on a connection of its own, from a minute
  before it starts to two minutes after it ends, whatever plays meanwhile (watching
  stops if the provider allows no more streams); the dot in the guide lists the
  recordings to come, the *REC* badge stops one under way, and the computer doesn't
  sleep while one is recorded. Settings › Recording picks the folder

## 0.1.12 (2026-11-25)

- Recording: R, or the dot by the channel buttons, asks for a folder and records the
  live channel into a Matroska file there, as it comes (nothing encoded again, no
  second connection to the provider); R, the square or the *REC* badge stops it, as
  does picking another channel, and a stream the provider drops carries on in a new
  file once it's back

## 0.1.11 (2026-11-25)

- Free channels to start with: *Try free channels* on the first screen, or *Free TV*
  in Add source, adds one of the lists the Free-TV project keeps of channels their
  broadcasters offer free to everyone, by country (yours first) or by topic
- Playlists: entries that are a YouTube, Dailymotion or Twitch page rather than a
  stream are left out; channel names lose the notes some lists add (`(720p)`,
  `[Geo-blocked]`, `Ⓖ`), and a channel in several groups (`Culture;Documentary`)
  goes in the first
- DASH streams (`.mpd`) play on macOS too, and those behind a redirect play
  everywhere (ffmpeg looked for their pieces at the address before the redirect)

## 0.1.10 (2026-11-23)

- Settings are a window now, in place of a menu: appearance, the picture, sources,
  hidden groups and the PIN, the keyboard, and updates, each with its own section;
  ⌘, (Ctrl+,) or the gear opens it, Esc or a click beside it closes it

## 0.1.9 (2026-11-23)

- Reminders from the guide: click a programme still to come (or one found by a
  search), and a minute before it starts a notice offers to watch it, even on another
  source; the bell in the guide lists the reminders set

## 0.1.8 (2026-11-19)

- Multiview: up to four live channels at once, from a channel's right-click menu;
  a click gives one the sound, a double-click watches it alone, and no more streams
  open than the provider allows
- Search the guide: a programme by name on every channel, what's on now first, then
  what's still to come and what's in the archive; ⌘F (Ctrl+F) while the guide is open
- Sleep timer, by the volume: playing stops after 15 minutes to an hour and a half,
  or when the programme on ends, the sound fading out over the last half minute
- Continue watching, among the categories of movies and series: what you're in the
  middle of, the latest first; a series picked there plays its episode you were on

## 0.1.7 (2026-11-19)

- The channels and the guide load again in the background every six hours, without
  stopping what plays; ⌘R (Ctrl+R) or Refresh now in the source menu does it at
  once, and the menu says when they were last updated

## 0.1.6 (2026-11-19)

- The display no longer dims or blanks under a playing picture on Windows and Linux
  either

## 0.1.5 (2026-11-19)

- Fill the window: Z (or Settings) lets the picture cover the window, its edges cut,
  instead of black bars, and stays that way
- A sets the picture's shape (16:9 or 4:3) for a stream that has it wrong, until the
  next channel
- ⌘, (Ctrl+, on Windows and Linux) opens the settings
- Menus too long for the window scroll

## 0.1.4 (2026-11-19)

- A mini player: P (or the button beside full screen) keeps the picture alone in a
  small window above the others; P, Esc or a double-click bring the full window back

## 0.1.3 (2026-11-19)

- Updates are signed: haze installs a new version only when its checksums carry the
  signature of the key the releases are made with
- An AirPlay speaker's buttons are taken only from the speaker haze plays on

## 0.1.2 (2026-11-18)

- A movie or an episode carried on from where it was left shows the right position,
  and its place is no longer lost after ten seconds
- Passwords of Xtream logins no longer end up in the log; a keychain that can't be
  read no longer loses the other sources' passwords on the next save
- Zapping waits for the channel before to let go of the provider and the speaker
- A live channel that keeps ending is tried a few times, not over and over
- Sound comes back on this computer's default output after the device in use is
  unplugged
- Settings, sources, favourites and progress are saved whole or not at all; a file
  that can't be read is kept aside instead of being overwritten

## 0.1.1 (2026-11-05)

- Full screen on macOS is really full screen: the menu bar, the title bar and the Dock
  stay away, even with the pointer at the top of the screen. F, Esc or a double-click
  leave it
- The display no longer dims or sleeps under a playing picture on macOS

## 0.1.0 (2026-10-30)

The first version of haze:

- Sources: M3U links and files (or a file dropped on the window) and Xtream Codes
  logins, several at once; passwords in the system keychain
- Live channels with logos, groups, search, favourites (in an order of your own:
  dragged, or moved from their right-click menu) and recently watched; zapping
  with ↑ ↓, the last channel back on the next start, reconnecting when a stream drops
- Hide groups (right-click one): they leave the lists, search and zapping until
  Settings › Show hidden groups, which lasts until haze quits; a PIN can lock them
- Guide (XMLTV) with the programme on now and what's next, the full guide (G) with
  the channels of any group, or the favourites, against the time, and catch-up from the archive (Xtream, and
  M3U `catchup` modes)
- An Xtream panel's playlist link (`get.php`) signs in to the panel's API, for
  posters, ratings, plots and seasons; sources saved as such a link move over on
  their own, favourites included
- Movies and series from the provider's video library, also sorted out of plain
  playlists; the next episode starts on its own
- Movies and episodes carry on where they were left; a bar shows how much of each
  was watched and a tick the ones seen
- Subtitles: text tracks from the stream, or an `.srt` / `.vtt` file dropped on the
  window
- AirPlay 2 and AirPlay 1 output with lip sync, the speaker's buttons, media keys and
  Now Playing; a picture delay per output
- Channel names read cleanly: the raised letters providers tag them with (`ᶠʰᵈ`,
  `ᴴᴰ`) become plain capitals, accents sit on their letters, and `|` no longer looks
  like `I`
- GPU decoding (VideoToolbox, D3D11, VA-API) and YUV drawn by a shader
- Updates itself: new versions download and verify in the background, then
  *Restart to update* shows in the top bar (Settings › Updates; `haze check-update`
  and `haze self-update` from the command line)

