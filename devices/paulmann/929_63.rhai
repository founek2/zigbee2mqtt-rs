// Paulmann 929.63 — SmartHome Zigbee LED-Modul Coin 1x6W Tunable White
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "929.63").

device(#{
    zigbee_model: ["H036-0006"],
    model: "929.63",
    vendor: "Paulmann",
    description: "SmartHome Zigbee LED-Modul Coin 1x6W Tunable White",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
