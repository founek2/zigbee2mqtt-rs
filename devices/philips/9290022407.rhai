// Philips 9290022407 — Hue smart plug bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022407").

device(#{
    zigbee_model: ["LOM002", "LOM004", "LOM010"],
    model: "9290022407",
    vendor: "Philips",
    description: "Hue smart plug bluetooth",
    ota: true,

    extend: [
        on_off(),
        custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107 }),
        identify(),
    ],
});
