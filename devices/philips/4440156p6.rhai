// Philips 4440156P6 — Hue Wellner white ambiance E27 806lm with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4440156P6").

device(#{
    zigbee_model: ["4440156P6"],
    model: "4440156P6",
    vendor: "Philips",
    description: "Hue Wellner white ambiance E27 806lm with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
