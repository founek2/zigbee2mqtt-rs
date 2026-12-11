// BOX ERC2202-Z — Dual controller
// Port of the zigbee-herdsman-converters definition (src/devices/box.ts, "ERC2202-Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_o7vduidq" },
    ],
    model: "ERC2202-Z",
    vendor: "BOX",
    description: "Dual controller",

    extend: [
        tuya::magic_packet(),
        tuya::dp_binary(#{ name: "state_l1", dp: 19, type: 1, value_on: ["ON", true], value_off: ["OFF", false], description: "On/off state of the switch" }),
        tuya::dp_binary(#{ name: "state_l2", dp: 20, type: 1, value_on: ["ON", true], value_off: ["OFF", false], description: "On/off state of the switch" }),
        tuya::dp_enum_lookup(#{ name: "record_rf", dp: 102, type: 4, description: "Record RF control", lookup: #{ "record_l1": 0, "record_l2": 1 } }),
        tuya::dp_enum_lookup(#{ name: "clear_rf", dp: 102, type: 4, description: "Clear RF control", lookup: #{ "clear_l1": 2, "clear_l2": 3 } }),
        tuya::dp_enum_lookup(#{ name: "rf_status", dp: 103, type: 4, description: "RF control status", lookup: #{ "ok": 0, "error": 1 }, read_only: true, expose: e::enum_("rf_status", access::STATE, ["ok", "error"]).with_description("RF control status") }),
    ],
});
