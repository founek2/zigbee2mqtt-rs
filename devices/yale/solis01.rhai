// Yale SOLIS01 — Solis digital lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "SOLIS01").

import "local";

device(#{
    zigbee_model: ["SOLIS01"],
    model: "SOLIS01",
    vendor: "Yale",
    description: "Solis digital lock",

    from_zigbee: [local::fz_solis_action()],

    extend: [
        local::lock_extend(#{ battery: #{ dont_divide_percentage: true } }),
    ],
});
