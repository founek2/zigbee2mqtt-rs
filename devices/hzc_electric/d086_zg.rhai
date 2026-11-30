// HZC Electric D086-ZG — Zigbee dual dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/hzc_electric.ts, "D086-ZG").

device(#{
    zigbee_model: ["DimmerSwitch-2Gang-ZB3.0"],
    model: "D086-ZG",
    vendor: "HZC Electric",
    description: "Zigbee dual dimmer",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        light(#{ endpoint_names: ["l1", "l2"], configure_reporting: true }),
    ],
});
