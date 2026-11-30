// Aurora Lighting AU-A1ZBMPRO1ZX — AOne MPROZX fixed IP65 fire rated smart tuneable LED downlight
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZBMPRO1ZX").

device(#{
    zigbee_model: ["TWMPROZXBulb50AU"],
    model: "AU-A1ZBMPRO1ZX",
    vendor: "Aurora Lighting",
    description: "AOne MPROZX fixed IP65 fire rated smart tuneable LED downlight",

    extend: [
        light(#{ color_temp: #{ range: [200, 455] }, power_on_behavior: false }),
    ],
});
