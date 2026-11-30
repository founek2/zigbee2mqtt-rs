// Tuya ZS-TYG3-SM-41Z — 4 gang smart switch with backlight and neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZS-TYG3-SM-41Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_k6jhsr0q" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_unsxl4ir" },
    ],
    model: "ZS-TYG3-SM-41Z",
    vendor: "Tuya",
    description: "4 gang smart switch with backlight and neutral wire",
    white_label: [
        #{ vendor: "Nova Digital", model: "FZB-4", description: "Interruptor de 4 canais com backlight e neutro", fingerprint: [#{ manufacturer_name: "TZE204_unsxl4ir" }] },
    ],
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, state: 1, backlight: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_description("All Switches").set_access("state", access::STATE_SET),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Mode of the backlight").with_category("config"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l1"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l2"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l3"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l4"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [4, "state_l4", "onOff"],
            [7, "countdown_l1", "countdown"],
            [8, "countdown_l2", "countdown"],
            [9, "countdown_l3", "countdown"],
            [10, "countdown_l4", "countdown"],
            [13, "state", "onOff"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [16, "backlight_mode", "onOff"],
        ]),
    ],
});
