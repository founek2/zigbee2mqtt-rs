// Light Solutions 3004482/3137308/3137309 — Zigbee dimmer for wire
// Port of the zigbee-herdsman-converters definition (src/devices/lightsolutions.ts, "3004482/3137308/3137309").

device(#{
    fingerprint: [
        #{ model_id: "Dimmer-Switch-ZB3.0", manufacturer_name: "Light Solutions" },
    ],
    model: "3004482/3137308/3137309",
    vendor: "Light Solutions",
    description: "Zigbee dimmer for wire",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
