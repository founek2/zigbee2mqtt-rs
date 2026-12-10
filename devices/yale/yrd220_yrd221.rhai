// Yale YRD220/YRD221 — Lockwood keyless push button deadbolt lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD220/YRD221").

import "local";

device(#{
    zigbee_model: ["YRD220/240 TSDB"],
    model: "YRD220/YRD221",
    vendor: "Yale",
    description: "Lockwood keyless push button deadbolt lock",

    extend: [
        local::lock_extend(#{ battery: #{ dont_divide_percentage: true } }),
    ],
});
