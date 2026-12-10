# Assets

Every file the game ships, where it came from and its license.

| Files | Source | License |
| --- | --- | --- |
| `assets/fighters/*/` | Pixel fighter sheets of the six heroes, generated for this project with OpenAI's image model and sliced by `store/slice_sheets.py`. The uncut sheets are in `store/sheets/`. | Project art, MIT with the code |
| `assets/stages/*.png` | Stage backgrounds generated for this project with OpenAI's image model; full-size sources in `store/sheets/stage-*.png`. `arena.png` is the original shared stage. | Project art, MIT with the code |
| `assets/icon.png` | Composed from Cao Cao's idle frame. | Project art, MIT with the code |
| `assets/audio/*.wav` | Synthesized for this project. | Project audio, MIT with the code |
| `assets/questions/*.txt` | Written for this project. Poems quoted are classical Chinese works in the public domain. | MIT with the code |
| Embedded fallback fonts | Inter, Space Grotesk and Droid Sans Fallback come from [rayui v0.5.0](https://github.com/gizlet/rayui/releases/tag/v0.5.0). Gizlet Sans is supplied separately by the Runtime. | Inter and Space Grotesk use SIL OFL 1.1. Droid Sans Fallback uses Apache 2.0. Notices ship in `licenses/` alongside MIT notices for `rayui` and [gizlet-device-input v2.0.0](https://github.com/gizlet/device-input/releases/tag/v2.0.0). |
| `store/fonts/NotoSansSC-Bold.otf` | [Noto Sans SC](https://github.com/notofonts/noto-cjk) Bold for Store artwork. | SIL Open Font License 1.1, `store/fonts/noto-sans-sc-OFL.txt` |

The heroes are historical figures drawn as original characters; they are not taken from any existing game.
