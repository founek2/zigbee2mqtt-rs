// HOBEIAN ZG-102Z — Door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-102Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_n8dljorx" },
    ],
    model: "ZG-102Z",
    vendor: "HOBEIAN",
    description: "Door sensor",

    exposes: [
        e::contact(),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "contact", "inverse"],
            [2, "battery", "raw"],
        ]),
    ],
});
