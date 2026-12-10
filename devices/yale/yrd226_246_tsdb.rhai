// Yale YRD226/246 TSDB — Assure lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD226/246 TSDB").

import "local";

device(#{
    zigbee_model: ["YRD226/246 TSDB"],
    model: "YRD226/246 TSDB",
    vendor: "Yale",
    description: "Assure lock",

    extend: [
        local::lock_extend(),
    ],
});
