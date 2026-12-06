// IKEA E160x/E170x/E190x — TRADFRI control outlet
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E160x/E170x/E190x").

device(#{
    zigbee_model: ["TRADFRI control outlet"],
    model: "E160x/E170x/E190x",
    vendor: "IKEA",
    description: "TRADFRI control outlet",
    white_label: [
        #{ vendor: "IKEA", model: "E1603", description: "E1603 (Type - F)" },
        #{ vendor: "IKEA", model: "E1702/E1703", description: "E1702/E1703 (Type - E)" },
        #{ vendor: "IKEA", model: "E1704", description: "E1704 (Type - G)" },
        #{ vendor: "IKEA", model: "E1705", description: "E1705 (Type - L)" },
        #{ vendor: "IKEA", model: "E1706/E1707/E1708/E1709/E1710", description: "E1706/E1707/E1708/E1709/E1710 (Type - B)" },
        #{ vendor: "IKEA", model: "E1902", description: "E1902 (Type - J)" },
    ],
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        on_off(),
        identify(),
    ],
});
