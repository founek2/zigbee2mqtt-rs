// Appartme APRM-04-005 — Thermostatic radiator valve Zigbee 2.0
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "APRM-04-005").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_fziifcxj" },
    ],
    model: "APRM-04-005",
    vendor: "Appartme",
    description: "Thermostatic radiator valve Zigbee 2.0",

    exposes: [
        e::climate().with_setpoint("current_heating_setpoint", 5, 30, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-5, 5, 0.5, access::STATE_SET).with_system_mode(["heat", "off"], access::STATE_SET, "heat = manual mode, off = anti-freeze mode").with_preset(["schedule", "manual", "antifrost"], "Mode of this device (similar to system_mode)"),
        e::child_lock(),
        e::battery(),
        e::binary("window_detection", access::STATE_SET, true, false).with_description("Enables/disables window detection on the device").with_category("config"),
        e::binary("window_open", access::STATE, true, false).with_description("Indicates if window is open").with_category("diagnostic"),
        e::binary("valve_testing", access::STATE_SET, true, false).with_description("Valve test, the valve opens and closes while F1 is displayed"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [2, (), #{ from: |v, meta| switch v {
                0 => #{ system_mode: "heat", preset: "schedule" },
                3 => #{ system_mode: "heat", preset: "manual" },
                5 => #{ system_mode: "off", preset: "antifrost" },
                _ => #{ system_mode: "heat", preset: "manual" },
            } }],
            [2, "preset", #{ lookup: #{ "schedule": tuya::enum_(0), "manual": tuya::enum_(3), "antifrost": tuya::enum_(5) } }],
            [2, "system_mode", #{ lookup: #{ "heat": tuya::enum_(3), "off": tuya::enum_(5) } }],
            [4, "current_heating_setpoint", "divideBy10"],
            [5, "local_temperature", "divideBy10"],
            [6, "battery", "raw"],
            [7, "child_lock", "lockUnlock"],
            [14, "window_detection", "raw"],
            [15, "window_open", "trueFalseEnum1"],
            [47, "local_temperature_calibration", "divideBy10"],
            [48, "valve_testing", "raw"],
        ]),
    ],
});
