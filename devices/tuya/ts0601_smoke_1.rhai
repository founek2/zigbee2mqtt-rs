// Tuya TS0601_smoke_1 — Smoke sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_smoke_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_0zaf1cr8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ntcy3xu1" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_0zaf1cr8" },
    ],
    model: "TS0601_smoke_1",
    vendor: "Tuya",
    description: "Smoke sensor",
    white_label: [
        #{ vendor: "Nous", model: "E8", description: "Smoke sensor", fingerprint: [#{ manufacturer_name: "_TZE200_0zaf1cr8" }, #{ manufacturer_name: "_TZE284_0zaf1cr8" }] },
    ],

    exposes: [
        e::smoke(),
        e::tamper(),
        e::battery_low(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "smoke", "trueFalse0"],
            [4, "tamper", "raw"],
            [14, "battery_low", "trueFalse0"],
        ]),
    ],
});
