// DOMRAEM DOM-Z-105P_DIMMER — LED controller 5 in 1
// Port of the zigbee-herdsman-converters definition (src/devices/domraem.ts, "DOM-Z-105P_DIMMER").

device(#{
    fingerprint: [
        #{ model_id: "DIMMER", manufacturer_name: "DOMRAEM" },
    ],
    model: "DOM-Z-105P_DIMMER",
    vendor: "DOMRAEM",
    description: "LED controller 5 in 1",

    extend: [
        light(),
    ],
});
