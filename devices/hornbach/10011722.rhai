// HORNBACH 10011722 — FLAIR Viyu smart LED candle CCT E14
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10011722").

device(#{
    zigbee_model: ["VIYU-C35-470-CCT-10011722"],
    model: "10011722",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart LED candle CCT E14",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
