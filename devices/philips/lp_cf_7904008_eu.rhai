// Philips LP_CF_7904008_EU — MasterConnect LEDtube EM/mains T8
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "LP_CF_7904008_EU").

device(#{
    zigbee_model: ["LEDtube T8 5FT V2.0"],
    model: "LP_CF_7904008_EU",
    vendor: "Philips",
    description: "MasterConnect LEDtube EM/mains T8",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
