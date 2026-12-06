# PhotoSoft — pin manifest

The daily driver is pinned to one tested upstream release snapshot. This file is
updated only when the pin is promoted; everything below is frozen within a pin
(including `Cargo.lock`). See "Branch model" in `docs/photosoft.md` and the local
plan in `plan/photosoft-plan.md`.

- Upstream tag: **v0.24.1** (stable)
- Upstream commit: `0cae043362c0c54a9d99f7d8e89ed1a6b84da5d9` (2026-12-05)
- `upstream/main` at pin time: `f47de2f39657e4ed05f66586b8f2de035679aa7c` (2026-12-06, 203 commits ahead of the tag)
- Previous pin considered: `v0.24.0-rc.2` (`9e518a5c55e52028869cc6d91b0555d5e7ddafae`) — superseded by v0.24.1 stable, detected on the Fase 0 fetch before the base was built
- Fallback pin: `v0.24.0` (`f5957d6ba1d83a3e340bc9696df325e22876cf2d`)
- rustc: 1.98.1 (2026-09-01)
- Rebrand commit: this branch's `PhotoSoft: rebrand identity (pin v0.24.1)` commit
- Icon master: `assets/app-icon/photosoft.svg` ("Ps" monogram — Inter SemiBold glyph outlines, P + lowercase s, on an ink radial field; derivatives regenerated)
- Features on `personal`: none yet (base created 2026-12-06)
- Personal build tag: `photosoft-v0.24.1-ps.1` (first build from `personal`)
- Notes: base rebuilt from the tag (no merge from `main`, no replayed patch);
  pre-reset state archived as tags `archive/photosoft-main-20261118`,
  `archive/base-lama` and branch `archive/wip-20261206`, all pushed.
  Upstream PR branches `pr/*` were not touched (hashes verified unchanged).
