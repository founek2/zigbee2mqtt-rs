// Scan Products 12501 — Zigbee push dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/scanproducts.ts, "12501").

device(#{
    zigbee_model: ["12501"],
    model: "12501",
    vendor: "Scan Products",
    description: "Zigbee push dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
