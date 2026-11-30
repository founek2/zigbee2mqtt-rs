// Philips 929003053401 — Hue Flourish white and color ambiance table light with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003053401").

device(#{
    zigbee_model: ["929003053401"],
    model: "929003053401",
    vendor: "Philips",
    description: "Hue Flourish white and color ambiance table light with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
