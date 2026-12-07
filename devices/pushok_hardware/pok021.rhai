// PushOk Hardware POK021 — Gas pulse meter
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK021").

import "local";

device(#{
    zigbee_model: ["POK021"],
    model: "POK021",
    vendor: "PushOk Hardware",
    description: "Gas pulse meter",
    ota: true,

    extend: [
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
        local::pulse_counter(),
    ],
});
