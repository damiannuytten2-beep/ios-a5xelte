# Working on the HEROLTE port (Galaxy S7 SM-G930F, Exynos 8890)

- Read `HEROLTE_PROGRESS.md` and `docs/herolte-bringup.md` first; record new device evidence in the former. The A5XELTE files below are the reference implementation this port adapts.
- XNU trials may write only BOOT (`/dev/block/platform/155a0000.ufs/by-name/BOOT`). Keep the stock BOOT and a TWRP backup of EFS (IMEI) off the phone; never write EFS, RECOVERY or the bootloader partitions. Confirm every other partition write with the user first.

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
https://hackios.appaiproxy.com/SKILL.md):
- CLI: `TRACKER_URL=https://hackios.appaiproxy.com node ~/.local/share/iosonand/cli.mjs`, kept
  outside the repo; read it and check its sha256 before running it
  (2026-12-03: 3a9e6fa328df28b0227c047de01ac5c833464cf934ee26a75d7c2c6d9326cbe4).
- Ask once how tracker updates and release posts should go (auto / ask / off) and save the answer
  in `~/.config/iosonand/agent-prefs.json` (never committed). Current answer: updates `auto`,
  release posts `ask`.
- After a boot: `status-get` first, then `status-set` with the phone model, build, date and the log
  line, plus a public `--source`; `gpu-issue-add` / `gpu-issue-set` for GPU faults; `fork-sync` for
  a new best result.
- Always ask, and show the exact file and caption, before any image or video upload.
- Only claim what a log, capture or pushed doc shows; unproven stays `unknown`; no personal data,
  no vendor files, no keys in git.
- Registration: the claim and its lineage are recorded in `docs/herolte-port-plan.md` P1c.
  `TRACKER_QUEUE.md` (gitignored) holds writes that have not reached the tracker yet, and
  `cli.mjs flush` sends them; let one process own that file — stop a running retry loop before
  flushing by hand, or the two can drop or duplicate a line.

## Language and crate rule

- Rust first: import a crate (crates.io, or `akshaynexus/OneiOS` at rev
  `fc833875d06e0a200917fc0f9a73d9e91617626e`) before writing anything new; add new tools as `s7tool`
  subcommands, not as new scripts.
- C/C++ only where Rust cannot go: XNU, IOKit's C++ interfaces, patches to existing C/C++ (Mesa, the
  shim, the Metal plug-in), vendor ABIs.
- No Python in anything that ships or runs on the device; Python stays a dev-script language.
- Keep every licence and credit entry for imported crates and reused patches.
