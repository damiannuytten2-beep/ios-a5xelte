# iOS on the Galaxy S7 (`herolte`, SM-G930F): research, base choice and port plan

Status: **plan only — nothing has been flashed, wiped or written to a phone.**
Date: 2026-12-03. Target device as reported at planning time: Samsung Galaxy S7; bootloader unlock was reported then, but the actual SM-G930W8 unlock state is still **unknown** (check Download mode before any write).

> **Superseded for the SM-G930W8 (2026-12-26):** the active phone is SM-G930W8 (`heroltebmc`), whose
> unlock state is unverified and which has **no `VENDOR` partition** (`sda16` is `HIDDEN` preload;
> firmware is in `/system/vendor` on SYSTEM `sda14`). For current status, commands and W8 differences
> use `README.md`, `AGENTS.md`, `HEROLTE_PROGRESS.md` and `docs/herolte-howto.md`. The rest of this
> file is the original 2026-12-03 plan, kept for history; lines mentioning VENDOR/`sda16` apply to
> SM-G930F notes only.

> Read this with `docs/herolte-howto.md` from the base repo open. That document is the
> authoritative build/flash procedure; this one is the plan around it.

## 0. One thing to confirm before anything else

"Samsung Galaxy S7" is two different phones with the same name:

| Variant | SoC | GPU | Port support |
| --- | --- | --- | --- |
| SM-G930F / G930FD / G930W8 / G930S/K/L | Exynos 8890 (S5E8890) | Mali-T880 MP12 | **Yes** — existing `herolte` port, this plan |
| SM-G930U / G930A / G930T / G930P / G930V / G930R4 / G9300 | Snapdragon 820 (MSM8996) | Adreno 530 | **No.** No existing port; bootloader normally locked |

**Confirmed by you (2026-12-03): SM-G930FD (Duos) or SM-G930W8 (Canada)** — both are Exynos 8890,
so the port applies; the base repo's howto lists them as untested but the same hardware as the
SM-G930F it was built on (the Duos only adds the second SIM).

The Exynos variant is the one with an unlocked bootloader and a working port, so this plan
assumes **SM-G930F (or G930FD/G930W8)**. If the model number in Settings → About phone → Model
number is a `G930U/A/T/P/V/R4/0`, stop: the GPU stack, the kernel tree and the flashing method
all change (freedreno/Turnip instead of Panfrost; the locked bootloader is most likely fatal).

Read it on the phone or over adb when it is plugged in (stock Android 8 has no `ro.soc.model`; a
LineageOS 18.1 build may, so try it and fall back either way):

```sh
adb shell getprop ro.product.model      # SM-G930F
adb shell getprop ro.product.device     # herolte  (hero2lte = S7 edge)
adb shell getprop ro.board.platform     # exynos8890
adb shell getprop ro.boot.hardware
adb shell getprop ro.boot.flash.locked  # 0 = unlocked (may be absent on this bootloader)
adb shell getprop ro.boot.warranty_bit  # 1 = Knox tripped
cat /proc/cpuinfo                       # 4x Mongoose + 4x Cortex-A53 = Exynos
```

## 1. Hardware (what the port has to drive; the last column is what the existing port already does — §4 is the summary)

Sources: LineageOS `android_kernel_samsung_universal8890` (`exynos8890.dtsi`,
`exynos8890-herolte_common.dtsi`), `ivoszbg/uniLoader` `board-herolte.c`, the port's
`docs/herolte-bringup.md`, GSMArena/Wikipedia. "Verified" means seen on this phone by the port, not just read from a DTS. The State column is only
"what the existing port already proves"; §4 is the status summary.

| Block | Detail | State |
| --- | --- | --- |
| SoC | Exynos 8890 (Exynos 8 Octa), 14 nm, part S5E8890 | — |
| CPU | 4× Mongoose M1 @ 2.29–2.6 GHz + 4× Cortex-A53 @ 1.59 GHz, **ARMv8.0-A** (no LSE atomics, no PAC → arm64, not arm64e) | All 8 cores run, 2288 MHz, thermal limit |
| GPU | ARM Mali-T880 MP12 @ 650 MHz, **Midgard v5** | GLES works via Panfrost; Metal in progress |
| RAM | 4 GB LPDDR4, two DRAM banks | ~3 GiB usable with the RAM-bank patches |
| Storage | 32/64 GB **UFS 2.0** on `0x155a0000` (Exynos UFS host) | R/W root in USERDATA |
| Display | 5.1" 1440×2560 Super AMOLED, panel **Samsung S6E3HA3 or S6E3HF4** (the board DT carries both `lcd_info` nodes; WQHD, 60 Hz, DSI HS 897 Mbps); Exynos DECON_F `0x13960000` + DSIM `0x13900000`, VGR0 scaler | Works; iOS draws 750×1334 @2x (iPhone 8 identity) and the panel scaler fits it |
| S-Boot framebuffer | `0xe2a00000`, 1440×2560 ARGB8888, stride 5760 | Used by the shim |
| Touch | Samsung LSI **`sec_ts` @ I²C `0x48`** on HSI2C `0x14e10000`, 28×16 lines, 4095×4095, IRQ GPA1-0, firmware `tsp_sec/hero.bin`, rails `tsp_io`/`tsp_avdd` (the port names S2MPS16 LDO32/33; the DT also has an S2MPB02 3.3 V `TOUCH_VDD_3.3V` rail — confirm before changing). The S7 **edge** uses a different chip (`stm,fts_touch` @ `0x49`), so don't borrow its touch code | Works, but only if iOS is started from TWRP |
| PMIC | S2MPS16 @ `0x66` on HSI2C `0x10550000` | — |
| Buttons | Power GPA2-4, Vol− GPA0-4, Vol+ GPA0-3, Home GPA0-5; capacitive back/recent keys on a Cypress **CY8CMBR3145** over I²C-GPIO `0x20` | Works (keys not yet) |
| Wi-Fi | Broadcom **BCM4359** over PCIe; firmware from the phone's own vendor files (`VENDOR` on SM-G930F; `/system/vendor` on SM-G930W8) | WPA2 + internet works (upstream SM-G930F, not verified on W8) |
| Bluetooth | Same Semco BCM4359C0 module, in-kernel HCI | Scans/links devices |
| Audio | **Cirrus Logic CS47L91** (Arizona) on Exynos I2S0, Samsung `lucky-arizona` machine driver, driven by an AudioServerPlugIn (`gpu/hakios-audio`, `heroaudio=3`). The Note FE uses the same codec, so its audio work is a donor | Loudspeaker works |
| Video codec | Samsung **MFC**: H.264 and HEVC per Samsung's codec list; 4K30 capture. HEVC *encode* is the capability to measure on the phone, not a given | Not driven yet — see §6 |
| Camera | Front Samsung S5K4E6 5 MP | Works (Note FE donor) |
| Camera | Rear S5K2L1 / IMX260 12 MP | Not working |
| Modem | Samsung Shannon; Android brings it up with proprietary `cbd`/`rild` over `/dev/umts_ipc0` | Not working — hardest item |
| Sensors | Accel/gyro/prox/baro/HRM | Not working |
| Haptics | Motor driven by the kernel | iOS does not drive it (CoreHaptics server does not start) |

## 2. Why the Samsung boot path is different

* **No `fastboot`, at all.** Samsung's S-Boot exposes **Download mode** (Vol− + Home + Power) and
  is written with **Odin** (Windows) or **heimdall** (Linux). There is no `fastboot boot`; the
  HackiOS/`ios-sweet` "boot from RAM, flash nothing" route does not exist here.
* **Mu-Silicium has no Exynos 8890 device** (its Exynos list is S8/8895, Note 20/9830, S24/2400).
  So the UEFI-based bases (HackiOS, UniXNU) are not available either.
* This phone instead boots **S-Boot → the loader in the BOOT partition** (`shim/herolte/`) → XNU.
  Only the BOOT partition is written for kernel trials; iOS's root lives in USERDATA. (Installing
  TWRP, once, writes RECOVERY — see P0.)
* Recovery: TWRP (Vol+ + Home + Power) is the working environment for flashing and log pulls, and
  iOS must be **started from TWRP** — a plain reboot leaves the touch panel unpowered.

## 3. What already exists (closest first)

| Repo / branch | Phone | State | What it gives us |
| --- | --- | --- | --- |
| `wardevsa/ios-a5xelte` @ **`herolte`** | **S7 SM-G930F** | iOS 16.7.16 to the home screen: GPU (GLES/Panfrost), Wi-Fi, BT, sound, front camera, brightness, battery | **The base.** It carries 271 numbered kernel patches `0001`–`0345` in `xnu/patches/` (the herolte board target starts at `0200`; the series continues to `0345-herolte-v80emu.patch`), `shim/herolte/`, `tools/mkadt_herolte.py`, `tools/herolte-*`, `gpu/{eagl,mesa,metal,hakios-gl,hakios-audio,camera}`, 9 CI workflows |
| same repo @ `herolte-ios26` | S7 | iOS 26.6.2 boots, CPU drawing, `backboardd` restarts, Control Center empty | The iOS 26 future path; no OpenGL there, so it needs Metal |
| same repo @ `herolte-ios18` | S7 | **Conflicting:** the upstream README (2026-11-15) said it did not boot; the tracker's `s7` best result says iOS 18.7.8 reached SpringBoard with no GPU. Treat as unverified | Experimental |
| `egemengunel/ios-a5xelte` @ `gracerlte` | Galaxy Note FE (same Exynos 8890) | iOS 16.7.16 with GPU, Wi-Fi, sound, BT scan, front camera | Donor for BT/camera/GPU IRQ (already merged as patch `0342`) |
| `zoltansepsi2021-afk/ios-s7edge` @ `community-v6` | S7 edge (same SoC) — **a fork of the S7 tree** (`parent: wardevsa/ios-a5xelte`) | README: V5.2 baseline iOS 16.7.16, V6 a candidate with hardware validation pending. Tracker (2026-12-01): haptics, keyboard, thermal, GLES (15–31 fps), boot, Wi-Fi, audio, battery, gpu `works`; touch, stability, bluetooth, camera, metal `in-progress`; video-encode, face-id `broken`. Its `sensors` row says `works` but its own detail says "not verified", and the README defers motion sensors — so **sensors are unverified** | **Donor for haptics, thermal, keyboard** and its S7-edge display/touch fixes: same base, so the code applies with little translation |
| `Floppikrob/ios-galaxy-s8` @ `main` | Galaxy S8 (SM-G950F, Exynos 8895, `dreamlte`) | iOS 16.7.16 to the **lock screen**, CPU-rendered, from the same S-Boot → BOOT-partition loader path; no GPU (its README: the Mali-G71 "cannot run iOS's Metal / AGX drivers, so hardware graphics is not realistic") | **Donor for P6**: its loader powers the touch rails through the PMIC (S8: S2MPS17 LDO34/35 over SPEEDY) and it keeps the ramoops + USERDATA log ring — the closest solved version of the S7's touch-power bug |
| `orhunnx/ios-a5xelte` @ `main` | Galaxy A5 2016 (Exynos 7580) | XNU enters, iOS userland not reached; **MIT** | The ancestor: 4 KiB pages, non-LSE A53, GICv2, Samsung loader |
| `hoaan1911/ios-on7xelte` | A5/J7/S7 combined | Older herolte state: boot to "Hello", no GPU | History only |
| `DokuroMitsukai/UniXNU-hero2lte` | S7 edge | 86 KB repo, UEFI attempt | Thin; not a base |
| `dipa-studio/ios-sweet` (MIT) | Redmi Note 10 Pro | CPU-only home screen | Ancestor of the whole family; docs and root-tweak scripts |
| `Scion-Project/scion-kernel` + `xnu` | Galaxy S9, Pixel 10 | Daily-usable iOS 16.5; Metal/AIR work | **Donor for Metal on Mali** (AIR → NIR → Gallium) and display timing |

The tracker's own references, in the order the brief asks for them:

* `references --chip "Exynos 8890"` → S7, S7 edge, Note FE: `gpu` works on all three; the S7 edge
  and Note FE also carry an explicit `gles` = works; `metal` is in progress on the S7 edge and broken
  on the Note FE. The S7 page has **no `gles` or `metal` row yet** — that is a gap to fill with your
  own measurement, not something to copy.
* `references --chip "S5E8890"` → **nothing**: the tracker indexes the marketing name, not the part
  number, so search `Exynos 8890`.
* `references --gpu "Mali-T880"` → the same three; `references --gpu "Mali Midgard"` adds the rest of
  the family (J7 Prime T830, J3 2017 and Kindle Fire T720, P8 Lite 2017, Tab A 2016, S6 edge+ T760,
  A5 2016 T720) — smaller GPUs, same Panfrost driver, useful for comparing driver bugs.
* `components wifi` → only `Ath12kWifi` (Qualcomm ath12k); `components mali` → nothing. The catalogue
  has no BCM4359 and no Panfrost entry, so for this phone the port's own `gpu/mesa` and Wi-Fi code is
  the reference, not the catalogue.
* `references --area metal` → the Mali-Metal precedents are S20 (Mali-G77), realme 8i (Mali-G57) and
  Pixel Fold (Mali-G710): all newer Mali generations than Midgard, but they show the AIR-translation
  route end to end. Scion (S9) and `malthiscode/ios-b1lte` (G76) stay the closest donors.
* `status-get --device s7-edge` and `history s7-edge` (2026-12-01): boot, Wi-Fi, audio, battery, gpu,
  gles, thermal, haptics, keyboard, sensors `works`; touch, stability, bluetooth, camera, metal
  `in-progress`; video-encode and face-id `broken`; brightness `unknown`.

There is **no UniXNU porting record** for herolte (`porting --codename herolte` is empty), so
UniXNU's per-area format cannot be applied here.

## 4. What works on the S7 today, and what the gaps are

Working (port README + tracker, iOS 16.7.16): boot, all 8 cores, ~3 GiB RAM, UFS read/write root,
GPU via OpenGL ES + Panfrost, display with tearing-free double buffering and the panel scaler,
touch, buttons, battery, brightness, Wi-Fi (WPA2, Safari), Bluetooth scanning, loudspeaker, front
camera, stock iOS 16 wallpaper, Control Center blur.

Not working: **Metal** (Today view / App Library blurs are black), modem, rear camera, sensors,
deep sleep, haptics from iOS, wallpaper-gallery thumbnails, Siri voices. Touch needs a TWRP boot.
Code changes for the Today/App Library blur and the wallpaper-gallery thumbnails
were written on 2026-12-26 (`HEROLTE_PROGRESS.md`) and are not yet tested on a phone.
`video-encode` has no implementation, which is exactly why widget snapshots stay white (§6).
No frame rate has been recorded for this phone on the tracker; the S7 edge reports 15–31 fps and
the Note FE 33 fps on the same GPU.

## 5. Base project to fork

**Fork `wardevsa/ios-a5xelte`, branch `herolte`.** Reasons:

1. It is the only tree that runs iOS on this exact phone, and it is the one the tracker's `s7`
   entry already cites.
2. Same SoC + same GPU as the Note FE and S7 edge donors, so their code applies with the least
   translation.
3. Its own `AGENTS.md` already encodes the safety rules (write only BOOT, keep stock BOOT and an
   EFS backup off the phone, never touch EFS/RECOVERY/bootloader).

Not the base: **HackiOS/`ios-sweet`** (no fastboot boot on Samsung, no Mu-Silicium UEFI for
8890), **UniXNU** (no record for this SoC, and its boot manager needs UEFI), **Open Mapple**
(MediaTek), **Scion** (Exynos 9810/S9 — its *Metal* code is still the donor), **OneiOS**
(side-by-side under One UI, i.e. Android stays; the S7 is not a Galaxy with One UI 6/7 anyway).
Those calls are checked against the tracker's server-rendered projects page (`?tab=repos&family=HackiOS`,
which lists every family) and each project's README; that page lists the S7 edge port as a **fork of the S7 tree**, which is
exactly why it is a donor and not a rival base.

**Licensing, checked before copying:** `orhunnx/ios-a5xelte` is MIT and `dipa-studio/ios-sweet` is
MIT, so the inherited tree is MIT; **`wardevsa/ios-a5xelte` has no top-level LICENSE file**, so
treat its own new code as "ask before copying" and credit it. Scion's tree is MIT by its own docs (GitHub reports NOASSERTION — read its NOTICE),
`malthiscode/ios-b1lte` (the Bifrost Metal donor) is BSD-2-Clause, Mesa/Panfrost is MIT.
GPL kernel code (LineageOS, Samsung) is a **reference only** — the XNU side is written against it,
never linked or copied into the MIT tree. The S8 donor is mixed: its XNU patches are APSL-2.0, its
`shim/dreamlte/touch_probe.c` is GPL-2.0, and the rest has no stated licence — read that loader as a
reference, never copy the GPL parts into this tree.

## 6. GPU: what is possible on Midgard, and the known failures

Facts that shape the whole graphics plan:

* Panfrost covers **Midgard v5 (T880)** for OpenGL ES 3.1 / GL 3.1 but **no Vulkan**: PanVK covers
  Bifrost (1.3) and Valhall v10+ (1.4), not Midgard. So `metal2vulkan` + Turnip/PanVK — the usual
  Metal route on Adreno and Valhall — **cannot work here**.
* The only Metal route on Midgard is the one Scion and `ios-b1lte` use: **Apple's AIR bitcode →
  NIR → Panfrost Gallium**, with a Metal plug-in (`libhakiosair`/`air_metal.c`) loaded into
  `backboardd`. The port already has this in `gpu/mesa/air-herolte.py` and has compiled and drawn
  MercuryPoster pipelines on the T880 (`docs/herolte-metal.md`, boots 18k39–18k45).
* iOS 26's Core Animation **has no OpenGL path**, so iOS 26 needs Metal; iOS 16.7.16 is the
  usable baseline until Metal lands.

Known failures to inherit, not rediscover (white widgets and black UI are tracker `gpu-issues` rows; the fault-hang and OOM rows are port reports, not tracker rows):

| Symptom | Cause | Fix that works |
| --- | --- | --- |
| **White widgets / white app snapshots** | iOS writes snapshots as HEIC via CMPhoto, which needs a hardware HEVC encoder from VideoToolbox; without one `CMPhotoCompressionSessionAddImage` fails (`hvc1`, −12900), so the widget stays white | Publish Apple's `AppleVideoToolboxParavirtualizationDriver` and back it with the phone's encoder (OneiOS uses MediaCodec); iOS 27 also needs the tile session (`ests`, `epti`, `etil`, `ecti`) |
| **Black widgets / blurs / lock screen** | A Metal path that fails (refused heap, function, format) draws black | Read the Metal plug-in log for the refusal; keep widgets on the CPU/GLES path until Metal covers them (Pixel 4 does this) |
| **GPU fault hangs** | Driver fault with no recovery | Recover and log the fault instead of hanging (Tab S7+ port) |
| **GPU OOM** | Heavy wallpapers on 4 GB phones | Cap surfaces; the S7 has ~3 GiB usable, so this is a live risk |

For the S7 the encoder is the **Exynos MFC**, which does H.264 and HEVC encode. Exynos 8890 lists
H.265 among its codecs and 4K30 capture, so backing VideoToolbox with MFC is plausible — but the
profile/level iOS asks for must be measured on the phone before claiming anything.

## 7. Language and crate rules (apply to every future session in this repo)

Do not rewrite logic that already exists in a popular crate or in a reference repo. Cargo first:

* **crates.io** for standard formats/protocols: `uefi`, `android-sparse`, `lzfse_rust`, `lzma-rs`,
  `flate2`, `zip`, `plist`, `simple_asn1`, `object`, `goblin`, `gimli`, `addr2line`,
  `macos-unifiedlogs`, `ureq`, `clap`, `sha2`, `md-5`.
* **`akshaynexus/OneiOS` library crates** (MIT) as git dependencies, pinned:
  `rev = "fc833875d06e0a200917fc0f9a73d9e91617626e"`
  (2026-12-03). The ones this port needs:
  `oneios-image` (remotezip IPSW range fetch, im4p/LZFSE, AEA, mountless APFS read/copy/info,
  hashes, seed-pack), `oneios-imagebuild`, `oneios-tweaks` (root tweaks, launchd/Mach-O hooks),
  `oneios-ios` (ad-hoc Mach-O codesign, macho-check, TBD from DSC), `oneios-sym` + `oneios-ksym`
  (DSC and kernel panic symbolizers), `oneios-log` + `oneios-ioslog`, **`oneios-a64`**
  (arm64e PAC/LSE/FP16 → ARMv8.0 lowering/census — the S7 has no PAC and the port already carries
  a v80 emulation patch), `oneios-phone` (adb staging, sparse write), `oneios-prelink`,
  `oneios-kernel`, `oneios-package`, `oneios-serve`, `oneios-conf`, `oneios-json`, `oneios-common`.
  Example line:
  `oneios-a64 = { git = "https://github.com/akshaynexus/OneiOS", rev = "fc833875d06e0a200917fc0f9a73d9e91617626e" }`
* **CLIs instead of reimplementing** (both MIT; read their READMEs):
  `cargo install --git https://github.com/akshaynexus/OneiOS oneios-tool` (all crates above in one
  binary), and `cargo install --git https://github.com/akshaynexus/iOSPlus10 op10tool`
  (`rev 146e889430bab755329dde7104cc0fa002f44bfb`) for `img2simg`/`simg2img`, `im4p`, `hfs-size`,
  `ipsw-get`. Note: op10tool's UEFI/fastboot features do not apply to a Samsung phone; do not plan
  around them.
* **New Rust only where nothing covers it**: a `s7tool` workspace in `tools/s7tool/` with
  subcommands `boot` (Samsung BOOT packing: stock header + DTBs + payload — `herolte-pack-boot.py`
  is the reference), `flash` (verified chunked/sparse USERDATA write over adb), `log`
  (pull + parse + symbolicate via `oneios-log`/`oneios-sym`), `adt` (ADT generation around
  `mkadt_herolte.py`), `a64` (census/lowering via `oneios-a64`).
* **C/C++ only where Rust cannot go**: XNU itself, IOKit's C++ interfaces, patches to existing
  C/C++ (Mesa, the shim, the Metal plug-in), vendor ABIs. **No Python in anything that ships or
  runs on the device**; Python is fine for dev scripts. Existing `tools/*.py` stay as they are
  until a subcommand above replaces them.
* Credit and license: keep `NOTICE`/credits entries for every imported crate and reused patch.

## 8. Ordered plan

Each step lists what proves it. Nothing is claimed on the tracker until its proof is public.
Phase labels run P0–P11; the document's own sections are §0–§10, so "§9" is a section, never a phase.

### P0 — Device identity and a way back (before any write)

1. Confirm the exact model string on the phone is `SM-G930FD` or `SM-G930W8` (§0) — same SoC, so
   only the second SIM and the region firmware differ.
2. On the phone: Settings → Developer options → **OEM unlock** on; already-unlocked phone keeps it.
3. Install TWRP for `herolte` (`ananjaser1211/android_device_samsung_hero`, Apache-2.0 device tree)
   with Odin/heimdall.
4. **Back up before anything else** (TWRP, `adb pull`), by partition *name*, never a guessed number:
   `EFS` (without it there is no IMEI ever again), `BOOT`, `RECOVERY`, `modemst1`, `modemst2`, `fsg`,
   `fsc`, `persist`. Keep them off the repo and off any cloud folder. On the port's tested phone the
   by-name links resolve to BOOT `sda5`, VENDOR `sda16`, USERDATA `sda18`; on SM-G930W8 there is no
   VENDOR and `sda16` is `HIDDEN` (see `HEROLTE_PROGRESS.md`). Check yours first and do not copy these numbers.
5. Verify what a reboot does: Download mode (Vol− + Home + Power) → heimdall `print-pit` to read the
   partition table, and TWRP → `adb devices` → `ls -l /dev/block/platform/155a0000.ufs/by-name/`.

Risk: Knox warranty bit flips to 1 permanently (Samsung Pay/Pass and some banking apps die);
USERDATA is erased in P2; a wrong partition write can brick. The write set, per phase: **TWRP install
→ RECOVERY** (once, and back up stock RECOVERY first), **kernel trials → BOOT**, **iOS root →
USERDATA**. EFS, the bootloader and every other partition are read-only for this project.

### P1 — Fork, claim, first commit (this is the "start")

#### P1a — fork and branch

```sh
gh auth login                                  # you, once (the tracker's gist proof needs it)
gh repo fork wardevsa/ios-a5xelte --clone      # origin = your fork, upstream = wardevsa
cd ios-a5xelte
git fetch origin --prune                       # a fork carries all branches
git switch herolte
gh repo edit --default-branch herolte          # the port is the branch people should see
```

#### P1b — the first commit

Contents (nothing else): `.claude/skills/iosonand-tracker/SKILL.md`, the
`## iOSOnAnd tracker` section in `AGENTS.md` (plus the §7 language/crate rule), the `.gitignore`
lines (`.env`, `.env.*`, `cli.mjs`, `TRACKER_QUEUE.md`), and this plan. Install the skill first:

```sh
mkdir -p .claude/skills/iosonand-tracker
curl -fsSLo .claude/skills/iosonand-tracker/SKILL.md https://hackios.appaiproxy.com/SKILL.md
```

The `AGENTS.md` section, verbatim:

```markdown
## iOSOnAnd tracker

This port's per-phone status is on the iOSOnAnd tracker
(https://hackios.appaiproxy.com/device/s7), repo `<you>/ios-a5xelte`, phone `s7`.
Follow the `iosonand-tracker` skill (`.claude/skills/iosonand-tracker/SKILL.md`; latest at
https://hackios.appaiproxy.com/SKILL.md):
- CLI: `TRACKER_URL=https://hackios.appaiproxy.com node ~/.local/share/iosonand/cli.mjs`, kept
  outside the repo; read it and check its sha256 before running it
  (current: 3a9e6fa328df28b0227c047de01ac5c833464cf934ee26a75d7c2c6d9326cbe4).
- Ask once how tracker updates and release posts should go (auto / ask / off) and save the answer
  in `~/.config/iosonand/agent-prefs.json` (never committed).
- After a boot: `status-get` first, then `status-set` with the phone model, build, date and the log
  line, plus a public `--source`; `gpu-issue-add` / `gpu-issue-set` for GPU faults; `fork-sync` for
  a new best result.
- Always ask, and show the exact file and caption, before any image or video upload.
- Only claim what a log, capture or pushed doc shows; unproven stays `unknown`; no personal data,
  no vendor files, no keys in git.
```

Language and crate rule — write this into `AGENTS.md` as well, not just here:

- Rust first: import a crate (crates.io, or `akshaynexus/OneiOS` at rev
  `fc833875d06e0a200917fc0f9a73d9e91617626e`) before writing anything new; add new tools as `s7tool`
  subcommands, not as new scripts.
- C/C++ only where Rust cannot go: XNU, IOKit's C++ interfaces, patches to existing C/C++ (Mesa, the
  shim, the Metal plug-in), vendor ABIs.
- No Python in anything that ships or runs on the device; Python stays a dev-script language.
- Keep every licence and credit entry for imported crates and reused patches.

#### P1c — register the repo on the tracker (run 2026-12-03; kept as the record)

**Run on 2026-12-03 from commit `e889e0d`.** The tracker's GitHub-backed login answered 503 (its
server-side quota), so these writes were staged in `TRACKER_QUEUE.md` (gitignored) and are sent with
`cli.mjs flush` once login works — **still pending as of 2026-12-03T04:00Z**, so the `s7` page does
not list this repo yet.

```sh
export TRACKER_URL=https://hackios.appaiproxy.com
R=damiannuytten2-beep/ios-a5xelte
node ~/.local/share/iosonand/cli.mjs login
node ~/.local/share/iosonand/cli.mjs repo-add $R --device s7 --branch herolte \
  --best-result "No run on this phone yet; base is wardevsa/ios-a5xelte@herolte"
node ~/.local/share/iosonand/cli.mjs repo-lineage $R --base wardevsa/ios-a5xelte \
  --relation fork-of --note "the herolte tree this fork is taken from"
node ~/.local/share/iosonand/cli.mjs repo-lineage $R --base orhunnx/ios-a5xelte \
  --relation derived-from --note "A5 2016 ancestor (MIT): 4 KiB pages, non-LSE A53, GICv2, Samsung loader"
node ~/.local/share/iosonand/cli.mjs repo-lineage $R --base dipa-studio/ios-sweet \
  --relation derived-from --note "ios-sweet line: UFS root, HFS+ and root-tweak scripts"
node ~/.local/share/iosonand/cli.mjs repo-lineage $R --base egemengunel/ios-a5xelte \
  --relation uses --note "BT, front camera, GPU IRQ (patch 0342)"
node ~/.local/share/iosonand/cli.mjs repo-lineage $R --base zoltansepsi2021-afk/ios-s7edge \
  --relation uses --note "haptics, thermal, keyboard (same base)"
node ~/.local/share/iosonand/cli.mjs repo-lineage $R --base malthiscode/ios-b1lte \
  --relation uses --note "Panfrost Metal fixes (BSD-2-Clause)"
node ~/.local/share/iosonand/cli.mjs repo-lineage $R --base Scion-Project/scion-kernel \
  --relation uses --note "Metal AIR->NIR over Panfrost, display timing"
```

The `s7` page had **no maintainer and one fork with an empty branch** before this; the claim makes
this fork the page's repo, with branch `herolte`. Then add an `in-progress` row only for the areas
the page lacks, each citing the pushed plan:

```sh
node ~/.local/share/iosonand/cli.mjs status-set s7 gles in-progress \
  --detail "fork of wardevsa/ios-a5xelte@herolte: upstream draws the iPhone X iOS 16.7.16 UI through Mesa Panfrost; planned baseline, not yet run on this phone (2026-12-03)" \
  --source https://github.com/damiannuytten2-beep/ios-a5xelte/blob/e889e0d484aeddd7674c93c3351f957ce84892f1/docs/herolte-port-plan.md
```

`metal` and `video-encode` get the same treatment. Do **not** rewrite the rows the page already has
(`boot`, `touch`, `wifi`, `audio`, `gpu`, …): those are upstream claims with their own sources, and
replacing `works` with your own `in-progress` would weaken them. Do **not** call `gpu-set` until you
have measured fps on your phone.

### P2 — Reproduce the baseline on your phone

1. Kernel: push to `herolte`, run the `xnu` workflow (`MACHINE_CONFIG=HEROLTE`), download
   `kernel.development.herolte`.
2. iOS root: **private** repo, `ios-root` workflow (downloads the iPhone X 16.7.16 IPSW members,
   stages HFSX, publishes `root.img.gz.part00..02` + `d22ap.adt`). The workflow refuses to run in
   a public repo — keep it that way.
3. GPU userland: `mesa-ios` workflow → Panfrost + EAGL bridge + audio plug-in + `hero-run`.
4. Loader and BOOT: `shim/herolte` build, `tools/mkadt_herolte.py --bank2 --bank2-mb 2048 --iphone8`,
   `tools/herolte-adt-ram-banks.py`, then `tools/herolte-pack-boot.py pack boot-stock.img ...`.
5. Flash: `herolte-flash-root.py` into USERDATA, then BOOT (both by partition name; `sda18` and
   `sda5` on the tested phone) with the saved Samsung header, verify the SHA-256 read-back, reboot.
6. Proof: `tools/herolte-log-pull.py` → commit the log (or a `docs/` record) → tracker `boot works`
   with your own detail, and `fork-sync --best-result`.

Exit criteria: home screen, Wi-Fi join, sound, touch after a TWRP boot, and a committed log naming
your model and build.

Risk: first boot takes minutes; a panic needs Vol−+Power, then TWRP. This is where USERDATA is first
erased.

### P3 — Board details and memory map, verified rather than assumed

Run the port's `shim/herolte/probe` stage (no XNU): it prints EL, FDT address, load address,
MIDR/MPIDR, granule, `CNTFRQ` and the ramdisk range on screen, then returns to TWRP. Reconcile with
`docs/herolte-bringup.md`: GIC-400 at `0x11001000`/`0x11002000`, 26 MHz timer PPI 11 → INTID 27,
DECON_F `0x13960000` (HW trigger `0x1010` at `+0x70`), UFS at `0x155a0000`, RAM
`0x80000000+0x7e400000` and `0x880000000+2 GiB`, reservations ESS `0x86000000`, ECT `0xa0000000`,
ION `0xe0000000..0xeee00000`. Record every deviation in `HEROLTE_PROGRESS.md`.

Risk: each probe overwrites BOOT — keep the stock image both on the PC and on the phone, and re-flash
it before changing direction.

### P4 — Display

It works already; the defects to fix:

* Brightness floor and the `home-button-type` choice (1 = Home button; gesture mode 2 breaks the
  status bar at this size) — `docs/herolte-howto.md`, patch `0343`.
* Panel scaler (VGR0) versus GPU scaling (`herovgr=0`), and the two-frame flip that removed tearing
  (patch `0322`).
* Optional: zero-copy display (the port lists it as next work).

Risk: display changes are the quickest way to a black screen; keep the last known-good BOOT image and
the exact boot-args that produced it.

### P5 — Storage

UFS driver works read/write for the HFSX root in USERDATA. Harden: verify every chunk's SHA-256,
keep the flash resumable (`--state`), and never widen writes past USERDATA. A `/data`-unmounted
TWRP is mandatory before flashing.

Risk: USERDATA writes are the destructive ones — P2 already erased Android from it, so from here a
bad write costs the iOS root, not your Android data. The external SD card is never touched.

### P6 — Touch and buttons

* Touch dead after a plain reboot → power the `sec_ts` rails in the loader/kernel instead of relying
  on TWRP: `xnu/patches/0211`, `shim/herolte/`, `hero*` boot-args. Confirm the rail first
  (`tsp_io`/`tsp_avdd`; the port names S2MPS16 LDO32/33, the DT also has S2MPB02 `TOUCH_VDD_3.3V`).
  `Floppikrob/ios-galaxy-s8` already does this on the next chip: its loader powers the S6SY761's
  rails from the PMIC before XNU starts — read its loader first.
* The capacitive back/recent keys (Cypress CY8CMBR3145) are not driven yet; the bring-up doc lists
  them as "for later".
* `home-button-type` stays 1 (Home button); gesture mode 2 brings a red status bar at this size.

Risk: guessing a regulator can brown out the panel or the touch IC; confirm `tsp_io`/`tsp_avdd` in the
DT and in a boot log before writing code.

### P7 — GPU acceleration, then Metal

1. Keep the working GLES path and **record a frame rate yourself** (the tracker has none for this
   phone) — then `gpu-set s7 --method gles --stack "CoreAnimation -> EAGL -> Mesa Panfrost ->
   kernel job service -> Mali-T880 MP12" --fps <measured> --fps-note "<where/when>" --repos
   <you>/ios-a5xelte --source <commit>`.
2. Metal, following `docs/herolte-metal.md` and the repo's own M1/M2 milestones: `air_metal_test`
   on MercuryPoster's `default.metallib`, then `hero_metal_test` for pipelines and draws, then the
   `QuartzCore` uber shaders (commits `31b023d4`, `59bd6441`, `50c342dd`) and the watchdog fallback
   to GLES (`1d963c40`). Donor fixes: `Scion-Project/scion-kernel` (`tools/mesa/air`,
   `air_metal.c`, `docs/metal.md`) and `malthiscode/ios-b1lte` (BSD-2) for Panfrost+Bifrost.
3. Only when Metal draws: `metal` = works (or in-progress while partial), and the black-blur and
   wallpaper issues logged as `gpu-issue-add` with the plug-in's refusal as cause.

Do not chase `metal2vulkan`: no Vulkan on Midgard.

Risk: Metal work can hang `backboardd`; keep the GLES fallback watchdog (`1d963c40`) and expect GPU
OOM on a ~3 GiB device with live wallpapers.

### P8 — Video encode (the white-widget fix)

Back `AppleVideoToolboxParavirtualizationDriver` with the **MFC** encoder: a kernel service that
exposes the MFC as the paravirtual encoder, plus the HEVC tile session for iOS 27 later. Read
`akshaynexus/OneiOS` `kernel/patches/oneios-hosted/codec/README.md` and `runtime/bridges/encoder`
(Rust, MIT) for the shape of the bridge, and `DenialOfGravity/ios-redfin` for a Venus/VideoToolbox
implementation. Exit criteria: a widget snapshot writes and displays, plus hardware video decode
for the wallpaper/Photos. Prove with the log line and a photo (asked before uploading).

Risk: speculative until the MFC's HEVC profile/level matches what CMPhoto asks for; measure it before
recording anything as working.

### P9 — Wi-Fi, Bluetooth, audio

All three work on the upstream SM-G930F; the work is robustness and repeatability: firmware from
the phone's own vendor files (`VENDOR`/`sda16` on SM-G930F, `/system/vendor` on SM-G930W8), WPA2 join
without a committed passphrase, and the audio lab workflow for the codec path.
Nothing here needs new drivers first.

Risk: Wi-Fi firmware and the network passphrase are device- and person-specific — never commit them.

### P10 — The remaining gaps, in value order

Rear camera (S5K2L1/IMX260; front is done) → sensors → deep sleep → haptics via CoreHaptics →
modem last (Shannon needs Samsung's `cbd`-style boot sequence over `/dev/umts_ipc0`; likely the
least tractable item and not worth blocking on). Borrow haptic/thermal *reference* code from
`zoltansepsi2021-afk/ios-s7edge` — same base, so it ports with little translation; its motion-sensor
claim is unverified (see §3).

Risk: the modem may be a dead end (Samsung's proprietary `cbd` boot sequence); timebox it last.

### P11 — Tracker, every time

After each boot that proves or breaks something: `status-get` first, then one `status-set` per
changed area with the phone model, build, date and the log line; `feature-add` for uncommon working
hardware; `gpu-issue-add`/`gpu-issue-set` for faults; `fork-sync` for a new best result. Images and
videos: **always ask first**, with the exact file and caption. Preferences live in
`~/.config/iosonand/agent-prefs.json`.

## 9. Risks, in order of how much they hurt (the phases above repeat the ones that apply to them)

1. **Wrong variant** (Snapdragon 820): the plan above does not apply; stop and re-plan.
2. **EFS loss** while experimenting → no IMEI, no cellular ever. Back it up first, twice.
3. **USERDATA erase** — Android data and internal storage are gone in P2. External SD is not touched.
4. **Knox bit** — permanent, breaks Samsung Pay/Pass, some banking apps.
5. **Boot loop** — recover by flashing the saved stock BOOT in TWRP/Odin; the bootloader itself is
   never touched.
6. **Thermals** — the port limits Mongoose to 728 MHz above 80 °C; a 2016 phone with a 3000 mAh
   battery will throttle. Expect the S7 edge's 15–31 fps class, not 60.
7. **Legal** — Apple's IPSW, the ADT and the Wi-Fi firmware are never committed, never uploaded;
   root builds happen in a private repo from your own IPSW and your own phone's vendor files (`VENDOR` on SM-G930F, `/system/vendor` on SM-G930W8). The base
   repo's own code has no LICENSE file, so ask before copying beyond the fork.
8. **iOS 26 is not the target yet** — no OpenGL path there; treat `herolte-ios26` as research until
   Metal works.

## 10. What I need from you to start

1. The model number (SM-G930F vs a Snapdragon `G930U/A/T/P/V/R4/0`) — or plug the phone in with USB
   debugging and I will read it.
2. A `gh auth login` on this machine, so I can fork, push the first commit, claim the repo for you
   and add it to the tracker.
3. Your tracker preferences (updates `auto`/`ask`/`off`, release posts `auto`/`ask`/`off`).

Sources: [LineageOS herolte](https://wiki.lineageos.org/devices/herolte/),
[herolte kernel](https://github.com/LineageOS/android_kernel_samsung_universal8890),
[herolte port](https://github.com/wardevsa/ios-a5xelte/tree/herolte),
[port howto](https://github.com/wardevsa/ios-a5xelte/blob/herolte/docs/herolte-howto.md),
[port bring-up](https://github.com/wardevsa/ios-a5xelte/blob/herolte/docs/herolte-bringup.md),
[port Metal notes](https://github.com/wardevsa/ios-a5xelte/blob/herolte/docs/herolte-metal.md),
[Note FE donor](https://github.com/egemengunel/ios-a5xelte/tree/gracerlte),
[S7 edge donor](https://github.com/zoltansepsi2021-afk/ios-s7edge/tree/community-v6),
[S8 donor](https://github.com/Floppikrob/ios-galaxy-s8),
[Scion](https://github.com/Scion-Project/scion-kernel),
[Mesa Panfrost](https://docs.mesa3d.org/drivers/panfrost.html),
[Mu-Silicium status (no 8890)](https://github.com/Project-Silicium/Mu-Silicium/blob/main/Status.md),
[OneiOS](https://github.com/akshaynexus/OneiOS),
[tracker](https://hackios.appaiproxy.com/device/s7).
