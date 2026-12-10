// Yale YRD450-BLE — Assure lock 2
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD450-BLE").

import "local";

device(#{
    zigbee_model: ["YRD450 TS", "YRD450-F TS"],
    model: "YRD450-BLE",
    vendor: "Yale",
    description: "Assure lock 2",

    extend: [
        local::lock_extend(),
    ],
});
