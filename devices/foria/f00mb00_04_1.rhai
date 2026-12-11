// FORIA F00MB00-04-1 — 4 scenes switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "F00MB00-04-1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_mfamvsdb" },
    ],
    model: "F00MB00-04-1",
    vendor: "FORIA",
    description: "4 scenes switch",

    extend: [
        tuya::magic_packet(),
        tuya::combine_actions([
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_1"]), dp: 1, lookup: #{ "scene_1": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_2"]), dp: 2, lookup: #{ "scene_2": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_3"]), dp: 3, lookup: #{ "scene_3": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_4"]), dp: 4, lookup: #{ "scene_4": 0 } }),
        ]),
        tuya::dp_binary(#{ name: "vibration", dp: 108, type: 4, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Enable vibration" }),
        tuya::dp_binary(#{ name: "approach", dp: 107, type: 4, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Enable approach detection" }),
        tuya::dp_binary(#{ name: "illumination", dp: 106, type: 4, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Enable illumination detection" }),
        tuya::dp_binary(#{ name: "backlight", dp: 105, type: 4, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Enable backlight" }),
    ],
});
