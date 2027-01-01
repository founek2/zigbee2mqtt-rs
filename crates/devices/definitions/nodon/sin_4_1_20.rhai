// NodOn SIN-4-1-20 — Multifunction relay switch
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SIN-4-1-20").

import "local";

device(#{
    zigbee_model: ["SIN-4-1-20"],
    model: "SIN-4-1-20",
    vendor: "NodOn",
    description: "Multifunction relay switch",
    version: "0.0.1",
    ota: true,
    endpoints: #{ "default": 1 },

    extend: [
        identify(),
        on_off(),
        local::impulse_mode(),
        local::switch_type_on_off(),
        local::wired_input_bind("genOnOff", 1),
    ],
});
