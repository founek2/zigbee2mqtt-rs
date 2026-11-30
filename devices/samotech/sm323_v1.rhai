// Samotech SM323_v1 — Zigbee dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/samotech.ts, "SM323_v1").

device(#{
    fingerprint: [
        #{ manufacturer_name: "Samotech", model_id: "Dimmer-Switch-ZB3.0" },
    ],
    model: "SM323_v1",
    vendor: "Samotech",
    description: "Zigbee dimmer switch",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
