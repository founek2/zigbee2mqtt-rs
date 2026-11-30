// TOMZN DDS238-1-Z1 — Single phase DIN-rail energy meter with switch function
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "DDS238-1-Z1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_byzdayie" },
    ],
    model: "DDS238-1-Z1",
    vendor: "TOMZN",
    description: "Single phase DIN-rail energy meter with switch function",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::current(),
        e::power(),
        e::voltage(),
        e::energy(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [17, "energy", "divideBy100"],
            [18, "current", "divideBy1000"],
            [19, "power", "divideBy10"],
            [20, "voltage", "divideBy10"],
        ]),
    ],
});
