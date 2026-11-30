// LivingWise LVS-ZB500D — Zigbee smart dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/livingwise.ts, "LVS-ZB500D").

device(#{
    zigbee_model: ["abb71ca5fe1846f185cfbda554046cce"],
    model: "LVS-ZB500D",
    vendor: "LivingWise",
    description: "Zigbee smart dimmer switch",

    extend: [
        light(),
    ],
});
