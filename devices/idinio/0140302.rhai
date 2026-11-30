// Idinio 0140302 — Zigbee LED foot dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/idinio.ts, "0140302").

device(#{
    fingerprint: [
        #{ model_id: "Dimmer-Switch-ZB3.0", manufacturer_name: "idinio" },
    ],
    model: "0140302",
    vendor: "Idinio",
    description: "Zigbee LED foot dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
