// Yale YRD410-BLE — Assure lock 2
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD410-BLE").

import "local";

device(#{
    zigbee_model: ["YRD410 TS", "YRD410 PB", "YRD410-PB"],
    model: "YRD410-BLE",
    vendor: "Yale",
    description: "Assure lock 2",

    extend: [
        local::lock_extend(),
    ],
});
