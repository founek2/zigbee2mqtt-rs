// PushOk Hardware POK015 — External probe temperature sensor: pt1000
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK015").

import "local";

device(#{
    zigbee_model: ["POK015"],
    model: "POK015",
    vendor: "PushOk Hardware",
    description: "External probe temperature sensor: pt1000",
    ota: true,

    extend: [
        local::extended_temperature(),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
    ],
});
