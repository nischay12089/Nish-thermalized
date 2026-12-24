# mi_thermald (HyperOS) → ColorOS 17 mapping

How each interface the stock `mi_thermald` uses on HyperOS is provided, replaced or missing on the POCO F7
(SM8735) running ColorOS 17, and what this port does about it.

Evidence comes from three places: the decompiled `mi_thermald` and `oplus_thermal` sources, the phone itself
(probe of every device in `thermald-devices.conf`, `strings` on ColorOS binaries, `dumpsys`, the vendor
sepolicy), and the host and on-device tests listed at the end. Where I could not observe something it is marked
**unverified**, not assumed.

Status column: **done** (implemented and observed), **code only** (implemented, not observed on hardware),
**not ported**, **n/a** (does not exist on ColorOS).

## 1. How the two systems talk to their thermal daemon

| Direction | HyperOS (`mi_thermald`) | ColorOS 17 | This port |
|---|---|---|---|
| Framework → HAL | none to the daemon itself; `IThermal` is served by a separate HAL | `IThermal/default` AIDL, called by `system_server` (`thermalservice`) | one process serves both: `thermal-aidl` registers `IThermal`, `thermal-engine` runs the control loop (**done**; `getTemperatures` verified after the AIDL flag fix) |
| Scenario → daemon | framework writes `thermal_message/sconfig` | no process was found holding any `thermal_message` node open; ColorOS decides scenes in `horae` and `IOplusThermalService` | `scene.rs` derives the scenario itself and writes `sconfig` (**done**, see §2) |
| Daemon → clients | none | `thermal-engine-v2` sockets, used through `libthermalclient` by the camera HAL, perf HAL and `urcc` | `client_server.rs` serves the same four sockets and wire frame (**done**, see §4) |
| Kernel → daemon | thermal uevents on a netlink socket, `thermal_message` nodes watched with inotify | same kernel nodes exist | `thermal-sysfs` netlink + inotify on `sconfig`, `boost`, `dynamic_tj`, `special_cpu_limit` (**done**; netlink socket create is denied by SELinux, see §7) |
| Config | `/vendor/etc` + `/odm/etc` profiles, AES-encrypted | same files shipped on ColorOS | `thermal-config` decrypts and parses them (**done**) |

## 2. Scenario switching (`sconfig`)

On HyperOS the framework chooses the scenario and `mi_thermald` follows it. On ColorOS nothing writes
`sconfig`, so the port classifies the scene from ColorOS state. Order of precedence is the order below.

| Input | ColorOS source | Used for | Status |
|---|---|---|---|
| Screen state | `thermal_message/screen_state` | screen off -> `normal`/`per-normal` (HyperOS: every foreground row needs the screen on); `charge` (27) only when also charging with the battery below 15 C | done (the 15 C row is inferred from `MiuiBatteryIntelligence`, battery `temp` is readable by root, not checked from the `mi_thermald` domain) |
| Charger online | `thermal_message/usb_online` (unreadable counts as online, like mi_thermald) | no longer selects a profile; it still gates the `sic` charge-current rules inside the engine | done |
| Power mode | `settings_system.xml`: `high_performance_mode_on`, `super_powersave_mode_state`, `super_endurance_mode_state`; `settings_global.xml`: `low_power` (re-read only when mtime changes; plain XML and ABX both parsed) | `per-*` (high performance), `hp-*` (battery saver / super saver) variants | code only |
| Foreground app | `/dev/cpuset/top-app/cgroup.procs` → `/proc/<pid>/cmdline`; no fallback (`/proc/oplus_power` is denied by SELinux) | benchmark → `nolimits`, Genshin → `yuanshen`, Star Rail → `xingtie`, other games → `mgame`, camera → `camera`, calls → `phone`/`videochat`, maps → `navigation`, video → `video` | done for camera (see §8) |
| External `sconfig` write | `thermal_message/sconfig` changed by anyone but us | honoured until the foreground app changes | code only |

Scene rules now follow HyperOS' own PowerKeeper table (see [HYPEROS_RE.md](HYPEROS_RE.md)): exact package lists, screen-off and
performance-mode collapsing, and Game Turbo's tgame switch, fixed on. The substring rules remain as a fallback.

The package lists and scene ids are data: `/vendor/etc/scene.json` (default `deploy/scene.json`, compiled in as the fallback). It is re-read when its
mtime changes, a broken file is logged and ignored. Schema and editing notes are in [REFERENCE.md](REFERENCE.md#scenejson-foreground-app---sconfig).

Limits: a game missing from both lists falls to the idle
profile. ColorOS' own scene engine (`horae`) is not read; its decisions are not exposed on any interface I found.

## 3. Kernel nodes and actuators

Probe of the 39 targets in `thermald-devices.conf` on the booted phone: **34 present, 5 missing**. Missing:
`backlight-clone` (`brightness0-clone`), `lmh_cpu4`, `lmh_cpu7`, `modem_pa_nr`, `modem_pa_lte`; rules that
name them are skipped (the port logs `monitor active/parsed` counts per profile).

| mi_thermald device | Node on this phone | State at probe | Who else uses it on ColorOS |
|---|---|---|---|
| `temp_state`, `modem_limit`, `ntn_limit`, `poor_modem_limit`, `modem_level`, `wifi_limit`, `voice_limit`, `market_download_limit`, `torch_level`, `super_hdr`, `cloud_game`, `dynamic_ttj` | `thermal_message/*` | present, rw, 0 | `libqti-perfd` (`boost`, `dynamic_tj`, `balance_mode`) |
| `thermal_fcc_override`, `thermal_fcc_override2` | `xm_power/charger/charger_thermal/wired_chg_curr{,2}` | present, rw, 8667000 (the SIC PID loop's live output at probe time, not a ceiling — it moves with every vote; the real ceiling is `thermald-devices.conf`'s `def_target:22000000` and each `*-SIC-BAT` rule's first `max`, 15600 mA) | `oplus_chg` is ColorOS' own charger driver (`/sys/class/oplus_chg/{battery,usb,wireless,ac,common}`) |
| `wireless_charge`, `mag_wireless_charge`, `wls_limit`, `revchg_bcl` | `xm_power/charger/*` | present, rw, 0 | |
| `power_level` | `thermal/power_save/power_level` | present, rw, 100000000 | |
| `gpu`, `battery`, `cdsp`, `cpu-cluster1..3` | cooling devices by type | present (e.g. `gpu` max 10, `battery` max 16, `cpu-cluster1` max 22) | |
| `hotplug_cpu0..7` | cooling devices `pause-cpu*` | present, max 1 | |
| `thermal_max_brightness` | `thermal_message/thermal_max_brightness` | present, rw, 0 | no reader found (see §6) |

Sensors: the 77 thermal zones are read through `thermal-sysfs`; the 7-zone virtual sensor and its weights are in
[REFERENCE.md](REFERENCE.md#sensor-detection). Board temperature comes from `thermal_message/board_sensor_temp`,
which ColorOS libraries also read (`libcameraopt`, `libmicamera_hal_core`, `libcamlog`, `displayfeature`,
`libqcodec2_*filter`, `com.qualcomm.mcx.policy.mfl`).

CPU frequency caps outside the engine: the effective cap is the lowest of all kernel frequency requests, listed
with their owner in `/proc/oplus_freqreq_monitor/fqm_dump`. Under a CPU stress test (engine on `nolimits`, no cap of
its own) URCC's worker held `msm_performance` `cpu_max_freq` at `0:1286400 … 2:1920000 … 7:1478400`, lowering it in
steps as the die heated (prime core down to 1228-1363 MHz). The engine's own caps go through
`thermal_message/cpu_limits` (`mi_thermal_interface`). The rc now releases URCC's node to hardware max and makes it
read-only (**done**: after the flash the prime core held 3014-3168 MHz under the same test, die 93-95 °C; the last step
below 3206 MHz is `tgame`'s own `cpu-cluster3` rule). `cpu_min_freq` boosts are untouched.

## 4. Client sockets (`thermal-engine-v2`)

`init` creates the sockets from the rc; the service calls `listen()` itself. Frame: 0x3ce0 bytes, `msg_type` at
+0, client name (20 bytes) at +4, request data at +0x18.

| Socket | Mode | Requests served | Status |
|---|---|---|---|
| `thermal-send-client` | 0660 | event listeners; `camera` and `camcorder` get their state on connect; at most 20 listeners | done |
| `thermal-recv-client` | 0666 | `override`, `config_query` (replies with 2 frames), `config_set` (up to 128) | done |
| `thermal-recv-passive-client` | 0660 | `spkr`, `camera_bw`, `camera_bw_0..15`, `display_bw`; value must satisfy `0 <= v < 0x8000`; reset to 0 when the client disconnects | done |
| `thermal-send-rule` | 0660 | rule/log subscribers are accepted and held open; nothing is pushed to them | code only |
| `\0THERMALE_UI` (abstract) | | bound on Android, subscribers held open, nothing pushed | code only |

Allowed connectors in the stock policy: `hal_camera`, `vendor_hal_perf_default`, `hal_urcc_default`,
`vendor_qt_service`, all only to `vendor_thermal-engine`. That domain cannot register `IThermal`, so the service
stays in `mi_thermald` and `deploy/thermal_clients_sepolicy.cil` grants the same four `connectto` rules to it.

## 5. Charging control

| mi_thermald | Port |
|---|---|
| `usb_monitor` reads `thermal_message/usb_online`; unreadable (−22) counts as online | same (`scene.rs`) |
| `charger_temp_thread` reads `thermal_message/charger_temp`, accepts 0..=8 as a level in °C | same, stored as millidegrees |
| `sic` algorithm votes the `thermal_fcc_override` device in mA × 1000 | `algo_sic.rs`, writes through the device manager (**done**, measured with a 90 W charger: [HYPEROS_RE.md §11](HYPEROS_RE.md)) |
| `battery` level rule (`wired_ctrl_limit`), screen on only in most profiles | dropped where a `sic` rule limits charging (`charge.rs`), kept in camera, 4k, navigation, highfps |
| `wireless_charge`, `mag_wireless_charge`, `wls_limit` | same device mechanism, **unverified** on hardware |

The `hal_thermal_default` domain could not read `usb_online`, which pinned the engine to the normal profile; that is
why the service runs as `mi_thermald`.

## 6. Brightness on heat

This is the part that does **not** map cleanly.

| Path | HyperOS | This phone | Port |
|---|---|---|---|
| Profile rule `thermal_max_brightness` (trigger 51 °C, clear 49 °C, target 160 on `VIRTUAL-SENSOR0`, 2 s poll) | mi_thermald writes the node; the display stack applies it | node exists and is writable; **no reader found and no brightness change observed** | rule is executed by the generic monitor (**code only**, effect unverified) |
| `backlight-clone` cooling device (`brightness0-clone`) | thermal framework actuator | missing | rules skipped |
| `panel0-backlight` cooling device (`cooling_device37`, 255/255) | | present | not referenced by any profile; unused |
| Display events: `/dev/mi_display/disp_feature` register events 5 (`Brightness_clone`) and 7 (`HBM`); at ≥ 5461 write `special_cpu_limit` 0, back to 10 at ≤ 5259 | `brightness_monitor` thread, enabled by `persist.vendor.thermal.brightness.bcl` | node and `mi_display` sysfs exist | **not ported**. `special_cpu_limit` is only watched, so high-brightness CPU capping never triggers |
| Reading panel brightness | `leds/lcd-backlight`, `backlight/panel0-backlight`, `mi_display/disp-DSI-0/brightness_clone` | `horae` reads `backlight/panel0-backlight/brightness` | not read by the port |

I could not observe the result of either brightness write: `actual_brightness` reads 0, and no process reads
`thermal_max_brightness`. Next step is to heat the device past 51 °C with the screen at full brightness and watch
`/sys/class/backlight/panel0-backlight/brightness` and the SurfaceFlinger/DisplayPowerController logs.

## 7. SELinux

Phone is enforcing. Observed denials for `u:r:mi_thermald:s0` after the final flash:

| Denial | Effect |
|---|---|
| `search` on `/proc/oplus_power` (`oplus_powerstats_proc`) | foreground fallback `top_process` unreadable; the cpuset path still works |
| `create` of `netlink_kobject_uevent_socket` | kernel thermal uevents not received; polling continues |

No `connectto` denials after the policy fragment. Never switch the service to `vendor_thermal-engine`: the phone
hung on the boot logo.

## 8. What was tested

| Check | Result |
|---|---|
| `getTemperatures` through `system_server` | works (cached temperatures present in `dumpsys thermalservice`) |
| `config_query` frame on `thermal-recv-client` | 31168 bytes (2 frames) |
| Frame with an unknown client name | 0 bytes |
| `thermal-send-client` read | 31168 bytes |
| Open the camera | foreground `com.android.camera`, `sconfig` 27 → 15 (`thermal-in-camera.conf`, 12 monitors, 5 ss) |
| `connectto` AVCs after the sepolicy fragment | none |
| Event listeners after boot | 1 (process not identified) |
| Host tests | frame layout, client table, `config_query`, bandwidth validation and reset, `config_set`; scene classification; ABX flags |

## 9. Open items

1. Port `brightness_monitor` (`mi_display` ioctl events → `special_cpu_limit`), or decide it is not wanted on ColorOS.
2. Verify the brightness cap on hardware (§6).
3. Identify the one event listener and confirm perf HAL and `urcc` connect (no denial is not proof of a connection).
4. Read `horae` output if it ever exposes one; today scenes are inferred from the foreground app only.
5. Allow `/proc/oplus_power` search and uevent netlink for `mi_thermald` in the policy fragment, if wanted.
