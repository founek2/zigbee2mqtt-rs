// Enbrighten 43082 — Zigbee in-wall smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/enbrighten.ts, "43082").

device(#{
    zigbee_model: ["43082"],
    model: "43082",
    vendor: "Enbrighten",
    description: "Zigbee in-wall smart dimmer",

    extend: [
        identify(),
        light(#{ configure_reporting: true, effect: false, power_on_behavior: false, level_config: #{ features: ["on_level", "execute_if_off"] } }),
        electricity_meter(#{ cluster: "metering" }),
        commands_on_off(#{ commands: ["on", "off"], bind: true }),
        commands_level_ctrl(#{ commands: ["brightness_move_up", "brightness_move_down", "brightness_stop"], bind: true }),
    ],
});
