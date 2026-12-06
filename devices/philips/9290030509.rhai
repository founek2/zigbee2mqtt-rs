// Philips 9290030509 — Hue smart plug - EU
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290030509").

device(#{
    zigbee_model: ["LOM008"],
    model: "9290030509",
    vendor: "Philips",
    description: "Hue smart plug - EU",
    ota: true,

    extend: [
        on_off(),
        custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107 }),
        identify(),
    ],
});
