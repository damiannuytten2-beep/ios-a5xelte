# iOS 16 on the Samsung Galaxy S7 (Exynos 8890, `herolte`)

This is `damiannuytten2-beep/ios-a5xelte`, a fork of
[`wardevsa/ios-a5xelte`](https://github.com/wardevsa/ios-a5xelte) (`herolte` branch).
The active target is the **SM-G930W8** (`heroltebmc`, Exynos 8890). The upstream
port targets the SM-G930F; its iOS results are listed separately below because
they are not yet verified on the SM-G930W8.

## Fork status, 2026-12-26: host builds only

Nothing has been flashed, wiped or booted on the SM-G930W8. The bootloader unlock
state and TWRP presence are not verified yet. Android (LineageOS 19.1) is still
installed and running. Read-only partition backups (including EFS/IMEI data) are
stored privately outside git.

Verified on the host on 2026-12-26:

- **Baseline XNU kernel:** GitHub Actions run
  [51969399529](https://github.com/damiannuytten2-beep/ios-a5xelte/actions/runs/51969399529)
  (`xnu` workflow, `MACHINE_CONFIG=HEROLTE`, macOS 13.5 sources =
  xnu-8796.141.3, `DEVELOPMENT`) succeeded on `macos-26-intel` with Xcode 26.0.1.
  Artifact `xnu-kernel-macos-26-intel` contains `kernel.development.herolte`
  (16,983,352 bytes, SHA-256
  `e995f76297a7660ea70277894afea2acf6c1348ba1710a036b136e0d3170549d`, matches
  `SHA256SUMS`); the Cortex-A53 LSE check found 0 instructions. On that day
  `macos-15-intel` jobs were cancelled without a runner; the workflow supports
  `runner=macos-26-intel`.
- **Windows loader build:** `tools/s7tool` (`build-loader`) with Arm GNU Toolchain
  16.2.rel1 produced `shim/herolte/out/probe.Image` (10,768 bytes, SHA-256
  `2ff9dd5d2e2d2c089e0fe6cb806a68e65000438cd323a3583734d94c90da3fa7`) and
  `xnu_boot.Image` (12,304 bytes, SHA-256
  `1e42e6d3e1441dfb54d678b86720b1cb199271a813bac4c291c4d6bdb4b1ba69`). Not run on
  the phone.
- **GPU userland build:** `mesa-ios` workflow run
  [51982591339](https://github.com/damiannuytten2-beep/ios-a5xelte/actions/runs/51982591339)
  (`workflow_dispatch` with `runner=macos-26-intel`) succeeded at commit
  `0d3cfa0`. The artifact `mesa-ios` (6,928,821 bytes) contains `libhakiosgl.dylib`,
  `libheroapp.dylib`, `hero-run`, `libheroeagl.dylib` and the rest; all 17
  entries of its `SHA256SUMS` verified locally. Not run on the phone.
- **W8 facts and evidence:** [HEROLTE_PROGRESS.md](HEROLTE_PROGRESS.md) and
  [AGENTS.md](AGENTS.md) record the read-only survey, the partition map, the
  private backups and the rules for future writes.

**Code changes waiting for a phone test (host build passed 2026-12-26):** the tree
now contains code changes for the black Today view / App Library blurs
(source-over vibrancy formula in `gpu/hakios-gl/src/eagl.c`; larger variable-blur
chain table) and for the black wallpaper-gallery thumbnails (HEIC writes become
PNG in `libheroapp`; poster snapshot default format as PNG; fresh PosterBoard
gallery cache; stale `SnapshotCache.cachedb` entries moved aside once by
`hero-run`). They compile in the `mesa-ios` run above but have not been run on a
phone; see `HEROLTE_PROGRESS.md` (2026-12-26) for the evidence and sources. Rear
camera and deep sleep are still not implemented.

**SM-G930W8 layout differences:** there is no `VENDOR` partition. `BOOT` is
`sda5`, `SYSTEM` is `sda14`, `HIDDEN` is `sda16` (ext4 with `/preload`, not
vendor firmware), `RECOVERY` is `sda6`, and `USERDATA` is `sda18`. `/vendor` is
a symlink to `/system/vendor` on SYSTEM. Wi-Fi blobs are in
`/system/vendor/etc/wifi/`; Bluetooth HCD files are in `/system/vendor/firmware/`.

Not yet done on W8 (device writes need separate approval): TWRP/unlock check,
BOOT or USERDATA writes, first XNU boot, and W8 tests of display, touch, Wi-Fi,
Bluetooth, audio, camera and GPU/Metal.

## Build and try it

Read [docs/herolte-howto.md](docs/herolte-howto.md). The procedure erases
USERDATA and replaces BOOT. Apple's iOS root, device tree and firmware are not in
this repository: build the root in a private repository and take firmware from
your own phone.

Inherited upstream status (SM-G930F, 2026-11-15): the upstream README reported
the unmodified iPhone X iOS 16.7.16 userland reaching the home screen with GPU
acceleration through OpenGL ES (Mesa Panfrost and the HakiOS EAGL bridge), panel
VGR0 scaling, Wi-Fi (WPA2), Bluetooth, loudspeaker and front camera, with modem,
rear camera, sensors, deep sleep, Face ID and Metal not working. Those are
upstream claims from the SM-G930F, not measurements on the W8. This fork has experimental `herolte-ios18` and `herolte-ios26` branches;
upstream also has `herolte-ios27`. None is verified for this fork.

Historical engineering notes are mostly in Spanish in
[HEROLTE_PROGRESS.md](HEROLTE_PROGRESS.md); the SM-G930W8 section is in English.

## Repository map

| Path | What |
| --- | --- |
| `docs/herolte-howto.md` | Build, pack, drop-zone, TWRP flash and log-pull steps (with W8 differences) |
| `docs/herolte-bringup.md`, `docs/herolte-metal.md` | Hardware notes and the Midgard Metal plan |
| `HEROLTE_PROGRESS.md`, `AGENTS.md` | Device evidence log and working rules; W8 section added 2026-12-26 |
| `tools/s7tool/` | Rust helper for Windows-native loader builds (`s7tool build-loader`) |
| `shim/herolte/`, `xnu/patches/`, `gpu/`, `apps/` | Loader, XNU patch series, GPU/Mesa/Metal work and userland pieces inherited from the base |

## Donor history and credits

The inherited A5XELTE (SM-A510F) and original `ios-sweet` (Redmi Note 10 Pro)
README sections were removed from this file. They described other phones and
other procedures (Xiaomi `fastboot`, OrangeFox, 16 KiB pages) that do not apply
to the S7. Their history remains in `A5XELTE_PROGRESS.md`, `NOTES.md`,
`docs/a5xelte-*.md` and git history. `tools/` still carries donor utilities from
those trees; only the S7 commands in `docs/herolte-howto.md` apply here.

Credits: Mesa/Panfrost, [HakiOS](https://github.com/oosexgang/hackios-xnu-kernel)
EAGL bridge (`gpu/hakios-gl`, see `gpu/hakios-gl/NOTICE.md`), Bergamota's EAGL
shim (`gpu/eagl`, see `gpu/eagl/NOTICE.md`), [ios-sweet](https://github.com/dipa-studio/ios-sweet),
[syncmodz/ios-s9](https://github.com/syncmodz/ios-s9), the LineageOS Exynos 8890
kernel for hardware tables, and the Galaxy Note FE port
([egemengunel/ios-a5xelte](https://github.com/egemengunel/ios-a5xelte)) for
Bluetooth, front camera, charger and GPU interrupt work. Display flip,
CoreAnimation timing, UI-thread migration and RAM banks follow
[Scion](https://github.com/Scion-Project/scion-kernel) and
[danstronics/ios-s9plus-exynos](https://github.com/danstronics/ios-s9plus-exynos).
Based on [orhunnx/ios-a5xelte](https://github.com/orhunnx/ios-a5xelte) (A5 2016).

There is no top-level `LICENSE` file in this fork or upstream; inherited files
carry their own notices (for example MIT, BSD-2-Clause, or APSL-2.0 for
Apple-derived code). Keep those notices and credits. Apple's software and vendor
firmware are not in this repository and must not be committed.
