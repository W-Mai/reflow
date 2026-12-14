<h1 align="center">
  <a href="https://benign.host/reflow/"><img src="docs/logo.svg" width="112" alt="Play Reflow online"></a><br>
  Reflow <sub><sup>排练</sup></sub>
</h1>

**[▶ Play online](https://benign.host/reflow/)** · [Download Reflow 0.6.0](https://github.com/W-Mai/reflow/releases/download/v0.6.0/Reflow-0.6.0-Offline.zip) · [Watch 33 seconds](https://benign.host/reflow/preview.mp4) · [Release notes](https://github.com/W-Mai/reflow/releases/tag/v0.6.0) · [简体中文](README.md)

Lay out an interface and listen to it play. A pad starts when the playhead reaches its edge. Its length along the scan sets the note duration. Rotate the scan and a melody can become a chord.

**Try a four-bar remix.** Download [Slipstream.mirx](https://github.com/W-Mai/reflow/releases/download/v0.6.0/Slipstream.mirx) and drop it into the studio. Press **Q** to loop a bar, then draw a new melody across the bottom row. [Quick compose guide](docs/quick-compose.md)

[Five editable drum tracks](https://github.com/W-Mai/reflow/releases/download/v0.6.0/Reflow-0.6.0-Drums.zip) · [Drum medley](https://benign.host/reflow/audio/drums.mp3) · [Original four tracks](https://benign.host/reflow/audio/reflow.mp3) · [14-track soundtrack](https://github.com/W-Mai/reflow/releases/download/v0.6.0/Reflow-0.6.0-Soundtrack.zip) · [Rust SDK](https://github.com/W-Mai/reflow/releases/download/v0.6.0/Reflow-0.6.0-SDK.zip)

<p align="center"><a href="https://crates.io/crates/mirui-reflow/0.6.0"><strong>mirui-reflow 0.6.0</strong></a> · <a href="https://docs.rs/mirui-reflow/0.6.0/reflow/">docs.rs</a> · <a href="examples/first_song.rs">Rust example</a></p>

[Two-bar Rust score](docs/C-to-G.rs) · [Quick start](docs/release-0.6.0.md) · [Rust and MirVM](CRATE.md) · [Portrait layout](docs/studio-phone.png) · [13-second walkthrough](docs/controls.mp4) · [Focus mode](docs/studio-focus.png)

![Four percussion rows in Palm Trick and the five drum studies](docs/drums-en.png)

**Start playing**　[Open the studio](https://benign.host/reflow/) or unzip the offline edition and open `Reflow.html`. Select **EN** and choose **Frame Skip**. Listen for the half-time groove in bar 5 and the break kicking back in at bar 9. Hover or hold a control to see its name. The sun or moon changes the theme. The four corners beside Play open Focus mode. Press **F** to toggle it and **Esc** to return.

**Mirui Community Edition** · **14 instruments** · **14 editable scores** · **English / 简体中文**

## Play and remix

Select **EN** in the header. The language choice is saved locally when browser storage is available. Click the bookshelf icon for **Demos** and pick a track to hear it. Page one holds five drum studies. Tap **1 / 3** for the five scores featuring *Lanterns*, then turn the page again for the original four. The first ten previews are full-song MIRX renders. The last four were recorded in the browser.

| Track | Style | Tempo | Listen for |
| --- | --- | --- | --- |
| [Palm Trick](docs/audio/palm-trick.mp3) | Funk drums | 106 BPM | Ghost notes weave around the backbeat and answer the kick |
| [Frame Skip](docs/audio/frame-skip.mp3) | Jungle | 172 BPM | Half time in the middle, then a return to full speed and a triplet break |
| [Back Alley](docs/audio/back-alley.mp3) | Latin percussion | 116 BPM | A 3–2 clave against a tom line that slips into triplets in bars 5 and 6 |
| [V Seven](docs/audio/v-seven.mp3) | Double kick | 154 BPM | Seven beats grouped 2+2+3 and 3+2+2, with a triplet kick figure from bar 5 |
| [Lionheart](docs/audio/lionheart.mp3) | Lion dance drums | 120 BPM | The two-beat roll accelerates through 10, 12 and 14 strokes, then stops on a single hit |
| [Lanterns](docs/audio/lanterns.mp3) | Chinese folk | 82 BPM | A pentatonic zither melody, an answer in the strings and a sweep into the octave reprise |
| [Sea Mail](docs/audio/sea-mail.mp3) | Bossa nova | 112 BPM | Nylon guitar syncopation over alternating bass notes |
| [Last Train](docs/audio/last-train.mp3) | Swing blues | 126 BPM | A walking bass and twelve bars of piano and guitar in B-flat |
| [Fifth Light](docs/audio/fifth-light.mp3) | Chamber | 118 BPM | A five-beat pulse grouped in three and two |
| [Nightflight](docs/audio/nightflight.mp3) | Synthwave | 124 BPM | Octave bass and electric piano layers, a drum break and a doubled hook |
| [Snowfall](https://benign.host/reflow/audio/snowfall.mp3) | Classical | 102 BPM | A three-beat piano phrase above a descending cello line |
| [Weightless](https://benign.host/reflow/audio/weightless.mp3) | Pop | 94 BPM | Electric piano over nylon-string arpeggios and soft strings |
| [Redline](https://benign.host/reflow/audio/redline.mp3) | Rock | 136 BPM | Overdriven fifths, an upper guitar line and fills in bars 4 and 8 |
| [After Hours](https://benign.host/reflow/audio/after-hours.mp3) | Funk | 108 BPM | A syncopated bass line, ghost notes and offbeat electric piano chords |

Tap the notes or drum kit icon to switch banks, including in multi-select. Drum labels are K for kick, S for snare, H for hi-hat, T1–T4 for toms from high to low, R for rim, C for clap and X for crash.

Each demo spans 8 to 16 bars. Click a number to jump to a bar, or use the controls on the right to copy or remove it. In portrait mode use the arrows beside the bar number to turn pages and **Layout** to copy or remove a bar. A score holds up to 16 bars. Tempo, beat count, gap and scan direction apply to the whole score.

## Fixed and movable Do

Tap **CDE** beside the chord or press **L** to choose Letters, Fixed Do or Movable Do. Choose syllables or numbers. In *Lanterns*, D4 reads **Re4** with Fixed Do and **Do4** with Movable Do set to Song. Tap outside or press **Esc** to close.

- **Fixed Do** keeps Do on C. **Movable Do → Song** uses the piece’s tonic, including in minor keys. Custom scores start with the root of the first bar.
- **Chord** follows the current bar’s root. Pick any of the twelve pitches to pin Do yourself.
- In number mode, `1` is Do in octave 4. Read `1'` an octave higher and `1,` an octave lower. Accidentals come first, as in `#4` and `b3`.

The browser remembers your choice locally. Audio, chords, exports and input stay the same. The top row of **1–8** shortcuts follows the chord scale. The labels underneath show the resulting notes.

## Enter a melody

Choose **New**, then tap the keyboard icon or press **N**. Type `1 3 5 8`. On a G minor bar those degrees play G, Bb, D and G.

- **1–8** enter notes, **0** adds a rest, **-** extends the note one unit, and **Z / X** shift the octave. Tap a pad to overwrite it on the next key, then keep inserting in scan order. **I** toggles insert and overwrite.
- Paste `1155665- | 4433221-` in the keyboard panel. Each barline inserts a new measure and keeps later bars intact. Play with Space or undo the whole paste in one step.
- **V** opens multi-select. Tap or swipe over pads, then choose an instrument. Shift-click to add to an existing selection. **Shift + V** matches the selected instrument. **Cmd/Ctrl + A** selects the current bar. Adjust pitch, gain and mute together. **Esc** returns to Sound.
- Press **B** or tap the dashed rectangle in multi-select, then drag a box in either direction. Hold **Shift** to add to a selection. Drag any selected pad to move the group. Displaced pads fill the vacated slots and slot lengths stay put. An incomplete fit snaps the whole group back.
- **Cmd/Ctrl + C** copies the selection. **Cmd/Ctrl + V** inserts a copy after the target selection. On touch screens, use the two-page and clipboard icons in multi-select. Copies keep absolute pitches, voices, gains, rests, relative weights and selected subgroups, even across bars. Undo each move or paste in one step.
- Drag the six-dot grip to swap sounds. In Layout or Melody, drag anywhere on the pad. Drop in a gap to return it. The timing of each slot stays put.
- Playback loops the active bar in Melody and multi-select. Switch back to Sound to hear the whole score.

[Watch group editing and MIRX import](docs/groups.mp4) · [Watch the 14-second editing walkthrough with sound](docs/editing.mp4)

## Take the same phrase from C to G

[Watch the 17-second walkthrough](docs/chords.mp4) · [Two-bar score](docs/C-to-G.rs)

Use the overlapping pages with a plus sign to fork a bar. Click the chord beside the down arrow or press **H** to choose a root and quality. Each play button loops the current bar. Press **Esc** to cancel.

![Compare the original pitches with the remapped second bar](docs/chords-en.png)

- **Replace** keeps the pitches and uses the new chord for future edits.
- **Remap** keeps scale degrees. C4 E4 G4 becomes G4 B4 D5 over G or G4 Bb4 D5 over G minor.

One undo restores the entire bar. Muted melodic pads follow the change. Drums, timing, gain and pad count stay intact. Notes outside C1–C7 fold by octaves.

## Write your first bar

1. Click the page with a plus sign for **New** to start with C4 on felt piano.
2. Click the two side-by-side squares for **Melody**. The new pad on the right is selected.
3. Tap **E** at four o’clock on its ring to play E4. In portrait mode, tap **+** beside the pitch twice.
4. Click the two stacked squares for **Chord**. A B4 appears below E4.

Press Space to play C4 followed by E4 and B4 together. Click **Scan right** to switch to a downward scan. Now C4 and E4 start together, and B4 joins later.

The chord root sits at the top of the ring. The other chord tones are highlighted. Move clockwise one step per semitone. On smaller pads a dot marks the same position. Each octave adds a petal. Drag vertically to retune or sideways to change volume. The petals open wider as the note gets louder. The curves are notation and the glow represents decay.

Tap a pad to audition it, even when muted. Press M to mute it in the loop. In **Layout**, drag a pad onto another to swap sounds. **Flip group** changes a row to a column or vice versa. **Orbit** rotates the group by one position per bar.

Press **[** or **]** to audition adjacent pads. Drag vertically, use the pitch controls or press Up and Down to move by scale degree. Shift + Up or Down moves by semitone. Left and Right change volume in 5% steps. Space starts or stops playback. Cmd/Ctrl + Z undoes the last edit. Add Shift to redo. A drag counts as one edit. History holds up to 64 edits.

## Files and building

**Rename a song** by tapping the pencil beside its title or pressing **F2**. Enter 1 to 64 characters, then press Enter to confirm or Esc to cancel. Undo works on renames. Your title stays the same across languages and travels with RS and MIRX exports. Library originals stay intact.

**Save** or Cmd/Ctrl + S downloads the full score as an `.rs` file. Drop it back in or choose **Open**. The browser also remembers recent edits when local storage is available.

| Export | How to use it |
| --- | --- |
| **Song RS** | Edit the `reflow::song!` declaration in a text editor. Change the first `Row` to `Column` and drop it back in to hear a chord. |
| **Bar RS** | `bar.rs` opens on its own or compiles as a Rust module. It captures the current orbit order. |
| **Song MIRX** | `song.mirx` includes the entire editable score and one pass from bar 1, regardless of the current selection. |
| **Bar MIRX** | `bar.mirx` captures the selected bar in its current orbit order. |
| **WAV** | Listen to the current bar in a media player or drag it into a DAW. |

Drop an RS or MIRX file into Reflow or choose Open to resume editing chords, muted notes and orbit rules. Undo restores your previous work. RS import reads only the song declaration. Saving normalizes formatting and discards comments. Run `cargo run --locked -- C-to-G.rs full.wav` inside the SDK’s `player` directory to render a complete score.

**To listen or save the full mix**, Alt/Option-drop `song.mirx` and choose **WAV** in the preview. The dry mix sustains notes across bar lines and fades only at the end.

[SDK and integration](CRATE.md) · [Rust bar](tests/fixtures/bar.rs) · [Render to WAV](examples/play_bar/main.rs) · [Compile from RS](examples/compile_bar.rs)

### Use Reflow from crates.io

The package is [`mirui-reflow`](https://crates.io/crates/mirui-reflow/0.6.0). Import it as `reflow`. This example uses `compiler` (which includes MirVM) and `render` to create a WAV without opening a window or audio device.

```sh
cargo new --bin reflow-demo
cd reflow-demo
cargo add mirui-reflow@=0.6.0 --rename reflow --no-default-features --features compiler,render
```

Copy [first_song.rs](examples/first_song.rs) into `src/main.rs` and run `cargo run`. It writes `song.rs`, `song.mirx` and `song.wav` and checks both renderers for identical note timing and PCM output.

```text
2 bars · 6 notes · 108 BPM · 142222 frames · Rust and MirVM match
```

[API reference](https://docs.rs/mirui-reflow/0.6.0/reflow/) · [Features and live Mirui integration](CRATE.md)

### Build the web studio

Use a Rust toolchain supporting the 2024 edition, Python 3 and a POSIX shell.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo test --locked --all-features
./build.sh
```

Open `target/reflow.html`. The file embeds fonts, samples, code and third-party notices.

Run `python3 tools/release.py` to build a static site in `dist/pages/` and the offline edition, soundtrack, preview and SHA-256 checksums in `dist/releases/`. This command only prepares local files.

In a clean checkout, run `python3 tools/sdk.py bar.mirx` to package the crate and a standalone example host under `dist/0.6.0/sdk/`. Pass additional MIRX exports with unique names to include them.

## Credits

The web player blends piano, nylon guitar, electric bass, cello and electric guitar recordings with synthesized zither, electric piano and drums. The recordings come from N. P. Brosowsky’s [tonejs-instruments collection](https://github.com/nbrosowsky/tonejs-instruments), licensed under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/). They were trimmed, mixed to mono, resampled, level-matched and faded. See the [original artists and processing notes](assets/Instruments-CC-BY.txt). The bank is included. To rebuild it, run `python3 tools/pack.py` with NumPy, curl and FFmpeg installed.

Built with the Mirui 0.61.2 community library. Geist and a Noto Sans SC subset provide the interface type. [Licenses](assets).

Reflow source is available under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Recordings and fonts retain their own licenses in [assets](assets).
