// Essentials _TZE200_i48qyn9s — Thermostat Zigbee smart home
// Port of the zigbee-herdsman-converters definition (src/devices/essentials.ts, "_TZE200_i48qyn9s").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_i48qyn9s" },
    ],
    model: "_TZE200_i48qyn9s",
    vendor: "Essentials",
    description: "Thermostat Zigbee smart home",
    ota: true,

    exposes: [
        e::battery(),
        e::battery_low(),
        e::child_lock(),
        e::climate().with_setpoint("current_heating_setpoint", 0.5, 29.5, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-12.5, 5.5, 0.1, access::STATE_SET).with_system_mode(["auto", "heat", "off"], access::STATE_SET, "Mode auto: schedule active. Mode heat: manual temperature setting. Mode off: \"away\" setting active"),
        e::numeric("comfort_temperature", access::STATE_SET).with_unit("°C").with_description("Comfort temperature").with_value_min(0).with_value_max(30),
        e::numeric("eco_temperature", access::STATE_SET).with_unit("°C").with_description("Eco temperature").with_value_min(0).with_value_max(35),
        e::numeric("open_window_temperature", access::STATE_SET).with_unit("°C").with_description("open winow detection temperature").with_value_min(0).with_value_max(35),
        e::binary("window_open", access::STATE, "YES", "NO").with_description("Open window detected"),
        e::numeric("detect_window_time_minute", access::STATE_SET).with_unit("min").with_description("Open window time in minutes").with_value_min(0).with_value_max(1000),
        e::composite("away_setting", "away_setting", access::STATE).with_feature(e::numeric("away_preset_days", access::STATE_SET).with_description("Away preset days").with_value_min(0).with_value_max(100)).with_feature(e::numeric("away_preset_temperature", access::STATE_SET).with_unit("°C").with_description("Away preset temperature").with_category("config").with_value_min(-10).with_value_max(35)).with_feature(e::numeric("year", access::STATE_SET).with_unit("year").with_description("Start away year 20xx")).with_feature(e::numeric("month", access::STATE_SET).with_unit("month").with_description("Start away month")).with_feature(e::numeric("day", access::STATE_SET).with_unit("day").with_description("Start away day")).with_feature(e::numeric("hour", access::STATE_SET).with_unit("hour").with_description("Start away hours")).with_feature(e::numeric("minute", access::STATE_SET).with_unit("min").with_description("Start away minutes")),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [2, "system_mode", #{ lookup: #{ "auto": tuya::enum_(0), "heat": tuya::enum_(1), "off": tuya::enum_(2) } }],
            [16, "current_heating_setpoint", #{ divide_by: 2 }],
            [24, "local_temperature", "divideBy10"],
            [30, "child_lock", "lockUnlock"],
            [34, "battery", #{ from: |v, meta| if v > 130 { 100 } else if v < 70 { 0 } else { to_fixed((v - 70) * 1.7, 1) } }],
            [45, "fault_code", #{ from: |v, meta| {
                log_warning(`ERROR CODE received: ${json_stringify(v)}`);
                v
            } }],
            [101, "comfort_temperature", "divideBy10"],
            [102, "eco_temperature", "divideBy10"],
            [103, "away_setting", #{ from: |v, meta| #{
                year: v[0] + 2000,
                month: v[1],
                day: v[2],
                hour: v[3],
                minute: v[4],
                away_preset_temperature: js_number(to_fixed(v[5] / 2.0, 1)),
                away_preset_days: (v[6] << 8) | v[7],
            }, to: |v, meta| () }],
            [104, "local_temperature_calibration", "divideBy10"],
            [105, "schedule_override_setpoint", "divideBy10"],
            [106, (), ()],
            [107, "window_open", #{ lookup: #{ "YES": true, "NO": false } }],
            [108, (), ()],
            [116, "open_window_temperature", #{ divide_by: 2 }],
            [117, "detect_window_time_minute", "raw"],
            [118, (), ()],
            [119, (), ()],
        ]),
    ],
});
