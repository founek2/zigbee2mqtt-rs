// Innr BY 178 T — Smart bulb tunable white B22
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "BY 178 T").

device(#{
    zigbee_model: ["BY 178 T"],
    model: "BY 178 T",
    vendor: "Innr",
    description: "Smart bulb tunable white B22",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
