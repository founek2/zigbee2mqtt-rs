// Yale YRD216-HA2-619 — Real living keyless push button deadbolt lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD216-HA2-619").

import "local";

device(#{
    zigbee_model: ["YRD216 PBDB"],
    model: "YRD216-HA2-619",
    vendor: "Yale",
    description: "Real living keyless push button deadbolt lock",

    extend: [
        local::lock_extend(#{ battery: #{ dont_divide_percentage: true } }),
    ],
});
