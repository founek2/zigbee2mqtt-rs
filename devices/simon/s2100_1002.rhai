// SIMON S2100-1002 — i7 2-gang smart switch (pairing)
// Port of the zigbee-herdsman-converters definition (src/devices/simon.ts, "S2100-1002"). The
// configure sets the model ID to 70E839TY or 70E851TY; the new definition applies at once here
// (zigbee2mqtt keeps this one until it resolves the definition again).

import "local";

device(#{
    zigbee_model: ["S2100-1002"],
    model: "S2100-1002",
    vendor: "SIMON",
    description: "i7 2-gang smart switch (pairing)",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["left", "right"], configure_reporting: false }),
    ],

    configure: [local::remap_neutral_non_neutral("70E839TY", "70E851TY")],
});
