// Commercial Electric 53170161 — Matte White Recessed Retrofit Smart Led Downlight - 4 Inch
// Port of the zigbee-herdsman-converters definition (src/devices/commercial_electric.ts, "53170161").

device(#{
    zigbee_model: ["Zigbee CCT Downlight"],
    model: "53170161",
    vendor: "Commercial Electric",
    description: "Matte White Recessed Retrofit Smart Led Downlight - 4 Inch",

    extend: [
        light(#{ color_temp: #{  } }),
        force_power_source("Mains (single phase)"),
    ],
});
