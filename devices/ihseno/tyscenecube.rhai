// iHseno TYSCENECUBE — Scene cube
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TYSCENECUBE").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_5ys44kzo" },
    ],
    model: "TYSCENECUBE",
    vendor: "iHseno",
    description: "Scene cube",

    extend: [
        tuya::magic_packet(),
        tuya::dp_enum_lookup(#{ dp: 1, name: "action", type: 1, read_only: true, expose: e::action(["side_1", "side_2", "side_3", "side_4", "knock", "shake"]), lookup: #{ "side_1": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 2, name: "action", type: 1, read_only: true, expose: e::action(["side_1", "side_2", "side_3", "side_4", "knock", "shake"]), lookup: #{ "side_2": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 3, name: "action", type: 1, read_only: true, expose: e::action(["side_1", "side_2", "side_3", "side_4", "knock", "shake"]), lookup: #{ "side_3": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 4, name: "action", type: 1, read_only: true, expose: e::action(["side_1", "side_2", "side_3", "side_4", "knock", "shake"]), lookup: #{ "side_4": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 5, name: "action", type: 1, read_only: true, expose: e::action(["side_1", "side_2", "side_3", "side_4", "knock", "shake"]), lookup: #{ "knock": 0 } }),
        tuya::dp_enum_lookup(#{ dp: 6, name: "action", type: 1, read_only: true, expose: e::action(["side_1", "side_2", "side_3", "side_4", "knock", "shake"]), lookup: #{ "shake": 0 } }),
        tuya::dp_numeric(#{ name: "battery", type: 2, read_only: true, expose: e::battery(), dp: 10 }),
    ],
});
