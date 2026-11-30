// EcoSmart D1821 — A19 RGB bulb
// Port of the zigbee-herdsman-converters definition (src/devices/ecosmart.ts, "D1821").

device(#{
    zigbee_model: ["zhaRGBW"],
    model: "D1821",
    vendor: "EcoSmart",
    description: "A19 RGB bulb",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
