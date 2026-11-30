// Philips 9290022267A — Hue white ambiance E27 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022267A").

device(#{
    zigbee_model: ["LTA008"],
    model: "9290022267A",
    vendor: "Philips",
    description: "Hue white ambiance E27 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 434] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
