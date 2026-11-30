// Iluminize 511.000 — Zigbee 3.0 universal LED-controller, 5 channel, RGBCCT LED
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.000").

device(#{
    zigbee_model: ["HK-ZD-RGBCCT-A", "511.000"],
    model: "511.000",
    vendor: "Iluminize",
    description: "Zigbee 3.0 universal LED-controller, 5 channel, RGBCCT LED",
    white_label: [
        #{ vendor: "Sunricher", model: "HK-ZD-RGBCCT-A" },
    ],

    extend: [
        light(#{ color_temp: #{  }, color: true, configure_reporting: true }),
    ],
});
