// ROBB ROB_200-061-0 — 50W Zigbee CCT LED driver (constant current)
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-061-0").

device(#{
    zigbee_model: ["ROB_200-061-0"],
    model: "ROB_200-061-0",
    vendor: "ROBB",
    description: "50W Zigbee CCT LED driver (constant current)",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] } }),
    ],
});
