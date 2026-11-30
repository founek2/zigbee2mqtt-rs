// Girier TZE284_4cqhd2ha — Vibration sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TZE284_4cqhd2ha").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_4cqhd2ha" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_8ply8mjj" },
    ],
    model: "TZE284_4cqhd2ha",
    vendor: "Girier",
    description: "Vibration sensor",
    white_label: [
        #{ vendor: "Conecto", model: "COZIGVS", description: "Vibration sensor", fingerprint: [#{ manufacturer_name: "_TZE200_8ply8mjj" }] },
    ],

    exposes: [
        e::binary("vibration", access::STATE, true, false).with_description("Indicates whether the device detected vibration"),
        e::numeric("sensitivity", access::STATE).with_description("Sensitivity of the sensor (single press the button when muted to switch between low (one beep), medium (two beeps) and max (three beeps))").with_value_min(0).with_value_max(2),
        e::text("buzzer_mute", access::STATE).with_description("ON when buzzer is muted (double press the button on device to toggle)"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "vibration", "trueFalse1"],
            [101, "sensitivity", "raw"],
            [103, "buzzer_mute", "onOff"],
        ]),
    ],
});
