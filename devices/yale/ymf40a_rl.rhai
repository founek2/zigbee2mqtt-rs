// Yale YMF40A RL — Real living lock / Intelligent biometric digital lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YMF40A RL").

import "local";

device(#{
    zigbee_model: ["06ffff2027", "06e01d220c"],
    model: "YMF40A RL",
    vendor: "Yale",
    description: "Real living lock / Intelligent biometric digital lock",

    extend: [
        local::lock_extend(#{ battery: #{ dont_divide_percentage: true } }),
    ],
});
