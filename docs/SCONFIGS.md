# sconfig profiles

Generated from the decrypted configs of this device (India region map, `ro.boot.hwversion` 7.29.0). `sconfig` is the id written to `/sys/class/thermal/thermal_message/sconfig`; the engine resolves it through `thermal-map-india.conf` to a profile file (`thermal-in-*` falls back to `thermal-*` when the regional file is not on the device). Temperatures are the virtual skin sensor (`VIRTUAL-SENSOR0`) in °C unless the rule names another sensor; `ss` targets are CPU max frequencies, `monitor` targets are device levels, `sic` targets are charge-current limits.

## sconfig → profile

| sconfig | map entry | profile file used | rules |
|---:|---|---|---:|
| 0 | `thermal-in-normal.conf` | `thermal-in-normal.conf` | 22 |
| 1 | `thermal-in-huanji.conf` | `thermal-in-huanji.conf` | 16 |
| 5 | `thermal-in-phone.conf` | `thermal-in-phone.conf` | 18 |
| 6 | `thermal-in-nolimits.conf` | `thermal-in-nolimits.conf` | 11 |
| 7 | `thermal-in-class0.conf` | `thermal-in-class0.conf` | 19 |
| 9 | `thermal-in-arvr.conf` | `thermal-in-arvr.conf` | 15 |
| 10 | `thermal-in-navigation.conf` | `thermal-in-navigation.conf` | 16 |
| 11 | `thermal-in-video.conf` | `thermal-in-video.conf` | 19 |
| 14 | `thermal-in-videochat.conf` | `thermal-in-videochat.conf` | 19 |
| 15 | `thermal-in-camera.conf` | `thermal-in-camera.conf` | 17 |
| 16 | `thermal-in-4k.conf` | `thermal-in-4k.conf` | 17 |
| 17 | `thermal-in-4k.conf` | `thermal-in-4k.conf` | 17 |
| 18 | `thermal-in-tgame.conf` | `thermal-in-tgame.conf` | 15 |
| 19 | `thermal-in-mgame.conf` | `thermal-in-mgame.conf` | 15 |
| 20 | `thermal-in-yuanshen.conf` | `thermal-in-yuanshen.conf` | 15 |
| 25 | `thermal-in-xingtie.conf` | `thermal-in-xingtie.conf` | 15 |
| 26 | `thermal-in-highfps.conf` | `thermal-in-highfps.conf` | 18 |
| 27 | `thermal-in-charge.conf` | `thermal-charge.conf` | 8 |
| 50 | `thermal-in-per-normal.conf` | `thermal-in-per-normal.conf` | 21 |
| 57 | `thermal-in-per-class0.conf` | `thermal-in-per-class0.conf` | 19 |
| 61 | `thermal-in-per-video.conf` | `thermal-in-per-video.conf` | 19 |
| 76 | `thermal-in-highfps.conf` | `thermal-in-highfps.conf` | 18 |
| 500 | `thermal-in-hp-normal.conf` | `thermal-in-hp-normal.conf` | 17 |
| 501 | `thermal-in-hp-mgame.conf` | `thermal-in-hp-mgame.conf` | 15 |
| 700 | `thermal-in-cgame.conf` | `thermal-in-cgame.conf` | 15 |
| 701 | `thermal-in-cclassvideo.conf` | `thermal-in-cclassvideo.conf` | 19 |
| 703 | `thermal-in-recharge.conf` | `thermal-in-recharge.conf` | 22 |
| 900 | `thermal-in-demo-normal.conf` | `thermal-in-demo-normal.conf` | 21 |
| 901 | `thermal-in-demo-huanji.conf` | `thermal-in-demo-huanji.conf` | 16 |
| 905 | `thermal-in-demo-phone.conf` | `thermal-in-demo-phone.conf` | 17 |
| 906 | `thermal-in-demo-nolimits.conf` | `thermal-in-demo-nolimits.conf` | 11 |
| 907 | `thermal-in-demo-class0.conf` | `thermal-in-demo-class0.conf` | 18 |
| 909 | `thermal-in-demo-arvr.conf` | `thermal-in-demo-arvr.conf` | 14 |
| 910 | `thermal-in-demo-navigation.conf` | `thermal-in-demo-navigation.conf` | 16 |
| 911 | `thermal-in-demo-video.conf` | `thermal-in-demo-video.conf` | 18 |
| 914 | `thermal-in-demo-videochat.conf` | `thermal-in-demo-videochat.conf` | 18 |
| 915 | `thermal-in-demo-camera.conf` | `thermal-in-demo-camera.conf` | 17 |
| 916 | `thermal-in-demo-4k.conf` | `thermal-in-demo-4k.conf` | 17 |
| 918 | `thermal-in-demo-tgame.conf` | `thermal-in-demo-tgame.conf` | 14 |
| 919 | `thermal-in-demo-mgame.conf` | `thermal-in-demo-mgame.conf` | 14 |
| 926 | `thermal-in-demo-highfps.conf` | `thermal-in-demo-highfps.conf` | 18 |
| 950 | `thermal-in-demo-per-normal.conf` | `thermal-in-demo-per-normal.conf` | 20 |
| 957 | `thermal-in-demo-per-class0.conf` | `thermal-in-demo-per-class0.conf` | 18 |
| 961 | `thermal-in-demo-per-video.conf` | `thermal-in-demo-per-video.conf` | 18 |
| 1400 | `thermal-in-demo-hp-normal.conf` | `thermal-in-demo-hp-normal.conf` | 16 |
| 1401 | `thermal-in-demo-hp-mgame.conf` | `thermal-in-demo-hp-mgame.conf` | 14 |

157 further ids (2, 3, 4, 8, 12, 13, 52, 58, 60, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 150, 152, 157, 158, 160, 161, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 250, 252, 257, 258, 260, 261, 300, 301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318, 319, 320, 350, 352, 357, 358, 360, 361, 600, 601, 702, 708, 800, 801, 917, 927, 1100, 1101, 1102, 1103, 1104, 1105, 1106, 1107, 1108, 1109, 1110, 1111, 1112, 1113, 1114, 1115, 1116, 1117, 1118, 1119, 1120, 1150, 1152, 1157, 1158, 1160, 1161, 1200, 1201, 1202, 1203, 1204, 1205, 1206, 1207, 1208, 1209, 1210, 1211, 1212, 1213, 1214, 1215, 1216, 1217, 1218, 1219, 1220, 1250, 1252, 1257, 1258, 1260, 1261, 1500, 1501, 1602, 1700, 1701) name regional, unfold or demo files that are not shipped on this device; the engine falls back to the global-mode file for them.

## Rules per profile

Each row: algorithm, device, first and last trigger temperature, first and last target. Hysteresis (`clr`) and every intermediate tier are in the config files.

### `thermal-in-normal.conf` (sconfig 0)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| MONITOR-SENSOR0 | monitor | VIRTUAL-SENSOR0 | VIRTUAL-SENSOR0 | 25–35 | 10000 → 1000 | 1000 |
| INDIA-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 30–48 | 1785 MHz → 1075 MHz | 2000 |
| INDIA-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–50 | 2707 MHz → 787 MHz | 2000 |
| INDIA-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–50 | 2707 MHz → 480 MHz | 2000 |
| INDIA-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 25–48 | 2745 MHz → 787 MHz | 2000 |
| INDIA-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 34–45 | 500 → 1514 | 2000 |
| INDIA-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–46 | 15600→600 mA (min 600) | 2000 |
| INDIA-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu5+cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 4 → 8 | 2000 |
| INDIA-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-MONITOR-NPU | monitor | VIRTUAL-SENSOR0 | cdsp | 25–48 | 1 → 8 | 1000 |
| INDIA-MONITOR-VOICE-LIMIT | monitor | VIRTUAL-SENSOR0 | voice_limit | 51–51 | 1 → 1 | 1000 |
| INDIA-MONITOR-BCL-AWARE | monitor | TEMP_AWARE | cpu0+cpu2+cpu5+hotplug_cpu3+hotplug_cpu4+hotplug_cpu7+temp_state+boost_limit | 0–0 | multi-device targets | 2000 |

### `thermal-in-huanji.conf` (sconfig 1)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-HUANJI-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 25–42.5 | 1190 MHz → 614 MHz | 2000 |
| INDIA-HUANJI-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 15–42.5 | 2073 MHz → 787 MHz | 2000 |
| INDIA-HUANJI-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 15–42.5 | 2208 MHz → 633 MHz | 2000 |
| INDIA-HUANJI-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–42.5 | 2400 MHz → 787 MHz | 2000 |
| INDIA-HUANJI-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 25–37 | 1414 → 1515 | 2000 |
| INDIA-HUANJI-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-HUANJI-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-HUANJI-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-HUANJI-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-HUANJI-MONITOR-BCL | monitor | BAT_SOC | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-HUANJI-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–15 | 8 → 8 | 2000 |
| INDIA-HUANJI-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-HUANJI-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-HUANJI-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-HUANJI-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-HUANJI-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |

### `thermal-in-phone.conf` (sconfig 5)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-PHONE-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–48 | 1516 MHz → 1190 MHz | 2000 |
| INDIA-PHONE-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 15–41 | 1516 MHz → 633 MHz | 2000 |
| INDIA-PHONE-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 15–41 | 1516 MHz → 633 MHz | 2000 |
| INDIA-PHONE-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–41 | 1478 MHz → 633 MHz | 2000 |
| INDIA-PHONE-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 15–37 | 1212 → 1515 | 2000 |
| INDIA-PHONE-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–39 | 10000→500 mA (min 500) | 2000 |
| INDIA-PHONE-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-PHONE-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-PHONE-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-PHONE-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 50–50 | 1 → 1 | 2000 |
| INDIA-PHONE-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-PHONE-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 6 → 9 | 2000 |
| INDIA-PHONE-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-PHONE-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-PHONE-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 30–47 | 1000030000 → 1000030808 | 2000 |
| INDIA-PHONE-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-PHONE-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-PHONE-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |

### `thermal-in-nolimits.conf` (sconfig 6)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-NOLIMITS-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 51–51 | 480 MHz → 480 MHz | 2000 |
| INDIA-NOLIMITS-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 51–51 | 480 MHz → 480 MHz | 2000 |
| INDIA-NOLIMITS-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 51–51 | 480 MHz → 480 MHz | 2000 |
| INDIA-NOLIMITS-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-NOLIMITS-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 51–53 | 110310001 → 112520001 | 2000 |
| INDIA-NOLIMITS-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-NOLIMITS-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 51–51 | 5 → 5 | 2000 |
| INDIA-NOLIMITS-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-NOLIMITS-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-NOLIMITS-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-NOLIMITS-MONITOR-DYNAMIC-TTJ | monitor | VIRTUAL-SENSOR0 | dynamic_ttj | 10–10 | 1105118 → 1105118 | 2000 |

### `thermal-in-class0.conf` (sconfig 7)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-CLASS0-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–48 | 1785 MHz → 1190 MHz | 2000 |
| INDIA-CLASS0-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–48 | 2707 MHz → 787 MHz | 2000 |
| INDIA-CLASS0-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–48 | 2707 MHz → 787 MHz | 2000 |
| INDIA-CLASS0-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 25–50 | 2745 MHz → 787 MHz | 2000 |
| INDIA-CLASS0-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 33–45 | 404 → 1414 | 2000 |
| INDIA-CLASS0-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-CLASS0-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-CLASS0-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-CLASS0-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-CLASS0-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-CLASS0-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu7+hotplug_cpu1+hotplug_cpu3 | SoC 5 % | multi-device targets | 2000 |
| INDIA-CLASS0-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 4 → 8 | 2000 |
| INDIA-CLASS0-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-CLASS0-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-CLASS0-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-CLASS0-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-CLASS0-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-CLASS0-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-CLASS0-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |

### `thermal-in-arvr.conf` (sconfig 9)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-ARVR-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–45 | 1516 MHz → 1516 MHz | 2000 |
| INDIA-ARVR-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 37–52 | 1516 MHz → 633 MHz | 2000 |
| INDIA-ARVR-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 37–52 | 1516 MHz → 633 MHz | 2000 |
| INDIA-ARVR-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 37–52 | 1785 MHz → 633 MHz | 2000 |
| INDIA-ARVR-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 35.5–45 | 101 → 1414 | 2000 |
| INDIA-ARVR-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-ARVR-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-ARVR-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-ARVR-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-ARVR-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-ARVR-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu5+cpu6+hotplug_cpu4+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-ARVR-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 36–51 | 2 → 5 | 2000 |
| INDIA-ARVR-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-ARVR-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-ARVR-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 41–41 | 1 → 1 | 1000 |

### `thermal-in-navigation.conf` (sconfig 10)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-NAVIGATION-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 39–45 | 1516 MHz → 1190 MHz | 2000 |
| INDIA-NAVIGATION-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–45 | 2073 MHz → 633 MHz | 2000 |
| INDIA-NAVIGATION-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–45 | 2073 MHz → 633 MHz | 2000 |
| INDIA-NAVIGATION-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 25–45 | 2054 MHz → 633 MHz | 2000 |
| INDIA-NAVIGATION-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 32–38 | 606 → 1515 | 2000 |
| INDIA-NAVIGATION-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-NAVIGATION-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-NAVIGATION-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-NAVIGATION-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-NAVIGATION-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-NAVIGATION-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 4 → 8 | 2000 |
| INDIA-NAVIGATION-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-NAVIGATION-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-NAVIGATION-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-NAVIGATION-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-NAVIGATION-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |

### `thermal-in-video.conf` (sconfig 11)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-VIDEO-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 30–48 | 1785 MHz → 1190 MHz | 2000 |
| INDIA-VIDEO-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–48 | 2707 MHz → 787 MHz | 2000 |
| INDIA-VIDEO-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–48 | 2707 MHz → 787 MHz | 2000 |
| INDIA-VIDEO-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–48 | 2745 MHz → 633 MHz | 2000 |
| INDIA-VIDEO-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 33–45 | 404 → 1414 | 2000 |
| INDIA-VIDEO-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-VIDEO-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-VIDEO-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-VIDEO-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-VIDEO-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-VIDEO-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-VIDEO-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 4 → 8 | 2000 |
| INDIA-VIDEO-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-VIDEO-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-VIDEO-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-VIDEO-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-VIDEO-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-VIDEO-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-VIDEO-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |

### `thermal-in-videochat.conf` (sconfig 14)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-VIDEOCHAT-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 30–48 | 1785 MHz → 1190 MHz | 2000 |
| INDIA-VIDEOCHAT-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–45 | 2073 MHz → 633 MHz | 2000 |
| INDIA-VIDEOCHAT-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–45 | 2073 MHz → 633 MHz | 2000 |
| INDIA-VIDEOCHAT-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 25–48 | 2054 MHz → 633 MHz | 2000 |
| INDIA-VIDEOCHAT-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–39 | 909 → 1414 | 2000 |
| INDIA-VIDEOCHAT-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–39 | 10000→500 mA (min 500) | 2000 |
| INDIA-VIDEOCHAT-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-VIDEOCHAT-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-VIDEOCHAT-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-VIDEOCHAT-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-VIDEOCHAT-MONITOR-BCL | monitor | BAT_SOC | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-VIDEOCHAT-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 6 → 9 | 2000 |
| INDIA-VIDEOCHAT-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-VIDEOCHAT-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-VIDEOCHAT-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-VIDEOCHAT-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 30–47 | 1000030000 → 1000030808 | 2000 |
| INDIA-VIDEOCHAT-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-VIDEOCHAT-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-VIDEOCHAT-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |

### `thermal-in-camera.conf` (sconfig 15)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-CAMERA-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–48 | 1401 MHz → 1190 MHz | 2000 |
| INDIA-CAMERA-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 15–48 | 2707 MHz → 633 MHz | 2000 |
| INDIA-CAMERA-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 15–48 | 2707 MHz → 633 MHz | 2000 |
| INDIA-CAMERA-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–48 | 2956 MHz → 787 MHz | 2000 |
| INDIA-CAMERA-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–42 | 505 → 1515 | 2000 |
| INDIA-CAMERA-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-CAMERA-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–95 | 110100003 → 110100005 | 2000 |
| INDIA-CAMERA-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu1+hotplug_cpu2+hotplug_cpu3 | 50–50 | multi-device targets | 2000 |
| INDIA-CAMERA-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 50–50 | 1 → 1 | 2000 |
| INDIA-CAMERA-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu4+cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-CAMERA-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 2 → 8 | 2000 |
| INDIA-CAMERA-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-CAMERA-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-CAMERA-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 25–47 | 1000030000 → 1000030808 | 2000 |
| INDIA-CAMERA-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-CAMERA-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-CAMERA-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 15–15 | 3 → 3 | 1000 |

### `thermal-in-4k.conf` (sconfig 16, 17)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-4K-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–48 | 1286 MHz → 1190 MHz | 2000 |
| INDIA-4K-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 15–48 | 2707 MHz → 633 MHz | 2000 |
| INDIA-4K-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 15–48 | 2707 MHz → 633 MHz | 2000 |
| INDIA-4K-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–48 | 3052 MHz → 787 MHz | 2000 |
| INDIA-4K-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–42 | 505 → 1515 | 2000 |
| INDIA-4K-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-4K-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–95 | 110100003 → 110100005 | 2000 |
| INDIA-4K-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu1+hotplug_cpu2+hotplug_cpu3 | 50–50 | multi-device targets | 2000 |
| INDIA-4K-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 50–50 | 1 → 1 | 2000 |
| INDIA-4K-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu4+cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-4K-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 2 → 7 | 2000 |
| INDIA-4K-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-4K-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-4K-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 25–47 | 1000030000 → 1000030808 | 2000 |
| INDIA-4K-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-4K-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 8 → 253 | 10000 |
| INDIA-4K-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 15–15 | 3 → 3 | 1000 |

### `thermal-in-tgame.conf` (sconfig 18)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-TGAME-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–48 | 1516 MHz → 1075 MHz | 2000 |
| INDIA-TGAME-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 43.5–48 | 2208 MHz → 633 MHz | 2000 |
| INDIA-TGAME-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 43.5–48 | 2208 MHz → 633 MHz | 2000 |
| INDIA-TGAME-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 43.5–48 | 2400 MHz → 633 MHz | 2000 |
| INDIA-TGAME-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 33–45 | 202 → 1515 | 2000 |
| INDIA-TGAME-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-TGAME-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 46–53 | 110100000 → 112520001 | 2000 |
| INDIA-TGAME-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-TGAME-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-TGAME-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-TGAME-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+cpu4+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-TGAME-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–15 | 3 → 3 | 2000 |
| INDIA-TGAME-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-TGAME-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-TGAME-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 1 → 1 | 1000 |

### `thermal-in-mgame.conf` (sconfig 19)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-MGAME-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 43–46 | 1516 MHz → 1075 MHz | 2000 |
| INDIA-MGAME-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 36–46 | 2208 MHz → 633 MHz | 2000 |
| INDIA-MGAME-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 36–46 | 2323 MHz → 633 MHz | 2000 |
| INDIA-MGAME-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 36–46 | 2400 MHz → 787 MHz | 2000 |
| INDIA-MGAME-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 34.5–45.5 | 202 → 1515 | 2000 |
| INDIA-MGAME-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→500 mA (min 500) | 2000 |
| INDIA-MGAME-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-MGAME-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-MGAME-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-MGAME-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-MGAME-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+cpu4+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-MGAME-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–15 | 3 → 3 | 2000 |
| INDIA-MGAME-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-MGAME-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-MGAME-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 1 → 1 | 1000 |

### `thermal-in-yuanshen.conf` (sconfig 20)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-YUANSHEN-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–48 | 1516 MHz → 1075 MHz | 2000 |
| INDIA-YUANSHEN-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 48–48 | 633 MHz → 633 MHz | 2000 |
| INDIA-YUANSHEN-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 48–48 | 633 MHz → 633 MHz | 2000 |
| INDIA-YUANSHEN-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 48–48 | 633 MHz → 633 MHz | 2000 |
| INDIA-YUANSHEN-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 33–45 | 202 → 1514 | 2000 |
| INDIA-YUANSHEN-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-YUANSHEN-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 47–53 | 150100000 → 112520001 | 2000 |
| INDIA-YUANSHEN-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-YUANSHEN-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-YUANSHEN-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-YUANSHEN-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu4+cpu7+hotplug_cpu5+hotplug_cpu6 | SoC 5 % | multi-device targets | 2000 |
| INDIA-YUANSHEN-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 48–48 | 3 → 3 | 2000 |
| INDIA-YUANSHEN-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-YUANSHEN-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-YUANSHEN-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 1 → 1 | 1000 |

### `thermal-in-xingtie.conf` (sconfig 25)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-XINGTIE-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–48 | 1516 MHz → 1075 MHz | 2000 |
| INDIA-XINGTIE-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 50–50 | 633 MHz → 633 MHz | 2000 |
| INDIA-XINGTIE-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 50–50 | 633 MHz → 633 MHz | 2000 |
| INDIA-XINGTIE-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 50–50 | 633 MHz → 633 MHz | 2000 |
| INDIA-XINGTIE-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 33–45 | 202 → 1514 | 2000 |
| INDIA-XINGTIE-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-XINGTIE-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 47–53 | 150100000 → 112520001 | 2000 |
| INDIA-XINGTIE-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-XINGTIE-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-XINGTIE-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-XINGTIE-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu4+cpu7+hotplug_cpu5+hotplug_cpu6 | SoC 5 % | multi-device targets | 2000 |
| INDIA-XINGTIE-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–15 | 3 → 3 | 2000 |
| INDIA-XINGTIE-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-XINGTIE-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-XINGTIE-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 1 → 1 | 1000 |

### `thermal-in-highfps.conf` (sconfig 26, 76)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-HIGHFPS-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–48 | 1516 MHz → 1190 MHz | 2000 |
| INDIA-HIGHFPS-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–46 | 2323 MHz → 940 MHz | 2000 |
| INDIA-HIGHFPS-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–46 | 2323 MHz → 940 MHz | 2000 |
| INDIA-HIGHFPS-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–48 | 2054 MHz → 480 MHz | 2000 |
| INDIA-HIGHFPS-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 33–42 | 303 → 1515 | 2000 |
| INDIA-HIGHFPS-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 39–53 | 110100000 → 112520001 | 2000 |
| INDIA-HIGHFPS-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-HIGHFPS-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-HIGHFPS-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-HIGHFPS-MONITOR-BCL | monitor | BAT_SOC | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-HIGHFPS-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 7 → 9 | 2000 |
| INDIA-HIGHFPS-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-HIGHFPS-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-HIGHFPS-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-HIGHFPS-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-HIGHFPS-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-HIGHFPS-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-HIGHFPS-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 2000 |

### `thermal-charge.conf` (sconfig 27)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| CHARGE-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–48 | 1785 MHz → 1075 MHz | 2000 |
| CHARGE-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–50 | 2707 MHz → 787 MHz | 2000 |
| CHARGE-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–50 | 2707 MHz → 480 MHz | 2000 |
| CHARGE-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 25–48 | 2745 MHz → 787 MHz | 2000 |
| CHARGE-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 34–45 | 500 → 1514 | 2000 |
| CHARGE-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| CHARGE-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu5+cpu7 | SoC 99 % | multi-device targets | 2000 |
| CHARGE-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 4 → 8 | 2000 |

### `thermal-in-per-normal.conf` (sconfig 50)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| MONITOR-SENSOR0 | monitor | VIRTUAL-SENSOR0 | VIRTUAL-SENSOR0 | 25–35 | 10000 → 1000 | 1000 |
| INDIA-PER-NORMAL-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 30–48 | 1785 MHz → 1190 MHz | 2000 |
| INDIA-PER-NORMAL-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 30–50 | 2438 MHz → 633 MHz | 2000 |
| INDIA-PER-NORMAL-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 30–50 | 2323 MHz → 633 MHz | 2000 |
| INDIA-PER-NORMAL-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 30–50 | 2515 MHz → 633 MHz | 2000 |
| INDIA-PER-NORMAL-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 34–45 | 500 → 1514 | 2000 |
| INDIA-PER-NORMAL-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–46 | 15600→600 mA (min 600) | 2000 |
| INDIA-PER-NORMAL-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-PER-NORMAL-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-PER-NORMAL-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-PER-NORMAL-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-PER-NORMAL-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-PER-NORMAL-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 25–45 | 5 → 8 | 2000 |
| INDIA-PER-NORMAL-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-PER-NORMAL-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-PER-NORMAL-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-PER-NORMAL-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-PER-NORMAL-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-PER-NORMAL-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-PER-NORMAL-MONITOR-NPU | monitor | VIRTUAL-SENSOR0 | cdsp | 25–48 | 1 → 8 | 1000 |
| INDIA-PER-NORMAL-MONITOR-VOICE-LIMIT | monitor | VIRTUAL-SENSOR0 | voice_limit | 51–51 | 1 → 1 | 1000 |

### `thermal-in-per-class0.conf` (sconfig 57)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-PER-CLASS0-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–48 | 1516 MHz → 1190 MHz | 2000 |
| INDIA-PER-CLASS0-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 37–50 | 1632 MHz → 633 MHz | 2000 |
| INDIA-PER-CLASS0-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 37–50 | 1632 MHz → 633 MHz | 2000 |
| INDIA-PER-CLASS0-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 37–50 | 1785 MHz → 633 MHz | 2000 |
| INDIA-PER-CLASS0-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 33–45 | 404 → 1414 | 2000 |
| INDIA-PER-CLASS0-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-PER-CLASS0-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-PER-CLASS0-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-PER-CLASS0-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-PER-CLASS0-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-PER-CLASS0-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu7+hotplug_cpu1+hotplug_cpu3 | SoC 5 % | multi-device targets | 2000 |
| INDIA-PER-CLASS0-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 4 → 8 | 2000 |
| INDIA-PER-CLASS0-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-PER-CLASS0-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-PER-CLASS0-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-PER-CLASS0-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-PER-CLASS0-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-PER-CLASS0-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-PER-CLASS0-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |

### `thermal-in-per-video.conf` (sconfig 61)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-PER-VIDEO-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 30–48 | 1785 MHz → 1190 MHz | 2000 |
| INDIA-PER-VIDEO-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 30–50 | 2438 MHz → 633 MHz | 2000 |
| INDIA-PER-VIDEO-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 30–50 | 2323 MHz → 633 MHz | 2000 |
| INDIA-PER-VIDEO-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 30–50 | 2515 MHz → 633 MHz | 2000 |
| INDIA-PER-VIDEO-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 33–45 | 404 → 1414 | 2000 |
| INDIA-PER-VIDEO-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-PER-VIDEO-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-PER-VIDEO-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-PER-VIDEO-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-PER-VIDEO-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-PER-VIDEO-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-PER-VIDEO-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 6 → 10 | 2000 |
| INDIA-PER-VIDEO-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-PER-VIDEO-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-PER-VIDEO-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-PER-VIDEO-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-PER-VIDEO-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-PER-VIDEO-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-PER-VIDEO-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |

### `thermal-in-hp-normal.conf` (sconfig 500)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-HP-NORMAL-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 30–46 | 1785 MHz → 364 MHz | 2000 |
| INDIA-HP-NORMAL-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–46 | 2323 MHz → 480 MHz | 2000 |
| INDIA-HP-NORMAL-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–46 | 2323 MHz → 480 MHz | 2000 |
| INDIA-HP-NORMAL-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 25–46 | 2169 MHz → 480 MHz | 2000 |
| INDIA-HP-NORMAL-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 34–45 | 500 → 1500 | 2000 |
| INDIA-HP-NORMAL-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-HP-NORMAL-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 44–47 | 110100000 → 112520001 | 2000 |
| INDIA-HP-NORMAL-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-HP-NORMAL-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 46–46 | multi-device targets | 2000 |
| INDIA-HP-NORMAL-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 46–46 | 1 → 1 | 2000 |
| INDIA-HP-NORMAL-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-HP-NORMAL-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 6 → 10 | 2000 |
| INDIA-HP-NORMAL-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-HP-NORMAL-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-HP-NORMAL-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-HP-NORMAL-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-HP-NORMAL-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |

### `thermal-in-hp-mgame.conf` (sconfig 501)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-HP-MGAME-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 43–46 | 1401 MHz → 364 MHz | 2000 |
| INDIA-HP-MGAME-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 36–46 | 2073 MHz → 480 MHz | 2000 |
| INDIA-HP-MGAME-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 36–46 | 2208 MHz → 480 MHz | 2000 |
| INDIA-HP-MGAME-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 36–46 | 2112 MHz → 480 MHz | 2000 |
| INDIA-HP-MGAME-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 33–45 | 202 → 1514 | 2000 |
| INDIA-HP-MGAME-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-HP-MGAME-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 43–47 | 110100000 → 112520001 | 2000 |
| INDIA-HP-MGAME-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-HP-MGAME-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 46–46 | multi-device targets | 2000 |
| INDIA-HP-MGAME-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 46–46 | 1 → 1 | 2000 |
| INDIA-HP-MGAME-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-HP-MGAME-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–15 | 8 → 8 | 2000 |
| INDIA-HP-MGAME-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-HP-MGAME-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-HP-MGAME-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |

### `thermal-in-cgame.conf` (sconfig 700)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-CGAME-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 15–46 | 1401 MHz → 1075 MHz | 2000 |
| INDIA-CGAME-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 15–46 | 1920 MHz → 787 MHz | 2000 |
| INDIA-CGAME-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 15–46 | 1824 MHz → 787 MHz | 2000 |
| INDIA-CGAME-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–46 | 1785 MHz → 787 MHz | 2000 |
| INDIA-CGAME-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 33–45 | 202 → 1514 | 2000 |
| INDIA-CGAME-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-CGAME-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 46–53 | 110100000 → 112520001 | 2000 |
| INDIA-CGAME-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-CGAME-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu5+hotplug_cpu6+hotplug_cpu7 | 15–50 | multi-device targets | 2000 |
| INDIA-CGAME-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 50–50 | 1 → 1 | 2000 |
| INDIA-CGAME-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu4+hotplug_cpu5+hotplug_cpu6+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-CGAME-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–15 | 3 → 3 | 2000 |
| INDIA-CGAME-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-CGAME-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-CGAME-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |

### `thermal-in-cclassvideo.conf` (sconfig 701)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-CCLASSVIDEO-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–48 | 1516 MHz → 1190 MHz | 2000 |
| INDIA-CCLASSVIDEO-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–50 | 2323 MHz → 633 MHz | 2000 |
| INDIA-CCLASSVIDEO-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–50 | 2323 MHz → 633 MHz | 2000 |
| INDIA-CCLASSVIDEO-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 25–50 | 2112 MHz → 633 MHz | 2000 |
| INDIA-CCLASSVIDEO-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 33–45 | 303 → 1414 | 2000 |
| INDIA-CCLASSVIDEO-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–45 | 15600→600 mA (min 600) | 2000 |
| INDIA-CCLASSVIDEO-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 10–53 | 110100000 → 112520001 | 2000 |
| INDIA-CCLASSVIDEO-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-CCLASSVIDEO-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-CCLASSVIDEO-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-CCLASSVIDEO-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-CCLASSVIDEO-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–15 | 7 → 7 | 2000 |
| INDIA-CCLASSVIDEO-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-CCLASSVIDEO-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-CCLASSVIDEO-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-CCLASSVIDEO-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-CCLASSVIDEO-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-CCLASSVIDEO-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-CCLASSVIDEO-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |

### `thermal-in-recharge.conf` (sconfig 703)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-RECHARGE-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 15–48 | 1401 MHz → 1075 MHz | 2000 |
| INDIA-RECHARGE-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 15–50 | 1401 MHz → 787 MHz | 2000 |
| INDIA-RECHARGE-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 15–50 | 1401 MHz → 480 MHz | 2000 |
| INDIA-RECHARGE-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–48 | 1363 MHz → 787 MHz | 2000 |
| INDIA-RECHARGE-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 34–45 | 500 → 1514 | 2000 |
| INDIA-RECHARGE-SIC-BAT | sic | VIRTUAL-SENSOR0 | thermal_fcc_override | 15–46 | 15600→600 mA (min 600) | 2000 |
| INDIA-RECHARGE-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-RECHARGE-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-RECHARGE-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-RECHARGE-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-RECHARGE-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu5+cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-RECHARGE-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 4 → 8 | 2000 |
| INDIA-RECHARGE-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-RECHARGE-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-RECHARGE-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-RECHARGE-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-RECHARGE-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-RECHARGE-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-RECHARGE-MONITOR-NPU | monitor | VIRTUAL-SENSOR0 | cdsp | 25–48 | 1 → 8 | 1000 |
| INDIA-RECHARGE-MONITOR-VOICE-LIMIT | monitor | VIRTUAL-SENSOR0 | voice_limit | 51–51 | 1 → 1 | 1000 |
| INDIA-RECHARGE-MONITOR-BCL-AWARE | monitor | TEMP_AWARE | cpu0+cpu2+cpu5+hotplug_cpu3+hotplug_cpu4+hotplug_cpu7+temp_state+boost_limit | 0–0 | multi-device targets | 2000 |
| INDIA-RECHARGE-MONITOR-REVCHG-BCL | monitor | VIRTUAL-SENSOR0 | revchg_bcl | 15–15 | 1 → 1 | 2000 |

### `thermal-in-demo-normal.conf` (sconfig 900)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| MONITOR-SENSOR0 | monitor | VIRTUAL-SENSOR0 | VIRTUAL-SENSOR0 | 25–35 | 10000 → 1000 | 1000 |
| INDIA-DEMO-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–48 | 1785 MHz → 1075 MHz | 2000 |
| INDIA-DEMO-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–50 | 2707 MHz → 787 MHz | 2000 |
| INDIA-DEMO-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–50 | 2707 MHz → 480 MHz | 2000 |
| INDIA-DEMO-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 25–48 | 2745 MHz → 787 MHz | 2000 |
| INDIA-DEMO-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu5+cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 4 → 8 | 2000 |
| INDIA-DEMO-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-DEMO-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-DEMO-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-DEMO-MONITOR-NPU | monitor | VIRTUAL-SENSOR0 | cdsp | 25–48 | 1 → 8 | 1000 |
| INDIA-DEMO-MONITOR-VOICE-LIMIT | monitor | VIRTUAL-SENSOR0 | voice_limit | 51–51 | 1 → 1 | 1000 |
| INDIA-DEMO-MONITOR-BCL-AWARE | monitor | TEMP_AWARE | cpu0+cpu2+cpu5+hotplug_cpu3+hotplug_cpu4+hotplug_cpu7+temp_state+boost_limit | 0–0 | multi-device targets | 2000 |

### `thermal-in-demo-huanji.conf` (sconfig 901)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-HUANJI-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 25–42.5 | 1190 MHz → 614 MHz | 2000 |
| INDIA-DEMO-HUANJI-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 15–42.5 | 2073 MHz → 787 MHz | 2000 |
| INDIA-DEMO-HUANJI-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 15–42.5 | 2208 MHz → 633 MHz | 2000 |
| INDIA-DEMO-HUANJI-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–42.5 | 2400 MHz → 787 MHz | 2000 |
| INDIA-DEMO-HUANJI-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-HUANJI-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-HUANJI-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-HUANJI-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-HUANJI-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-HUANJI-MONITOR-BCL | monitor | BAT_SOC | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-HUANJI-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–15 | 8 → 8 | 2000 |
| INDIA-DEMO-HUANJI-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-HUANJI-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-HUANJI-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-DEMO-HUANJI-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-DEMO-HUANJI-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |

### `thermal-in-demo-phone.conf` (sconfig 905)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-PHONE-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–48 | 1516 MHz → 1190 MHz | 2000 |
| INDIA-DEMO-PHONE-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 15–41 | 1516 MHz → 633 MHz | 2000 |
| INDIA-DEMO-PHONE-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 15–41 | 1516 MHz → 633 MHz | 2000 |
| INDIA-DEMO-PHONE-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–41 | 1478 MHz → 633 MHz | 2000 |
| INDIA-DEMO-PHONE-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-PHONE-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-PHONE-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-PHONE-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-PHONE-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 50–50 | 1 → 1 | 2000 |
| INDIA-DEMO-PHONE-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-PHONE-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 6 → 9 | 2000 |
| INDIA-DEMO-PHONE-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-PHONE-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-PHONE-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 30–47 | 1000030000 → 1000030808 | 2000 |
| INDIA-DEMO-PHONE-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-DEMO-PHONE-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-PHONE-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |

### `thermal-in-demo-nolimits.conf` (sconfig 906)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-NOLIMITS-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 51–51 | 480 MHz → 480 MHz | 2000 |
| INDIA-DEMO-NOLIMITS-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 51–51 | 480 MHz → 480 MHz | 2000 |
| INDIA-DEMO-NOLIMITS-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 51–51 | 480 MHz → 480 MHz | 2000 |
| INDIA-DEMO-NOLIMITS-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-NOLIMITS-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 51–53 | 110310001 → 112520001 | 2000 |
| INDIA-DEMO-NOLIMITS-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-NOLIMITS-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 51–51 | 5 → 5 | 2000 |
| INDIA-DEMO-NOLIMITS-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-NOLIMITS-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-NOLIMITS-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-NOLIMITS-MONITOR-DYNAMIC-TTJ | monitor | VIRTUAL-SENSOR0 | dynamic_ttj | 10–10 | 1105118 → 1105118 | 2000 |

### `thermal-in-demo-class0.conf` (sconfig 907)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-CLASS0-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–48 | 1785 MHz → 1190 MHz | 2000 |
| INDIA-DEMO-CLASS0-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–48 | 2707 MHz → 787 MHz | 2000 |
| INDIA-DEMO-CLASS0-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–48 | 2707 MHz → 787 MHz | 2000 |
| INDIA-DEMO-CLASS0-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 25–50 | 2745 MHz → 787 MHz | 2000 |
| INDIA-DEMO-CLASS0-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-CLASS0-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-CLASS0-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-CLASS0-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-CLASS0-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-CLASS0-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu7+hotplug_cpu1+hotplug_cpu3 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-CLASS0-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 4 → 8 | 2000 |
| INDIA-DEMO-CLASS0-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-CLASS0-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-CLASS0-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-CLASS0-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-CLASS0-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-DEMO-CLASS0-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-DEMO-CLASS0-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |

### `thermal-in-demo-arvr.conf` (sconfig 909)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-ARVR-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–45 | 1516 MHz → 1516 MHz | 2000 |
| INDIA-DEMO-ARVR-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 37–52 | 1516 MHz → 633 MHz | 2000 |
| INDIA-DEMO-ARVR-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 37–52 | 1516 MHz → 633 MHz | 2000 |
| INDIA-DEMO-ARVR-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 37–52 | 1785 MHz → 633 MHz | 2000 |
| INDIA-DEMO-ARVR-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-ARVR-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-ARVR-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-ARVR-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-ARVR-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-ARVR-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu5+cpu6+hotplug_cpu4+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-ARVR-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 36–51 | 2 → 5 | 2000 |
| INDIA-DEMO-ARVR-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-ARVR-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-ARVR-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 41–41 | 1 → 1 | 1000 |

### `thermal-in-demo-navigation.conf` (sconfig 910)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-NAVIGATION-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 39–45 | 1516 MHz → 1190 MHz | 2000 |
| INDIA-DEMO-NAVIGATION-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–45 | 2073 MHz → 633 MHz | 2000 |
| INDIA-DEMO-NAVIGATION-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–45 | 2073 MHz → 633 MHz | 2000 |
| INDIA-DEMO-NAVIGATION-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 25–45 | 2054 MHz → 633 MHz | 2000 |
| INDIA-DEMO-NAVIGATION-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-NAVIGATION-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-NAVIGATION-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-NAVIGATION-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-NAVIGATION-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-NAVIGATION-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-NAVIGATION-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 4 → 8 | 2000 |
| INDIA-DEMO-NAVIGATION-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-NAVIGATION-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-NAVIGATION-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-NAVIGATION-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-DEMO-NAVIGATION-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |

### `thermal-in-demo-video.conf` (sconfig 911)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-VIDEO-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–48 | 1785 MHz → 1190 MHz | 2000 |
| INDIA-DEMO-VIDEO-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–48 | 2707 MHz → 787 MHz | 2000 |
| INDIA-DEMO-VIDEO-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–48 | 2707 MHz → 787 MHz | 2000 |
| INDIA-DEMO-VIDEO-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–48 | 2745 MHz → 633 MHz | 2000 |
| INDIA-DEMO-VIDEO-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-VIDEO-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-VIDEO-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-VIDEO-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-VIDEO-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-VIDEO-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-VIDEO-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 4 → 8 | 2000 |
| INDIA-DEMO-VIDEO-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-VIDEO-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-VIDEO-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-VIDEO-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-VIDEO-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-DEMO-VIDEO-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-DEMO-VIDEO-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |

### `thermal-in-demo-videochat.conf` (sconfig 914)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-VIDEOCHAT-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–48 | 1785 MHz → 1190 MHz | 2000 |
| INDIA-DEMO-VIDEOCHAT-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–45 | 2073 MHz → 633 MHz | 2000 |
| INDIA-DEMO-VIDEOCHAT-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–45 | 2073 MHz → 633 MHz | 2000 |
| INDIA-DEMO-VIDEOCHAT-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 25–48 | 2112 MHz → 633 MHz | 2000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-BCL | monitor | BAT_SOC | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 6 → 9 | 2000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 30–47 | 1000030000 → 1000030808 | 2000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-VIDEOCHAT-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-DEMO-VIDEOCHAT-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |

### `thermal-in-demo-camera.conf` (sconfig 915)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-CAMERA-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–48 | 1401 MHz → 1190 MHz | 2000 |
| INDIA-DEMO-CAMERA-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 15–48 | 2707 MHz → 633 MHz | 2000 |
| INDIA-DEMO-CAMERA-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 15–48 | 2707 MHz → 633 MHz | 2000 |
| INDIA-DEMO-CAMERA-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–48 | 2956 MHz → 787 MHz | 2000 |
| INDIA-DEMO-CAMERA-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-CAMERA-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-CAMERA-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–95 | 110100003 → 110100005 | 2000 |
| INDIA-DEMO-CAMERA-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu1+hotplug_cpu2+hotplug_cpu3 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-CAMERA-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 50–50 | 1 → 1 | 2000 |
| INDIA-DEMO-CAMERA-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu4+cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-CAMERA-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 2 → 8 | 2000 |
| INDIA-DEMO-CAMERA-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-CAMERA-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-CAMERA-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 25–47 | 1000030000 → 1000030808 | 2000 |
| INDIA-DEMO-CAMERA-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-CAMERA-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-DEMO-CAMERA-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 15–15 | 3 → 3 | 1000 |

### `thermal-in-demo-4k.conf` (sconfig 916)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-4K-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–48 | 1286 MHz → 1190 MHz | 2000 |
| INDIA-DEMO-4K-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 15–48 | 2707 MHz → 633 MHz | 2000 |
| INDIA-DEMO-4K-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 15–48 | 2707 MHz → 633 MHz | 2000 |
| INDIA-DEMO-4K-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–48 | 3052 MHz → 787 MHz | 2000 |
| INDIA-DEMO-4K-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-4K-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-4K-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–95 | 110100003 → 110100005 | 2000 |
| INDIA-DEMO-4K-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu1+hotplug_cpu2+hotplug_cpu3 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-4K-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 50–50 | 1 → 1 | 2000 |
| INDIA-DEMO-4K-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu4+cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-4K-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 2 → 7 | 2000 |
| INDIA-DEMO-4K-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-4K-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-4K-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 25–47 | 1000030000 → 1000030808 | 2000 |
| INDIA-DEMO-4K-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-4K-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 8 → 253 | 10000 |
| INDIA-DEMO-4K-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 15–15 | 3 → 3 | 1000 |

### `thermal-in-demo-tgame.conf` (sconfig 918)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-TGAME-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–48 | 1516 MHz → 1075 MHz | 2000 |
| INDIA-DEMO-TGAME-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 43.5–48 | 2208 MHz → 633 MHz | 2000 |
| INDIA-DEMO-TGAME-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 43.5–48 | 2208 MHz → 633 MHz | 2000 |
| INDIA-DEMO-TGAME-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 43.5–48 | 2400 MHz → 633 MHz | 2000 |
| INDIA-DEMO-TGAME-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-TGAME-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 46–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-TGAME-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-TGAME-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-TGAME-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-TGAME-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+cpu4+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-TGAME-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–15 | 3 → 3 | 2000 |
| INDIA-DEMO-TGAME-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-TGAME-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-TGAME-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 1 → 1 | 1000 |

### `thermal-in-demo-mgame.conf` (sconfig 919)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-MGAME-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 43–46 | 1516 MHz → 1075 MHz | 2000 |
| INDIA-DEMO-MGAME-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 36–46 | 2208 MHz → 633 MHz | 2000 |
| INDIA-DEMO-MGAME-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 36–46 | 2323 MHz → 633 MHz | 2000 |
| INDIA-DEMO-MGAME-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 36–46 | 2400 MHz → 787 MHz | 2000 |
| INDIA-DEMO-MGAME-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-MGAME-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-MGAME-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-MGAME-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-MGAME-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-MGAME-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+cpu4+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-MGAME-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–15 | 3 → 3 | 2000 |
| INDIA-DEMO-MGAME-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-MGAME-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-MGAME-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 1 → 1 | 1000 |

### `thermal-in-demo-highfps.conf` (sconfig 926)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-HIGHFPS-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–48 | 1516 MHz → 1190 MHz | 2000 |
| INDIA-DEMO-HIGHFPS-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–46 | 2323 MHz → 940 MHz | 2000 |
| INDIA-DEMO-HIGHFPS-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–46 | 2323 MHz → 940 MHz | 2000 |
| INDIA-DEMO-HIGHFPS-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 15–48 | 2054 MHz → 480 MHz | 2000 |
| INDIA-DEMO-HIGHFPS-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-HIGHFPS-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 39–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-HIGHFPS-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-HIGHFPS-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-HIGHFPS-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-HIGHFPS-MONITOR-BCL | monitor | BAT_SOC | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-HIGHFPS-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 7 → 9 | 2000 |
| INDIA-DEMO-HIGHFPS-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-HIGHFPS-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-HIGHFPS-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-HIGHFPS-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-DEMO-HIGHFPS-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-HIGHFPS-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-DEMO-HIGHFPS-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 2000 |

### `thermal-in-demo-per-normal.conf` (sconfig 950)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| MONITOR-SENSOR0 | monitor | VIRTUAL-SENSOR0 | VIRTUAL-SENSOR0 | 25–35 | 10000 → 1000 | 1000 |
| INDIA-DEMO-PER-NORMAL-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–48 | 1516 MHz → 1190 MHz | 2000 |
| INDIA-DEMO-PER-NORMAL-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 37–50 | 2073 MHz → 633 MHz | 2000 |
| INDIA-DEMO-PER-NORMAL-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 37–50 | 2073 MHz → 633 MHz | 2000 |
| INDIA-DEMO-PER-NORMAL-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 37–50 | 2054 MHz → 633 MHz | 2000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 25–45 | 5 → 8 | 2000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-PER-NORMAL-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-NPU | monitor | VIRTUAL-SENSOR0 | cdsp | 25–48 | 1 → 8 | 1000 |
| INDIA-DEMO-PER-NORMAL-MONITOR-VOICE-LIMIT | monitor | VIRTUAL-SENSOR0 | voice_limit | 51–51 | 1 → 1 | 1000 |

### `thermal-in-demo-per-class0.conf` (sconfig 957)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-PER-CLASS0-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–48 | 1516 MHz → 1190 MHz | 2000 |
| INDIA-DEMO-PER-CLASS0-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 37–50 | 1632 MHz → 633 MHz | 2000 |
| INDIA-DEMO-PER-CLASS0-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 37–50 | 1632 MHz → 633 MHz | 2000 |
| INDIA-DEMO-PER-CLASS0-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 37–50 | 1785 MHz → 633 MHz | 2000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu7+hotplug_cpu1+hotplug_cpu3 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 4 → 8 | 2000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-PER-CLASS0-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
| INDIA-DEMO-PER-CLASS0-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |

### `thermal-in-demo-per-video.conf` (sconfig 961)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-PER-VIDEO-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 45–48 | 1516 MHz → 1190 MHz | 2000 |
| INDIA-DEMO-PER-VIDEO-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 35–50 | 1728 MHz → 633 MHz | 2000 |
| INDIA-DEMO-PER-VIDEO-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 35–50 | 1728 MHz → 633 MHz | 2000 |
| INDIA-DEMO-PER-VIDEO-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 35–50 | 1785 MHz → 633 MHz | 2000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 45–53 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 50–50 | multi-device targets | 2000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 48–48 | 1 → 1 | 2000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 6 → 10 | 2000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-POOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | poor_modem_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-PER-VIDEO-MONITOR-MODEM-LEVEL | monitor | VIRTUAL-SENSOR0 | modem_level | 41–46 | 7 → 253 | 10000 |
| INDIA-DEMO-PER-VIDEO-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |

### `thermal-in-demo-hp-normal.conf` (sconfig 1400)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-HP-NORMAL-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 40–46 | 1632 MHz → 364 MHz | 2000 |
| INDIA-DEMO-HP-NORMAL-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 25–46 | 2323 MHz → 480 MHz | 2000 |
| INDIA-DEMO-HP-NORMAL-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 25–46 | 2323 MHz → 480 MHz | 2000 |
| INDIA-DEMO-HP-NORMAL-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 25–46 | 2169 MHz → 480 MHz | 2000 |
| INDIA-DEMO-HP-NORMAL-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-HP-NORMAL-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 44–47 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-HP-NORMAL-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-HP-NORMAL-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 46–46 | multi-device targets | 2000 |
| INDIA-DEMO-HP-NORMAL-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 46–46 | 1 → 1 | 2000 |
| INDIA-DEMO-HP-NORMAL-MONITOR-BCL | monitor | BAT_SOC | cpu2+cpu3+cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-HP-NORMAL-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–45 | 6 → 10 | 2000 |
| INDIA-DEMO-HP-NORMAL-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-HP-NORMAL-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-HP-NORMAL-MONITOR-WIFI-LIMIT | monitor | VIRTUAL-SENSOR0 | wifi_limit | 42–47 | 1000010000 → 1000030808 | 2000 |
| INDIA-DEMO-HP-NORMAL-MONITOR-MODEM-5GTO4G | monitor | VIRTUAL-SENSOR0 | modem_limit | 47–47 | 1 → 1 | 20000 |
| INDIA-DEMO-HP-NORMAL-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |

### `thermal-in-demo-hp-mgame.conf` (sconfig 1401)

| rule | algo | sensor | device | trigger °C | target (first → last) | poll ms |
|---|---|---|---|---|---|---:|
| INDIA-DEMO-HP-MGAME-SS-CPU0 | ss | VIRTUAL-SENSOR0 | cpu0 | 43–46 | 1401 MHz → 364 MHz | 2000 |
| INDIA-DEMO-HP-MGAME-SS-CPU2 | ss | VIRTUAL-SENSOR0 | cpu2 | 36–46 | 2073 MHz → 480 MHz | 2000 |
| INDIA-DEMO-HP-MGAME-SS-CPU5 | ss | VIRTUAL-SENSOR0 | cpu5 | 36–46 | 2208 MHz → 480 MHz | 2000 |
| INDIA-DEMO-HP-MGAME-SS-CPU7 | ss | VIRTUAL-SENSOR0 | cpu7 | 36–46 | 2112 MHz → 480 MHz | 2000 |
| INDIA-DEMO-HP-MGAME-MONITOR-BAT | monitor | VIRTUAL-SENSOR0 | battery | 30–40 | 808 → 1515 | 2000 |
| INDIA-DEMO-HP-MGAME-MONITOR-TEMP_STATE | monitor | VIRTUAL-SENSOR0 | temp_state | 43–47 | 110100000 → 112520001 | 2000 |
| INDIA-DEMO-HP-MGAME-MONITOR-FLASH | monitor | flash_therm | temp_state | 60–65 | 110100003 → 110100004 | 2000 |
| INDIA-DEMO-HP-MGAME-MONITOR-CCC | monitor | VIRTUAL-SENSOR0 | hotplug_cpu2+hotplug_cpu3+hotplug_cpu7 | 46–46 | multi-device targets | 2000 |
| INDIA-DEMO-HP-MGAME-MONITOR-BOOST_LIMIT | monitor | VIRTUAL-SENSOR0 | boost_limit | 46–46 | 1 → 1 | 2000 |
| INDIA-DEMO-HP-MGAME-MONITOR-BCL | monitor | BAT_SOC | cpu2+hotplug_cpu3+hotplug_cpu7 | SoC 5 % | multi-device targets | 2000 |
| INDIA-DEMO-HP-MGAME-MONITOR-GPU | monitor | VIRTUAL-SENSOR0 | gpu | 15–15 | 8 → 8 | 2000 |
| INDIA-DEMO-HP-MGAME-MONITOR-BACKLIGHT | monitor | VIRTUAL-SENSOR0 | thermal_max_brightness | 51–51 | 160 → 160 | 2000 |
| INDIA-DEMO-HP-MGAME-MONITOR-PARALLEL-TO-SERIAL | monitor | VIRTUAL-SENSOR0 | market_download_limit | 40–40 | 1 → 1 | 2000 |
| INDIA-DEMO-HP-MGAME-SS-LMH_CPU7 | ss | VIRTUAL-SENSOR0 | cpu-cluster3 | 25–25 | 3 → 3 | 1000 |
