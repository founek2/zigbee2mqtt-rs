// Tuya TS0601_cover_7 — Cover motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_7").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_zvo63cmo" },
    ],
    model: "TS0601_cover_7",
    vendor: "Tuya",
    description: "Cover motor",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "position", "raw"],
            [101, "battery", "raw"],
        ]),
    ],
});
