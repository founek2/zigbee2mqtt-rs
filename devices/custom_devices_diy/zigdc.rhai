// xyzroe ZigDC — ZigDC
// Port of the zigbee-herdsman-converters definition (src/devices/xyzroe.ts, "ZigDC").
// In this folder for the ptvo converters of custom_devices_diy.ts (devices/custom_devices_diy/base).

import "local";

device(#{
    zigbee_model: ["ZigDC"],
    model: "ZigDC",
    vendor: "xyzroe",
    description: "ZigDC",
    endpoints: #{ l1: 1, l2: 2, l3: 3, l5: 5, l6: 6, l7: 7, l8: 8 },
    multi_endpoint: true,

    exposes: [
        e::current().with_endpoint("ch1"),
        e::voltage().with_endpoint("ch1"),
        e::power().with_endpoint("ch1"),
        e::current().with_endpoint("ch2"),
        e::voltage().with_endpoint("ch2"),
        e::power().with_endpoint("ch2"),
        e::current().with_endpoint("ch3"),
        e::voltage().with_endpoint("ch3"),
        e::power().with_endpoint("ch3"),
        e::current().with_endpoint("ch4"),
        e::voltage().with_endpoint("ch4"),
        e::power().with_endpoint("ch4"),
        e::current().with_endpoint("ch5"),
        e::voltage().with_endpoint("ch5"),
        e::power().with_endpoint("ch5"),
        e::current().with_endpoint("ch6"),
        e::voltage().with_endpoint("ch6"),
        e::power().with_endpoint("ch6"),
        e::temperature().with_endpoint("l6"),
        e::humidity().with_endpoint("l6"),
        e::action(["single", "double", "triple", "hold", "release"]),
        e::numeric("cpu_temperature", access::STATE).with_label("CPU temperature").with_unit("°C").with_description("Temperature of the CPU").with_property("temperature").with_endpoint("l2"),
        e::enum_("switch_type", access::ALL, ["switch", "single_click", "multi_click", "reset_to_defaults"]).with_description("IN1").with_endpoint("l7"),
        e::enum_("switch_actions", access::ALL, ["on", "off", "toggle"]).with_endpoint("l7"),
        e::enum_("bind_command", access::ALL, ["on/off", "toggle", "change_level_up", "change_level_down", "change_level_up_with_off", "change_level_down_with_off", "recall_scene_0", "recall_scene_1", "recall_scene_2", "recall_scene_3", "recall_scene_4", "recall_scene_5"]).with_endpoint("l7"),
        e::enum_("switch_type", access::ALL, ["switch", "single_click", "multi_click", "reset_to_defaults"]).with_description("IN2").with_endpoint("l8"),
        e::enum_("switch_actions", access::ALL, ["on", "off", "toggle"]).with_endpoint("l8"),
        e::enum_("bind_command", access::ALL, ["on/off", "toggle", "change_level_up", "change_level_down", "change_level_up_with_off", "change_level_down_with_off", "recall_scene_0", "recall_scene_1", "recall_scene_2", "recall_scene_3", "recall_scene_4", "recall_scene_5"]).with_endpoint("l8"),
        e::enum_("switch_type", access::ALL, ["switch", "single_click", "multi_click", "reset_to_defaults"]).with_description("BTN").with_endpoint("l1"),
        e::enum_("switch_actions", access::ALL, ["on", "off", "toggle"]).with_endpoint("l1"),
        e::enum_("bind_command", access::ALL, ["on/off", "toggle", "change_level_up", "change_level_down", "change_level_up_with_off", "change_level_down_with_off", "recall_scene_0", "recall_scene_1", "recall_scene_2", "recall_scene_3", "recall_scene_4", "recall_scene_5"]).with_endpoint("l1"),
        e::numeric("uptime", access::STATE).with_unit("sec").with_description("Uptime"),
        e::numeric("interval", access::SET).with_unit("sec").with_description("Reporting interval").with_value_min(5).with_value_max(600).with_value_step(1),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), local::fz_ptvo_multistate_action(), local::fz_zigdc_ina3221(), local::fz_zigdc_uptime(), local::fz_zigdc_input_config()],
    to_zigbee: [local::tz_zigdc_interval(), local::tz_zigdc_input_config()],

    configure: [
        zcl::read("genBasic", ["modelId", "swBuildId", "powerSource"], #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 20, 120, 0.1, #{ endpoint: 2 }),
    ],
});
