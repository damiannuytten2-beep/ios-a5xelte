# Working on the HEROLTE port (Galaxy S7, Exynos 8890)

Read `HEROLTE_PROGRESS.md` and `docs/herolte-bringup.md` first; record new device evidence in the former. The A5XELTE files below are the reference implementation this port adapts.

## Active phone: SM-G930W8 (heroltebmc), 2026-12-26

- Phone: Samsung Galaxy S7 **SM-G930W8**, codename `heroltebmc` (Canada/BMC; bootloader `G930W8VLS4CRH1`; Exynos 8890; Mali-T880 MP12; 4 GB RAM; 32 GB UFS; 1440x2560 SAMOLED; `sec_ts` touch; CS47L91 audio; BCM4359C0 Wi-Fi/BT; Shannon 335 modem). Root is available with `adb root` on the installed LineageOS 19.1-20250523-UNOFFICIAL-herolte (Android 12, userdebug). Bootloader unlock state is not readable from props; do not claim it until checked.
- Working repo: `damiannuytten2-beep/ios-a5xelte`, branch `herolte` (fork of `wardevsa/ios-a5xelte@herolte`; upstream also has `herolte-ios18`, `herolte-ios26`, `herolte-ios27` experiments).
- Baseline: iOS 16.7.16 (iPhone X userland, 20H392) on native XNU, GLES through the EAGL bridge + Mesa Panfrost. This fork has `herolte-ios18` and `herolte-ios26`; upstream also has `herolte-ios27`. These branches are experimental. Midgard has no Vulkan, so metal2vulkan is not possible; Metal needs the experimental HeroMetal path (M4 drew the iOS 18 MercuryPoster wallpaper on the SM-G930F, but SpringBoard still uses GLES in tested builds on this line).
- Windows 11 native only: no WSL/WSL2, no Linux VM, no Docker. Use PowerShell; GitHub-hosted macOS runners do XNU/Mesa/iOS-root builds. On 2026-12-26 `macos-15-intel` XNU jobs were cancelled without a runner; `runner=macos-26-intel` built the baseline with Xcode 26.0.1 (see `docs/herolte-howto.md`).
- W8 partition layout differs from the SM-G930F notes: `/dev/block/by-name` has no `VENDOR`; `sda16` is `HIDDEN`, an ext4 filesystem with `/preload` content (not vendor firmware), and `/vendor` is `/system/vendor` on SYSTEM (`sda14`). Wi-Fi firmware blobs are in `/system/vendor/etc/wifi/` (`bcmdhd_*_c0_plus_blob`, `nvram.txt*`); Bluetooth HCD files are in `/system/vendor/firmware/` (`bcm4359C0_semco.hcd`, `bcm4359C0_murata.hcd`). The full W8 partition map is in `HEROLTE_PROGRESS.md` (2026-12-26 section).
- Private read-only backups (2026-12-26): `%LOCALAPPDATA%\iOSOnAnd\backups\s7-sm-g930w8-2026-12-26` (BOOT, RECOVERY, EFS, RADIO, PARAM, PERSISTENT, STEADY, CPEFS, CP_DEBUG, HIDDEN, PERSDATA; each re-read and SHA-256 verified). They contain EFS/IMEI data: keep them off git, uploads and cloud sync.
- Safety: XNU trials may write only BOOT (`/dev/block/platform/155a0000.ufs/by-name/BOOT`) after explicit user approval. Never write bootloader, EFS, RADIO, PARAM, PERSISTENT, STEADY, CPEFS or RECOVERY without explicit approval. USERDATA writes (iOS root, drop zone) erase Android data and need separate explicit approval and a verified backup. `HIDDEN` is a preload ext4 partition, not the vendor partition; firmware files are on SYSTEM.
- Status on this phone (2026-12-26): read-only survey, backups and host-only builds. Nothing flashed, no port code run on W8. Host-tested (not on the phone): `s7tool build-loader` outputs (hashes in `README.md`; details in `HEROLTE_PROGRESS.md`); baseline XNU built by xnu workflow run [51969399529](https://github.com/damiannuytten2-beep/ios-a5xelte/actions/runs/51969399529) on `macos-26-intel` with Xcode 26.0.1 at commit `47f21d5`: `kernel.development.herolte` 16,983,352 bytes, SHA-256 `e995f76297a7660ea70277894afea2acf6c1348ba1710a036b136e0d3170549d`, Cortex-A53 LSE check 0. All tracker `works` rows for `s7` are SM-G930F/other sources, not W8 evidence.

# Working on the A5XELTE fork

- For Samsung SM-A510F work, read `A5XELTE_PROGRESS.md` and `docs/a5xelte-migration-map.md` first. Record new device evidence in the former and commit completed changes. Keep private VM addresses, passwords, device dumps and downloaded Apple binaries out of git.
- Preserve recovery p11, EFS p3 and the existing Linux BOOT checkpoint. Current XNU trials may write only the explicitly authorized BOOT p10; the donor's Xiaomi `fastboot` and USERDATA instructions are not A5XELTE instructions.
- Keep build success, recovered kernel markers, physical screen reports and iOS runtime behavior as separate claims. `NOTES.md` below is SWEET donor history; do not edit it to imply Samsung behavior.

## Original SWEET contributor instructions (donor reference)

- Read `NOTES.md` before starting; it contains the project goal, hardware facts,
  current blocker, local artifact locations and the next concrete action.
- The user switches agents frequently. Update the active handoff in `NOTES.md`
  after each milestone and before stopping. Record commits, CI run IDs, exact
  build/boot results and unfinished work. Distinguish observations from guesses.
- Commit completed changes. Use `gh` for GitHub Actions kernel builds and logs.
  Local single-file cross-compiles are useful before spending a CI run.
- Device bring-up uses temporary `fastboot boot` images. Preserve the Android
  installation and partition backups. The user approved (2026-10-15) using
  internal UFS for iOS and said Android may be deleted: the iOS root goes
  into the existing `userdata` partition (no GPT changes). Keep bootloaders,
  recovery, modem, persist and the backups intact, and confirm each
  destructive step with the user before running it.
- Keep device dumps, serial numbers and downloaded Apple artifacts out of git.

## iOSOnAnd tracker

This port's per-phone status is on the iOSOnAnd tracker
(https://hackios.appaiproxy.com/device/s7), repo `damiannuytten2-beep/ios-a5xelte`, phone `s7`.
Follow the `iosonand-tracker` skill (`.claude/skills/iosonand-tracker/SKILL.md`; latest at
https://hackios.appaiproxy.com/SKILL.md). It is already claimed: the fork (id 772) is linked to
`s7`, and tracker login `damiannuytten2-beep` maintains device `s7` and this repo. Do not run
`repo-add` again.
- CLI (Windows path, outside the repo): `%LOCALAPPDATA%\iOSOnAnd\cli.mjs`. Set
  `$env:TRACKER_URL = "https://hackios.appaiproxy.com"`. Read the CLI and verify its SHA-256 before
  running it; when the server hash changes, re-download and diff before use.
  2026-12-26 SHA-256: `31c9db7b1441c5c6b6651cff2be7130bbd19f928a5e889015c6da772eab0c789`
  (replaces the 2026-12-03 copy `3a9e6fa3...`; the new CLI adds `--repo`, `device-get` and
  takeover commands). Skill SHA-256 (2026-12-26):
  `c8dbe566b5c2bcaeaed852efea7a41990985847cd623eb93780f7d46e9b825b0`.
- Login uses the gist proof (`node "%LOCALAPPDATA%\iOSOnAnd\cli.mjs" login`, `gh` must be logged
  in); the token stays outside the repo in `%USERPROFILE%\.config\iosonand\tokens.json`. Never
  ask for or commit tokens.
- Prefs (in `%USERPROFILE%\.config\iosonand\agent-prefs.json`, never committed), entry
  `damiannuytten2-beep/ios-a5xelte s7`: updates `ask`, release/progress posts `ask` (2026-12-26).
  Show the exact commands, detail text and source, and wait for a yes before every tracker write.
  Images/videos always need a separate yes with the exact file and caption.
- Use `--repo damiannuytten2-beep/ios-a5xelte` on status, feature, GPU, Apple-services, history and
  device result commands so each read or write targets this fork (omitting it targets the main
  repo `wardevsa/ios-a5xelte`). Read `status-get` / `device-get s7` before writing; ask before
  changing a row set by a maintainer; only claim what a public pushed doc or log shows, with the
  phone model, build and date, and a public `--source` (never a local path). Unproven stays
  `unknown`; no personal data, vendor files or keys in git.
- After a boot: `status-set` for each proved or broken area, `feature-add` / `feature-set` for
  notable features, `gpu-set` / `gpu-issue-add` / `gpu-issue-set` for GPU measurements or faults,
  and `fork-sync` for a new best result — all with user approval and after the evidence doc is
  pushed.
- If the tracker is unreachable, `queue ...` writes to the gitignored `TRACKER_QUEUE.md`; let one
  process own it and send with `flush`.

## Language and crate rule

- Rust first: import a crate (crates.io, or `akshaynexus/OneiOS` at rev
  `fc833875d06e0a200917fc0f9a73d9e91617626e`) before writing anything new; add new tools as `s7tool`
  subcommands, not as new scripts.
- `tools/s7tool` is the Rust helper. `s7tool build-loader` builds `shim/herolte` from PowerShell
  with the Arm GNU Toolchain in `%LOCALAPPDATA%\iOSOnAnd\arm-gnu-toolchain` (no `sh`, `awk` or
  `python3` needed); outputs `shim/herolte/out/probe.Image` and `xnu_boot.Image`.
- C/C++ only where Rust cannot go: XNU, IOKit's C++ interfaces, patches to existing C/C++ (Mesa, the
  shim, the Metal plug-in), vendor ABIs.
- No Python in anything that ships or runs on the device; Python stays a dev-script language.
- Keep every licence and credit entry for imported crates and reused patches.
