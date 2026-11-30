// Gledopto GL-B-003P — Zigbee 7W E26/E27 Bulb RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-B-003P").

device(#{
    zigbee_model: ["GL-B-003P"],
    model: "GL-B-003P",
    vendor: "Gledopto",
    description: "Zigbee 7W E26/E27 Bulb RGB+CCT (pro)",

    extend: [
        gledopto_light(#{ power_on_behavior: true, color_temp: #{ range: [155, 495] }, turns_off_at_brightness_1: true }),
    ],
});
