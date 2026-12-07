// Custom devices (DiY) DNCKATSW004 — DNCKAT quadruple key wired wall light switch
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "DNCKATSW004").

import "local";

device(#{
    zigbee_model: ["DNCKAT_S004"],
    model: "DNCKATSW004",
    vendor: "Custom devices (DiY)",
    description: "DNCKAT quadruple key wired wall light switch",

    exposes: [
        e::action(["release_bottom_left", "hold_bottom_left", "release_bottom_right", "hold_bottom_right", "release_top_left", "hold_top_left", "release_top_right", "hold_top_right"]),
    ],

    from_zigbee: [local::fz_dnckat_s00x_buttons()],

    extend: [
        device_endpoints(#{ endpoints: [["bottom_left", 1], ["bottom_right", 2], ["top_left", 3], ["top_right", 4]] }),
        on_off(#{ endpoint_names: ["bottom_left", "bottom_right", "top_left", "top_right"] }),
    ],
});
