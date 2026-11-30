// DOMRAEM DOM-Z-105P_RGBCCT — LED controller 5 in 1
// Port of the zigbee-herdsman-converters definition (src/devices/domraem.ts, "DOM-Z-105P_RGBCCT").

device(#{
    fingerprint: [
        #{ model_id: "RGBWC", manufacturer_name: "DOMRAEM" },
    ],
    model: "DOM-Z-105P_RGBCCT",
    vendor: "DOMRAEM",
    description: "LED controller 5 in 1",

    extend: [
        light(#{ color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
