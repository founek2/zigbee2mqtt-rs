// Sunricher HK-ZD-CCT-A — 50W Zigbee CCT LED driver (constant current)
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "HK-ZD-CCT-A").

device(#{
    zigbee_model: ["HK-ZD-CCT-A"],
    model: "HK-ZD-CCT-A",
    vendor: "Sunricher",
    description: "50W Zigbee CCT LED driver (constant current)",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] }, configure_reporting: true }),
    ],
});
