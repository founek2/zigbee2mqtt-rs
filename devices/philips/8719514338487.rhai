// Philips 8719514338487 — Hue white ambiance Pillar spotlight with Bluetooth (white) + dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514338487").

device(#{
    zigbee_model: ["929003046701"],
    model: "8719514338487",
    vendor: "Philips",
    description: "Hue white ambiance Pillar spotlight with Bluetooth (white) + dimmer switch",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
