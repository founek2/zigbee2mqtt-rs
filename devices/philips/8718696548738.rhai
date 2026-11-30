// Philips 8718696548738 — Hue white ambiance E26/E27
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696548738").

device(#{
    zigbee_model: ["LTW010", "LTW001", "LTW004"],
    model: "8718696548738",
    vendor: "Philips",
    description: "Hue white ambiance E26/E27",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
