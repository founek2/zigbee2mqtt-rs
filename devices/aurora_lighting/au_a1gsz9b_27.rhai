// Aurora Lighting AU-A1GSZ9B/27 — AOne 9W smart GLS B22
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1GSZ9B/27").

device(#{
    zigbee_model: ["FWBulb51AU"],
    model: "AU-A1GSZ9B/27",
    vendor: "Aurora Lighting",
    description: "AOne 9W smart GLS B22",

    extend: [
        light(),
    ],
});
