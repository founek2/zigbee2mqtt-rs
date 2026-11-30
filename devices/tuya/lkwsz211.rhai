// Linkoze LKWSZ211 — Scene remote with 2 keys
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "LKWSZ211").

device(#{
    fingerprint: [
        #{ model_id: "TS0021", manufacturer_name: "_TZ3210_3ulg9kpo" },
    ],
    model: "LKWSZ211",
    vendor: "Linkoze",
    description: "Scene remote with 2 keys",

    exposes: [
        e::battery(),
        e::action(["button_1_single", "button_1_double", "button_1_hold", "button_2_single", "button_2_double", "button_2_hold"]),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "action", #{ lookup: #{ "button_1_single": tuya::enum_(0), "button_1_double": tuya::enum_(1), "button_1_hold": tuya::enum_(2) } }],
            [2, "action", #{ lookup: #{ "button_2_single": tuya::enum_(0), "button_2_double": tuya::enum_(1), "button_2_hold": tuya::enum_(2) } }],
            [10, "battery", "raw"],
        ]),
    ],
});
