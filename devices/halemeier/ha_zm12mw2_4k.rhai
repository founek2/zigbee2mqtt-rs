// Halemeier HA-ZM12mw2-4K — 4-channel WS LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/halemeier.ts, "HA-ZM12mw2-4K").

device(#{
    zigbee_model: ["HA-ZM12mw2-4K"],
    model: "HA-ZM12mw2-4K",
    vendor: "Halemeier",
    description: "4-channel WS LED driver",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] }, endpoint_names: ["l1", "l2", "l3", "l4"] }),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]] }),
    ],
});
