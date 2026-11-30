// KlikAanKlikUit ZCC-3500 — Zigbee socket switch
// Port of the zigbee-herdsman-converters definition (src/devices/klikaanklikuit.ts, "ZCC-3500").

device(#{
    zigbee_model: ["Socket Switch"],
    model: "ZCC-3500",
    vendor: "KlikAanKlikUit",
    description: "Zigbee socket switch",

    extend: [
        on_off(),
    ],
});
