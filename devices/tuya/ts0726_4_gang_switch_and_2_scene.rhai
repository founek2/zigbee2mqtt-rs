// Tuya TS0726_4_gang_switch_and_2_scene — Multi 4 gang switch and 2 scene with backlight
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0726_4_gang_switch_and_2_scene").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_qhyadm57" },
    ],
    model: "TS0726_4_gang_switch_and_2_scene",
    vendor: "Tuya",
    description: "Multi 4 gang switch and 2 scene with backlight",
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4, l5: 5, l6: 6 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::switch_().with_endpoint("l4"),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l1"),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l2"),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l3"),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l4"),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "scene"]).with_endpoint("l1"),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "scene"]).with_endpoint("l2"),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "scene"]).with_endpoint("l3"),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "scene"]).with_endpoint("l4"),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Mode of the backlight").with_category("config"),
        e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6"]),
    ],

    from_zigbee: [fz::on_off(), tuya::fz_power_on_behavior_2(), local::fz_ts0726_action()],
    to_zigbee: [tz::on_off(), tuya::tz_power_on_behavior_2(), local::tz_ts0726_switch_mode(), tuya::tz_backlight_indicator_mode_2()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genOnOff", #{ endpoint: 5 }),
        zcl::bind("genOnOff", #{ endpoint: 6 }),
    ],
});
