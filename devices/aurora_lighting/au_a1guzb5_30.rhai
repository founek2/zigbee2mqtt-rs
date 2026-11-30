// Aurora Lighting AU-A1GUZB5/30 — AOne 4.8W smart dimmable GU10 lamp 3000K
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1GUZB5/30").

device(#{
    zigbee_model: ["FWGU10Bulb50AU", "FWGU10Bulb01UK"],
    model: "AU-A1GUZB5/30",
    vendor: "Aurora Lighting",
    description: "AOne 4.8W smart dimmable GU10 lamp 3000K",

    extend: [
        light(),
    ],
});
