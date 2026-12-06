// Philips 9290022408 — Hue smart plug - AU
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022408").

device(#{
    zigbee_model: ["LOM005"],
    model: "9290022408",
    vendor: "Philips",
    description: "Hue smart plug - AU",
    ota: true,

    extend: [
        on_off(),
        custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107 }),
        identify(),
    ],
});
