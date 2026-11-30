// Spacetronik ZB-DG02 — Gas leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/spacetronik.ts, "ZB-DG02").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_uc0iv1hb" },
    ],
    model: "ZB-DG02",
    vendor: "Spacetronik",
    description: "Gas leakage sensor",

    exposes: [
        e::gas(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "gas", "trueFalse0"],
        ]),
    ],
});
