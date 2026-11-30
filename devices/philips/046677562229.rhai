// Philips 046677562229 — Hue White PAR20 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "046677562229").

device(#{
    zigbee_model: ["LWS002"],
    model: "046677562229",
    vendor: "Philips",
    description: "Hue White PAR20 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
