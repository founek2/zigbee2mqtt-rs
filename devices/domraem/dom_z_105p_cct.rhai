// DOMRAEM DOM-Z-105P_CCT — LED controller 5 in 1
// Port of the zigbee-herdsman-converters definition (src/devices/domraem.ts, "DOM-Z-105P_CCT").

device(#{
    fingerprint: [
        #{ model_id: "CCT", manufacturer_name: "DOMRAEM" },
    ],
    model: "DOM-Z-105P_CCT",
    vendor: "DOMRAEM",
    description: "LED controller 5 in 1",

    extend: [
        light(#{ color_temp: #{ range: [158, 495] } }),
    ],
});
