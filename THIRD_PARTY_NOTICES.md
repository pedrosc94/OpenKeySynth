# Third-Party Notices

OpenKeySynth is distributed under the MIT License (see `LICENSE`). It uses and
redistributes the following third-party software and assets.

## GPUI / Zed

- **Component:** `gpui`, `gpui_platform`, `gpui_renderer_d3d11` and related
  GPUI crates, version 0.3.0 (Zed Industries, Inc.)
- **License:** Apache License 2.0
- **Copyright:** Copyright 2022–2025 Zed Industries, Inc.
- **Source:** <https://github.com/zed-industries/gpui>
- **Redistributed assets:** The precompiled Direct3D 11 shader objects in
  `assets/shaders/` (`*_vs.cso`, `*_ps.cso`) were compiled from
  `gpui_renderer_d3d11` 0.3.0's `src/shaders.hlsl`.

The full Apache License 2.0 text is included in `licenses/Apache-2.0.txt`.

## Material Design Icons

- **Component:** Icons in `assets/icons/` based on Google's Material Design
  Icons, with project-specific additions and adaptations.
- **License:** Apache License 2.0
- **Copyright:** Copyright Google LLC
- **Source:** <https://github.com/google/material-design-icons>

The full Apache License 2.0 text is included in `licenses/Apache-2.0.txt`.

## Rust dependencies

Direct dependencies declared in `Cargo.toml`:

| Crate | Version | License |
|---|---|---|
| `anyhow` | 1 | MIT OR Apache-2.0 |
| `cpal` | 0.18 | Apache-2.0 |
| `gpui` | 0.3.0 | Apache-2.0 |
| `gpui_platform` | 0.3.0 | Apache-2.0 |
| `midir` | 0.11 | MIT |
| `midly` | 0.5 | Unlicense |
| `raw-window-handle` | 0.6 | MIT OR Apache-2.0 OR Zlib |
| `serde` | 1 | MIT OR Apache-2.0 |
| `serde_json` | 1 | MIT OR Apache-2.0 |
| `windows` | 0.62 | MIT OR Apache-2.0 |

Transitive dependencies are pinned in `Cargo.lock`. An audit of their
`cargo metadata` license declarations found only permissive licenses (MIT,
Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, CC0-1.0, Unicode-3.0,
Unlicense, 0BSD, BSL-1.0, MIT-0, NCSA) and weak file-level copyleft licenses
(MPL-2.0, used unmodified as crate dependencies). No dependency is offered
only under a strong copyleft license; dual-licensed crates are used under a
permissive option.

## Music

The built-in songs are arrangements of public-domain classical and traditional
works. The arrangement data and the beat-notation encoding in `src/songs.rs`
were written for this project and are not copied from Synthesia or any other
piano trainer. Imported MIDI files remain the responsibility of the user.

## Trademarks

Synthesia is a trademark of Synthesia LLC. OpenKeySynth is an independent
project, is not affiliated with or endorsed by Synthesia LLC, and contains no
Synthesia code, artwork, or other proprietary assets. The name is used only
for descriptive comparison.
