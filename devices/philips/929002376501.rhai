// Philips 929002376501 — Hue Bloom Gen4 with Bluetooth (White) - US
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002376501").

device(#{
    zigbee_model: ["929002376501"],
    model: "929002376501",
    vendor: "Philips",
    description: "Hue Bloom Gen4 with Bluetooth (White) - US",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
