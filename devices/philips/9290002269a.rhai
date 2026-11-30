// Philips 9290002269A — Philips Hue A60 bulb with on/off control
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290002269A").

device(#{
    zigbee_model: ["LWF005"],
    model: "9290002269A",
    vendor: "Philips",
    description: "Philips Hue A60 bulb with on/off control",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
