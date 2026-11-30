// Leviton DG15S-1BW — Decora smart Zigbee 3.0 certified 15A switch
// Port of the zigbee-herdsman-converters definition (src/devices/leviton.ts, "DG15S-1BW").

device(#{
    zigbee_model: ["DG15S"],
    model: "DG15S-1BW",
    vendor: "Leviton",
    description: "Decora smart Zigbee 3.0 certified 15A switch",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
