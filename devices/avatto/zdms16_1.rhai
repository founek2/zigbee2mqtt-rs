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
        e::light().with_brightness().with_min_brightness().with_max_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).set_access("min_brightness", access::STATE_SET).set_access("max_brightness", access::STATE_SET),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::enum_("switch_type", access::ALL, ["toggle", "state", "momentary"]).with_description("Type of the switch").with_category("config"),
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
