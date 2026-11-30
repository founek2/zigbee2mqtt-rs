// Innr RCL 240 T — Smart round ceiling lamp comfort
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RCL 240 T").

device(#{
    zigbee_model: ["RCL 240 T"],
    model: "RCL 240 T",
    vendor: "Innr",
    description: "Smart round ceiling lamp comfort",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [200, 454] }, turns_off_at_brightness_1: true }),
    ],
});
