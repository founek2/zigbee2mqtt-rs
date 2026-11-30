// Schwaiger HAL500 — LED bulb GU10 350 lumen, dimmable, color, white 2700-6500K
// Port of the zigbee-herdsman-converters definition (src/devices/schwaiger.ts, "HAL500").

device(#{
    fingerprint: [
        #{ model_id: "ZBT-CCTLight-GU100904", manufacturer_name: "LDS" },
    ],
    model: "HAL500",
    vendor: "Schwaiger",
    description: "LED bulb GU10 350 lumen, dimmable, color, white 2700-6500K",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
