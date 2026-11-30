// HORNBACH 10011723 — FLAIR Viyu smart LED bulb CCT E27
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10011723").

device(#{
    zigbee_model: ["VIYU-A60-806-CCT-10011723"],
    model: "10011723",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart LED bulb CCT E27",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
