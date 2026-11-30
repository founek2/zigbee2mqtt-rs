// Philips 442296118491 — Hue Secure Camera Floodlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "442296118491").

device(#{
    zigbee_model: ["442296118491"],
    model: "442296118491",
    vendor: "Philips",
    description: "Hue Secure Camera Floodlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
