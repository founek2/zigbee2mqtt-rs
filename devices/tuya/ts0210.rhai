// Tuya TS0210 — Vibration sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0210").

device(#{
    zigbee_model: ["TS0210"],
    model: "TS0210",
    vendor: "Tuya",
    description: "Vibration sensor",
    white_label: [
        #{ vendor: "Niceboy", model: "ORBIS Vibration Sensor", description: "Vibration sensor", fingerprint: [#{ manufacturer_name: "_TYZB01_821siati" }] },
        #{ vendor: "iHseno", model: "_TZ3000_lzdjjfss", description: "Vibration sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_lzdjjfss" }] },
        #{ vendor: "ONENUO", model: "TS0210_5oy7cysk", description: "Vibration sensor", fingerprint: [#{ manufacturer_name: "'_TZ32101000000_5oy7cysk'" }] },
        #{ vendor: "EKAZA", model: "EKVZ-T1016", description: "Vibration sensor", fingerprint: [#{ manufacturer_name: "_TZ3210_kjafhwd2" }] },
    ],

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::binary("vibration", access::STATE, true, false).with_description("Indicates whether the device detected vibration"),
        e::numeric("sensitivity", access::STATE_SET).with_description("Sensitivity of the sensor (0 = highest sensitivity, 50 = lowest sensitivity). Press button on the device right before changing this").with_value_min(0).with_value_max(50),
    ],

    from_zigbee: [fz::battery(), fz::ias_vibration_alarm_1_with_timeout()],
    to_zigbee: [#{ key: ["sensitivity"],
           convert_set: |key, value, meta| {
               let level = to_number(value, "sensitivity");
               #{ actions: [zcl::write("ssIasZone", "currentZoneSensitivityLevel", "uint8", level)], state: #{ sensitivity: level } }
           } }],
});
