// Hej GLSK6ZB-1714 — Goqual 4 gang Switch
// Port of the zigbee-herdsman-converters definition (src/devices/hej.ts, "GLSK6ZB-1714").

device(#{
    zigbee_model: ["HejSW04"],
    model: "GLSK6ZB-1714",
    vendor: "Hej",
    description: "Goqual 4 gang Switch",

    extend: [
        device_endpoints(#{ endpoints: [["top_left", 1], ["bottom_left", 2], ["top_right", 3], ["bottom_right", 4]] }),
        on_off(#{ configure_reporting: false, endpoint_names: ["top_left", "bottom_left", "top_right", "bottom_right"], power_on_behavior: false }),
    ],
});
