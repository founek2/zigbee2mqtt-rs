// Philips 4034030P6 — Hue Fair with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4034030P6").

device(#{
    zigbee_model: ["4034030P6"],
    model: "4034030P6",
    vendor: "Philips",
    description: "Hue Fair with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
