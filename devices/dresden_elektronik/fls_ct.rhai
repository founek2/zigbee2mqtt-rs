// Dresden Elektronik FLS-CT — Zigbee Light Link wireless electronic ballast color temperature
// Port of the zigbee-herdsman-converters definition (src/devices/dresden_elektronik.ts, "FLS-CT").

device(#{
    zigbee_model: ["FLS-CT"],
    model: "FLS-CT",
    vendor: "Dresden Elektronik",
    description: "Zigbee Light Link wireless electronic ballast color temperature",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 500] } }),
    ],
});
