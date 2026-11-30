// Philips 9290038550H — Hue white ambiance A67 1600lm with Bluetooth E27
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290038550H").

device(#{
    zigbee_model: ["LTA016"],
    model: "9290038550H",
    vendor: "Philips",
    description: "Hue white ambiance A67 1600lm with Bluetooth E27",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
