# Third-Party Notices

OpenKeySynth is distributed under the MIT License (see `LICENSE`). It uses and
redistributes the following third-party software and assets.

For binary releases, distribute this file together with
[`LICENSE`](LICENSE), [`THIRD_PARTY_LICENSES.html`](THIRD_PARTY_LICENSES.html)
and [`licenses/Apache-2.0.txt`](licenses/Apache-2.0.txt).

## GPUI / Zed

- **Component:** `gpui`, `gpui_platform`, `gpui_renderer_d3d11` and related
  GPUI crates, version 0.3.0 (Zed Industries, Inc.)
- **License:** Apache License 2.0
- **Copyright:** Copyright 2022–2025 Zed Industries, Inc.
- **Source:** <https://github.com/zed-industries/gpui>
- **Redistributed assets:** The precompiled Direct3D 11 shader objects in
  `assets/shaders/` (`*_vs.cso`, `*_ps.cso`) were compiled from
  `gpui_renderer_d3d11` 0.3.0's `src/shaders.hlsl`.

The full Apache License 2.0 text is included in
`licenses/Apache-2.0.txt` and in `THIRD_PARTY_LICENSES.html`.

## Material Design Icons

- **Component:** Icons in `assets/icons/` based on Google's Material Design
  Icons, with project-specific additions and adaptations.
- **License:** Apache License 2.0
- **Copyright:** Copyright Google LLC
- **Source:** <https://github.com/google/material-design-icons>

The full Apache License 2.0 text is included in
`licenses/Apache-2.0.txt` and in `THIRD_PARTY_LICENSES.html`.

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

### Full license bundle

[`THIRD_PARTY_LICENSES.html`](THIRD_PARTY_LICENSES.html) is the complete,
generated bundle of copyright notices and license texts for the locked
dependency graph in `Cargo.lock`, covering Windows, macOS and Linux target
dependencies. It was generated with
[cargo-about](https://github.com/EmbarkStudios/cargo-about) 0.9.3.

The locked graph contains permissive licenses (Apache-2.0, MIT, BSD-2-Clause,
BSD-3-Clause, 0BSD, ISC, Zlib, Unlicense, CC0-1.0, BSL-1.0, MIT-0, NCSA,
Unicode-3.0) and weak file-level copyleft licenses (MPL-2.0, used unmodified
as separate dependency crates). No dependency is offered only under a strong
copyleft license; dual-licensed crates are used under a permissive option.

Specifically:

- **MPL-2.0:** `dwrote`, `option-ext`, and build-time `cbindgen`. These are
  used unmodified as separate crates. If you modify any MPL-2.0 source files,
  you must make those modified files available under MPL-2.0.
- **Unicode-3.0:** ICU/Unicode data crates (`icu_*`, `zerovec`, etc.). Their
  copyright and permission notice is reproduced in
  `THIRD_PARTY_LICENSES.html`.
- **Dual permissive/copyleft:** `r-efi` (`MIT OR Apache-2.0 OR
  LGPL-2.1-or-later`) and `self_cell` (`Apache-2.0 OR GPL-2.0-only`) are used
  under their permissive MIT/Apache-2.0 options.

Regenerate the bundle after dependency changes:

```sh
cargo about generate about.hbs --manifest-path Cargo.toml --locked --fail \
  -o THIRD_PARTY_LICENSES.html
```

The `accepted` license list and template used for generation are in
`about.toml` and `about.hbs`.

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
