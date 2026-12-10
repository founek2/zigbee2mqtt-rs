// Yale YRD430-BLE — Assure lock 2
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD430-BLE").

import "local";

device(#{
    zigbee_model: ["YRD430 TS", "YRD430 PB"],
    model: "YRD430-BLE",
    vendor: "Yale",
    description: "Assure lock 2",

    from_zigbee: [fz::lock_set_pin_code_response()],

    extend: [
        local::lock_extend(),
    ],
});
