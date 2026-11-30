// DOMRAEM DOM-Z-105P_RGB — LED controller 5 in 1
// Port of the zigbee-herdsman-converters definition (src/devices/domraem.ts, "DOM-Z-105P_RGB").

device(#{
    fingerprint: [
        #{ model_id: "RGB", manufacturer_name: "DOMRAEM" },
    ],
    model: "DOM-Z-105P_RGB",
    vendor: "DOMRAEM",
    description: "LED controller 5 in 1",

    extend: [
        light(#{ color: #{ modes: ["hs"], enhanced_hue: false } }),
    ],
});
