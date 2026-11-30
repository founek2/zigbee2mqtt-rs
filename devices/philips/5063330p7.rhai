// Philips 5063330P7 — Hue Bluetooth white & color ambiance spot Fugato black (3 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5063330P7").

device(#{
    zigbee_model: ["5063330P7"],
    model: "5063330P7",
    vendor: "Philips",
    description: "Hue Bluetooth white & color ambiance spot Fugato black (3 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
