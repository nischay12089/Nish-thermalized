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
re-read on mtime change, built-in fallback; see REFERENCE.md). Host tests: `cargo test --workspace` passes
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

### Game Turbo optimisation: fixed on

Stands in for Game Turbo's "performance optimization" (`key_is_enable_optimize_game`): games use the tgame family
(`GAME_OPTIMIZE = Some(true)` in `scene.rs`). HyperOS ships it off; the port fixes it on with no property to change it.
With the screen on outside battery saver its CPU/GPU caps are replaced by the built-in ladder, so it mainly changes the charging and other non-CPU rules.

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

## 9. Fast-charge speed tiers (NishTools' 15/33/90 W `ChargeTile`)

Decompiled with jadx 1.5.3 (`system_ext/app/PowerKeeper/PowerKeeper.apk`, `product/app/Joyose/Joyose.apk`,
`product/priv-app/MIUISecurityCenterGlobal/MIUISecurityCenterGlobal.apk`, dex strings scanned first to pick which of
SecurityCenter's 6 dex files to decompile). Goal: find every write path HyperOS has that touches charge current, to
check the app's `ChargeTile` (`SPEED_MA = {3800, 8400, 0}` mA, labelled "15 W"/"33 W"/"90 W",
[ChargeTile.java](../../../framework-patch/app/src/com/android/nishtools/ChargeTile.java)) against it.

1. **Joyose has no role here.** (verified) Its per-game telemetry record (`l0.e$a`) carries an `isCharging` boolean
   purely as a logging field (for FPS/jank stats, `toString()` prints "isCharging: "). No charge-current write
   anywhere in `classes.dex`.
2. **PowerKeeper does not drive `thermal_fcc_override`/`wired_chg_curr` either.** (verified) Grepping all decompiled
   sources for `fcc|wired_chg|chgCurr` matches only telemetry collectors (`ForegroundEndCollector`,
   `BoardCollector`, ...) that log the word "charging", not the node. `DynamicTurboPowerHandler` ("dynamic turbo
   power") looked promising from its name but is a battery-life **estimator**: it samples `average_current` /
   `fg1_vol` (or the `IMiCharge` JNI shim's equivalent paths) to learn screen-on/off power draw for the remaining-time
   estimate, including a `mIsFeatureFlip` path that sums two *separate* fuel gauges (`fg1_*`/`fg2_*`) for Xiaomi's
   folding "Flip" phones with two physical battery packs — not relevant to a non-folding phone, and not a current
   cap either way. `thermal_fcc_override` is written only by mi_thermald itself (`devices.c:736`, the `usb_monitor`
   thread; see `MI_THERMALD_MAPPING.md`), never by an app.
3. **Stock HyperOS has no 3-tier wattage selector.** (verified) The actual "Fast charging" UI lives in SecurityCenter
   (`com.miui.powercenter.fastCharge.FastChargeActivity`, `classes3.dex`): one boolean `Settings.Secure` key
   (`key_fast_charge_enabled`, on/off only), a separate notification toggle, and a `power_threshold` dropdown stored
   as `(index + 1) * 10` (`key_fast_charge_power_threshold`, default 20). There is no "15/33/90 W" choice anywhere in
   SecurityCenter, PowerKeeper or Joyose — NishTools' `ChargeTile` is the app's own design bolted onto the one knob
   mi_thermald actually exposes (`thermal_fcc_override`), not a port of a stock feature. (A same-named
   `AbstractC0844a`/`U5.c` "TURN_ON/OFF_FAST_CHARGE" pair turned out to be unrelated: it's the *reverse wireless
   charging* (power-share) output-speed toggle, `IMiCharge.setWlsTxSpeed`, not the phone's own wired input.)
4. **The twin `thermal_fcc_override2` node is real but genuinely idle on this firmware — not a missing vote.**
   (verified, and worth recording so it isn't re-investigated as a bug later) `thermald-devices.conf` declares a
   second device, tagged `#sic_node2`: `thermal_fcc_override2` -> `wired_chg_curr2`, same `def_target:22000000`,
   same `select_higher:0` as device 1. `COLOROS_MAPPING.md` confirms both nodes exist and are `rw` on the ported
   hardware too (both read back `8667000` when probed). That looked like a real dual-charge-pump gap — `charge.rs`
   only votes device 1 — until checking every decrypted charge scene: `thermal-charge.conf`'s `[CHARGE-SIC-BAT]`,
   `thermal-chg-only.conf`'s `[CHG-ONLY-SIC-BAT]` and `thermal-recharge.conf`'s `[RECHARGE-SIC-BAT]` all declare
   `device thermal_fcc_override` alone — never `thermal_fcc_override+thermal_fcc_override2` (the devcfg "+"
   multi-device syntax `algo_sic_chrono.c` actually parses, as seen on `CHARGE-MONITOR-BCL`'s
   `cpu2+cpu5+cpu7`). Genuine HyperOS firmware's own SIC algorithm never drives node 2 either, so `charge.rs`
   voting only `thermal_fcc_override` already matches stock behaviour exactly; this is not the gap.
5. **Point 4 of an earlier draft of this section was wrong, corrected here after on-phone measurement
   (2026-12-20).** It read `COLOROS_MAPPING.md`'s `wired_chg_curr` "present, rw, 8667000" as a fixed ceiling and
   compared it against the "33 W" preset's 8,400,000 uA. `wired_chg_curr` is not a limit: it is the SIC PID loop's
   live output (and the result of any votes on it), so "8667000" was one snapshot of a value that moves — on the
   same phone, the same session read it at 8000000, 7543000, 5000000, 3468000, 3000000 (under `tgame`'s cooler SIC
   cap) and 8400000 (with the app's "33 W" vote as the lowest). `COLOROS_MAPPING.md:55` now says this.
   The real ceiling is config, not a probe: `thermald-devices.conf`'s `def_target:22000000` and every decrypted
   `*-SIC-BAT` rule's first `max` entry, 15600 mA, confirmed across `normal`, `nolimits`, `charge`, `chg-only`,
   `recharge`, `tgame`, `mgame` and `class0`. Against that real ceiling, "33 W" (8.4 A) and "90 W" (uncapped, so SIC
   allows up to 15.6 A) are a real, large gap — they only read as similar when SIC has already pulled the cap below
   8.4 A for some other reason (heat, scene), which is the intended stacking, not a bug. They will look identical on
   a USB SDP cable (~0.65 A) that never approaches either cap; a real fast charger is needed to actually see the
   tiers apart, and that had not been tried as of this measurement.
   The driver accepted every write tried from 1000 to 8,400,000 uA; 0 and 1 were rejected (`charge.rs`'s existing
   `STOP_UA = 1_000` comment already documents this).
6. **Question 6 (1S vs 2S) is answered: 1S.** `voltage_now` read 3,552,000 uV at 18% while charging — about 3.55 V,
   consistent with one cell (2S would read near 7 V). So `SPEED_MA`'s ~3.9 V-per-cell assumption holds and the
   labels stay as they are: "15 W" (3.8 A) and "33 W" (8.4 A) are the app's votes against a 1S pack; "90 W" leaves
   SIC's own 15.6 A ceiling (≈60 W at the battery, before charge-pump/adapter losses) as the only cap. No `SPEED_MA`
   change is needed or was made.

## 10. The real "top speed" mechanism: SecurityCenter's wired-charge-mode dropdown and `smart_charge`

The user then asked why `nolimits` charges faster (answered above by the SIC curve comparison in section 9), and
separately to check SecurityCenter specifically, since it "has the control of it." It does — a different, more
direct mechanism than the SIC curve, and one that is **confirmed present on this exact phone**, not just on genuine
Xiaomi hardware.

1. **The real UI**: `com.miui.powercenter.charge.ChargeFeatureFragment` (`classes3.dex`, the actual "Charging"
   settings page — distinct from `FastChargeActivity`'s simpler on/off screen found earlier) has a
   `pref_key_charge_protection_wired_charge_mode` dropdown with up to three options, gated by device support flags:
   `WIRED_STANDARD` (always), `WIRED_LOW_FAST` (if `AbstractC0867A.c0()`), and **`WIRED_TOP_SPEED_FAST`** (if
   `U5.c.f()` — true for Xiaomi's own `odin`/`pissarropro`/`zeus`/`pissarroinpro` codenames, **or** the property
   `persist.vendor.accelerate.charge`). (verified, jadx `--show-bad-code` to recover `onPreferenceChange`, 646
   instructions jadx's normal pass couldn't decompile)
2. **What each mode actually sets** — two plain `Settings.Secure` ints, nothing more at this layer:
   `AbstractC0867A.X0(z)` sets `key_fast_charge_enabled` (1 for `WIRED_TOP_SPEED_FAST`, 0 otherwise) and
   `AbstractC0867A.R0(ctx, z)` sets `pc_low_battery_fast_charge` (1 only for `WIRED_LOW_FAST`). Whatever reads
   `key_fast_charge_enabled` to act on it was not found in PowerKeeper or SecurityCenter (one unused string
   constant in PowerKeeper, no reader); presumably read natively (kernel ContentObserver or a HAL), not traced
   further. (verified for the two Settings keys; the consumer is unverified)
3. **The separate "Side Road Charge" boost** (`Q5.a`, `classes3.dex`, Settings key
   `key_security_side_road_charge_state`): while plugged in (wired only), foreground app running (not home screen),
   battery level above a cloud-set threshold, and the current `sconfig` scene on an allow-list (cloud property
   `persist.vendor.smart.bypass.plus`), it posts a notification and writes the **`smart_chg`** IMiCharge path to
   `1024 | enabled` (`Q5.a.v()`). This is a boost *while actively using the phone*, independent of the wired-mode
   dropdown above.
4. **`smart_chg` is real IMiCharge plumbing** (`o6.AbstractC0887l`, wraps `miui.util.IMiCharge`, the same shim
   PowerKeeper's `DynamicTurboPowerHandler` uses for `average_current`/`fg1_vol`/etc. — see section 9 point 2) —
   and it is a real path on this phone, confirmed live (2026-12-20):
   `/sys/class/xm_power/charger/smart_charge/` exists with a real backing driver
   (`driver -> .../bus/platform/drivers/smart_charge`, `of_node -> .../soc/smart_charge` — an actual devicetree
   node, not a stub) and six leaf files: `smart_chg`, `smart_batt`, `smart_night` (`system:system`, mode 660, root
   can read/write), `smart_ichg`, `smart_fv`, `smart_sic_mode` (mode 664, world-writable), plus `board_temp` and
   `scene` as inputs. All six currently read `0` (idle — device was plugged but `smart_chg` never engaged, since
   nothing on this ROM writes it; SecurityCenter doesn't run here). `smart_ichg` is documented elsewhere
   (`KERNEL_NODES.md:950`) as "0 = no cap, non-zero caps charge current in uA" and `smart_sic_mode` as a "SIC mode
   switch" — i.e. this subsystem can apparently override or bypass the SIC loop from section 9 entirely, separate
   from `thermal_fcc_override`.
5. **`persist.vendor.accelerate.charge` already reads `true` on this phone** (checked live), which is exactly the
   property that unlocks `WIRED_TOP_SPEED_FAST` in stock SecurityCenter's dropdown (point 1). So the capability is
   present and already enabled at the property level; nothing is driving it only because SecurityCenter isn't
   running on this ROM.
6. **Live test (2026-12-20, user-supervised): `smart_chg` does not visibly engage via a plain sysfs write, under
   either a weak cable or a real charger.** Tried the exact value stock SecurityCenter writes (`1025` = `1024|1`
   to enable, `1024`/`0` to disable), with `su`, four separate write/read cycles:
   - Weak SDP cable (~91 mA draw): write `1025` -> read back `1024`. No change in `current_now` or `wired_chg_curr`.
   - Real `USB_PD` charger (~2.3-2.6 A draw, battery 52%, nowhere near taper): same result, sampled every 2 s for
     10 s. `current_now` and `wired_chg_curr` moved only within their normal SIC noise band; `smart_ichg` stayed
     `0` throughout.
   - The readback does not even consistently reflect the last write: `1025`->`1024`, then `1024`->`0`, then
     `0`->`0`, across the same session. Something is transforming or ignoring the value between write and read;
     it is not a plain stateful register from userspace's point of view.
   - `persist.vendor.smart.bypass.plus` (the cloud-pushed allow-list "Side Road Charge" reads, section 10 point 3)
     reads empty on this ROM — SecurityCenter has never populated it, consistent with it never running here.

   **Conclusion: a raw `fs::write`/`echo` to `smart_chg` is not a reliable control path on this board**, at least
   not alone. Either the real control goes through IMiCharge's native binder call rather than a bare sysfs write
   (plausible — the driver may validate the caller, not just the bytes), or some other precondition (a populated
   `persist.vendor.smart.bypass.plus`, a specific `scene` value, a running vendor service) gates it that a raw
   write from `adb shell` does not satisfy. Not resolved. `smart_fv` and `smart_ichg` were never written, only
   read, through every test above; the device was left at `smart_chg=0`/`smart_ichg=0`/`smart_fv=0`, its
   resting state throughout this session.

7. **Correction (2026-12-21): `smart_chg` is the wrong lever for "top speed".** SecurityCenter's `1024 | enabled`
   write belongs to **"Side Road Charge"** (`key_security_side_road_charge_state`, gated by
   `persist.vendor.smart.bypass.plus`). "Side road" is 旁路, i.e. **bypass charging**: while gaming the adapter
   feeds the system and the battery charges less, which is why no write ever raised `current_now`. The daemon no
   longer writes `smart_chg` at all. `IMiCharge`'s service (`vendor.xiaomi.hardware.micharge-service`, running on
   this ROM) also lists `fuelgauge/strategy_fg/fast_charge`, but that node is read-only (`0440`) and reads `1`: a
   "fast charging active" status, not a switch. With the battery authenticated (`authentic=1`,
   `batt_power_match=1`) and a 90 W PD PPS adapter, the charge pump already runs at ~17 V (div4); measured
   2026-12-21 at 70%: "15 W" held 3.6 A, "33 W" peaked at 4.85 A before the battery's own taper took over.
   So NishTools' Top speed now swaps in the stock No limits profile's `SIC-BAT` table while charging (full
   15.6 A to 35 degC skin and 8 A to 41.3 degC, versus 10.6 A from 31.8 degC and 5 A from 39.8 degC in normal;
   both still cut to 1-2 A from 44.5 degC). That is the "nolimits charges faster" effect from section 9, made
   available without leaving the active CPU/GPU profile. Only the rule driving `thermal_fcc_override` is swapped
   (`charge::swap_fcc_rules`): profiles with no battery SIC rule (camera, 4k, navigation, highfps, huanji) keep
   charging uncapped by SIC, and the swap is skipped if `VIRTUAL-SENSOR0` isn't registered. Side effect:
   tgame's deliberate 3 A charge cap is lifted too, so gaming while charging runs warmer (still 1 A at 44.5 degC).
   Battery current only rises where SIC is the limit: below ~50% and with skin at ~32-41 degC; above that the
   battery's own taper dominates (section 9 measurement at 70%).

## 11. The whole wired-charging chain, and why 15/33/90 W did not work (2026-12-24)

Sources: `vendor.xiaomi.hardware.micharge-service` (Ghidra 12.1.3, all 133 functions), the `vendor_dlkm` `mca_*` modules,
the `oplus_chg_mca` source, the phone's device tree, and a 90 W PD PPS charger on the phone.

1. **The micharge HAL has no charging logic.** `setMiChargePath` / `getMiChargePath` look a name up in a table built at start
   and write or read that sysfs node on a worker thread with a timeout. The rest is battery, wireless and accessory getters and
   setters. No app on this ROM uses it to set a speed.
2. **`oplus_chg_mca` does not limit current.** `cool_down`, `normal_cool_down` and `slow_chg_en` are stored only. It can block
   charging (stop-at-% and bypass votes) and, for ColorOS' single boost, writes `wired_thermal_remove`, which lifts every vote below.
3. **`mca_charger_thermal` turns our writes into the limit**, as voter `mca_thermal` on `div1/2/4_single/multi` and `buck_*`:
   `min(wired_chg_curr, adapter limit, wired_thermal[level])`.
   - Adapter limit (`sic_init_list`, by adapter power): 33 W 6.6 A, 67 W 12.4 A, 90 W 15.6 A, 100 W 17.6 A, 120 W 22 A; QC3 6 A.
     A 33 W charger therefore never gives the app's "33 W" 8.4 A cap a chance to act.
   - `level` is the `battery` cooling device (`wired_ctrl_limit`): 13.5, 11, 9, 8, 7, 6, 5, 4, 3.5, 3, 2.5, 2, 1.5, 1, 0.5 A for 1-15.
   - `wired_chg_curr` reads back `min(ours, adapter limit)`, and 0 after an unplug.
4. **`mca_strategy_quickchg`** then takes the lowest of that, the battery's voltage-stage current (15.6 A below about 4.18 V,
   12.4 A to 4.28 V, 10.9 A to 4.50 V, 8.7 A to 4.57 V), charge-pump and adapter limits. After a cut late in a voltage stage it
   climbs back in 20 mV steps, so going from 15 W to a faster speed at 75% took minutes; below that it takes seconds.

Three faults were in this port, all fixed:

| Fault | Effect | Fix |
|---|---|---|
| Skin sensor was the hotter of the formula and horae's shell zones, which follow `batt_therm` | read 39.9 degC instead of 35.4 while charging: 90 W held to 5 A | formula only |
| The `battery` level rule stayed active next to the SIC rule | with the screen on 7 A at 34 degC, 5 A at 36, 2 A at 38.5, even on Top speed | `charge::drop_level_rule` |
| The driver zeroes `wired_chg_curr` on unplug, the engine wrote only changes | 15 W and 33 W stopped limiting after the first replug | `DeviceManager::resend_if_lost` |

Measured with the 90 W charger, screen on: 9.8 A (43 W) at 63%; at 72%, 4.9 A before and 9-9.9 A after the sensor fix; at
76%, Top speed 8.4 A, 15 W 3.8 A cap with 4.1 A measured and falling.
Not measured: a 33 W or 15 W charger, a real unplug with the 15 W cap set (the lost cap was simulated by overwriting the node),
and charging from a low battery.
