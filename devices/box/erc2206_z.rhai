// BOX ERC2206-Z — Roller shutter controller
// Port of the zigbee-herdsman-converters definition (src/devices/box.ts, "ERC2206-Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ra6wrlgv" },
    ],
    model: "ERC2206-Z",
    vendor: "BOX",
    description: "Roller shutter controller",

    extend: [
        tuya::magic_packet(),
        tuya::dp_enum_lookup(#{ name: "state", dp: 1, type: 4, description: "Shutter state", lookup: #{ "open": 0, "stop": 1, "close": 2 }, expose: e::enum_("state", access::STATE_SET, ["open", "stop", "close"]).with_description("Shutter state") }),
        tuya::dp_enum_lookup(#{ name: "direction", dp: 5, type: 4, description: "Motor direction", lookup: #{ "forward": 0, "back": 1 }, expose: e::enum_("direction", access::STATE_SET, ["forward", "back"]).with_description("Motor direction") }),
        tuya::dp_enum_lookup(#{ name: "record_rf", dp: 101, type: 1, description: "Record RF control", lookup: #{ "record": true, "stop": false } }),
        tuya::dp_enum_lookup(#{ name: "clear_rf", dp: 102, type: 1, description: "Clear RF control", lookup: #{ "clear": true, "stop": false } }),
    ],
});
