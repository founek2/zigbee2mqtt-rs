// Tuya TS0601_stairwell_switch — 1 gang stairwell switch with child lock
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_stairwell_switch").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_fhv95pf1" },
    ],
    model: "TS0601_stairwell_switch",
    vendor: "Tuya",
    description: "1 gang stairwell switch with child lock",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::binary("child_lock", access::STATE_SET, "ON", "OFF").with_description("Child Lock"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [29, "child_lock", "onOff"],
        ]),
    ],
});
