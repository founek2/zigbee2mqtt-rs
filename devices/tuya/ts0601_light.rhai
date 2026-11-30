// Tuya TS0601_light — Light
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_light").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_86nbew0j" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_io0zdqh1" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_drs6j6m5" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ywe90lt0" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_qyss8gjy" },
    ],
    model: "TS0601_light",
    vendor: "Tuya",
    description: "Light",
    white_label: [
        #{ vendor: "Ltech", model: "TY-12-100-400-W1Z", description: "12W 100-400mA Zigbee CC Dimmable LED driver", fingerprint: [#{ manufacturer_name: "_TZE200_86nbew0j" }] },
        #{ vendor: "Ltech", model: "TY-75-24-G2Z2", description: "150W 24V Zigbee CV tunable white LED driver", fingerprint: [#{ manufacturer_name: "_TZE200_io0zdqh1" }] },
        #{ vendor: "Lifud", model: "LF-AAZ012-0400-42", description: "Zigbee dimmable LED driver 4-40W 220-240Vac", fingerprint: [#{ manufacturer_name: "_TZE200_drs6j6m5" }] },
        #{ vendor: "Lifud", model: "LF-GAZ150A6250-24", description: "Lifud Zigbee LED Driver CCT 150W 24V", fingerprint: [#{ manufacturer_name: "_TZE200_ywe90lt0" }] },
        #{ vendor: "Lifud", model: "LF-GAZ150B6250-24", description: "Lifud Zigbee LED Driver 150W 24V", fingerprint: [#{ manufacturer_name: "_TZE204_drs6j6m5" }] },
    ],

    exposes: [
        e::light().with_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "power_on_behavior", "powerOnBehavior"],
            [3, "brightness", "scale0_254to0_1000"],
        ]),
    ],
});
