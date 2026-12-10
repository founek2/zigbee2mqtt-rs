// Yale YRD246HA20BP — Assure lock key free deadbolt with Zigbee
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD246HA20BP").

import "local";

device(#{
    zigbee_model: ["YRD246 TSDB"],
    model: "YRD246HA20BP",
    vendor: "Yale",
    description: "Assure lock key free deadbolt with Zigbee",

    extend: [
        local::lock_extend(#{ battery: #{ dont_divide_percentage: true } }),
    ],
});
