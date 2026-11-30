// Custom devices (DiY) m5NanoC6 — DIY Zigbee light using M5NanoC6
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "m5NanoC6").

device(#{
    zigbee_model: ["ZBColorLightBulb"],
    model: "m5NanoC6",
    vendor: "Custom devices (DiY)",
    description: "DIY Zigbee light using M5NanoC6",

    extend: [
        light(#{ color: #{ modes: ["xy", "hs"] } }),
    ],
});
