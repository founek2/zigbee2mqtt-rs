// Samotech SM325-ZG — Zigbee smart pull cord dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/samotech.ts, "SM325-ZG").

device(#{
    zigbee_model: ["SM325-ZG"],
    model: "SM325-ZG",
    vendor: "Samotech",
    description: "Zigbee smart pull cord dimmer switch",

    extend: [
        light(#{ configure_reporting: true, effect: false, power_on_behavior: false }),
    ],
});
