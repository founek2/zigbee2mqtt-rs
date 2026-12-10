// Yale YRD256HA20BP — Assure lock SL
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD256HA20BP").

import "local";

device(#{
    zigbee_model: ["YRD256 TSDB", "YRD256L TSDB"],
    model: "YRD256HA20BP",
    vendor: "Yale",
    description: "Assure lock SL",

    extend: [
        local::lock_extend(),
    ],
});
