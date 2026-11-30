// Paulmann 50049/500.63 — Smart Home Zigbee YourLED RGB Controller max. 60W / Smart Home Zigbee LED Reflektor 3,5W GU10 RGBW dimmbar
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "50049/500.63").

device(#{
    zigbee_model: ["RGBW light", "500.49", "RGBW_light"],
    model: "50049/500.63",
    vendor: "Paulmann",
    description: "Smart Home Zigbee YourLED RGB Controller max. 60W / Smart Home Zigbee LED Reflektor 3,5W GU10 RGBW dimmbar",

    extend: [
        light(#{ color_temp: #{  }, color: #{ modes: ["xy", "hs"], apply_red_fix: true } }),
    ],
});
