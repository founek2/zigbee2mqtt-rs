// PushOk Hardware POK014 — External probe temperature sensor: k-type
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK014").

import "local";

device(#{
    zigbee_model: ["POK014"],
    model: "POK014",
    vendor: "PushOk Hardware",
    description: "External probe temperature sensor: k-type",
    ota: true,

    extend: [
        local::extended_temperature(),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
    ],
});
