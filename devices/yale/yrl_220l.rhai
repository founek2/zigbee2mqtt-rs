// Yale YRL-220L — Real living keyless leveler lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRL-220L").

import "local";

device(#{
    zigbee_model: ["YRL220 TS LL"],
    model: "YRL-220L",
    vendor: "Yale",
    description: "Real living keyless leveler lock",

    extend: [
        local::lock_extend(#{ battery: #{ dont_divide_percentage: true } }),
    ],
});
