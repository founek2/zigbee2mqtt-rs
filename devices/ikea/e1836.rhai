// IKEA E1836 — ASKVADER on/off switch
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E1836").

device(#{
    zigbee_model: ["ASKVADER on/off switch"],
    model: "E1836",
    vendor: "IKEA",
    description: "ASKVADER on/off switch",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        on_off(),
        identify(),
    ],
});
