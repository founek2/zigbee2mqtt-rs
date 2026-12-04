// eWeLink ZB-SW02 — Smart light switch/2 gang relay
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "ZB-SW02").

device(#{
    zigbee_model: ["ZB-SW02", "E220-KR2N0Z0-HA", "SWITCH-ZR03-2"],
    model: "ZB-SW02",
    vendor: "eWeLink",
    description: "Smart light switch/2 gang relay",

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        on_off(#{ endpoint_names: ["left", "right"], configure_reporting: false }),
        skip_default_response(),
    ],
});
