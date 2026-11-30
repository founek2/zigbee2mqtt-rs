// Ekaza EKAC-T3096Z — 2 channel dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "EKAC-T3096Z").

device(#{
    fingerprint: [
        #{ model_id: "TS110E", manufacturer_name: "_TZE200_ubgdwsnr" },
    ],
    model: "EKAC-T3096Z",
    vendor: "Ekaza",
    description: "2 channel dimmer",

    exposes: [
        e::light().with_brightness().with_endpoint("l1"),
        e::light().with_brightness().with_endpoint("l2"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "brightness_l1", "scale0_254to0_1000"],
            [7, "state_l2", "onOff"],
            [8, "brightness_l2", "scale0_254to0_1000"],
        ]),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
    ],
});
