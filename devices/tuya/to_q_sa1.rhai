// Tongou TO-Q-SA1 — Zigbee energy meter (transformer clamp)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TO-Q-SA1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_pglpvdar" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_4hdbt6rn" },
    ],
    model: "TO-Q-SA1",
    vendor: "Tongou",
    description: "Zigbee energy meter (transformer clamp)",
    white_label: [
        #{ vendor: "Tongou", model: "TOSA1-01WXJAT2A", description: "Smart energy meter, two wire", fingerprint: [#{ manufacturer_name: "_TZE284_4hdbt6rn" }] },
    ],
    multi_endpoint_skip: ["test1", "forward_electricity"],

    exposes: [
        e::energy(),
        e::voltage(),
        e::current(),
        e::power(),
        e::ac_frequency(),
        e::numeric("power_factor", access::STATE).with_unit("%").with_description("Instantaneous measured power factor"),
        e::temperature().with_description("Current temperature"),
        e::enum_("event", access::STATE, ["normal", "over_current_trip", "over_power_trip", "high_temp_trip", "over_voltage_trip", "under_voltage_trip", "over_current_alarm", "over_power_alarm", "high_temp_alarm", "over_voltage_alarm", "under_voltage_alarm", "remote_on", "remote_off", "manual_on", "manual_off", "leakage_trip", "leakage_alarm", "restore_default", "automatic_closing", "electricity_shortage", "electricity_shortage_alarm", "timing_switch_On", "timing_switch_off"]).with_description("Last event of the device"),
        e::enum_("over_current_setting", access::STATE_SET, ["Ignore", "Alarm"]).with_description("Over current setting"),
        e::numeric("over_current_threshold", access::STATE_SET).with_unit("A").with_description("Setup the value on the device").with_value_min(1).with_value_max(50),
        e::enum_("over_voltage_setting", access::STATE_SET, ["Ignore", "Alarm"]).with_description("Over voltage setting"),
        e::numeric("over_voltage_threshold", access::STATE_SET).with_unit("V").with_description("Setup value on the device").with_value_min(240).with_value_max(295),
        e::enum_("under_voltage_setting", access::STATE_SET, ["Ignore", "Alarm"]).with_description("Under voltage setting"),
        e::numeric("under_voltage_threshold", access::STATE_SET).with_unit("V").with_description("Setup value on the device").with_value_min(90).with_value_max(220),
        e::enum_("temperature_setting", access::STATE_SET, ["Ignore", "Alarm"]).with_description("Temperature setting"),
        e::numeric("temperature_threshold", access::STATE_SET).with_unit("°C").with_description("Setup value on the device").with_value_min(-25).with_value_max(80),
        e::enum_("over_power_setting", access::STATE_SET, ["Ignore", "Alarm"]).with_description("Over power setting"),
        e::numeric("over_power_threshold", access::STATE_SET).with_unit("W").with_description("Setup value on the device").with_value_min(1000).with_value_max(26000),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true, query_interval_seconds: 60 }),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [6, (), "phaseVariant2"],
            [13, "test1", "raw"],
            [32, "ac_frequency", "divideBy100"],
            [50, "power_factor", "raw"],
            [102, "over_voltage_setting", #{ lookup: #{ "Ignore": tuya::enum_(0), "Alarm": tuya::enum_(1) } }],
            [103, "under_voltage_setting", #{ lookup: #{ "Ignore": tuya::enum_(0), "Alarm": tuya::enum_(1) } }],
            [104, "over_current_setting", #{ lookup: #{ "Ignore": tuya::enum_(0), "Alarm": tuya::enum_(1) } }],
            [105, "over_power_setting", #{ lookup: #{ "Ignore": tuya::enum_(0), "Alarm": tuya::enum_(1) } }],
            [107, "temperature_setting", #{ lookup: #{ "Ignore": tuya::enum_(0), "Alarm": tuya::enum_(1) } }],
            [110, "event", #{ lookup: #{ "normal": 0, "over_current_trip": 1, "over_power_trip": 2, "high_temp_trip": 3, "over_voltage_trip": 4, "under_voltage_trip": 5, "over_current_alarm": 6, "over_power_alarm": 7, "high_temp_alarm": 8, "over_voltage_alarm": 9, "under_voltage_alarm": 10, "remote_on": 11, "remote_off": 12, "manual_on": 13, "manual_off": 14, "leakage_trip": 15, "leakage_alarm": 16, "restore_default": 17, "automatic_closing": 18, "electricity_shortage": 19, "electricity_shortage_alarm": 20, "timing_switch_on": 21, "timing_switch_off": 22 } }],
            [114, "over_current_threshold", "raw"],
            [115, "over_voltage_threshold", "raw"],
            [116, "under_voltage_threshold", "raw"],
            [118, "temperature_threshold", "divideBy10"],
            [119, "over_power_threshold", "raw"],
            [125, "forward_electricity", "raw"],
            [131, "temperature", "divideBy10"],
        ]),
    ],
});
