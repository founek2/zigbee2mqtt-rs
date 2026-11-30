// LDS ZBT-RGBWLight-A0000 — Ynoa smart LED E27
// Port of the zigbee-herdsman-converters definition (src/devices/lds.ts, "ZBT-RGBWLight-A0000").

device(#{
    zigbee_model: ["ZBT-RGBWLight-A0000"],
    model: "ZBT-RGBWLight-A0000",
    vendor: "LDS",
    description: "Ynoa smart LED E27",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
