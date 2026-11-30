// Aurora Lighting AU-A1VGSZ5E/19 — AOne 4W smart dimmable Vintage GLS lamp 1900K
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1VGSZ5E/19").

device(#{
    zigbee_model: ["FWA60Bulb50AU"],
    model: "AU-A1VGSZ5E/19",
    vendor: "Aurora Lighting",
    description: "AOne 4W smart dimmable Vintage GLS lamp 1900K",

    extend: [
        light(#{ effect: false }),
    ],
});
