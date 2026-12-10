// NodOn SIN-4-1-20_PRO — Multifunction relay switch
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SIN-4-1-20_PRO").

import "local";

device(#{
    zigbee_model: ["SIN-4-1-20_PRO"],
    model: "SIN-4-1-20_PRO",
    vendor: "NodOn",
    description: "Multifunction relay switch",
    ota: true,

    extend: [
        on_off(),
        local::impulse_mode(),
        local::switch_type_on_off(),
    ],
});
