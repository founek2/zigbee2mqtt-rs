// Yale YMF40/YDM4109+/YDF40 — Real living lock / Intelligent biometric digital lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YMF40/YDM4109+/YDF40").

import "local";

device(#{
    zigbee_model: ["iZBModule01", "0700000001"],
    model: "YMF40/YDM4109+/YDF40",
    vendor: "Yale",
    description: "Real living lock / Intelligent biometric digital lock",

    extend: [
        local::lock_extend(#{ battery: #{ dont_divide_percentage: true } }),
    ],
});
