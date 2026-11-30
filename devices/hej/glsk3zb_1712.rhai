// Hej GLSK3ZB-1712 — Goqual 2 gang Switch
// Port of the zigbee-herdsman-converters definition (src/devices/hej.ts, "GLSK3ZB-1712").

device(#{
    zigbee_model: ["HejSW02"],
    model: "GLSK3ZB-1712",
    vendor: "Hej",
    description: "Goqual 2 gang Switch",

    extend: [
        device_endpoints(#{ endpoints: [["top", 1], ["bottom", 2]] }),
        on_off(#{ configure_reporting: false, endpoint_names: ["top", "bottom"], power_on_behavior: false }),
    ],
});
