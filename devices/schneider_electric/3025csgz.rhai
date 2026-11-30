// Schneider Electric 3025CSGZ — Dual connected smart socket
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "3025CSGZ").

device(#{
    zigbee_model: ["CH/Socket/2"],
    model: "3025CSGZ",
    vendor: "Schneider Electric",
    description: "Dual connected smart socket",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
    ],
});
