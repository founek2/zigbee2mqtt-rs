// Yale YRD420-BLE — Assure lock 2
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD420-BLE").

import "local";

device(#{
    zigbee_model: ["YRD420 TS"],
    model: "YRD420-BLE",
    vendor: "Yale",
    description: "Assure lock 2",

    extend: [
        local::lock_extend(),
    ],
});
