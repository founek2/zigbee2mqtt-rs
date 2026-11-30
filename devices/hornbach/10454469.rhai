// HORNBACH 10454469 — FLAIR Viyu smart LED bulb CCT E27
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10454469").

device(#{
    zigbee_model: ["VIYU_A60_806_CCT_10454469"],
    model: "10454469",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart LED bulb CCT E27",

    extend: [
        light(#{ color_temp: #{ range: [220, 500] } }),
    ],
});
