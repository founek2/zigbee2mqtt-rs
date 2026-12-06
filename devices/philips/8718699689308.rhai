// Philips 8718699689308 — Hue smart plug - UK
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718699689308").

device(#{
    zigbee_model: ["LOM003", "LOM009"],
    model: "8718699689308",
    vendor: "Philips",
    description: "Hue smart plug - UK",
    ota: true,

    extend: [
        on_off(),
        custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107 }),
        identify(),
    ],
});
