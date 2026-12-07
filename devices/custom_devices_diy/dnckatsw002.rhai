// Custom devices (DiY) DNCKATSW002 — DNCKAT double key wired wall light switch
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "DNCKATSW002").

import "local";

device(#{
    zigbee_model: ["DNCKAT_S002"],
    model: "DNCKATSW002",
    vendor: "Custom devices (DiY)",
    description: "DNCKAT double key wired wall light switch",

    exposes: [
        e::action(["release_left", "hold_left", "release_right", "hold_right"]),
    ],

    from_zigbee: [local::fz_dnckat_s00x_buttons()],

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        on_off(#{ endpoint_names: ["left", "right"] }),
    ],
});
