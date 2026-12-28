// AVATTO ZDMS16-1 — Zigbee Module 1 channel Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/avatto.ts, "ZDMS16-1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_5cuocqty" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_nqqylykc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_nqqylykc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_2cyb66xl" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_tgdnh7pw" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_nqqylykc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_huu3td85" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_huu3td85" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_huu3td85" },
    ],
    model: "ZDMS16-1",
    vendor: "AVATTO",
    description: "Zigbee Module 1 channel Dimmer",
    white_label: [
        #{ vendor: "Nova Digital", model: "MS-DM-ZB", description: "Zigbee Module 1 channel Dimmer", fingerprint: [#{ manufacturer_name: "_TZE28C1000000_huu3td85" }] },
    ],

    exposes: [
        tuya::exposes::light_brightness_with_min_max(),
        tuya::exposes::countdown(),
        tuya::exposes::switch_type(),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "brightness", "scale0_254to0_1000"],
            [3, "min_brightness", "scale0_254to0_1000"],
            [4, "switch_type", "switchType2"],
            [5, "max_brightness", "scale0_254to0_1000"],
            [6, "countdown", "countdown"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
        ]),
    ],
});
