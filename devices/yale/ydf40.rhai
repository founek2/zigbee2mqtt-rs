// Yale YDF40 — Real living lock / Intelligent biometric digital lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YDF40").

import "local";

device(#{
    zigbee_model: ["c700000202", "06ffff2029"],
    model: "YDF40",
    vendor: "Yale",
    description: "Real living lock / Intelligent biometric digital lock",

    extend: [
        local::lock_extend(#{ battery: #{ dont_divide_percentage: true } }, #{ max: 900 }, ["closuresDoorLock"]),
    ],
});
