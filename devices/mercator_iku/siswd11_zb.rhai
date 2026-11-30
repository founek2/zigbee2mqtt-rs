// Mercator Ikuü SISWD11-ZB — Inline module dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/mercator.ts, "SISWD11-ZB").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_jowqowye" },
    ],
    model: "SISWD11-ZB",
    vendor: "Mercator Ikuü",
    description: "Inline module dimmer switch",

    exposes: [
        e::light().with_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [2, "brightness", "scale0_254to0_1000"],
        ]),
    ],
});
