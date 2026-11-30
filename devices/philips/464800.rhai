// Philips 464800 — Hue white ambiance BR30 flood light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "464800").

device(#{
    zigbee_model: ["LTW011", "LTB002"],
    model: "464800",
    vendor: "Philips",
    description: "Hue white ambiance BR30 flood light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
