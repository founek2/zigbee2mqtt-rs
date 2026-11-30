// Philips 9290038548H — Hue white ambiance A60 810lm with Bluetooth E27
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290038548H").

device(#{
    zigbee_model: ["LTA014"],
    model: "9290038548H",
    vendor: "Philips",
    description: "Hue white ambiance A60 810lm with Bluetooth E27",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
