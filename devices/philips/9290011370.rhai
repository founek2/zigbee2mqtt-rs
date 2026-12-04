// Philips 9290011370 — Hue white A60 bulb
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290011370").

device(#{
    zigbee_model: ["LWB006", "LWB010", "LWB014", "LWB019", "LWF001", "LWF002", "LWW001"],
    model: "9290011370",
    vendor: "Philips",
    description: "Hue white A60 bulb",
    white_label: [
        #{ vendor: "Philips", model: "9290011370A" },
        #{ vendor: "Philips", model: "9290011370B" },
        #{ vendor: "Philips", model: "9290011371" },
        #{ vendor: "Philips", model: "9290011371A" },
        #{ vendor: "Philips", model: "9290011371B" },
        #{ vendor: "Philips", model: "8718696449691" },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
