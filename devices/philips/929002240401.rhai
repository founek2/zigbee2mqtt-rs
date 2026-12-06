// Philips 929002240401 — Hue smart plug - EU
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002240401").

device(#{
    zigbee_model: ["LOM001"],
    model: "929002240401",
    vendor: "Philips",
    description: "Hue smart plug - EU",
    ota: true,

    extend: [
        on_off(),
        custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107 }),
        identify(),
    ],
});
