// Yale YMF30 — Digital lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YMF30").

import "local";

device(#{
    zigbee_model: ["0600000001"],
    model: "YMF30",
    vendor: "Yale",
    description: "Digital lock",

    extend: [
        local::lock_extend(#{ battery: #{ dont_divide_percentage: true } }),
    ],
});
