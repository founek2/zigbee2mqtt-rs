// Tuya ZS-TYG3-SM-21Z — 2 gang smart switch with backlight and neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZS-TYG3-SM-21Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wunufsil" },
    ],
    model: "ZS-TYG3-SM-21Z",
    vendor: "Tuya",
    description: "2 gang smart switch with backlight and neutral wire",
    endpoints: #{ l1: 1, l2: 1, state: 1, backlight: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_description("All Switches").set_access("state", access::STATE_SET),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Mode of the backlight").with_category("config"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l1"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l2"),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [7, "countdown_l1", "countdown"],
            [8, "countdown_l2", "countdown"],
            [13, "state", "onOff"],
            [14, "power_on_behavior", "powerOnBehaviorEnum"],
            [16, "backlight_mode", "onOff"],
        ]),
    ],
});
