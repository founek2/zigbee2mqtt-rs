// Moes SFL02-Z-1 — Star feather smart switch 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "SFL02-Z-1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_stvgmdjz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_stvgmdjz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ydkqbmpt" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_z3u99qxt" },
    ],
    model: "SFL02-Z-1",
    vendor: "Moes",
    description: "Star feather smart switch 1 gang",
    white_label: [
        #{ vendor: "Nova Digital", model: "TPZ-1", description: "Topazio smart switch 1 gang", fingerprint: [#{ manufacturer_name: "_TZE200_ydkqbmpt" }] },
    ],
    endpoints: #{ l1: 1, state: 1, backlight: 1, induction: 1 },
    multi_endpoint: true,

    exposes: [
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Mode of the backlight").with_category("config"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1).with_endpoint("l1"),
        e::numeric("momentary_1", access::STATE_SET).with_unit("s").with_description("Momentary switch timer (0=disable)").with_value_min(0).with_value_max(3600).with_value_step(1),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::enum_("mode", access::STATE_SET, ["switch_1", "scene_1"]).with_description("Switch1 mode").with_endpoint("l1"),
        e::action(["scene_1"]),
        e::enum_("indicator_status", access::ALL, ["off", "relay", "invert"]).with_description("Indicator status"),
        e::enum_("induction_mode", access::ALL, ["ON", "OFF"]).with_description("Induction mode"),
        e::enum_("vibration_mode", access::ALL, ["Gear 0", "Gear 1", "Gear 2", "Gear 3"]).with_description("Vibration"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "action", #{ static_value: "scene_1" }],
            [18, "mode_l1", #{ lookup: #{ "switch_1": tuya::enum_(0), "scene_1": tuya::enum_(1) } }],
            [24, "state_l1", "onOff"],
            [30, "countdown_l1", "countdown"],
            [36, "backlight_mode", "onOff"],
            [37, "indicator_status", #{ lookup: #{ "off": tuya::enum_(0), "relay": tuya::enum_(1), "invert": tuya::enum_(2) } }],
            [38, "power_on_behavior", "powerOnBehaviorEnum"],
            [103, "induction_mode", "onOff"],
            [104, "vibration_mode", #{ lookup: #{ "Gear 0": tuya::enum_(0), "Gear 1": tuya::enum_(1), "Gear 2": tuya::enum_(2), "Gear 3": tuya::enum_(3) } }],
            [105, "momentary_1", "countdown"],
        ]),
    ],
});
