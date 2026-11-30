// ADEO WSD005 — ENKI LEXMAN motor for roller shutler
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "WSD005").

device(#{
    zigbee_model: ["WSD005"],
    model: "WSD005",
    vendor: "ADEO",
    description: "ENKI LEXMAN motor for roller shutler",

    extend: [
        window_covering(#{ controls: ["lift"] }),
    ],
});
