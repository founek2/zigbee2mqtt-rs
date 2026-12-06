// IKEA E2201 — RODRET wireless dimmer/power switch
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2201").

device(#{
    zigbee_model: ["RODRET Dimmer", "RODRET wireless dimmer"],
    model: "E2201",
    vendor: "IKEA",
    description: "RODRET wireless dimmer/power switch",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        bind_cluster(#{ cluster: "genPollCtrl", cluster_type: "input" }),
        identify(#{ is_sleepy: true }),
        commands_on_off(#{ commands: ["on", "off"] }),
        commands_level_ctrl(#{ commands: ["brightness_move_up", "brightness_move_down", "brightness_stop"] }),
        battery(#{ voltage: true, voltage_reporting: true }),
    ],
});
