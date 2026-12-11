// smarthjemmet.dk QUAD-ZIG-SW — FUGA compatible switch from Smarthjemmet.dk
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "QUAD-ZIG-SW").
// In this folder for the converters of custom_devices_diy.ts (devices/custom_devices_diy/base).

import "local";

device(#{
    zigbee_model: ["QUAD-ZIG-SW"],
    model: "QUAD-ZIG-SW",
    vendor: "smarthjemmet.dk",
    description: "FUGA compatible switch from Smarthjemmet.dk",
    endpoints: #{ button_1: 2, button_2: 3, button_3: 4, button_4: 5 },
    multi_endpoint: true,

    exposes: [
        e::enum_("switch_type_1", access::ALL, ["switch", "multi-click"]).with_endpoint("button_1"),
        e::enum_("switch_type_2", access::ALL, ["switch", "multi-click"]).with_endpoint("button_2"),
        e::enum_("switch_type_3", access::ALL, ["switch", "multi-click"]).with_endpoint("button_3"),
        e::enum_("switch_type_4", access::ALL, ["switch", "multi-click"]).with_endpoint("button_4"),
        e::battery(),
        e::action(["single", "double", "triple", "hold", "release"]),
        e::battery_voltage(),
    ],

    from_zigbee: [local::fz_multi_zig_sw_buttons(), local::fz_multi_zig_sw_battery(), local::fz_multi_zig_sw_config()],
    to_zigbee: [local::tz_multi_zig_sw_switch_type()],

    extend: [
        custom_cluster("genOnOffSwitchCfg", 7, #{ "switchType": #{ id: 0, type: 48 } }),
    ],

    configure: [
        zcl::read("genBasic", ["modelId", "swBuildId", "powerSource"], #{ endpoint: 1 }),
    ],
});
