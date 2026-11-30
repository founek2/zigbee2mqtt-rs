// STREDA DF3-11R-03/PW — Outlet
// Port of the zigbee-herdsman-converters definition (src/devices/streda.ts, "DF3-11R-03/PW").

device(#{
    zigbee_model: ["DF3-11R-03/PW"],
    model: "DF3-11R-03/PW",
    vendor: "STREDA",
    description: "Outlet",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["led", 2], ["led_2", 4]] }),
        light(#{ endpoint_names: ["led", "led_2"], color: #{ modes: ["hs"] } }),
    ],
});
