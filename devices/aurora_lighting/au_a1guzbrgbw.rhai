// Aurora Lighting AU-A1GUZBRGBW — AOne 5.6w smart RGBW tuneable GU10 lamp
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1GUZBRGBW").

device(#{
    zigbee_model: ["RGBGU10Bulb50AU", "RGBGU10Bulb50AU2"],
    model: "AU-A1GUZBRGBW",
    vendor: "Aurora Lighting",
    description: "AOne 5.6w smart RGBW tuneable GU10 lamp",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
