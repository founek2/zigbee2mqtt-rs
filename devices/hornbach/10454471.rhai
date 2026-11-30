// HORNBACH 10454471 — FLAIR Viyu smart LED bulb RGBW E27
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10454471").

device(#{
    zigbee_model: ["VIYU_A60_806_RGBW_10454471"],
    model: "10454471",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart LED bulb RGBW E27",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
