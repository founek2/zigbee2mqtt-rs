// Philips 929003055801 — Hue white ambiance bathroom ceiling light Adore with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003055801").

device(#{
    zigbee_model: ["929003055801", "929004611401", "929004611501_01", "929004611501_02", "929004611501_03"],
    model: "929003055801",
    vendor: "Philips",
    description: "Hue white ambiance bathroom ceiling light Adore with Bluetooth",
    white_label: [
        #{ vendor: "Philips", model: "929004611401", fingerprint: [#{ model_id: "929004611401" }] },
        #{ vendor: "Philips", model: "929004611501", fingerprint: [#{ model_id: "929004611501_01" }, #{ model_id: "929004611501_02" }, #{ model_id: "929004611501_03" }] },
    ],
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
