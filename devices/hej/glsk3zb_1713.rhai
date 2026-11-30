// Hej GLSK3ZB-1713 — Goqual 3 gang Switch
// Port of the zigbee-herdsman-converters definition (src/devices/hej.ts, "GLSK3ZB-1713").

device(#{
    zigbee_model: ["HejSW03"],
    model: "GLSK3ZB-1713",
    vendor: "Hej",
    description: "Goqual 3 gang Switch",

    extend: [
        device_endpoints(#{ endpoints: [["top", 1], ["center", 2], ["bottom", 3]] }),
        on_off(#{ configure_reporting: false, endpoint_names: ["top", "center", "bottom"], power_on_behavior: false }),
    ],
});
