// Dresden Elektronik FLS-H — Zigbee Light Link wireless electronic ballast
// Port of the zigbee-herdsman-converters definition (src/devices/dresden_elektronik.ts, "FLS-H").

device(#{
    zigbee_model: ["FLS-H3"],
    model: "FLS-H",
    vendor: "Dresden Elektronik",
    description: "Zigbee Light Link wireless electronic ballast",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 500] }, color: true }),
    ],
});
