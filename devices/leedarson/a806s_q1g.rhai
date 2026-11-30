// Leedarson A806S-Q1G — LED E27 color
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "A806S-Q1G").

device(#{
    zigbee_model: ["LED_E27_ORD"],
    model: "A806S-Q1G",
    vendor: "Leedarson",
    description: "LED E27 color",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
