// Yale YRD210-HA-605 — Real living keyless push button deadbolt lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD210-HA-605").

import "local";

device(#{
    zigbee_model: ["YRD210 PB DB"],
    model: "YRD210-HA-605",
    vendor: "Yale",
    description: "Real living keyless push button deadbolt lock",

    extend: [
        local::lock_extend(#{ battery: #{ dont_divide_percentage: true } }),
    ],
});
