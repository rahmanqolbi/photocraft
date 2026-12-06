# PhotoSoft app icon

A **"Ps" monogram**: the PhotoSoft initials set in Inter SemiBold — capital P
paired with a lowercase s, tightly tracked — in warm Paper on a deep ink-navy
field with a soft radial glow behind the letters. No ornament, no extra marks:
the letter pair is the whole logo, readable down to 16 px.

The capital/lowercase rhythm echoes the general app-icon grammar of two-letter
monograms, but every execution choice is this fork's own: Inter glyphs (not a
script/serif drawing), warm paper letters, and an ink field — deliberately not
the navy-and-electric-blue pairing used by Adobe's Photoshop icon.

## Palette

| Colour | Value | Used for |
|---|---|---|
| Ink navy (field) | radial `#26334a` → `#141e2e` → `#090e17` | the full-bleed rounded-square field |
| Paper (letters) | vertical gradient `#fffdf6` → `#e9e2d0` | the letterforms |
| Glow / keyline | soft steel-blue glow, white 9% inner border | depth behind the letters |

## Geometry

A 512-unit tile (`viewBox="0 0 512 512"`), rounded square with `rx=112`, and a
1.5-unit inner keyline. The letterforms are the Inter SemiBold glyph outlines
for "P" and "s" (`assets/fonts/Inter-SemiBold.ttf`, SIL Open Font License),
converted to paths, scaled to a 212-unit cap height, tracked −4.5%, and centred
as a pair on the tile. The macOS renders pad it onto Apple's 824/1024 icon
grid; the Windows and Linux renders use the whole tile.

## Provenance

An original setting made for this fork: stock Inter SemiBold glyphs (kept in
`assets/fonts/` under their OFL licence) converted to outlines and composed on
the ink radial field above. No traced artwork and no other product's logo
material. Licensed like the rest of the project, MIT OR Apache-2.0; the font's
own licence is in `assets/fonts/`.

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
