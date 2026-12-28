// Novato ZPV-01 — Battery powered smart valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZPV-01").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_dsagrkvg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_zm8zpwas" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_sdvbnmj5" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_zm8zpwas" },
    ],
    model: "ZPV-01",
    vendor: "Novato",
    description: "Battery powered smart valve",

    exposes: [
        tuya::exposes::switch_(),
        e::enum_("valve_state", access::STATE, ["Closed", "Unknown", "Open"]).with_description("Valve Status"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [8, "valve_state", #{ lookup: #{ "unknown": tuya::enum_(0), "open": tuya::enum_(1), "closed": tuya::enum_(2) } }],
            [101, "battery", "raw"],
        ]),
    ],
});
