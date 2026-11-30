// Philips 7602031P7 — Hue Go with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "7602031P7").

device(#{
    zigbee_model: ["LCT026", "7602031P7", "7602031U7", "7602031PU", "7602031J6", "915005822501", "915005822001"],
    model: "7602031P7",
    vendor: "Philips",
    description: "Hue Go with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
