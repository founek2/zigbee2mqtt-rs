// Hej GLSK6ZB-1715 — Goqual 5 gang Switch
// Port of the zigbee-herdsman-converters definition (src/devices/hej.ts, "GLSK6ZB-1715").

device(#{
    zigbee_model: ["HejSW05"],
    model: "GLSK6ZB-1715",
    vendor: "Hej",
    description: "Goqual 5 gang Switch",

    extend: [
        device_endpoints(#{ endpoints: [["top_left", 1], ["center_left", 2], ["bottom_left", 3], ["top_right", 4], ["bottom_right", 5]] }),
        on_off(#{ configure_reporting: false, endpoint_names: ["top_left", "center_left", "bottom_left", "top_right", "bottom_right"], power_on_behavior: false }),
    ],
});
