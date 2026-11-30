// Philips 915005996701 — Hue white ambiance ceiling black Enrave M with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005996701").

device(#{
    zigbee_model: ["915005996701", "929003574301"],
    model: "915005996701",
    vendor: "Philips",
    description: "Hue white ambiance ceiling black Enrave M with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
