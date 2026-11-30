// Enbrighten 43080 — Zigbee in-wall smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/enbrighten.ts, "43080").

device(#{
    zigbee_model: ["43080", "43113", "43090", "43096"],
    model: "43080",
    vendor: "Enbrighten",
    description: "Zigbee in-wall smart dimmer",
    white_label: [
        #{ vendor: "Enbrighten", model: "43113", description: "Zigbee in-wall smart dimmer", fingerprint: [#{ model_id: "43113" }] },
        #{ vendor: "Enbrighten", model: "43090", description: "Zigbee in-wall smart toggle style dimmer", fingerprint: [#{ model_id: "43090" }] },
        #{ vendor: "Enbrighten", model: "43096", description: "Zigbee plug-in smart dimmer with dual outlets on one control", fingerprint: [#{ model_id: "43096" }] },
    ],

    extend: [
        identify(),
        light(#{ configure_reporting: true, effect: false, power_on_behavior: false, level_config: #{ features: ["on_level", "execute_if_off"] } }),
        commands_on_off(#{ commands: ["on", "off"], bind: true }),
        commands_level_ctrl(#{ commands: ["brightness_move_up", "brightness_move_down", "brightness_stop"], bind: true }),
    ],
});
