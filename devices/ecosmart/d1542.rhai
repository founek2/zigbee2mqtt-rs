// EcoSmart D1542 — GU10 adjustable white bulb
// Port of the zigbee-herdsman-converters definition (src/devices/ecosmart.ts, "D1542").

device(#{
    zigbee_model: ["zhaTunW"],
    model: "D1542",
    vendor: "EcoSmart",
    description: "GU10 adjustable white bulb",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
