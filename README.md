# OpenKeySynth

An open-source, native desktop piano trainer built in Rust with
[Zed's GPUI](https://github.com/zed-industries/gpui) (0.3, DirectX 11 renderer on Windows).
OpenKeySynth is an independent project inspired by
[Synthesia](https://www.synthesiagame.com/) — it is not affiliated with Synthesia LLC and ships no Synthesia code
or assets.

Falling notes, an 88-key on-screen piano, MIDI-file import, a real-time built-in synthesizer, MIDI-keyboard input,
Watch / Practice / Performance modes, scoring with stars, A–B loops, speed control, finger hints, progress tracking,
display settings and themes — all in one native window.

![Library](docs/screenshots/library.png)

| Ready to play | Practice mode |
|---|---|
| ![Ready](docs/screenshots/ready.png) | ![Practice](docs/screenshots/practice.png) |
| **Settings — General** | **Settings — Display** |
| ![Settings](docs/screenshots/settings.png) | ![Display settings](docs/screenshots/display.png) |

## Features

### Play modes
- **Watch & Listen** — the song plays itself with falling notes and progress bar; selecting one hand keeps it
  bright while the other hand plays in the background (dimmed notes, hand-colored key flashes).
- **Practice** — the song waits at each note/chord until you play the right key(s). Pending columns and keys glow
  green, wrong keys count against accuracy, `Enter` skips a note the song is waiting on. Pick Left or Right hand
  and the other hand is played for you automatically (Synthesia-style); pressing its keys is free play.
- **Play a Song (Performance)** — the song keeps time; press keys as notes reach the hit line. Judgments are
  **Perfect** (±40 ms), **Good** (±85 ms) and **OK** (±160 ms); missed notes and wrong keys break your combo.
  Live score, combo and accuracy are shown in the top bar, and a results card with stars, judgment breakdown,
  max combo and personal best appears at the end.

### Falling notes & keyboard
- Full 88-key keyboard (A0–C8) with adaptive note labels on white and black keys, computer-key keybind hints
  on every mapped key (including the pt-PT black-key bindings), octave guides and mouse support (click keys to play).
- Note bars aligned precisely to keys, colored by hand (blue = left, green = right); notes over black keys use a
  noticeably darker shade than notes over white keys so the two rows read at a glance. Subtle black-key lane
  shading connects the falling notes to the keyboard.
- Falling notes carry high-contrast note-name chips, keybind keycaps (toggleable in Settings → General) and
  suggested fingers (1–5, computed from chords and hand position), with a hit line, landing glow and
  judgment pop-ups.
- Gameplay feedback: wrong keys flash the pressed key red, recent hits pulse the hit line, emit lane beams,
  shockwaves and sparks, and hit notes fade and drop their labels to keep the playfield clear.
- Viewport-aware layout: playfield and keyboard rescale with the window; countdown before playback (optional).

### Practice tools
- **A–B loop** (Watch and Practice): `Ctrl+1` sets loop start, `Ctrl+2` sets loop end (auto-enables looping),
  `Ctrl+L` toggles it. The loop region is drawn on the timeline; notes inside re-arm each pass.
- **Speed control** 0.25×–2.0× during any mode (`↑`/`↓` or the − / + buttons).
- **Metronome** with accented downbeats, adjustable volume and a per-song default (`Ctrl+M`).
- **Hands**: Both / Left / Right in every mode. In Practice and Performance the other hand is auto-played for you
  (dimmed notes, hand-colored key flashes); in Watch a single selected hand stays bright while the other plays in
  the background. The Ready screen and player top bar show which hand auto-plays.
- **Watch seek**: `←`/`→` jumps 5 seconds in Watch mode.

### Song library
- 11 built-in public-domain arrangements across beginner → intermediate levels (Ode to Joy, Twinkle Twinkle,
  Mary Had a Little Lamb, Jingle Bells, Happy Birthday, Minuet in G, Canon in D, Greensleeves, Prelude in C,
  Für Elise, Moonlight Sonata), each with two-hand arrangements and generated fingering.
- **MIDI import**: toolbar button, drag-and-drop `.mid`/`.midi` files onto the window, or `Ctrl+O`. The parser
  handles format 0/1 files, tempo maps, time signatures, multi-track hand assignment, note deduplication and
  automatic difficulty rating. Imported files are remembered between launches.
- Search (press `/` in the library), category/difficulty sidebar filters, favorites, sorting
  (Featured / A–Z / Difficulty / Length), per-song progress bars, best score and 0–3 stars.

### Sound & input
- **Built-in polyphonic piano synth** (cpal, no soundfont required): wavetable tone with brighter attack,
  pitch-dependent decay, velocity response, stereo panning, soft limiter, sustain pedal (CC64) support, and a
  synthesized metronome click. Falls back silently if no audio output is available.
- **MIDI keyboard input** via midir, hot-pluggable with device picker + Refresh in Settings.
- **Computer keyboard piano** with a movable, editable **playable range** (default 24 keys, C3–B4):
  the default layout is pt-PT friendly and maps the 24 keys `qawsedrftgyhujikolpç+º´~` in
  ascending semitone order (C3–B4). Keys outside the playable range are grayed/shadowed on the
  88-key keyboard.

  | Note | C3 | C#3 | D3 | D#3 | E3 | F3 | F#3 | G3 | G#3 | A3 | A#3 | B3 |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|
  | Key | Q | A | W | S | E | D | R | F | T | G | Y | H |

  | Note | C4 | C#4 | D4 | D#4 | E4 | F4 | F#4 | G4 | G#4 | A4 | A#4 | B4 |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|
  | Key | U | J | I | K | O | L | P | Ç | + | º | ´ | ~ |

  - Pick **7–24 working keys** with the WORKING KEYS chips in Settings → Controls (default 24).
    Shrinking truncates the keymap; expanding fills new slots with unused default bindings.
  - Move the range left/right by semitone (`−1` / `+1`) or jump to the next placement that matches
    the configured key pattern (same white/black key layout — e.g. 17 or 24 keys jump by a full
    octave, while a 7-key range can step C→G by +7 and G→C by +5). Jump controls show the actual
    semitone step and are available on the Ready screen, the player timeline bar while playing, and
    Settings → Controls. On the player screen, `Ctrl+←/→` shifts one semitone and
    `Ctrl+Shift+←/→` jumps one key-pattern step. The Ready screen warns when notes you must play fall
    outside the range.
  - In Settings → Controls, click any piano key and press a computer key to rebind it (pressing a
    key already used swaps the two bindings); `Backspace` unbinds a key; **Reset keys** restores the
    defaults. Key capture uses the typed character, so layout-specific keys (ç, º, ´, ~) work.

### Settings & persistence (saved to `%APPDATA%/OpenKeySynth/`)
- Themes: **Midnight**, **Graphite**, **Daylight**.
- Toggles: note names on falling notes, labels on the keyboard, keybind hints on keys & falling notes, finger
  hints, practice guidance beams, countdown, default metronome, computer-keyboard input.
- Sliders: note fall time (1.2–5.0 s), master volume, metronome volume.
- MIDI device list, audio output info, **playable range size (7–24 keys), range shift controls &
  interactive keymap editor** (click a key on the range diagram, press the new computer key),
  shortcut list, two-step "reset all progress".
- **Display settings**: window mode (**Windowed**, **Fullscreen Window** borderless at the desktop mode, and
  **Full Screen** which switches the monitor to a chosen resolution + refresh rate and restores the desktop
  mode on exit or close), monitor-detected resolution and refresh-rate chips, current monitor readout, and
  separate **menu / while playing FPS limits** (Display sync or 30/60/90/120/144 caps implemented with
  vsync-skipping frame callbacks).
- **Performance overlay toggles**: FPS counter, frame latency, memory usage, GPU usage (top-right of the
  library window / playfield, never overlapping the keyboard).
- Progress file stores best score, best accuracy, stars, max combo, plays, practice passes and favorites per song.
- Settings and progress from the previous `gpui-synth` folder are imported automatically on first launch and
  written to `OpenKeySynth` from then on.

## Controls

| Keys | Action |
|---|---|
| `Space` | Start (Ready) / Pause / Resume / Retry (Results) |
| `Ctrl+R` | Restart song |
| `Esc` | Back to library / close settings / clear search |
| `Enter` / `Tab` | Skip the note Practice is waiting on |
| `↑` / `↓` | Speed up / slow down (0.05 steps) |
| `←` / `→` | Seek −5 s / +5 s (Watch) |
| `Ctrl+←` / `Ctrl+→` | Move playable range −1 / +1 semitone |
| `Ctrl+Shift+←` / `Ctrl+Shift+→` | Jump playable range to the previous / next key-pattern placement |
| `Ctrl+1` / `Ctrl+2` | Set loop start / loop end |
| `Ctrl+L` | Toggle loop |
| `Ctrl+M` | Toggle metronome |
| `Ctrl+H` | Cycle hands (Ready screen) |
| `Ctrl+E` | Cycle play mode (Ready screen) |
| `/` | Focus library search |
| `Ctrl+O` | Import MIDI files |

## Building & running

```sh
cargo run --release
```

The release binary is `target/release/openkeysynth` (`.exe` on Windows). On Windows you can also double-click
`target/release/openkeysynth.exe`.

Requirements: a recent stable Rust toolchain (edition 2024; tested on 1.100) and GPUI's platform requirements.

### Windows notes

`.cargo/config.toml` accommodates a Windows machine without the MSVC Build Tools or Windows SDK, using Rust's
`x86_64-pc-windows-gnu` toolchain:

1. The `x86_64-pc-windows-gnu` target uses `rust-lld` (bundled with Rust), so no hard-coded GCC linker path is
   required. A MinGW toolchain providing `windres`, `dlltool`, `as` and `gcc` must be on `PATH`.
2. `GPUI_SHADERS_DIR` points at the repo-relative `assets/shaders/`, which holds the precompiled GPUI D3D11 shaders
   (`*_vs.cso`, `*_ps.cso`). These were compiled from gpui_renderer_d3d11 0.3.0's `shaders.hlsl` with the system
   `d3dcompiler_47.dll` (same flags/entry points as GPUI's `fxc` build step). See `THIRD_PARTY_NOTICES.md`.

On a machine with Visual Studio Build Tools + Windows SDK installed (the default rustup MSVC setup), the GNU
target section is ignored and builds work normally. GPUI's build script will compile its shaders automatically
with `fxc.exe` if `GPUI_SHADERS_DIR` is removed. On macOS/Linux, remove `.cargo/config.toml` and build normally.

## Tests

```sh
cargo test
```

28 unit tests cover pitch/notation parsing, chord fingering, default pt-PT keymap and range lookups,
range shifting/re-clamping, working-key count resizing (7–24) and default fill, pattern-aligned range jumps,
window/display/FPS setting clamps, display resolution/refresh option filtering,
key rebinding swaps/unbinding, MIDI import (timing, metadata, error handling),
theme note-color shading, gameplay logic (judging windows, scoring, accuracy, stars, practice waiting/skipping,
single-hand auto-play in
Practice/Performance/Watch, free-play presses of the auto-played hand, loop wrapping at the boundary), storage
round-trips and synth voice lifetime.

## Project layout

```
src/
  main.rs         window setup, embedded assets, root Render impl, keyboard/mouse/drop wiring
  app.rs          application state, display-synced frame clock, FPS cap scheduler, window settings, input, persistence
  display.rs      monitor mode discovery + temporary Windows display-mode switching for Full Screen (tests)
  game.rs         play modes, note status, judging, scoring, loops, practice engine (pure logic + tests)
  model.rs        Song/Note/Hand model, note names, fingering algorithm
  songs.rs        built-in arrangements (beat-notation DSL)
  midi_import.rs  SMF parser: tempo maps, tracks, hand assignment, difficulty (tests)
  audio.rs        cpal synthesizer: wavetable voices, envelopes, sustain, metronome click (tests)
  midi_input.rs   midir port discovery + note/sustain callback
  storage.rs      JSON settings/progress in %APPDATA%/OpenKeySynth with legacy migration (tests)
  theme.rs        Midnight / Graphite / Daylight palettes
  ui/             assets (SVG icons), shared widgets, library, player and overlays
assets/shaders/   precompiled GPUI D3D11 shaders
assets/icons/     SVG icons embedded in the binary
```

## Design notes & limitations

- Audio is produced by the built-in synth so the app works without external soundfonts; it is intentionally
  lightweight (5-harmonic wavetable + detuned string + envelopes), not sample-accurate piano.
- Gameplay advances once per rendered frame from real elapsed time and requests display-synced frames while
  playing/animating (the background timer is a 16 ms fallback for MIDI polling and idle windows). Menu/playing
  FPS caps ride the same vsync callback source and only dirty/draw when the next capped frame is due, so capped
  frames skip drawing and presenting instead of rendering and discarding work.
- **Full Screen** mode uses Windows `ChangeDisplaySettingsExW` for the selected resolution/refresh and restores
  the original desktop mode when switching back to Windowed/Fullscreen Window or closing the app. **Fullscreen
  Window** stays on the desktop resolution/refresh rate.
- The performance overlay samples GPU utilization through Windows PDH and memory from the process working set.
- Display mode switching is Windows-only; on other platforms the chips remain visible with fallback presets but
  mode changes report an unsupported message.
- SMPTE-timed MIDI files are rejected; tempo-mapped (metrical) files are supported.
- Computer keyboard input covers a movable playable range of 7–24 semitones (default 24, C3–B4); the
  range length equals the number of keymap slots and is configurable in Settings → Controls. Use a
  MIDI keyboard for the full 88-key range, shift the range to fit, or pick one hand so the other hand
  auto-plays.
- This is an offline, single-player trainer: it does not include Synthesia's online song store, sheet-music
  engraving view, video backgrounds or classroom features.
- User data lives outside the repo in `%APPDATA%/OpenKeySynth/` (`settings.json`, `progress.json`).

## License & legal

- **OpenKeySynth** is released under the [MIT License](LICENSE).
- **GPUI** (`gpui`, `gpui_platform`, `gpui_renderer_d3d11`) is Apache-2.0, © Zed Industries, Inc. The
  precompiled D3D11 shaders in `assets/shaders/` come from GPUI's `gpui_renderer_d3d11` shader sources.
- **Icons** in `assets/icons/` are based on Google Material Design Icons (Apache-2.0), with project-specific
  additions.
- The full Apache-2.0 text is in [`licenses/Apache-2.0.txt`](licenses/Apache-2.0.txt), the attribution and
  dependency-license audit is in [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md), and the complete generated
  dependency notice bundle (all license texts and copyright notices from `Cargo.lock`) is in
  [`THIRD_PARTY_LICENSES.html`](THIRD_PARTY_LICENSES.html).
- **Songs:** the 11 built-in pieces are arrangements of public-domain classical and traditional compositions;
  the arrangement data in `src/songs.rs` is original to this project.
- **Trademarks:** Synthesia is a trademark of Synthesia LLC. OpenKeySynth is independent, not affiliated with or
  endorsed by Synthesia LLC, and contains no Synthesia code, artwork, or other proprietary assets.
- **Dependencies:** the locked dependency graph contains only permissive licenses and weak file-level copyleft
  (MPL-2.0) crates used unmodified as dependencies; no GPL/AGPL-only dependency is required. See
  `THIRD_PARTY_NOTICES.md` for the audit table and `THIRD_PARTY_LICENSES.html` for the full notice bundle.
- **Distributing binaries:** include `LICENSE`, `THIRD_PARTY_NOTICES.md`, `THIRD_PARTY_LICENSES.html` and
  `licenses/Apache-2.0.txt` alongside the executable. Regenerate the bundle after dependency changes with:

  ```sh
  cargo about generate about.hbs --manifest-path Cargo.toml --locked --fail \
    -o THIRD_PARTY_LICENSES.html
  ```

  The `cargo-about` configuration and template live in `about.toml` and `about.hbs`.
