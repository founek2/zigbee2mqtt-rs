// Aurora Lighting AU-A1GSZ9CX — AOne GLS lamp 9w tunable dimmable 2200-5000K
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1GSZ9CX").

device(#{
    zigbee_model: ["TWBulb51AU"],
    model: "AU-A1GSZ9CX",
    vendor: "Aurora Lighting",
    description: "AOne GLS lamp 9w tunable dimmable 2200-5000K",

    extend: [
        light(#{ color_temp: #{ range: [200, 454] } }),
    ],
});
