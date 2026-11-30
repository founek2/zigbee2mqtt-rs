// Sunricher ZG192910-4 — Zigbee LED-controller
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "ZG192910-4").

device(#{
    zigbee_model: ["CCT Lighting"],
    model: "ZG192910-4",
    vendor: "Sunricher",
    description: "Zigbee LED-controller",

    extend: [
        light(#{ color_temp: #{  }, configure_reporting: true }),
    ],
});
