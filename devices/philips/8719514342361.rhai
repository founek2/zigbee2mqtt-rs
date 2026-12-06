// Philips 8719514342361 — Hue smart plug - AU
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514342361").

device(#{
    zigbee_model: ["LOM011"],
    model: "8719514342361",
    vendor: "Philips",
    description: "Hue smart plug - AU",
    ota: true,

    extend: [
        on_off(),
        custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107 }),
        identify(),
    ],
});
