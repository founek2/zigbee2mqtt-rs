// Tuya AR331Pro — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "AR331Pro").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_nbv4tdaz" },
    ],
    model: "AR331Pro",
    vendor: "Tuya",
    description: "Thermostatic radiator valve",

    exposes: [
        e::battery(),
        e::binary("battery_status", access::STATE, true, false).with_description("Battery low warning"),
        e::binary("preheat", access::STATE, "ON", "OFF").with_description("Preheat/boost active (read-only status; use boost_heating to control)"),
        e::child_lock(),
        e::climate().with_preset(["auto", "manual", "holiday", "comfort", "eco", "standby"], "Mode of this device (similar to system_mode)").with_setpoint("current_heating_setpoint", 5, 40, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-7, 7, 0.5, access::STATE_SET).with_running_state(["idle", "heat"], access::STATE, "The current running state"),
        e::binary("summer_mode", access::STATE_SET, "ON", "OFF").with_description("Summer mode: disables heating, valve stays closed. Frost protection temperature remains active as safety net."),
        e::enum_("heating_cooling_mode", access::STATE_SET, ["heat", "cool"]).with_description("Heating or cooling mode. In cooling mode valve is closed, works as temperature and window/door sensor."),
        e::numeric("eco_temperature", access::STATE_SET).with_unit("°C").with_description("Eco temperature").with_value_min(5).with_value_max(20).with_value_step(0.5),
        e::numeric("comfort_temperature", access::STATE_SET).with_unit("°C").with_description("Comfort temperature").with_value_min(5).with_value_max(40).with_value_step(0.5),
        e::text("holiday_time", access::STATE_SET).with_description("Holiday start and end in format YYYY/MM/DD HH:MM | YYYY/MM/DD HH:MM"),
        e::numeric("frost_protection_temperature", access::STATE_SET).with_unit("°C").with_description("Frost protection: valve opens below this temperature").with_value_min(0).with_value_max(15).with_value_step(0.5),
        e::binary("boost_heating", access::STATE_SET, "ON", "OFF").with_description("Boost heating: the device will enter boost heating mode."),
        e::numeric("boost_time", access::STATE_SET).with_unit("min").with_description("Boost duration in minutes").with_value_min(0).with_value_max(1440).with_value_step(30),
        e::binary("window_detection", access::STATE_SET, "ON", "OFF").with_description("Enable open-window detection"),
        e::binary("window_open", access::STATE, "open", "closed").with_description("Window is currently detected as"),
        e::numeric("window_temp", access::STATE_SET).with_unit("°C").with_description("Window detection: temperature drop threshold").with_value_min(5).with_value_max(40).with_value_step(0.5),
        e::numeric("window_delay", access::STATE_SET).with_unit("min").with_description("Window detection: delay before triggering (minutes)").with_value_min(0).with_value_max(1440).with_value_step(1),
        e::numeric("window_close_delay", access::STATE_SET).with_unit("min").with_description("Window detection: minimum open time before valve closes (minutes)").with_value_min(0).with_value_max(1440).with_value_step(1),
        e::binary("valve_state", access::STATE, "open", "close").with_description("Current valve state (read-only)"),
        e::numeric("fault_code", access::STATE).with_description("Fault code bitmap (bit 0: program_fault, bit 1: low_battery, bit 2: sensor_fault)"),
        e::enum_("screen_orientation", access::STATE_SET, ["up", "right", "down", "left"]).with_description("Display orientation"),
        e::numeric("display_brightness", access::STATE_SET).with_description("Display brightness (1–7)").with_value_min(1).with_value_max(7).with_value_step(1),
        e::binary("override_active", access::STATE_SET, "ON", "OFF").with_description("Temporary manual override active"),
        e::numeric("override_temperature", access::STATE_SET).with_unit("°C").with_description("Temporary manual override temperature").with_value_min(5).with_value_max(40).with_value_step(0.5),
        tuya::exposes::schedule_all_days(access::STATE_SET, "00:00/16.0 06:00/20.5 09:00/18.0 12:00/21.0 14:00/18.0 17:00/21.0 22:00/16.0 23:00/16.0"),
    ],

    // An override temperature out of range is corrected, at most every 2 s
    responders: [#{
        cluster: "manuSpecificTuya",
        types: ["commandDataReport", "commandDataResponse"],
        respond: |msg, meta| {
            let actions = [];
            for entry in msg.data.dpValues {
                if entry.dp != 114 { continue; }
                let raw = switch entry.datatype {
                    2 => entry.data.read_uint32_be(0),
                    // two bytes, little endian (device quirk)
                    0 if entry.data.len() >= 2 => entry.data.read_uint16_le(0),
                    _ => continue,
                };
                if raw > 32767 { raw -= 65536; }
                let temperature = raw / 10.0;
                if temperature >= 5 && temperature <= 40 { continue; }
                let now = date_now();
                if now - store_get(meta, "ar331ProDp114CorrectionTime", 0) < 2000 { continue; }
                store_put(meta, "ar331ProDp114CorrectionTime", now);
                actions.push(tuya::send_dp(114, tuya::DP_VALUE, if temperature < 5 { 50 } else { 400 }));
            }
            actions
        },
    }],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "preheat", "onOff"],
            [2, "preset", #{ lookup: #{ "auto": tuya::enum_(0), "manual": tuya::enum_(1), "holiday": tuya::enum_(2), "eco": tuya::enum_(3), "comfort": tuya::enum_(4), "standby": tuya::enum_(5) } }],
            [3, "running_state", #{ lookup: #{ "heat": tuya::enum_(0), "idle": tuya::enum_(1) } }],
            [4, "current_heating_setpoint", #{
                from: "divideBy10",
                // the presets have limits of their own
                to: |v, meta| {
                    if v < 5 { v = 5; }
                    if v > 40 { v = 40; }
                    switch meta.state.preset {
                        "holiday" if v > 15 => v = 15,
                        "eco" if v > 18 => v = 18,
                        "comfort" if v < 18.5 => v = 18.5,
                    }
                    math_round(v * 10)
                },
            }],
            [5, "local_temperature", #{ from: |v, meta| (if v > 32767 { v - 65536 } else { v }) / 10.0 }],
            [6, "battery", "raw"],
            [7, "child_lock", #{ lookup: #{ "LOCK": false, "UNLOCK": true } }],
            [14, "window_detection", "onOff"],
            [15, "window_open", #{ lookup: #{ "open": tuya::enum_(0), "closed": tuya::enum_(1) } }],
            [16, "window_temp", "divideBy10"],
            [18, "display_brightness", "raw"],
            [35, "fault_code", "raw"],
            [47, "local_temperature_calibration", "divideBy10"],
            [49, "valve_state", #{ lookup: #{ "open": tuya::enum_(0), "close": tuya::enum_(1) } }],
            [101, "boost_heating", "onOff"],
            [102, "boost_time", #{ from: |v, meta| math_round(v / 60.0), to: |v, meta| math_round(v) * 60 }],
            [103, "eco_temperature", "divideBy10"],
            [104, "comfort_temperature", "divideBy10"],
            [105, "window_delay", #{ from: |v, meta| math_round(v / 60.0), to: |v, meta| math_round(v) * 60 }],
            [106, "holiday_time", "ar331ProHolidayTime"],
            [107, "frost_protection_temperature", "divideBy10"],
            [108, "window_close_delay", #{ from: |v, meta| math_round(v / 60.0), to: |v, meta| math_round(v) * 60 }],
            [109, "heating_cooling_mode", #{ lookup: #{ "heat": false, "cool": true } }],
            [110, "battery_status", "raw"],
            [111, "screen_orientation", #{ lookup: #{ "up": 0, "right": 90, "down": 180, "left": 270 } }],
            [113, "summer_mode", "onOff"],
            [114, "override_temperature", #{
                from: |v, meta| {
                    if type_of(v) == "array" {
                        if v.len() < 2 { return tuya::with_state((), #{ override_temperature: () }); }
                        v = v.read_uint16_le(0);
                    }
                    if v > 32767 { v -= 65536; }
                    let temperature = v / 10.0;
                    if temperature < 5 { 5 } else if temperature > 40 { 40 } else { temperature }
                },
                to: |v, meta| math_round(v * 10),
            }],
            [115, "override_active", "onOff"],
            [28, "schedule_monday", #{ schedule_day: 1, transitions: 8 }],
            [29, "schedule_tuesday", #{ schedule_day: 2, transitions: 8 }],
            [30, "schedule_wednesday", #{ schedule_day: 3, transitions: 8 }],
            [31, "schedule_thursday", #{ schedule_day: 4, transitions: 8 }],
            [32, "schedule_friday", #{ schedule_day: 5, transitions: 8 }],
            [33, "schedule_saturday", #{ schedule_day: 6, transitions: 8 }],
            [34, "schedule_sunday", #{ schedule_day: 7, transitions: 8 }],
        ]),
    ],
});
