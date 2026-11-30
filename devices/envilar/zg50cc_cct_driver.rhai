// Envilar ZG50CC-CCT-DRIVER — Zigbee CCT LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/envilar.ts, "ZG50CC-CCT-DRIVER").

device(#{
    zigbee_model: ["ZG50CC-CCT-DRIVER", "HK-CCT"],
    model: "ZG50CC-CCT-DRIVER",
    vendor: "Envilar",
    description: "Zigbee CCT LED driver",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] } }),
    ],
});
