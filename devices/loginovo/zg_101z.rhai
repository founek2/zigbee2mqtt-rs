// Loginovo ZG-101Z — SOS button
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZG-101Z").

device(#{
    zigbee_model: ["ZG-101Z"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nojsjtj2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vrcfo4i0" },
    ],
    model: "ZG-101Z",
    vendor: "Loginovo",
    description: "SOS button",

    extend: [
        tuya::combine_actions([
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["sos"]), dp: 26, lookup: #{ "sos": 0 } }),
            tuya::dp_enum_lookup(#{ name: "action", type: 2, read_only: true, expose: e::action(["emergency"]), dp: 29, lookup: #{ "emergency": 0 } }),
        ]),
        ias_zone_alarm(#{ zone_type: "generic", zone_attributes: ["battery_low"] }),
    ],
});
