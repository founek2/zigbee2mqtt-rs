// Philips 9290024426 — Hue smart plug - CH
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024426").

device(#{
    zigbee_model: ["LOM006"],
    model: "9290024426",
    vendor: "Philips",
    description: "Hue smart plug - CH",
    ota: true,

    extend: [
        on_off(),
        custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107 }),
        identify(),
    ],
});
