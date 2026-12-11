// BOX ERC2201-Z — Wireless controller
// Port of the zigbee-herdsman-converters definition (src/devices/box.ts, "ERC2201-Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_lhpnrfmy" },
    ],
    model: "ERC2201-Z",
    vendor: "BOX",
    description: "Wireless controller",

    extend: [
        tuya::magic_packet(),
        tuya::dp_binary(#{ name: "state", type: 1, value_on: ["ON", true], value_off: ["OFF", false], expose: e::switch_().set_access("state", access::STATE_SET), dp: 19 }),
        tuya::dp_enum_lookup(#{ name: "record_rf", dp: 102, type: 4, description: "Record RF control", lookup: #{ "record": 0 } }),
        tuya::dp_enum_lookup(#{ name: "clear_rf", dp: 102, type: 4, description: "Clear RF control", lookup: #{ "clear": 1 } }),
        tuya::dp_enum_lookup(#{ name: "rf_status", dp: 103, type: 4, description: "RF control status", lookup: #{ "ok": 0, "error": 1 }, read_only: true, expose: e::enum_("rf_status", access::STATE, ["ok", "error"]).with_description("RF control status") }),
        tuya::dp_enum_lookup(#{ dp: 104, name: "record_scene", type: 4, description: "Record RF for scene", lookup: #{ "scene_1": 0, "scene_2": 1, "scene_3": 2, "scene_4": 3, "scene_5": 4, "scene_6": 5, "scene_7": 6, "scene_8": 7, "scene_9": 8, "scene_10": 9 }, expose: e::enum_("record_scene", access::STATE_SET, ["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]).with_description("Record RF for scene") }),
        tuya::dp_enum_lookup(#{ dp: 104, name: "clear_scene", type: 4, description: "Clear RF for scene", lookup: #{ "scene_1": 10, "scene_2": 11, "scene_3": 12, "scene_4": 13, "scene_5": 14, "scene_6": 15, "scene_7": 16, "scene_8": 17, "scene_9": 18, "scene_10": 19 }, expose: e::enum_("clear_scene", access::STATE_SET, ["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]).with_description("Clear RF for scene") }),
        tuya::dp_enum_lookup(#{ name: "rf_scene_status", dp: 105, type: 4, description: "RF control command for scene status", lookup: #{ "ok": 0, "error": 1 }, read_only: true, expose: e::enum_("rf_scene_status", access::STATE, ["ok", "error"]).with_description("RF control command for scene status") }),
        tuya::dp_enum_lookup(#{ dp: 1, name: "action", type: 4, read_only: true, expose: e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]), lookup: #{ "scene_1": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 2, name: "action", type: 4, read_only: true, expose: e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]), lookup: #{ "scene_2": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 3, name: "action", type: 4, read_only: true, expose: e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]), lookup: #{ "scene_3": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 4, name: "action", type: 4, read_only: true, expose: e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]), lookup: #{ "scene_4": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 5, name: "action", type: 4, read_only: true, expose: e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]), lookup: #{ "scene_5": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 6, name: "action", type: 4, read_only: true, expose: e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]), lookup: #{ "scene_6": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 7, name: "action", type: 4, read_only: true, expose: e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]), lookup: #{ "scene_7": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 8, name: "action", type: 4, read_only: true, expose: e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]), lookup: #{ "scene_8": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 9, name: "action", type: 4, read_only: true, expose: e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]), lookup: #{ "scene_9": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 10, name: "action", type: 4, read_only: true, expose: e::action(["scene_1", "scene_2", "scene_3", "scene_4", "scene_5", "scene_6", "scene_7", "scene_8", "scene_9", "scene_10"]), lookup: #{ "scene_10": 0 } }),
    ],
});
