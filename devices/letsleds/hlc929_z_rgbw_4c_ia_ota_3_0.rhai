// Letsleds HLC929-Z-RGBW-4C-IA-OTA-3.0 — RGBW down light (color temp is inverted)
// Port of the zigbee-herdsman-converters definition (src/devices/letsled.ts, "HLC929-Z-RGBW-4C-IA-OTA-3.0").

device(#{
    fingerprint: [
        #{ model_id: "RGBW Down Light", manufacturer_name: "Letsleds China" },
    ],
    model: "HLC929-Z-RGBW-4C-IA-OTA-3.0",
    vendor: "Letsleds",
    description: "RGBW down light (color temp is inverted)",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true }),
    ],
});
