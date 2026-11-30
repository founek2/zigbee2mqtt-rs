// KlikAanKlikUit ZCC-250 — Zigbee socket dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/klikaanklikuit.ts, "ZCC-250").

device(#{
    zigbee_model: ["Socket Dimmer"],
    model: "ZCC-250",
    vendor: "KlikAanKlikUit",
    description: "Zigbee socket dimmer",

    extend: [
        light(),
    ],
});
