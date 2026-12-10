// Yale YRL226L TS — Assure lock SL
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRL226L TS").

import "local";

device(#{
    zigbee_model: ["YRL226L TS"],
    model: "YRL226L TS",
    vendor: "Yale",
    description: "Assure lock SL",

    extend: [
        local::lock_extend(),
    ],
});
