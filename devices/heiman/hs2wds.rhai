// Heiman HS2WDS — LED 9W CCT E27
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2WDS").

device(#{
    zigbee_model: ["TemperLight"],
    model: "HS2WDS",
    vendor: "Heiman",
    description: "LED 9W CCT E27",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
