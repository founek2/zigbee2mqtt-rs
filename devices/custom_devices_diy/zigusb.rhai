// xyzroe ZigUSB — Zigbee USB power monitor and switch
// Port of the zigbee-herdsman-converters definition (src/devices/xyzroe.ts, "ZigUSB").
// In this folder for the ptvo converters of custom_devices_diy.ts (devices/custom_devices_diy/base).

import "local";

device(#{
    zigbee_model: ["ZigUSB"],
    model: "ZigUSB",
    vendor: "xyzroe",
    description: "Zigbee USB power monitor and switch",
    endpoints: #{ l1: 1, l2: 2, l4: 4, l5: 5 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::numeric("restart", access::SET).with_unit("seconds").with_description("OFF time").with_value_min(1).with_value_max(30).with_value_step(1).with_endpoint("l1"),
        e::enum_("button_mode", access::ALL, ["single_click", "multi_click"]).with_endpoint("l1"),
        e::enum_("link_to_output", access::ALL, ["no", "yes"]).with_endpoint("l1"),
        e::enum_("bind_command", access::ALL, ["on/off", "toggle", "change_level_up", "change_level_down", "change_level_up_with_off", "change_level_down_with_off", "recall_scene_0", "recall_scene_1", "recall_scene_2", "recall_scene_3", "recall_scene_4", "recall_scene_5"]).with_endpoint("l1"),
        e::enum_("action", access::STATE, ["single", "double", "triple"]).with_description("Single click works only with NO link to output").with_category("diagnostic"),
        e::current().with_endpoint("l2"),
        e::voltage().with_endpoint("l2"),
        e::power().with_endpoint("l2"),
        e::numeric("interval", access::SET).with_unit("sec").with_description("Reporting interval").with_value_min(1).with_value_max(3600).with_value_step(1).with_endpoint("l2"),
        e::numeric("cpu_temperature", access::STATE).with_label("CPU temperature").with_unit("°C").with_description("Temperature of the CPU").with_property("temperature").with_endpoint("l4"),
        e::numeric("uptime", access::STATE).with_unit("seconds").with_description("CC2530").with_endpoint("l5"),
    ],

    from_zigbee: [local::fz_zigusb_on_off_invert(), local::fz_zigusb_analog_input(), fz::temperature(), local::fz_ptvo_multistate_action(), local::fz_zigusb_button_config()],
    to_zigbee: [#{ key: ["restart", "interval"], convert_set: |key, value, meta| { assert_number(value, key); let state = #{}; state[key] = value; let action = if key == "restart" { zcl::command("genOnOff", "onWithTimedOff", #{ ctrlbits: 0, ontime: math_round(value * 10), offwaittime: 0 }) } else { zcl::report("genOnOff", "onOff", value, value, 0) }; #{ actions: [action], state: state } } }, local::tz_zigusb_on_off_invert(), local::tz_ptvo_analog_input(), local::tz_zigusb_button_config()],

    configure: [
        zcl::read("genBasic", ["modelId", "swBuildId", "powerSource"], #{ endpoint: 1 }),
    ],
});
