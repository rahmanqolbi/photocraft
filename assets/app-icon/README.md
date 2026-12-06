# PhotoSoft app icon

A **"PS" monogram**: the initials of PhotoSoft as two clean strokes — P (stem +
bowl) and S (a single curve with rounded terminals) — in Paper on a deep
ink-navy field. No ornament, no extra marks: the letter pair is the whole logo,
readable down to 16 px.

## Palette

| Colour | Value | Used for |
|---|---|---|
| Ink navy (field) | gradient `#232f42` → `#0b111c` | the full-bleed rounded-square field |
| Paper | `#f4efe6` | the letterforms |

## Geometry

A 512-unit tile (`viewBox="0 0 512 512"`), rounded square with `rx=112`, no
border. Both letters are single stroked paths (`stroke-width` 48, round join;
the S uses round caps), optically centred as a pair on the tile. The macOS
renders pad it onto Apple's 824/1024 icon grid; the Windows and Linux renders
use the whole tile.

## Provenance

An original geometric vector construction made for this fork (hand-written SVG:
two stroked paths over a gradient field, no third-party material, no traced
artwork). It is not a derivative of any other product's logo — "PS" here is
simply the PhotoSoft initials. Licensed like the rest of the project, MIT OR
Apache-2.0. License: see `LICENSE.txt`.

The PhotoSoft master is `photosoft.svg`; `photocraft.svg` and
`photocraft-small.svg` carry identical copies because those filenames are the
machine names the packaging expects (see `docs/photosoft.md`).

## Files

- `photocraft.svg`: canonical master (identical to `photosoft.svg`).
- `photocraft-small.svg`: identical master; also the hicolor scalable icon.
- `photocraft-1024.png`: 1024 px render on the macOS grid (824 content centred).
- `photocraft.icns`: macOS bundle icon (`CFBundleIconFile`); PNG entries only.
  Regenerate canonically with `packaging/icons.sh` on macOS (it uses
  `iconutil`); the copy here was packed from the same PNG renders.
- `photocraft.ico`: Windows icon, 16–256 px, embedded in the `.exe` by
  `apps/photocraft/build.rs`; packed by `cargo xtask ico`.
- `hicolor/<size>/apps/com.photosoft.photosoft.png` (16–512) and
  `hicolor/scalable/...svg`: Linux icon theme.

The app also sets the window icon and Wayland app ID at runtime
(`apps/photocraft/src/app_icon.rs`, `main.rs`). On Windows the taskbar shows
the icon of the Start Menu shortcut that launches the exe, so the MSI's
`<Icon Id>` keeps the `.exe` extension (ICE50); `app_icon.rs` documents the
details and tests the `.ico` sizes and the WiX icon references.

## Nightly channel

The nightly derivatives (`photocraft-nightly.*`) are not rebuilt for this art:
they keep the upstream artwork and provenance in `nightly-provenance.json`.
The stable channel icon above is the PhotoSoft identity.

## Regenerate

Replace `photosoft.svg`, copy it to `photocraft.svg` / `photocraft-small.svg`,
render the PNG sizes, then run `packaging/icons.sh` (needs `resvg`, plus
`iconutil` on macOS for the `.icns`); the `.ico` is packed by `cargo xtask ico`.
The outputs are committed, so packaging never needs these tools.
