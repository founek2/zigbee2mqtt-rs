// Yale YRD652HA20BP — Assure lock SL
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD652HA20BP").

import "local";

device(#{
    zigbee_model: ["YRD652 TSDB", "YRD652L TSDB"],
    model: "YRD652HA20BP",
    vendor: "Yale",
    description: "Assure lock SL",

    extend: [
        local::lock_extend(),
    ],
});
