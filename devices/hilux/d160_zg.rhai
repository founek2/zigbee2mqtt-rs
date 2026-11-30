// Hilux D160-ZG — Zigbee LED dimmer smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/hilux.ts, "D160-ZG").

device(#{
    fingerprint: [
        #{ model_id: "Dimmer-Switch-ZB3.0", manufacturer_name: "Hilux" },
    ],
    model: "D160-ZG",
    vendor: "Hilux",
    description: "Zigbee LED dimmer smart switch",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
