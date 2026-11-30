// Quotra B07JHL6DRV — RGB WW LED strip
// Port of the zigbee-herdsman-converters definition (src/devices/quotra.ts, "B07JHL6DRV").

device(#{
    zigbee_model: ["QV-RGBCCT"],
    model: "B07JHL6DRV",
    vendor: "Quotra",
    description: "RGB WW LED strip",

    extend: [
        light(#{ color_temp: #{ range: [150, 500] }, color: true, power_on_behavior: false }),
    ],
});
