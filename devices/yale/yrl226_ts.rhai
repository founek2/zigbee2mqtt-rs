// Yale YRL226 TS — Assure lock SL
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRL226 TS").

import "local";

device(#{
    zigbee_model: ["YRL226 TS"],
    model: "YRL226 TS",
    vendor: "Yale",
    description: "Assure lock SL",

    extend: [
        local::lock_extend(),
    ],
});
