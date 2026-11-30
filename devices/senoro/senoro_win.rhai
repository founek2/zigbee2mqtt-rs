// Senoro Senoro.Win — Senoro window alarm
// Port of the zigbee-herdsman-converters definition (src/devices/senoro.ts, "Senoro.Win").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ytx9fudw" },
    ],
    model: "Senoro.Win",
    vendor: "Senoro",
    description: "Senoro window alarm",

    exposes: [
        e::enum_("opening_state", access::STATE, ["open", "closed", "tilted"]).with_description("Opening state"),
        e::binary("alarm", access::STATE_SET, true, false).with_description("Alarm state"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [101, "opening_state", #{ lookup: #{ "open": 0, "closed": 1, "tilted": 2 } }],
            [16, "alarm", "raw"],
            [2, "battery", "raw"],
        ]),
    ],
});
