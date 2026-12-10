// Yale YDD-D4F0-TSDB — Lockwood T-Lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YDD-D4F0-TSDB").

import "local";

device(#{
    zigbee_model: ["YDD-D4F0 TSDB"],
    model: "YDD-D4F0-TSDB",
    vendor: "Yale",
    description: "Lockwood T-Lock",

    extend: [
        local::lock_extend(),
    ],
});
