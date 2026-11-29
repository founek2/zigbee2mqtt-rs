// Nous E8 — Smoke sensor
// Port of the zigbee-herdsman-converters definition "TS0601_smoke_1" (src/devices/tuya.ts); E8 is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "E8", ..., ["_TZE200_0zaf1cr8", "_TZE284_0zaf1cr8"])`.

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_0zaf1cr8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_0zaf1cr8" },
    ],
    model: "E8",
    vendor: "Nous",
    description: "Smoke sensor",
    extend: [
        tuya::base(),
        tuya::datapoints([
        [1, "smoke", "trueFalse0"],
        [4, "tamper", "raw"],
        [14, "battery_low", "trueFalse0"],
        ]),
    ],
    exposes: [
        e::binary("smoke", access::STATE, true, false).with_description("Indicates whether the device detected smoke"),
        e::binary("tamper", access::STATE, true, false).with_description("Indicates whether the device is tampered"),
        e::binary("battery_low", access::STATE, true, false).with_description("Indicates if the battery of this device is almost empty").with_category("diagnostic"),
    ],
});
