// Philips 929004295101 — Hue Essential Flex lightstrip (5m)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004295101").

device(#{
    zigbee_model: ["929004295101"],
    model: "929004295101",
    vendor: "Philips",
    description: "Hue Essential Flex lightstrip (5m)",
    ota: true,

    extend: [
        identify(),
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 447] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
    ],
});
