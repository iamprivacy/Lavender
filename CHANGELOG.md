# Changelog

All notable user-facing changes to Lavender are documented here, newest first.
Each release section becomes the GitHub Release notes for that version, so keep
bullets short, objective, and written for end users.

Format per release: `## vX.Y.Z (YYYY-MM-DD)`, then the star-and-donate banner
(the `BANNER` block in `.github/scripts/release_manifest.py`, copied exactly),
then an optional short paragraph, then any of the subheadings **Added**,
**Changed**, **Fixed**, **Removed**, each a bullet list, always in that order (a
test enforces both). Section headings and their bullets carry a leading emoji
accent (for example ✨ Added, 🔧 Changed, 🐛 Fixed). Changes land under
**Unreleased** as they are made; cutting a release renames that section to the
new version. Before the cut, read `git log --oneline <last tag>..HEAD` against
the bullets so nothing user-visible is missing, and fold anything fixed within
the same cycle into the bullet it fixes rather than giving it one of its own.

A bullet is written on one line, however long it runs. GitHub renders a Release
body with every newline turned into a line break, so a bullet wrapped across
source lines arrives on the Releases page broken mid-sentence, one ragged
fragment per source line. A test enforces it.

A bullet that closes a reported issue names it in full and links to it:
`([issue #11](https://github.com/iamprivacy/Lavender/issues/11))`, never a bare
`(#11)`. These notes are read outside the repo, where a bare number is neither
a link nor obviously an issue. A test enforces it.

## 🗂️ v0.1.7 (2026-12-17)

<p align="center">
  <strong>💜 If you enjoy Lavender, a star on this repo goes a long way, and if you'd like to help me afford to keep developing it, consider donating.</strong>
</p>

<p align="center">
  <a href="https://www.buymeacoffee.com/iamprivacy"><img src="https://img.shields.io/badge/-Buy%20me%20a%20coffee-ffdd00?style=flat&logo=buy-me-a-coffee&logoColor=black" alt="Buy Me a Coffee"></a>
</p>

### ✨ Added

- 🎤 lrc.red is a new optional extra lyrics source, asked after Apple Music: word-synced lyrics for many songs, and with unsynced lyrics accepted, words for some songs no other source has. Off by default; turn it on in Settings, under Lyrics source, Extra sources ([issue #1](https://github.com/iamprivacy/Lavender/issues/1)).

### 🔧 Changed

- ⏱️ With unsynced lyrics accepted, unsynced lyrics from one extra source are used only when no source after it has the song synced, so QQ Music's synced lyrics now win over NetEase's unsynced ones.

## 🗂️ v0.1.6 (2026-12-10)

<p align="center">
  <strong>💜 If you enjoy Lavender, a star on this repo goes a long way, and if you'd like to help me afford to keep developing it, consider donating.</strong>
</p>

<p align="center">
  <a href="https://www.buymeacoffee.com/iamprivacy"><img src="https://img.shields.io/badge/-Buy%20me%20a%20coffee-ffdd00?style=flat&logo=buy-me-a-coffee&logoColor=black" alt="Buy Me a Coffee"></a>
</p>

### ✨ Added

- 🔄 Optional: Lavender can refresh your library each time it opens, so new, changed and removed files show up on their own. Turn it on in Settings, under Lyrics source, Library.

### 🐛 Fixed

- 🌊 Waves: right after an update, lookups no longer fall back to default settings before Lavender has been opened once.
- 🌊 Waves: every answer comes within 20 seconds, tracks without an album tag are looked up, and a bad request no longer stops the helper.
- 🧱 A mass download or export no longer hangs when one track fails; that track is logged as an error and the run goes on.

## 🗂️ v0.1.5 (2026-11-26)

<p align="center">
  <strong>💜 If you enjoy Lavender, a star on this repo goes a long way, and if you'd like to help me afford to keep developing it, consider donating.</strong>
</p>

<p align="center">
  <a href="https://www.buymeacoffee.com/iamprivacy"><img src="https://img.shields.io/badge/-Buy%20me%20a%20coffee-ffdd00?style=flat&logo=buy-me-a-coffee&logoColor=black" alt="Buy Me a Coffee"></a>
</p>

### ✨ Added

- 🌊 The [Waves](https://getwaves.dev) music app can ask an installed Lavender for lyrics while it downloads, so your Lavender settings (local database, tolerant matching, extra sources) pick them. Lavender opens no window for this, changes nothing in your library, and answers whether or not its own window is open.

## 🗂️ v0.1.4 (2026-11-22)

<p align="center">
  <strong>💜 If you enjoy Lavender, a star on this repo goes a long way, and if you'd like to help me afford to keep developing it, consider donating.</strong>
</p>

<p align="center">
  <a href="https://www.buymeacoffee.com/iamprivacy"><img src="https://img.shields.io/badge/-Buy%20me%20a%20coffee-ffdd00?style=flat&logo=buy-me-a-coffee&logoColor=black" alt="Buy Me a Coffee"></a>
</p>

💡 To fix lyrics saved by earlier versions, turn on **Let repairs replace damaged lyrics with a different text** under Settings > Repairs, then run **Download all lyrics** over your whole library with **Upgrade to the best match** on (local database only). Be aware that with that setting on, lyrics you edited yourself can be replaced by a version found elsewhere if they have credit lines or bad timing, so leave it off to keep your edits.

### ✨ Added

- ⏱️ A setting under Extra sources keeps the words of badly timed lyrics as plain lyrics (on by default) or skips them.
- 🛠️ Repairs settings let Upgrade replace damaged lyrics with a different text (off by default, as it can undo your edits) and keep word-synced lyrics word-synced when it does (on).

### 🐛 Fixed

- 🎤 Extra-source lyrics no longer start with credit lines such as 作词, which could leave a player stuck on the first line.
- 🚫 Words blanked out as **** count as censored, so uncensored lyrics are preferred.
- ⏱️ Badly timed extra-source lyrics are saved as plain text, and only when no source has better.
- 🔁 With the local database, when LRCLIB only has plain lyrics, the extra sources you turned on are asked for synced ones in the same download.
- 🧭 A local match whose timing stops too early or runs past the song gives way to a working copy filed under another album.
- ⬆️ Upgrade no longer swaps in censored, badly timed or different word-synced lyrics, and repairs earlier ones: credit lines are cut with word timing kept, and bad timing is fixed from a copy with the same words.

## 🗂️ v0.1.3 (2026-11-22)

<p align="center">
  <strong>💜 If you enjoy Lavender, a star on this repo goes a long way, and if you'd like to help me afford to keep developing it, consider donating.</strong>
</p>

<p align="center">
  <a href="https://www.buymeacoffee.com/iamprivacy"><img src="https://img.shields.io/badge/-Buy%20me%20a%20coffee-ffdd00?style=flat&logo=buy-me-a-coffee&logoColor=black" alt="Buy Me a Coffee"></a>
</p>

### 🐛 Fixed

- 📤 Export all lyrics survives window reloads, can pause, resume after a restart and retry failed tracks, skips files that already match, and writes word timestamps into .lrc files when that setting is on.
- 💾 Tracks checked by a lookup or Upgrade run are remembered even if Lavender quits right after, so the next run skips them.

## 🗂️ v0.1.2 (2026-11-14)

<p align="center">
  <strong>💜 If you enjoy Lavender, a star on this repo goes a long way, and if you'd like to help me afford to keep developing it, consider donating.</strong>
</p>

<p align="center">
  <a href="https://www.buymeacoffee.com/iamprivacy"><img src="https://img.shields.io/badge/-Buy%20me%20a%20coffee-ffdd00?style=flat&logo=buy-me-a-coffee&logoColor=black" alt="Buy Me a Coffee"></a>
</p>

Lavender now picks better-timed synced lyrics. To bring songs you already downloaded up to date, click **Download all lyrics**, choose **Upgrade to the best match** under "Download lyrics for" and click **Download** (the choice appears when the lyrics source is set to Local database). The first Upgrade run after this update looks at every track again, even ones an earlier run kept, and replaces lyrics only where the database has a better copy; lyrics you edited yourself or got from elsewhere are left alone.

### 🔧 Changed

- 📡 Scanning reads new songs several at a time and opens each file once, skipping cover art and checking for .txt and .lrc lyrics with one look at each folder, so first scans and new music on network shares go noticeably faster.
- 🧭 A saved scan follows its folder to another drive letter or mount path: add the folder from its new place and its songs come back without a rescan.
- ⏱️ Synced lyrics timed unevenly (stamps tapped late, so lines run ahead and behind the singing) now give way to a cleaner copy of the same recording, even one filed under another album; the download log says when the album's own copy was passed over for its timing, and Upgrade to the best match replaces such a copy already saved, forgetting once which tracks earlier Upgrade runs kept so it looks at them again. Uploads of the song now vote once each when Lavender checks which timing the others agree with, and two copies are compared the same way round whichever is read first.

### 🐛 Fixed

- 🚀 Adding a removed folder back from its saved scan is fast again; before, it slowed down sharply with the size of the folder, as every restored song searched all unlinked lyrics. A full rescan is faster for the same reason.
- 🔌 A library folder on a network share or drive that is not connected keeps its songs; before, a scan while it was offline removed them all and the next scan read every file again. Lavender now says which folder it could not reach.
- 📂 When a saved scan of a removed folder cannot be forgotten, Lavender now says so and why; before, Forget did nothing and showed nothing.

## 🗂️ v0.1.1 (2026-11-09)

<p align="center">
  <strong>💜 If you enjoy Lavender, a star on this repo goes a long way, and if you'd like to help me afford to keep developing it, consider donating.</strong>
</p>

<p align="center">
  <a href="https://www.buymeacoffee.com/iamprivacy"><img src="https://img.shields.io/badge/-Buy%20me%20a%20coffee-ffdd00?style=flat&logo=buy-me-a-coffee&logoColor=black" alt="Buy Me a Coffee"></a>
</p>

### ✨ Added

- 📂 Removing a library folder keeps its scan: add the folder back and its tracks return with their lyrics and lookup history without reading every file's tags again, and only files that changed in the meantime are rescanned. The folder chooser lists these saved scans with their track counts, with a button to add one back or forget it.
- 🍺 Macs can install and update Lavender with Homebrew: `brew install --cask iamprivacy/lavender/lavender`.

### 🐛 Fixed

- 🎤 Lyrics stay with their song after a full rescan, or after music is removed and other music added; before, a new track could show the lyrics of a removed one.
- 🐛 Switching to a different library folder and refreshing no longer fails with a long error full of question marks when the old folder held many tracks.

## 🗂️ v0.1.0 (2026-11-07)

<p align="center">
  <strong>💜 If you enjoy Lavender, a star on this repo goes a long way, and if you'd like to help me afford to keep developing it, consider donating.</strong>
</p>

<p align="center">
  <a href="https://www.buymeacoffee.com/iamprivacy"><img src="https://img.shields.io/badge/-Buy%20me%20a%20coffee-ffdd00?style=flat&logo=buy-me-a-coffee&logoColor=black" alt="Buy Me a Coffee"></a>
</p>

First Lavender release, based on LRCGET 2.2.2. Everything LRCGET does is still here; with the lyrics source set to Online LRCLIB and the extra sources off, lyrics are looked up exactly as LRCGET looks them up.

### ✨ Added

- 💾 A Local database lyrics source: point Lavender at a copy of the [LRCLIB database dump](https://lrclib.net/db-dumps) and mass downloads, the per-track lyrics search and My LRCLIB previews run against your own disk, following the LRCLIB server's own matching rules.
- 🔎 Local search uses the search index that ships inside the dump, with the best matches first; a dump without a usable index gets exact title searches and online keyword searches, and Lavender tells you so once.
- 🌐 If not found locally, try online LRCLIB (on by default) asks lrclib.net for the tracks the local database cannot answer; a missing database (an unplugged drive, say) is reported once and picked up again when it is back.
- 🗄️ A database card in Settings shows the file, its size, the number of tracks and lyrics, the dump date and whether a search index is available; the dump is opened read-only and never modified, so it can live on an external drive.
- ⬇️ Check for a newer dump reads LRCLIB's dump listing and downloads the archive over up to 8 connections with live speed and progress; a download can be stopped and resumed later from its partial file, even after closing the app, the finished file is checked against the expected size, and an update never deletes a file it did not download.
- 📦 The `.gz` archive is decompressed in the app with a progress bar (an archive you downloaded yourself works too), even with Settings closed, and your current database stays in use until the new one is downloaded, decompressed and checked.
- 💽 A disk-space check before a download shows how much space the archive and the new database need and warns when the chosen folders do not have it.
- 🎯 Tolerant local matching (on by default) retries a miss while allowing for several artists joined with commas or "&", "(feat. ...)" credits on one side only, version tags such as "(Radio Edit)" or "- Live", explicit badges and the same recording filed under another album; an exact match with plain lyrics only gives way to a synced copy of the same performance filed under another album spelling. Each tolerant match says how it matched in the download log.
- 🧭 A content score decides among rows the metadata rules rank alike, before the length gap: sanity checks on the timed lines (no timing, too few lines, stamps past the end, stopping early, stacked duplicates, a credits line), then how many other uploads of the song agree with the timing, then word sync over line sync. The mass download, the Search Lyrics dialog and Upgrade all rank by it, a local exact match shared by several rows is picked the same way, and a live, acoustic or demo take never outranks a row of the recording the file holds.
- 🥇 The per-track Search Lyrics dialog puts the rows a mass download would accept first, in the download's own order (artist, album, synced over plain, content, closest length), and marks the first one "Best match"; local mode only, the rest of the list stays as it was.
- ⏭️ Skip tracks already not found in this database leaves out the tracks the current dump could not answer on the next mass download; a track counts again after a retag, a newer dump or more lookup options, online misses are asked again after 14 days. The download dialog shows how many tracks were left out.
- ⬆️ A fourth "Download lyrics for" choice, Upgrade to the best match (local mode): plain lyrics get synced ones from the local database, then online LRCLIB and the extra sources you turned on (synced only); synced lyrics are replaced only by a row of the local database that ranks above the row they came from, and lyrics you edited or got elsewhere are kept (lyrics picked from this database in Search Lyrics can be replaced by a higher-ranked row); an `.lrc` already next to the music is never rewritten, and each kept track says why in the download log.
- 🧠 An Upgrade run remembers each track it looked at and kept (with the files it wrote), so the next Upgrade run leaves it out, the way misses are already left out; the track is looked at again when its lyrics, tags, the database, the lookup settings or the export selection change. The popup's checkbox and the settings page count these next to the remembered misses, and Clear empties both.
- 🎹 Mark titles tagged (Instrumental) as instrumental (on by default, local only): a track whose title ends in "(Instrumental)", "[Instrumental Version]" or "- Instrumental", behind an explicit or clean badge too, is marked instrumental without taking lyrics text from the local database, since a dump row with words for an instrumental is a wrong upload.
- 🔞 A "Lyrics edition" setting on the Lyrics source page: uncensored lyrics unless the file's title or album says Clean (the default), always uncensored, or always clean. The local database and the extra sources rank the other edition last, by a "(Clean)" or "[Explicit]" badge, Apple Music's own rating, or words masked with asterisks ("b***h"), and an extra source asks its next candidates when the first answer masks words; Upgrade replaces stored lyrics with masked words by an uncensored text, whoever wrote them. Online LRCLIB answers are passed on as they come.
- 🎵 Optional extra lyrics sources: when LRCLIB has nothing for a track, Lavender can ask the AMLL TTML database, Apple Music, NetEase Cloud Music and QQ Music, in that order, in local and online mode alike (all off by default, held to the same title, length and artist rules); credit lines are dropped and a duet's singer marks are kept. Publishing and flagging always go to LRCLIB.
- 🍎 Apple Music uses your own subscription: you sign in with Apple in a private window inside Lavender, and Lavender keeps only the sign-in token. The API is unofficial and using it is against Apple Music's terms, as the settings page says.
- 🔤 Word-synced lyrics from the AMLL database, Apple Music and NetEase keep a timestamp per word, so the player highlights each word as it is sung, and `.lrc` export can carry the word timestamps (enhanced LRC) when you turn it on.
- 🗃️ A mass download is kept by Lavender itself, not by the page: its queue, counts and log survive a reload of the window and a restart of the app. A run the app was closed on (or crashed on) is shown again as "Download interrupted" with how many tracks are done, and Resume continues with the rest; Discard forgets it.
- ⏸️ The download dialog has Pause and Resume, and the library header shows a paused run; a paused run is kept until it is resumed or discarded, even across a restart.
- 📶 When the lyrics source cannot be reached (the connection dropped, the local database's drive went away), the download waits and tries the same track again, with growing pauses up to a minute, instead of logging every remaining track as not found. The dialog says what it is waiting for.
- 🔁 A finished run with tracks not found offers "Retry not found", which queues those tracks again.
- 💡 With "Automatically export lyrics" off, the download popup says that lyrics stay in Lavender until they are exported, since other music players only see lyrics saved as files next to the music.
- 🌸 A start-up screen shows the Lavender name over falling buds while the library opens.
- 🔄 An in-app update check (off until you turn it on) finds a new Lavender release and installs it only after the release's signed checksum list and the download's hash both match, and only the package that list names for your system.
- 💜 A lavender colour palette, a songbook-and-sprig icon and an app identifier of its own, so Lavender installs side by side with LRCGET with its own settings and library.
- 🔐 Every release ships a `SHA256SUMS` file to verify each download.

### 🔧 Changed

- ✂️ The settings dialog is titled Settings, like the menu entry that opens it, and says things in few, plain words; what each option sends where is still spelled out.
- 📏 Buttons keep their label on one line, every settings button has the same height, and checkboxes no longer shrink beside a long label.
- ℹ️ The About window shows Lavender's own home page, contact and Buy Me a Coffee button, and credits LRCGET as the app Lavender is built on.

### 🐛 Fixed

- 🧯 A mass download no longer loses its progress when the window shows the "try again" page of the browser engine and reloads: the run goes on in the background meanwhile and the dialog picks it up again.
- 📋 The download log no longer repeats or mixes up rows when two tracks share the same title and artist.
