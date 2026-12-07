// Custom devices (DiY) DNCKATSW003 — DNCKAT triple key wired wall light switch
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "DNCKATSW003").

import "local";

device(#{
    zigbee_model: ["DNCKAT_S003"],
    model: "DNCKATSW003",
    vendor: "Custom devices (DiY)",
    description: "DNCKAT triple key wired wall light switch",

    exposes: [
        e::action(["release_left", "hold_left", "release_right", "hold_right", "release_center", "hold_center"]),
    ],

    from_zigbee: [local::fz_dnckat_s00x_buttons()],

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["center", 2], ["right", 3]] }),
        on_off(#{ endpoint_names: ["left", "center", "right"] }),
    ],
});
