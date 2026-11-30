// STREDA BN1-C-03/PW — Ceiling outlet
// Port of the zigbee-herdsman-converters definition (src/devices/streda.ts, "BN1-C-03/PW").

device(#{
    zigbee_model: ["BN1-C-03/PW", "HN1-CW-4-03/PW"],
    model: "BN1-C-03/PW",
    vendor: "STREDA",
    description: "Ceiling outlet",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["led", 2], ["outlet", 3], ["led_2", 4]] }),
        on_off(#{ endpoint_names: ["outlet"], power_on_behavior: false }),
        light(#{ endpoint_names: ["led", "led_2"], color: #{ modes: ["hs"] } }),
    ],
});
