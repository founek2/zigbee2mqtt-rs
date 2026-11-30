// Hej GLSK3ZB-1711 — Goqual 1 gang Switch
// Port of the zigbee-herdsman-converters definition (src/devices/hej.ts, "GLSK3ZB-1711").

device(#{
    zigbee_model: ["HejSW01"],
    model: "GLSK3ZB-1711",
    vendor: "Hej",
    description: "Goqual 1 gang Switch",

    extend: [
        on_off(#{ configure_reporting: false, power_on_behavior: false }),
    ],
});
