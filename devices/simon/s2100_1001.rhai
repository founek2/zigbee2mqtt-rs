// SIMON S2100-1001 — i7 1-gang smart switch (pairing)
// Port of the zigbee-herdsman-converters definition (src/devices/simon.ts, "S2100-1001"). The
// configure sets the model ID to 70E838TY or 70E850TY; the new definition applies at once here
// (zigbee2mqtt keeps this one until it resolves the definition again).

import "local";

device(#{
    zigbee_model: ["S2100-1001"],
    model: "S2100-1001",
    vendor: "SIMON",
    description: "i7 1-gang smart switch (pairing)",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["switch", 1]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["switch"], configure_reporting: false }),
    ],

    configure: [local::remap_neutral_non_neutral("70E838TY", "70E850TY")],
});
