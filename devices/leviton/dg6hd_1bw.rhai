// Leviton DG6HD-1BW — Zigbee in-wall smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/leviton.ts, "DG6HD-1BW").

device(#{
    zigbee_model: ["DG6HD"],
    model: "DG6HD-1BW",
    vendor: "Leviton",
    description: "Zigbee in-wall smart dimmer",

    extend: [
        light(#{ effect: false, configure_reporting: true }),
    ],
});
