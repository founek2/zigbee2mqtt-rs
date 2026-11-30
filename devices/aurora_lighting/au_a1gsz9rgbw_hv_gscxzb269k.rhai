// Aurora Lighting AU-A1GSZ9RGBW_HV-GSCXZB269K — AOne 9.5W smart RGBW GLS E27/B22
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1GSZ9RGBW_HV-GSCXZB269K").

device(#{
    zigbee_model: ["RGBBulb01UK", "RGBBulb02UK", "RGBBulb51AU"],
    model: "AU-A1GSZ9RGBW_HV-GSCXZB269K",
    vendor: "Aurora Lighting",
    description: "AOne 9.5W smart RGBW GLS E27/B22",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
