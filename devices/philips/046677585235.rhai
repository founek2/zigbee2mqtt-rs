// Philips 046677585235 — Hue Dymera indoor and outdoor wall light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "046677585235").

device(#{
    zigbee_model: ["LCW004", "LCW005"],
    model: "046677585235",
    vendor: "Philips",
    description: "Hue Dymera indoor and outdoor wall light",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["top", 11], ["bottom", 12]] }),
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, endpoint_names: ["top", "bottom"], effect: false, hue_effect: true }),
        identify(#{ endpoint_names: ["top", "bottom"] }),
    ],
});
