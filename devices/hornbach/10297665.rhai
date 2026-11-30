// HORNBACH 10297665 — FLAIR Viyu smart LED bulb CCT E27 filament
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10297665").

device(#{
    zigbee_model: ["VIYU_A60_470_FI_D_CCT_10297665"],
    model: "10297665",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart LED bulb CCT E27 filament",

    extend: [
        light(#{ color_temp: #{ range: [250, 454] } }),
    ],
});
