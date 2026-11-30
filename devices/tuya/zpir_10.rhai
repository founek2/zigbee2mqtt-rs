// Tuya ZPIR-10 — Treatlife human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZPIR-10").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ppuj1vem" },
    ],
    model: "ZPIR-10",
    vendor: "Tuya",
    description: "Treatlife human presence sensor",

    exposes: [
        e::occupancy(),
        e::battery(),
        e::illuminance(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "occupancy", "trueFalse0"],
            [4, "battery", "raw"],
            [101, "illuminance", "raw"],
        ]),
    ],
});
