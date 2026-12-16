# Study PK · 知识擂台

A same-screen, two-player quiz fighting game for Gizlet handhelds and desktops. Two friends share one R36S: each picks a historical hero, then both race to answer the same question. Whoever locks in the right answer first makes their hero attack.

It is built for a quick break between classes: a round lasts about two minutes and the next one starts right away.

## Agreed first scope

- Flow: choose a stage → each player chooses a hero → VS intro → battle → results → rematch or back.
- Four stages, each with its own subject and about 30 offline questions: the palace (classical poetry and Chinese history), the observatory (natural science), the map hall (geography) and the academy (English words).
- Six heroes drawn as pixel fighters: Cao Cao, Isaac Newton, Napoleon, Hua Mulan, Leonardo da Vinci and Li Bai.
- Battle: the question is at the top and six answers sit in a 2×3 grid below. Each player moves their own cursor and confirms with their own button. The first correct answer attacks; three correct in a row fires a special move. A wrong answer locks that player out for about a second while the rival can still answer. A round ends when a hero's health reaches zero or the 99-second clock runs out.
- Basic sound effects and a bundled Chinese font.
- Left out of this version: online play, single-player campaign, custom question banks, music and more heroes.

## Controls

Controls come through [gizlet-device-input](https://github.com/gizlet/device-input): desktop Launchers pass the profile's mapping in `GIZLET_INPUT_CONFIG` (**Settings → Controllers**), Gizlet OS applies `GIZLET_SWAP_AB`, and `Escape`, `Tab`, `F1`–`F12` and modifier keys stay reserved for the system and browser.

| Action | 1P | 2P |
| --- | --- | --- |
| R36S / single gamepad | Left stick or D-pad to move, `L1` to confirm | Right stick to move (`Y`/`X` also step left/right), `R1` to confirm |
| Keyboard (defaults) | `W` `A` `S` `D` or Arrow keys to move, `Q` (`L1`) to confirm | `R` / `F` (right stick up/down) and `U` / `I` (`Y`/`X`, left/right) to move, `E` (`R1`) to confirm |
| Two gamepads | Gamepad 1: stick or D-pad, `A`/`L1`/`R1` to confirm, `B` to go back | Gamepad 2: stick or D-pad, `A`/`L1`/`R1` to confirm, `B` to go back |

Menus use `A` (`Space`, `Enter` or `K`) to confirm, `B` (`Backspace` or `J`) to go back or exit from the stage screen, and `Start` (`P`) to pause a battle. You can also bind `right_stick_left` and `right_stick_right` in `GIZLET_INPUT_CONFIG`.

## Platforms

Gizlet OS handhelds (R36S at 640×480, R36MAX2 at 1024×768, and other panel sizes via `InitWindow(0, 0)`), Windows x64, and macOS (Apple silicon and Intel) in a resizable, high-DPI window. Every screen lays out dynamically from the current display or window size without letterboxing.

## Development

Toolchain: Rust 1.88 or newer with `rustup`, CMake (raylib-sys builds desktop raylib with it), and Python 3.11 or newer for packaging. Device packages also need zig 0.17 and a Gizlet runtime 1 `libraylib.so`, built from [gizlet/os](https://github.com/gizlet/os) with `bazel build --config=r36s //runtime:raylib`.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Runs the game in a desktop window with keyboard and gamepad input |
| `./scripts/dev.sh build` | Builds the desktop executable |
| `./scripts/dev.sh test` | Runs the rule and question-bank tests |
| `./scripts/dev.sh package [TARGET...]` | Writes `.gzl` packages to `dist/`; no target builds the Gizlet OS package with `GIZLET_RAYLIB_LIB` set |

On macOS, run `rustup target add aarch64-unknown-linux-gnu aarch64-apple-darwin x86_64-apple-darwin`. Set `PYTHON` when `python3` is older than 3.11. On Windows, install Visual Studio's C++ tools, CMake and LLVM, and run the commands from Git Bash.

## Key files

- `src/main.rs`: window/display setup (`InitWindow(0, 0)` on Gizlet OS; resizable high-DPI window on desktop; `STUDY_PK_WINDOW=WxH` override) and main loop.
- `src/game.rs`: responsive `Layout` and the screens: stage select, hero select, VS intro, battle, results and pause.
- `src/rules.rs`: battle rules, question banks and the answer grid, with their tests.
- `src/input.rs`: maps the Gizlet controls from [gizlet-device-input](https://github.com/gizlet/device-input) (`v2.0.0`, including evdev on `gizlet-os`, raylib gamepads/keyboard, `GIZLET_INPUT_CONFIG` and `GIZLET_SWAP_AB`) to two players.
- `src/gfx.rs`: text, sprites, backgrounds and sound effects. Drawing, measuring and wrapping use rayui v0.5.1, scaling font buckets cleanly for the current resolution and DPI. When `GIZLET_FONT_DIR` contains the Runtime Gizlet Sans Regular and Bold pair, rayui uses it. Its embedded Latin and Chinese faces cover desktops and older runtimes.
- `src/capture.rs`: `STUDY_PK_CAPTURE=DIR ./target/debug/study-pk` plays a scripted match and saves screenshots of each screen to `DIR` (1024×768 by default, or `STUDY_PK_WINDOW=WxH`).
- `assets/questions/*.txt`: one question per line, `prompt | answer | wrong | wrong ...`; missing wrong answers are drawn from the other answers in the same stage.
- `gizlet.toml`: Store metadata and the packages for each platform.
- `store/`: Store listing art and its sources. `store/make_art.py` builds the cover and icon from `store/sheets/` and copies screenshots made with the capture mode; `store/about/` holds the long descriptions.
- `scripts/package.sh`, `scripts/pack.py`: build and pack `.gzl` files.
- `assets/`: fighters, stages, questions and sounds. Sources and licenses are in `ASSETS.md`.

## Store art

```sh
cargo build --locked
STUDY_PK_CAPTURE=/tmp/study-pk-shots ./target/debug/study-pk
python3 store/make_art.py /tmp/study-pk-shots   # needs Pillow
```

Then review `store/cover.png`, `store/icon.png` (and its 64×64 preview) and `store/screenshots/` (1024×768) before committing.

Check layouts across screen sizes before releasing: set `STUDY_PK_WINDOW=640x480`, `1024x768`, and a wide desktop size such as `1280x720`, and set `STUDY_PK_CAPTURE_LAYOUT=1` during capture to exercise a long bilingual question and mixed-language answers in the six-cell grid (with both the Runtime font directory and an empty directory).

## License

Code is MIT-licensed, see `LICENSE`. `scripts/zig-cc` and `scripts/pack.py` are adapted from [gizlet/overeaten](https://github.com/gizlet/overeaten) (MIT). Asset credits are in `ASSETS.md`.
