// Philips 9290024783 — Hue Filament White Ambiance A60/E27 Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024783").

device(#{
    zigbee_model: ["LTA007"],
    model: "9290024783",
    vendor: "Philips",
    description: "Hue Filament White Ambiance A60/E27 Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [222, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
