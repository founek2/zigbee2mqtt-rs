// Tuya PJ-MGW1203 — Clamp meter
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "PJ-MGW1203").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_cjbofhxw" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_cjbofhxw" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_cjbofhxw" },
    ],
    model: "PJ-MGW1203",
    vendor: "Tuya",
    description: "Clamp meter",
    white_label: [
        #{ vendor: "Tuya", model: "PJ-1203-W", description: "Electricity energy monitor", fingerprint: [#{ manufacturer_name: "_TZE284_cjbofhxw" }, #{ manufacturer_name: "_TZE28C1000000_cjbofhxw" }] },
    ],

    exposes: [
        e::current(),
        e::power(),
        e::voltage(),
        e::energy(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [18, "current", "divideBy1000"],
            [19, "power", "divideBy10"],
            [20, "voltage", "divideBy10"],
            [101, "energy", "divideBy1000"],
        ]),
    ],
});
