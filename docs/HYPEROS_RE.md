# HyperOS thermal scene control: what the stock apps do

Reverse engineering of the stock POCO F7 (`onyx`, HyperOS 3.0.3 IN) thermal userspace: **PowerKeeper**
(`com.miui.powerkeeper`), **Security Center / Game Turbo** (`com.miui.securitycenter`, package
`MIUISecurityCenterGlobal`), **Joyose** (`com.xiaomi.joyose`), and the two framework jars they talk to
(`miui-services.jar`, `miui-framework.jar`). It explains who writes `thermal_message/sconfig`, how a scene becomes
an id, and what that means for `crates/thermal-engine/src/scene.rs`.

Sources: the extracted partitions under `MIO-KITCHEN-4.2.1-win/hyper/` (`product/priv-app/MIUISecurityCenterGlobal`,
`product/app/Joyose`, `system_ext/app/PowerKeeper`, `system_ext/framework/miui-{services,framework}.jar`,
`odm/etc/setting.xml`, `odm/etc/scene_temp.xml`), decompiled with jadx 1.5.1. Class and method names below are the
decompiled ones. Security Center and Joyose are R8-obfuscated, so their names are short (`Y2.g`, `R2.q`, ...); the
PowerKeeper side of the same binder interface is unobfuscated and is used to translate them.

Status words: **verified** = read in code or data on disk. **inferred** = follows from verified pieces but I did not see
the last hop. **not verified on the phone** = nothing here was run against a HyperOS device; the cloud config a real
HyperOS phone downloads was not available.

## 1. Short answer

1. **Who writes `sconfig`:** PowerKeeper, `SwitchProcessor.writeThermalId()` -> `FileUtil.writeToFile("/sys/class/thermal/thermal_message/sconfig", id)`.
   Joyose and `miui-services` only read it. (verified)
2. **What picks the id:** a scene tree loaded from `/odm/etc/setting.xml` (13 listener "elements", 90-odd scenario rows,
   highest matching id wins), then `SwitchProcessor.mapToThermalId` (section 3.2). (verified)
3. **Balanced-mode games land on `mgame` (19), not `tgame` (18).** `tgame` and the per-game variants (`yuanshen` 20,
   `xingtie` 25) are selected only when the **Game Turbo "performance optimization" switch** is on
   (`key_is_enable_optimize_game`), or, when nobody set that switch, when the phone is in **performance power mode**
   (raw scene id >= 50). The shipped default is off. (verified, section 4)
4. **The port was already at 19 during the PUBG run** (`thermal_run1.txt`, `sconfig=19` from 13:52:19), which is exactly
   HyperOS's default for a balanced phone. So scene choice alone does not explain a gap. What the scene choice does
   change is large: `mgame` caps cpu2/cpu5/cpu7 from **36 C**, `tgame` from **43.5 C** (section 5). With Game Turbo's
   optimisation on, HyperOS holds full clocks about 7 C longer. (verified from the profiles)
5. **Things that are not thermal and are not in the port** (section 6): Joyose's per-game `migt`/`fstb`/perflock
   commands (keyed by TGAME vs MGAME), its 8-step "thermal level" feed to games, MiPerf boosts keyed by activity and
   `sconfig`, and TurboSched's `thermal_message/boost` writes. They need kernel nodes the ColorOS kernel may not have
   (`/sys/module/migt`, `/sys/kernel/fpsgo`); that was not checked. They are the other candidates for the gap.
6. **The ~1 GHz CPU max-frequency dip at 13:53:59** is not a HyperOS behaviour: the engine's own targets did not move
   (`cpu0 2016000 ... cpu7 2400000` in the same log block) while `scaling_max_freq` fell to 979/1056/1056/1094 MHz.
   None of the apps above exist on ColorOS, so the writer is not them and not this engine; it could be a ColorOS
   component, the kernel thermal framework or LMH. Unidentified.

## 2. Interfaces and who touches them

| Node / interface | Writer on HyperOS | Reader | Evidence |
|---|---|---|---|
| `thermal_message/sconfig` | **PowerKeeper** `SwitchProcessor.writeThermalId` (scene id). Also `ThermalStoreUtils.comunicateWithNative(0/1)` writes 0/1 for the legacy "global mode", and sends the same digit to the local socket `thermal-switch-socket` when the node is missing | mi_thermald; Joyose `g0.b` (FileObserver), PowerKeeper `ThermalStateObserver`, `MiuiBatteryServiceImpl` (`SENSOR_SCENE_FILE_PATH`), `MiuiMiPerfStubImpl`, display `ThermalBrightnessController` | `powerkeeper/thermal/processor/SwitchProcessor.java`, `utils/ThermalStoreUtils.java`; `joyose/g0/b.java:151`; `miui-services/.../MiuiMiPerfStubImpl.java:168`, `ThermalBrightnessController.java:23` |
| `thermal_message/balance_mode` | PowerKeeper `PowerModeHandler.writeTpBalanceMode` with the power mode (1 performance, 2 balanced, 3 saving), **only if** cloud `power_mode_optimization.boost` is true. Bundled default is `false` | `SLAService` (NetworkBoost), mi_thermald | `statemachine/PowerModeHandler.java`, `pk_local.json` `power_mode_optimization` |
| `thermal_message/boost` | `miui-services` `TurboSchedManagerService` (`"BT-Limit"` node write, cloud-gated thermal break) | mi_thermald, PowerKeeper `ScenarioCollectorUtils` | `TurboSchedManagerService.java:9,2272` |
| `thermal_message/temp_state` | mi_thermald (profile rule) | PowerKeeper `feedbackcontrol/ThermalManager` (file listener `TempStateListener`; what it does with the value was not traced, `MSG_THERMAL_KILL_APP_SCAN` exists) | `ThermalManager.java:83,1201` |
| `thermal_message/thermal_max_brightness` | mi_thermald (profile rule, 160 at 51 C) | **`miui-services` display `ThermalBrightnessController`** (`FILE_SAFETY_BRIGHTNESS`), together with `sconfig`, `board_sensor_temp`, `display_therm_temp` | `ThermalBrightnessController.java:21-25,335` |
| `thermal_message/special_cpu_limit` | PowerKeeper `ThermalIECHandler` (`SHUTDOWN_SPECIAL_CPU_LIMIT`) | mi_thermald | `statemachine/ThermalIECHandler.java:80` |
| `thermal_message/{super_hdr,cloud_game,wifi_limit}` | mi_thermald (profile rules; inferred from the device list) | `miui-services` `GameHdrThermalHandler`, `CloudGameThermalHandler`, `MiuiNetworkPolicyManagerService` | the three handlers |
| `thermal/power_save/{powersave_mode,power_level}` | PowerKeeper `PowerSaveModeHandler` | audio (`AudioPowerSaveModeObserver`), mi_thermald | `PowerSaveModeHandler.java:113,283,324` |
| `/data/vendor/thermal/config/setting.xml` | cloud download | PowerKeeper `SettingProvider` (overrides `/vendor/odm/etc/setting.xml`, which overrides the APK asset) | `thermal/setting/SettingProvider.java` |
| `/data/thermal/config/*` (zip) and `/data/vendor/thermal/thermal-global-mode` | PowerKeeper `ThermalStoreUtils.downLoadConfigureDefault` / `storeThermalGlobalMode` (cloud thermal profile bundle) | mi_thermald | `ThermalStoreUtils.java` |

**Answer to the open brightness question.** The reader of `thermal_max_brightness` is the HyperOS display service
(`ThermalBrightnessController`, `miui-services.jar`). ColorOS has no such reader, so the profile rule writes a node
nobody consumes. That matches the port's observation (section 6 of `COLOROS_MAPPING.md`: "no reader found").
Nothing in this port or in ColorOS applies the cap. (verified on the HyperOS side, inferred for ColorOS)

## 3. Scene engine

### 3.1 Elements and scenario tree

`/odm/etc/setting.xml` lists 13 listeners in this order; each owns one slot of the "current scenario" vector, and a
`<scenario defined="...">` row is 13 slot values. `0` in a row is a wildcard.
`ScenarioManager$ScenarioTree.traverse` walks the tree taking, at each slot, the branch for the current value **and** the
wildcard branch, and returns the **maximum** id of the matches (`ScenarioManager.java:78-89`). Highest id wins.

| Slot | Listener | Values | Source |
|---:|---|---|---|
| 0 | `SZForegroundGroup` | foreground package group: 1 huanji, 2 abnormal, 3 game, 4 evaluation(benchmark), 5 class0, 6 pubg, 7 camera, 8 youtube, 9 arvr, 10 game2, 11 navigation, 12 yuanshen, 13 video, 14 demo, 15 videochat, 16 optiGame (Game Turbo list), 18 xingtie, 97 none | `ForegroundGroupListener.updateCloudData`, `SZForegroundGroupListener` |
| 1 | `HighFpsTopActivity` | 2 = activity in cloud `thermal_highfps_group_activities` | `HighFpsTopActivityListener` |
| 2 | `Screen` | 98 unlocked and on, 99 off or locked | `ScreenListener.elementChanged` |
| 3 | `Call` | 98 off-hook, 99 otherwise | `CallListener` |
| 4 | `Camera` | 98 camera in use, 1 = 4K, 2 = 8K | `CameraListener` |
| 5 | `PowerMode` | 98 performance mode, 99 otherwise. At runtime only mode 1 gives 98, so **battery saver behaves like balanced** | `PowerModeListener.elementChanged` |
| 6 | `IEC` | 98 = IEC battery test running | `IECListener` |
| 7 | `SpecialCScenario` | cgame/cclassvideo combos | `SpecialCScenarioListener` |
| 8 | `Fps` | 1 = 120 fps video in youku/bilibili | `FpsListener` |
| 9 | `LowTempCharge` | 1 = broadcast `ACTION_POWER_KEEPER_LOW_TEMP_FAST_CHARGING` (cold-battery fast charge, from `MiuiBatteryIntelligence`) | `LowTempChargeListener` |
| 10 | `SPTM_2` | 98 = SPTM mode (benchmark-like) | `SPTMListener2` |
| 11 | `DemoPhoneMishow` | 98 = retail demo | `DemoPhoneMishowListener` |
| 12 | `ReverseChargeState` | 98 = reverse charging | `ReverseChargeStateListener` |

### 3.2 Raw ids and `SwitchProcessor.mapToThermalId`

Raw ids from `setting.xml` (only the rows reachable on a phone that is not a demo unit):

| Raw id | Row (slot 0 / screen / call / camera / power / other) | Name |
|---:|---|---|
| 0 | all wildcards | normal |
| 5 | call=98 | phone |
| 6 | fg=4 (benchmark), or SPTM=98 | noLimits |
| 7 | fg=5 | class0 |
| 10 | fg=11 | navigation |
| 11 | fg=13 | video |
| 14 | fg=15, camera=98 | videochatOrCamera |
| 15 | fg=7, or camera=98 with HighFps=1 | camera |
| 16 / 17 | camera=1 / 2 | 4K / 8K |
| 18 | fg=3, 6, 10 or 16 | game (pubg, game2, optiGame) |
| 19 | fg=12 | yuanshen |
| 25 | fg=18 | xingtie |
| 26 | fg=13, HighFps=2, Fps=1 | highfps |
| 27 | screen=99, LowTempCharge=1 | LowTempCharge |
| 50 | PowerMode=98 | per-normal |
| 51-69, 75-77 | the same rows with PowerMode=98 | per-* |
| 500 / 501 | IEC=98 (game rows: fg 3, 6, 10, 16, 12) | hp-normal / hp-game ("IEC test") |
| 700 | game fg + call=98, or SpecialCScenario=2 | cgame |
| 701 | fg=5, SpecialCScenario=1 | cclassvideo |
| 703 | ReverseCharge=98 | recharge |
| 9xx | DemoPhoneMishow=98 | demo copies |

Slot meanings for 4, 7, 8, 10, 11, 12 are read off the rows and listener names; I did not read every listener body.
Every foreground row requires screen=98, so a locked or off screen matches only the wildcard rows `0`/`50` and `27`.

`SwitchProcessor.mapToThermalId(i2)` then rewrites the id (`i4 = i2/100` is kept as a prefix, `i5 = i2 % 100`):

| Group (from `setting.xml` `<processor name="Switch">`) | Members | Result |
|---|---|---|
| `need_map` | 14 18 19 25 51 55 56 59 60 62 64 65 66 67 68 69 75 77 | only these ids are rewritten; anything else passes through (so 0, 5, 6, 7, 10, 11, 15, 26, 27, 50, 57, 61, 76, 500, 501, 700, 701, 703 are final) |
| `game` | 18, 68 | `tgame` (18) if `getConfigMode`, else `mgame` (19) |
| `yuanshen` | 19, 69 | `yuanshen` (20) if `getConfigMode`, else 19 |
| `performance_boost_game` | 25, 75 | 25 if `getConfigMode`, else 19 |
| `camera` | 14, 64 | 14 if cloud `thermal_videochat_config_enable` lists this device, else 15 |
| `unperfromance` | 51 55 56 59 60 62 65 66 67 77 | `id - 50`: per-huanji 1, per-phone 5, per-noLimits 6, per-arvr 9, per-navigation 10, per-demo 12, per-camera 15, per-4K 16, per-8K 17, per-charge 27 |

`getConfigMode(i2)` = `mIsEnableOptimize` (the Game Turbo switch) if set, else cloud `needOptimize` if set, else
`i2 % 100 >= 50` (performance mode). NEW_DEVICES (which `onyx` is: it is in neither `OLD_DEVICES` set, `ScenarioConfig`)
uses boundary 50 and ids 18/19/20/25/14/15. (`SwitchProcessor.Policy`, `ScenarioConfig` static block)

Net effect: **in performance mode only `per-normal` (50), `per-class0` (57) and `per-video` (61) survive as distinct
profiles**; navigation, phone, camera, benchmarks collapse to their normal ids, and games go to `tgame`.

`scene_temp.xml` (odm) is a separate table read by PowerKeeper's `SceneAndNTCTemperatureData` (the "dfs report",
abnormal-heat diagnostics): per-scene skin temperature above which the scene counts as hot (default 48 C,
nolimits/arvr 53 C, camera/4K 49 C, games 50 C, ntc `xo-therm` 78 C, `quiet_therm` 70 C). It is a reporting
threshold, not a control input.

## 4. Game Turbo and PowerKeeper: what turns "optimise" on

PowerKeeper exposes `com.miui.powerkeeper.feedbackcontrol.IFeedbackControl` (bound by
`FeedbackControlService`). Security Center's obfuscated copy of the interface maps as follows
(transaction numbers match):

| Security Center | PowerKeeper | Effect |
|---|---|---|
| `X(boolean)` | `setEnableOptimizeGame` (10) | writes Misc setting `key_is_enable_optimize_game` |
| `I0()` | `isEnableOptimizeGame` (9) | reads it; default = `needOptimize` cloud value, else `false` |
| `P2(String[])` | `setOptimizeGameNames` (11) | writes `key_optimize_game_names`; these packages become foreground group **16** (`optiGame`, `putIfAbsent`, so a `thermal_group` entry wins) |
| `m2()` | `getOptimizeVersion` (12) | 2 on every device not in a list of old Redmi models (so 2 on `onyx`) |
| `I3(int,String)` / `h4()` | `setThermalMode` / `restoreThermalMode` | legacy 0/1 global-mode write to `sconfig` |

Callers in Security Center:

* `Y2.g` ("PerformanceManager"): `t(boolean)` and `j()` call `X(...)`. `j()` runs when the **system power mode is performance**
  ("checkPerformanceMode: system power mode is performance, so set game performance mode"). The Game Turbo settings page
  (`PerformanceSettingsFragment`, switch `f22594c`) calls `X(z10)` when the device uses optimise version 2.
* `com.miui.gamebooster.service.g` (`onServiceConnected`): pushes Game Turbo's game list with `P2(f22036v)` and reads
  `I0()`.
* Game Turbo's list is `assets/top_200_games.json` (608 packages) plus 9 hard-coded extras (`E2.a.a`) matched against the
  installed apps. `P.f()` returns true if any installed non-system app is in it.

So on HyperOS **any installed app in that list is a game for the thermal engine** (inferred: I saw the list, the
`P2` call with a `String[]` and the `putIfAbsent(...,16)` consumer, not the code that builds the array) (group 16 -> raw 18), without needing
the cloud `thermal_group`. `PowerKeeper` also broadcasts `action_game_optimize_state` (sticky, `game_id` 0 = MGAME,
1 = TGAME, `GameProcessor.sendBroadcast`), which Joyose consumes (section 6).

### Package lists (verified, now the `packages` of `deploy/scene.json`)

| Scene (sconfig) | Source | Entries |
|---|---|---:|
| game (19/18) | Security Center `assets/top_200_games.json` (608) + `E2.a` extras (9) + PowerKeeper `local.config` `thermal_group` `game`/`pubg`/`game2` | 621 |
| benchmark (6) | `thermal_group.evaluation` (benchmarks -> sconfig 6) | 63 |
| class0 (7) | `thermal_group.class0` | 33 |
| navigation (10) | `thermal_group.navigation` | 7 |
| video (11) | `thermal_group.video` | 21 |

PowerKeeper's `assets/local.config` is base64 JSON; it is only the factory default. **The bundled `thermal_group`
is China-centric** (no `yuanshen`/`xingtie` keys at all) and a real phone replaces it from the cloud
(`SimpleSettings Misc "thermal_group"`, `CloudFunctionConfig`). The cloud values on the user's phone, `needOptimize`
and `thermal_videochat_config_enable` per device were not available, so the lists above are a floor, not the
HyperOS truth. The port therefore keeps its older substring rules as a fallback (a miss is expensive: an unclassified
game gets the `normal` profile, which throttles cpu2/cpu5 from 25 C and the GPU from 15 C).

## 5. What the scenes change in the profiles (this phone's `thermal-in-*.conf`)

From `docs/SCONFIGS.md`. All temperatures are the virtual skin sensor.

| Rule | `mgame` (19) | `tgame` (18) | `yuanshen` (20) | `xingtie` (25) | `normal` (0) |
|---|---|---|---|---|---|
| cpu0 cap steps | 43-46 C | 45-48 C | 45-48 C | 45-48 C | 30-48 C |
| cpu2 / cpu5 / cpu7 cap steps | **36**-46 C | **43.5**-48 C | 48 C only (cliff to 633 MHz) | 50 C only (cliff) | 25-50 C |
| cpu5 first step | 2323 MHz | 2208 MHz | - | - | 2707 MHz |
| GPU | level 3 from 15 C | level 3 from 15 C | level 3 at 48 C | level 3 from 15 C | 4 -> 8 from 15 C |
| `temp_state` | from 45 C | from 46 C | from 47 C | from 47 C | from 45 C |
| charge current floor | 500 mA | 600 mA | 600 mA | 600 mA | 600 mA |

The GPU 937 MHz pin the earlier session saw is in every game profile except `yuanshen`, so it is HyperOS behaviour
too, not a port artefact.

## 6. Joyose and the non-thermal levers (not ported)

All verified in code, none ported, none measured:

* **Joyose watches `sconfig`** (`g0.b.FileObserverC0029b`): ids 9, 10, 13, 16 switch its FSTB list between the
  "performance" and "normal" rule sets (`g0.b.f()`), and it reads `board_sensor_temp`.
* **TGAME vs MGAME in Joyose** (`com.xiaomi.joyose.utils.g0`, receiver for `action_game_optimize_state`): sets
  `f1710c = "TGAME" | "MGAME"` and republishes it to the game-booster record (`thermalSwitch`), `q0.i`, `k0.b`, `t0.c`.
  Per-game boost command lists are looked up with a key that gets `#MGAME` appended unless it is TGAME
  (`gamebooster/control/j.java:341`), so **each game has a TGAME and an MGAME command set** (kernel writes such as
  `/sys/module/migt/parameters/*`, `/sys/kernel/fpsgo/fstb/*`, `/proc/sys/walt/*`, `/dev/cpuset/game*`). The command
  lists themselves come from the cloud (`booster_config`, `common_config`; the APK bundles only a tiny
  `default_cloud.json` and per-game Adreno `*-gpu` profiles).
* **Thermal gates on boost:** `MiEventController.c()` refuses a boost when the board temperature is above 48 C (TGAME)
  or 46 C (MGAME), i.e. the same numbers as the end of the cpu ladders in section 5 (`r.java`).
* **Thermal level for the game (TLC):** `gamebooster/control/w.java` maps temperature to a level 0-7 using an 8-entry
  table, with separate tables for TGAME (`common_TLC_T`) and MGAME (`common_TLC_M`), and tells the game
  (`a0.d.e().r(level)`, bundle key `thermal_level`). The tables are cloud data.
* **`MiuiMiPerfStubImpl`** (`miui-services`): looks up a MiPerf boost mode per package/activity from
  `/odm/etc/miperf_{app,actvity}_cfg.xml`, and when the app is unlisted applies a default if the current `sconfig` is in
  `MiPerf.getThermalMap()`.
* **TurboSched** writes `thermal_message/boost` ("BT-Limit") and has a cloud "thermal break".
* **PowerKeeper power mode:** `PowerModeHandler` switches process policy, touch report rate, backlight and
  background residency, and (cloud-gated) `balance_mode`.

## 7. What changed in the port

`crates/thermal-engine/src/scene.rs` (rules and package lists now come from `/vendor/etc/scene.json`, default `deploy/scene.json`,
re-read on mtime change, built-in fallback; see the README). Host tests: `cargo test --workspace` passes
(19 engine tests: 5 scene tests that cite the `setting.xml` rows plus 4 for the loader, fallback and a malformed file).

| Situation | Before | After |
|---|---|---|
| Foreground app, matching | substring guesses | HyperOS exact lists first, old substrings as fallback; `pkg:service` process names are reduced to the package |
| Game not named in the old substrings (e.g. `com.kiloo.subwaysurf`) | 0 (`normal`) | 18/19 (it is in Game Turbo's list) |
| BGMI balanced | 19 | **18** (see switch below) |
| Genshin / Star Rail balanced | 20 / 25 | 20 / 25 with the switch on, **19** with it off. Parity caveat: the bundled `thermal_group` has no `yuanshen`/`xingtie` key, so a stock phone reaches Genshin through Game Turbo's list (group 16, raw 18 -> 18 or 19, never 20). 20 and 25 are HyperOS behaviour only if the cloud list names those games |
| Performance power mode, game | 19 | 18 |
| Performance mode, navigation | 60 | 10 |
| Performance mode, benchmark / camera / phone | 6 / 15 / 5 (via old rules) | 6 / 15 / 5 (same, now by the table) |
| Class0 apps (browsers, shopping, social) | 0 | 7 (per-class0 57 in performance mode) |
| Screen on, idle app, charger plugged | 27 (`charge`) | 0 (PowerKeeper's table never produces 27 for that; `usb_online` still gates the `sic` charge-current rules in `algo_sic.rs`, so charge control stays active under profile 0. Not checked whether mi_thermald itself had a second, non-PowerKeeper rule) |
| Screen off | 27 if on charger | 0, or 27 only when charging with the battery below 15 C (the `LowTempCharge` row), else `normal`; performance mode 50. The 15 C figure is inferred from a constant in `MiuiBatteryIntelligence` (`mTemp >= 150`); `onyx` is not in its `MIUI_SUPPORT_LOW_TEMP_PRODUCT` list and the broadcast also needs an HVDCP/PD-PPS charger, so on this phone the HyperOS row may never fire. `/sys/class/power_supply/battery/temp` reads `345` (tenths of a degree) as root; access from the `mi_thermald` domain was not tested, and if it is denied the 27 path is simply never taken |
| Battery saver | `hp-*` | unchanged (port extension, not HyperOS: HyperOS saver behaves like balanced and 500/501 are its IEC battery test) |

### The one switch: `persist.vendor.nish.game_optimize`

Stands in for Game Turbo's "performance optimization" (`key_is_enable_optimize_game`).

| Value | Meaning |
|---|---|
| `1` / `on` / unset | games use the tgame family (`DEFAULT_GAME_OPTIMIZE = Some(true)`) |
| `0` / `off` | mgame for every game, even in performance mode (HyperOS: an explicit off beats performance mode) |
| `auto` | exactly HyperOS' unset behaviour: mgame, tgame in performance mode |

**Default choice.** HyperOS ships the switch off, which makes a fresh HyperOS phone behave like the old port. The port
defaults it on because the goal is better game performance and the `tgame` profile is the lever that exists in the
shipped config (section 5). That is a deliberate deviation from parity; `setprop persist.vendor.nish.game_optimize auto`
restores it. Not measured on the phone.

### Not done

* In-call detection: HyperOS uses telephony off-hook. The port still guesses from the foreground dialer package, so
  `cgame` (700, game + call) and a call over a non-dialer app are not produced. Video chat (14) needs the camera-in-use
  state and is only guessed for meeting apps.
* Camera 4K/8K (16/17), highfps (26), cclassvideo (701), recharge (703), demo rows: need signals the port does not have.
* Everything in section 6, and PowerKeeper's `balance_mode`/`power_level`/`special_cpu_limit` writers.
* Writing the real `ThermalBrightnessController` behaviour on ColorOS (no reader exists, section 2).

## 8. Verification state

* Host: workspace tests pass; the Android release binary builds
  (`cargo +stable-x86_64-pc-windows-gnu build --release --target aarch64-linux-android -p thermal-service`,
  note the default MSVC toolchain fails at `link.exe` for the host build script).
* Phone: **not flashed, not measured.** No before/after numbers exist for the scene change.
* The HyperOS cloud config was not available, so the effective `thermal_group`, `needOptimize` and the Joyose command
  lists on a real HyperOS phone are unknown.
