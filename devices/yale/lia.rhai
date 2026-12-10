// Yale LIA — Digital Lock Lia
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "LIA").

import "local";

device(#{
    zigbee_model: ["LIA"],
    model: "LIA",
    vendor: "Yale",
    description: "Digital Lock Lia",

    from_zigbee: [local::fz_lia_action()],

    extend: [
        local::lock_extend(),
    ],
});
