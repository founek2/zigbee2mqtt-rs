// HORNBACH 10011725 — FLAIR Viyu smart LED bulb RGB E27
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10011725").

device(#{
    zigbee_model: ["VIYU-A60-806-RGBW-10011725"],
    model: "10011725",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart LED bulb RGB E27",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
