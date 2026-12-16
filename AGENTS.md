# Study PK

A same-screen, two-player quiz fighting game for Gizlet. Setup, controls, and key files are in [README.md](README.md). The agreed scope is the README's "Agreed first scope" section; ask before changing it.

## Commands

Run these from the repository root. `./scripts/dev.sh test` must pass before each commit. Also run `./scripts/dev.sh package` after changing the build, packaging, assets, or `gizlet.toml`.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Runs the game in a desktop window |
| `./scripts/dev.sh build` | Builds the desktop executable |
| `./scripts/dev.sh test` | Runs `cargo test`: rules, question banks and input mapping |
| `./scripts/dev.sh package` | Writes the `.gzl` packages declared in `gizlet.toml` to `dist/` |

## Gizlet rules

- `gizlet.toml` describes the app for the Store and devices, as the [format specification](https://github.com/gizlet/gizlet/blob/main/docs/gizlet-toml.md) defines. Keep `id`, the package targets, and the save layout compatible with released versions.
- Every push to `main` publishes `<version>-dev.<run number>` to the Store's dev channel. To publish a stable release, tag a commit on `main` with `v<version>`, then open a pull request that raises `version`. Keep the version in `gizlet.toml` plain, without a `-` or `+` suffix.
- Design for the R36S's D-pad, A, and B on every screen, with keyboard equivalents on desktop via `gizlet-device-input` (`GIZLET_INPUT_CONFIG`, `GIZLET_SWAP_AB`, and reserved-key exclusion). Lay out from the screen's actual size, never a fixed resolution: the same package runs on the R36S (640×480), the R36MAX2 (1024×768), and desktop windows of any size, so check at least 640×480, 1024×768, and a wide resized desktop window. In battle, 1P uses the left stick or D-pad with L1 and 2P the right stick with R1.
- Keep saves and app state under `GIZLET_SAVE_DIR`. Choose localized text from `GIZLET_LANG`.
- Keep `gizlet-device-input/evdev` behind the `gizlet-os` feature (`cfg(all(target_os = "linux", feature = "gizlet-os"))`) and load assets relative to the package folder.
- Ship only code and assets the project may redistribute. Record each third-party asset in `ASSETS.md` and keep the license notices of copied code.
- Keep `README.md` and this file current when commands, controls, structure, or rules change.

Started with [gizlet/skill](https://github.com/gizlet/skill) at bde2005; updated to a4b8e6a for responsive screen sizing, 1024×768 Store screenshots, and repository conventions. Use its migration guide to adopt newer conventions.
