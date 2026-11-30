// Namron 3802968 — LED Filament Flex 5W CCT E27 Clear
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "3802968").

device(#{
    zigbee_model: ["3802968"],
    model: "3802968",
    vendor: "Namron",
    description: "LED Filament Flex 5W CCT E27 Clear",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, turns_off_at_brightness_1: true }),
    ],
});
