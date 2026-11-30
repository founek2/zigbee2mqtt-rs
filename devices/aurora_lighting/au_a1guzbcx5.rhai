// Aurora Lighting AU-A1GUZBCX5 — AOne 5.4W smart tuneable GU10 lamp
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1GUZBCX5").

device(#{
    zigbee_model: ["TWGU10Bulb50AU"],
    model: "AU-A1GUZBCX5",
    vendor: "Aurora Lighting",
    description: "AOne 5.4W smart tuneable GU10 lamp",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
