// Savolar SAV-DL6IN-24V-12W — Zigbee 12W Downlight RGB+CCT with external antenna design
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "SAV-DL6IN-24V-12W").

device(#{
    zigbee_model: ["SAV-DL6IN-24V-12W"],
    model: "SAV-DL6IN-24V-12W",
    vendor: "Savolar",
    description: "Zigbee 12W Downlight RGB+CCT with external antenna design",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: true, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
