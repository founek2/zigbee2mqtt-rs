// Shenzhen Homa HLD503-Z-CT — Smart LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/shenzhen_homa.ts, "HLD503-Z-CT").

device(#{
    zigbee_model: ["HOMA1009", "050", "HOMA1022"],
    model: "HLD503-Z-CT",
    vendor: "Shenzhen Homa",
    description: "Smart LED driver",

    extend: [
        light(#{ color_temp: #{ range: [150, 500] } }),
    ],
});
