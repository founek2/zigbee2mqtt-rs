// DOMRAEM DOM-Z-105P_RGBW — LED controller 5 in 1
// Port of the zigbee-herdsman-converters definition (src/devices/domraem.ts, "DOM-Z-105P_RGBW").

device(#{
    fingerprint: [
        #{ model_id: "RGBW", manufacturer_name: "DOMRAEM" },
    ],
    model: "DOM-Z-105P_RGBW",
    vendor: "DOMRAEM",
    description: "LED controller 5 in 1",

    extend: [
        light(#{ color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
