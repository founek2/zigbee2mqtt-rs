// Philips 929004296901 — Hue wired dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004296901").

device(#{
    zigbee_model: ["LWM007"],
    model: "929004296901",
    vendor: "Philips",
    description: "Hue wired dimmer switch",
    ota: true,
    endpoints: #{ "default": 11 },

    extend: [
        identify(),
        philips_light(#{ turns_off_at_brightness1: true, configure_reporting: true, effect: false, hue_effect: true }),
    ],
});
