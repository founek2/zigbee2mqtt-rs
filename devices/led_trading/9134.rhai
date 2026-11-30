// LED-Trading 9134 — Powerstrip with 4 sockets and USB
// Port of the zigbee-herdsman-converters definition (src/devices/led_trading.ts, "9134").

device(#{
    zigbee_model: ["HK-LN-SOCKET-A", "HK-LN-SOCKET-EU-5"],
    model: "9134",
    vendor: "LED-Trading",
    description: "Powerstrip with 4 sockets and USB",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4], ["l5", 5]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3", "l4", "l5"] }),
    ],
});
