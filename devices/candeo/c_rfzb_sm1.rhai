// Candeo C-RFZB-SM1 — Zigbee & RF Switch Module
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-RFZB-SM1").

device(#{
    fingerprint: [
        #{ model_id: "C-RFZB-SM1" },
    ],
    model: "C-RFZB-SM1",
    vendor: "Candeo",
    description: "Zigbee & RF Switch Module",

    extend: [
        on_off(#{ power_on_behavior: true }),
    ],
});
