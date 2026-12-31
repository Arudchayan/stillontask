# StillOnTask logo

The StillOnTask mark is a **watchful focus eye**: a white outer ring, a blue iris and pupil with catchlights, and a blood-red alert bead on the upper-right — drawn as code and rendered with [Blood](https://github.com/anomalyco/blood) / [Bloodshot](https://github.com/anomalyco/bloodshot).

## Files

| File | Use |
|---|---|
| `stillon-task.ico` | Multi-resolution Windows icon (16, 20, 24, 32, 40, 48, 64, 128, 256 px, 32 bpp alpha): embedded in `stillontask.exe` (via `crates/stillontask/build.rs` + `stillon-task.rc`), tray icon, NSIS installer/uninstaller |
| `stillon-task-icon.png` | 1024×1024 master mark (transparent outside the rounded plate) |
| `stillon-task-banner.png` | 1200×630 banner: mark + wordmark + tagline + `FREE · MIT · LOCAL-FIRST` pill |
| `stillon-task-{16,24,32,48,64,128,256,512}.png` | Down-scaled PNG exports |
| `blood/stillon_task_logo.blood` | Bloodshot scene for the mark (1024×1024) |
| `blood/stillon_task_banner.blood` | Bloodshot scene for the banner (1200×630) |

The companion extension icons live in `companion/public/icon/{16,32,48,128}.png`; screenshots in `assets/screenshots/` were captured from the Settings window demo (`cargo run -p sot-surface-windows --example settings_demo`).

## Reproduce

Put the two `.blood` scenes in a [Bloodshot](https://github.com/anomalyco/bloodshot) checkout under `src/examples/studies/`, then with its pinned Blood 0.0.23 toolchain (Git Bash on Windows):

```sh
./scripts/bloodshot build stillon_task_logo
./scripts/bloodshot build stillon_task_banner
./target/stillon_task_logo   --still stillon-task-icon.png   --at f0
./target/stillon_task_banner --still stillon-task-banner.png --at f0
```

The `.ico`, down-scaled PNGs and companion icons are resized from `stillon-task-icon.png` with Pillow (`Image.resize(..., LANCZOS)` and `Image.save(..., format="ICO", sizes=[...])`).

## Palette

| Token | Hex | Use |
|---|---|---|
| Field / plate | `#08080A` / `#0B0B0E` | Banner field / mark plate |
| Ink | `#F4F4F5` | Outer focus ring, catchlights, wordmark |
| Accent | `#7AA2FF` | Iris, pill accent |
| Iris rim / inner | `#34498A` / `#A9C2FF` | Depth in the iris |
| Blood bead | `#FF585F` | Alert bead ("bloodshot" accent) |
| Muted | `#9A9AA5` | Tagline and secondary copy |

## Licence

MIT — same as the rest of StillOnTask. The mark is original work drawn with primitive shapes in the scenes above; no third-party artwork or fonts beyond the Windows system font stack (`Segoe UI`) are bundled.
