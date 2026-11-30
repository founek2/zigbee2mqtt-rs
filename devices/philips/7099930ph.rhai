// Philips 7099930PH — Hue Iris (Generation 2)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "7099930PH").

device(#{
    zigbee_model: ["LLC006", "7099930PH"],
    model: "7099930PH",
    vendor: "Philips",
    description: "Hue Iris (Generation 2)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
