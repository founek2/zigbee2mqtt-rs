// Dresden Elektronik FLS-PP — Zigbee Light Link wireless electronic ballast
// Port of the zigbee-herdsman-converters definition (src/devices/dresden_elektronik.ts, "FLS-PP").

device(#{
    zigbee_model: ["FLS-PP3", "FLS-PP3\u0000", "FLS-PP3 White\u0000"],
    model: "FLS-PP",
    vendor: "Dresden Elektronik",
    description: "Zigbee Light Link wireless electronic ballast",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["rgb", 10], ["white", 11]] }),
        light(#{ color_temp: #{ range: [153, 500] }, color: true, endpoint_names: ["rgb", "white"] }),
    ],
});
