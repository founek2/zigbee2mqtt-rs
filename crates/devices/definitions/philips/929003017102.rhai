// Philips 929003017102 — Hue wall switch module
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003017102").

import "local";

device(#{
    zigbee_model: ["RDM001", "9290030171", "RDM004"],
    model: "929003017102",
    vendor: "Philips",
    description: "Hue wall switch module",
    ota: true,

    exposes: [
        e::battery(),
        e::action(["left_press", "left_press_release", "right_press", "right_press_release", "left_hold", "left_hold_release", "right_hold", "right_hold_release", "toggle", "brightness_move_up", "brightness_move_down", "brightness_stop"]),
        local::e_device_mode(),
    ],

    from_zigbee: [
        fz::battery(),
        local::fz_device_mode(),
        local::fz_hue_wall_switch(),
        fz::command_toggle(),
        fz::command_move(),
        fz::command_stop(),
    ],
    to_zigbee: [
        local::tz_device_mode(),
    ],

    extend: [
        local::philips_cluster(),
        local::gen_basic_cluster(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("manuSpecificPhilips", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        zcl::write("genBasic", 52, "enum8", 0, #{ manufacturer_code: 0x100b, endpoint: 1 }),
    ],
});
