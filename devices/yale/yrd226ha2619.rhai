// Yale YRD226HA2619 — Assure lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD226HA2619").

import "local";

device(#{
    zigbee_model: ["YRD226 TSDB", "YRD226L TSDB"],
    model: "YRD226HA2619",
    vendor: "Yale",
    description: "Assure lock",

    extend: [
        local::lock_extend(),
    ],
});
