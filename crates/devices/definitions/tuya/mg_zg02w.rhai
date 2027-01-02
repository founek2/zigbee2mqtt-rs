// Tuya MG-ZG02W — 2 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "MG-ZG02W").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nh9m9emk" },
        // The IDs below are from ZHA (zhaquirks/tuya/ts0601_switch.py, zha-quirks 2.6.0), not in zigbee2mqtt.
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_nh9m9emk" },
    ],
    model: "MG-ZG02W",
    vendor: "Tuya",
    description: "2 gang switch",
    endpoints: #{ l1: 1, l2: 1 },
    multi_endpoint: true,

    exposes: [
        tuya::exposes::switch_().with_endpoint("l1"),
        tuya::exposes::switch_().with_endpoint("l2"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
        ]),
    ],
});
