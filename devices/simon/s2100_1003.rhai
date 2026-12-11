// SIMON S2100-1003 — i7 3-gang smart switch (pairing)
// Port of the zigbee-herdsman-converters definition (src/devices/simon.ts, "S2100-1003"). The
// configure sets the model ID to 70E840TY or 70E852TY; the new definition applies at once here
// (zigbee2mqtt keeps this one until it resolves the definition again).

import "local";

device(#{
    zigbee_model: ["S2100-1003"],
    model: "S2100-1003",
    vendor: "SIMON",
    description: "i7 3-gang smart switch (pairing)",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["middle", 2], ["right", 3]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["left", "middle", "right"], configure_reporting: false }),
    ],

    configure: [local::remap_neutral_non_neutral("70E840TY", "70E852TY")],
});
