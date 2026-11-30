// HORNBACH 10454468 — FLAIR Viyu smart LED bulb CCT E27
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10454468").

device(#{
    zigbee_model: ["VIYU_C35_470_CCT_10454468"],
    model: "10454468",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart LED bulb CCT E27",

    extend: [
        light(#{ color_temp: #{ range: [200, 454] } }),
    ],
});
