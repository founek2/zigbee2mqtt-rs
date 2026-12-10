// Tongou TOWSMR1 — Single-phase multifunction RCBO (DIN Module)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TOWSMR1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_kobbcyum" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_kobbcyum" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_hecsejsb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_432zhuwe" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_432zhuwe" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_s5vuaadg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_tuhfx7tf" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_tuhfx7tf" },
    ],
    model: "TOWSMR1",
    vendor: "Tongou",
    description: "Single-phase multifunction RCBO (DIN Module)",
    white_label: [
        #{ vendor: "Tongou", model: "TOWSMR1-40A-AC", description: "Single-phase multifunction RCBO (DIN Module)", fingerprint: [#{ manufacturer_name: "_TZE284_432zhuwe" }, #{ manufacturer_name: "_TZE204_432zhuwe" }, #{ manufacturer_name: "_TZE204_kobbcyum" }] },
        #{ vendor: "Tongou", model: "TOWSMR1-40A-A", description: "Single-phase multifunction RCBO (DIN Module)", fingerprint: [#{ manufacturer_name: "_TZE284_s5vuaadg" }] },
        #{ vendor: "Tongou", model: "TOWSMR1-20A-AC", description: "Single-phase multifunction RCBO (DIN Module)", fingerprint: [#{ manufacturer_name: "_TZE284_tuhfx7tf" }, #{ manufacturer_name: "_TZE204_tuhfx7tf" }] },
    ],

    exposes: |device, options| {
        let exposes = [
            e::switch_().set_access("state", access::STATE_SET),
            e::temperature(),
            e::current(),
            e::power(),
            e::voltage(),
            e::energy(),
            e::enum_("event", access::STATE, ["normal", "over_current_trip", "over_power_trip", "high_temp_trip", "over_voltage_trip", "under_voltage_trip", "over_current_alarm", "over_power_alarm", "high_temp_alarm", "over_voltage_alarm", "under_voltage_alarm", "remote_on", "remote_off", "manual_on", "manual_off", "leakage_trip", "leakage_alarm", "restore_default", "automatic_closing", "electricity_shortage", "electricity_shortage_alarm", "timing_switch_On", "timing_switch_off"]).with_description("Last event of the device"),
            e::enum_("over_voltage_setting", access::STATE_SET, ["Ignore", "Alarm", "Trip"]).with_description("Over voltage setting"),
            e::numeric("over_voltage_threshold", access::STATE_SET).with_unit("V").with_description("Setup value on the device").with_value_min(240).with_value_max(295),
            e::enum_("under_voltage_setting", access::STATE_SET, ["Ignore", "Alarm", "Trip"]).with_description("Under voltage setting"),
            e::numeric("under_voltage_threshold", access::STATE_SET).with_unit("V").with_description("Setup value on the device").with_value_min(145).with_value_max(220),
            e::enum_("temperature_setting", access::STATE_SET, ["Ignore", "Alarm", "Trip"]).with_description("Temperature setting"),
            e::numeric("temperature_threshold", access::STATE_SET).with_unit("°C").with_description("Setup value on the device").with_value_min(-25).with_value_max(100),
            e::enum_("over_power_setting", access::STATE_SET, ["Ignore", "Alarm", "Trip"]).with_description("Over power setting"),
            e::numeric("over_power_threshold", access::STATE_SET).with_unit("W").with_description("Setup value on the device").with_value_min(5).with_value_max(25000).with_value_step(10),
            e::binary("auto_reclosing", access::STATE_SET, "ON", "OFF").with_description("When the circuit breaker trips due to voltage protection, it will automatically close when the circuit voltage returns to normal"),
            e::binary("restore_default", access::STATE_SET, "ON", "OFF").with_description("Turn ON to restore default settings"),
            e::binary("overcurrent_recloser", access::STATE_SET, "ON", "OFF").with_label("Overcurrent Recloser").with_description("When the circuit breaker trips due to overcurrent protection, it will automatically close when the circuit voltage returns to normal"),
            e::binary("leakage_recloser", access::STATE_SET, "ON", "OFF").with_label("Leakage Recloser").with_description("When the circuit breaker trips due to leakage protection, it will automatically close when the circuit voltage returns to normal"),
            e::binary("overpower_recloser", access::STATE_SET, "ON", "OFF").with_label("Overpower Recloser").with_description("When the circuit breaker trips due to overpower protection, it will automatically close when the circuit voltage returns to normal"),
        ];
        if device.manufacturer_name in ["_TZE204_432zhuwe", "_TZE204_kobbcyum", "_TZE284_432zhuwe"] {
            exposes += [
                e::numeric("leakage_current", access::STATE).with_unit("mA").with_description("Measured current difference between live and neutral wires").with_category("diagnostic"),
                e::enum_("over_current_setting", access::STATE_SET, ["Ignore", "Alarm", "Trip"]).with_description("Over current setting"),
                e::numeric("over_current_threshold", access::STATE_SET).with_unit("A").with_description("Setup the value on the device").with_value_min(1).with_value_max(40),
                e::enum_("leakage_setting", access::STATE_SET, ["Ignore", "Alarm", "Trip"]).with_description("Leakage setting"),
                e::numeric("leakage_threshold", access::STATE_SET).with_unit("mA").with_description("Setup value on the device").with_value_min(30).with_value_max(100).with_value_step(5),
            ];
        } else if device.manufacturer_name == "_TZE284_s5vuaadg" {
            exposes += [
                e::enum_("over_current_setting", access::STATE_SET, ["Ignore", "Alarm", "Trip"]).with_description("Over current setting"),
                e::numeric("over_current_threshold", access::STATE_SET).with_unit("A").with_description("Setup the value on the device").with_value_min(1).with_value_max(40),
            ];
        } else if device.manufacturer_name in ["_TZE204_tuhfx7tf", "_TZE284_tuhfx7tf"] {
            exposes += [
                e::numeric("leakage_current", access::STATE).with_unit("mA").with_description("Measured current difference between live and neutral wires").with_category("diagnostic"),
                e::enum_("over_current_setting", access::STATE_SET, ["Ignore", "Alarm", "Trip"]).with_description("Over current setting"),
                e::numeric("over_current_threshold", access::STATE_SET).with_unit("A").with_description("Setup the value on the device").with_value_min(1).with_value_max(20),
                e::enum_("leakage_setting", access::STATE_SET, ["Ignore", "Alarm", "Trip"]).with_description("Leakage setting"),
                e::numeric("leakage_threshold", access::STATE_SET).with_unit("mA").with_description("Setup value on the device").with_value_min(30).with_value_max(100).with_value_step(5),
            ];
        }
        exposes
    },

    extend: [
        tuya::base(#{ query_on_configure: true, query_interval_seconds: 10 }),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [6, (), "phaseVariant2"],
            [15, "leakage_current", "raw"],
            [16, "state", "onOff"],
            [110, "event", #{ lookup: #{ "normal": 0, "over_current_trip": 1, "over_power_trip": 2, "high_temp_trip": 3, "over_voltage_trip": 4, "under_voltage_trip": 5, "over_current_alarm": 6, "over_power_alarm": 7, "high_temp_alarm": 8, "over_voltage_alarm": 9, "under_voltage_alarm": 10, "remote_on": 11, "remote_off": 12, "manual_on": 13, "manual_off": 14, "leakage_trip": 15, "leakage_alarm": 16, "restore_default": 17, "automatic_closing": 18, "electricity_shortage": 19, "electricity_shortage_alarm": 20, "timing_switch_on": 21, "timing_switch_off": 22 } }],
            [102, "over_voltage_setting", #{ lookup: #{ "Ignore": tuya::enum_(0), "Alarm": tuya::enum_(1), "Trip": tuya::enum_(2) } }],
            [103, "under_voltage_setting", #{ lookup: #{ "Ignore": tuya::enum_(0), "Alarm": tuya::enum_(1), "Trip": tuya::enum_(2) } }],
            [104, "over_current_setting", #{ lookup: #{ "Ignore": tuya::enum_(0), "Alarm": tuya::enum_(1), "Trip": tuya::enum_(2) } }],
            [105, "over_power_setting", #{ lookup: #{ "Ignore": tuya::enum_(0), "Alarm": tuya::enum_(1), "Trip": tuya::enum_(2) } }],
            [107, "temperature_setting", #{ lookup: #{ "Ignore": tuya::enum_(0), "Alarm": tuya::enum_(1), "Trip": tuya::enum_(2) } }],
            [108, "leakage_setting", #{ lookup: #{ "Ignore": tuya::enum_(0), "Alarm": tuya::enum_(1), "Trip": tuya::enum_(2) } }],
            [112, "auto_reclosing", "onOff"],
            [113, "restore_default", "onOff"],
            [114, "over_current_threshold", "raw"],
            [115, "over_voltage_threshold", "raw"],
            [116, "under_voltage_threshold", "raw"],
            [117, "leakage_threshold", "raw"],
            [118, "temperature_threshold", "divideBy10"],
            [119, "over_power_threshold", "raw"],
            [131, "temperature", "divideBy10"],
            [143, "overcurrent_recloser", "onOff"],
            [144, "leakage_recloser", "onOff"],
            [145, "overpower_recloser", "onOff"],
        ]),
    ],
});
