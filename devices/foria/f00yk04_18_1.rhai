// FORIA F00YK04-18-1 — 18 scenes remote
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "F00YK04-18-1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_dhke3p9w" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_dhke3p9w" },
    ],
    model: "F00YK04-18-1",
    vendor: "FORIA",
    description: "18 scenes remote",

    extend: [
        tuya::magic_packet(),
        tuya::combine_actions([
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_1"]), dp: 1, lookup: #{ "scene_1": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_2"]), dp: 2, lookup: #{ "scene_2": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_3"]), dp: 3, lookup: #{ "scene_3": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_4"]), dp: 4, lookup: #{ "scene_4": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_5"]), dp: 5, lookup: #{ "scene_5": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_6"]), dp: 6, lookup: #{ "scene_6": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_7"]), dp: 7, lookup: #{ "scene_7": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_8"]), dp: 8, lookup: #{ "scene_8": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_9"]), dp: 9, lookup: #{ "scene_9": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_10"]), dp: 10, lookup: #{ "scene_10": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_11"]), dp: 11, lookup: #{ "scene_11": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_12"]), dp: 12, lookup: #{ "scene_12": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_13"]), dp: 13, lookup: #{ "scene_13": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_14"]), dp: 14, lookup: #{ "scene_14": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_15"]), dp: 15, lookup: #{ "scene_15": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_16"]), dp: 16, lookup: #{ "scene_16": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_17"]), dp: 101, lookup: #{ "scene_17": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["scene_18"]), dp: 102, lookup: #{ "scene_18": 0 } }),
        ]),
    ],
});
