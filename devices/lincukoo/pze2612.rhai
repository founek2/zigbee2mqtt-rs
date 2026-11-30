// Lincukoo PZE2612 — Outdoor Smart Plug
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "PZE2612").

device(#{
    zigbee_model: ["CK-BL702-MSW-01(7011)"],
    model: "PZE2612",
    vendor: "Lincukoo",
    description: "Outdoor Smart Plug",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["1", "2"] }),
    ],
});
