// STREDA SN2-E-03/PW — Spotlight dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/streda.ts, "SN2-E-03/PW").

device(#{
    zigbee_model: ["SN2-E-03/PW"],
    model: "SN2-E-03/PW",
    vendor: "STREDA",
    description: "Spotlight dimmer",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["led", 2], ["dimmer", 3], ["led_2", 4]] }),
        light(#{ endpoint_names: ["dimmer"], power_on_behavior: false, level_config: #{} }),
        light(#{ endpoint_names: ["led", "led_2"], color: #{ modes: ["hs"] } }),
    ],
});
