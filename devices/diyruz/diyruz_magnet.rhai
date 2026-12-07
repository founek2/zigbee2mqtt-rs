// DIYRuZ DIYRuZ_magnet — DIYRuZ contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/diyruz.ts, "DIYRuZ_magnet").

import "local";

device(#{
    zigbee_model: ["DIYRuZ_magnet"],
    model: "DIYRuZ_magnet",
    vendor: "DIYRuZ",
    description: "DIYRuZ contact sensor",

    exposes: [
        e::battery(),
        e::contact(),
    ],

    from_zigbee: [local::fz_keypad20_battery(), #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"], convert: |msg, meta| #{ contact: msg.data.onOff != 0 } }],
});
