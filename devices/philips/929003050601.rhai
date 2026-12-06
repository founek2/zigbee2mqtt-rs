// Philips 929003050601 — Hue smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003050601").

device(#{
    zigbee_model: ["LOM007"],
    model: "929003050601",
    vendor: "Philips",
    description: "Hue smart plug",
    ota: true,

    extend: [
        on_off(),
        custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107 }),
        identify(),
    ],
});
