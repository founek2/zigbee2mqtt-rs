// NodOn SIN-4-1-21 — Multifunction relay switch with metering
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SIN-4-1-21").

import "local";

device(#{
    zigbee_model: ["SIN-4-1-21"],
    model: "SIN-4-1-21",
    vendor: "NodOn",
    description: "Multifunction relay switch with metering",
    version: "0.0.1",
    ota: true,
    endpoints: #{ "default": 1 },

    extend: [
        identify(),
        on_off(#{ power_on_behavior: true }),
        electricity_meter(#{ cluster: "metering" }),
        local::impulse_mode(),
        local::switch_type_on_off(),
        local::wired_input_bind("genOnOff", 1),
    ],
});
