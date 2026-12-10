// Yale YRD426NRSC — Assure lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRD426NRSC").

import "local";

device(#{
    zigbee_model: ["YRD446 BLE TSDB"],
    model: "YRD426NRSC",
    vendor: "Yale",
    description: "Assure lock",

    extend: [
        local::lock_extend(),
    ],
});
