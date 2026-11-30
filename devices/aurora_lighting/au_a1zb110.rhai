// Aurora Lighting AU-A1ZB110 — AOne 1-10V in-line dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZB110").

device(#{
    zigbee_model: ["NPD3032"],
    model: "AU-A1ZB110",
    vendor: "Aurora Lighting",
    description: "AOne 1-10V in-line dimmer",

    extend: [
        identify(),
        light(#{ power_on_behavior: false }),
    ],
});
