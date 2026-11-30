// Tuya TS0601_sos — SOS panic button
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_sos").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_2baujqot" },
    ],
    model: "TS0601_sos",
    vendor: "Tuya",
    description: "SOS panic button",

    exposes: [
        e::action(["emergency"]),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [23, "action", #{ static_value: "emergency" }],
            [3, "battery", "raw"],
        ]),
    ],
});
