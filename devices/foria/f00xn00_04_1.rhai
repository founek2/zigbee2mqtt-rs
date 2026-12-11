// FORIA F00XN00-04-1 — Dimmer 4 scenes
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "F00XN00-04-1").

device(#{
    fingerprint: [
        #{ model_id: "TS1002", manufacturer_name: "_TZ3000_etufnltx" },
    ],
    model: "F00XN00-04-1",
    vendor: "FORIA",
    description: "Dimmer 4 scenes",

    extend: [
        tuya::magic_packet(),
        battery(#{ voltage: true }),
        tuya::combine_actions([
            action_enum_lookup(#{ action_lookup: [["scene_1", 1], ["scene_2", 2], ["scene_3", 3], ["scene_4", 4]], cluster: "genOnOff", commands: ["commandTuyaAction"], attribute: "data", parse: |msg, attr| msg.data[attr][1] }),
            commands_on_off(),
            commands_level_ctrl(#{ commands: ["brightness_move_up", "brightness_move_down", "brightness_stop"] }),
        ]),
    ],
});
