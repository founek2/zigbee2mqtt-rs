// STREDA BN1-1-03/PW — Outlet
// Port of the zigbee-herdsman-converters definition (src/devices/streda.ts, "BN1-1-03/PW").

device(#{
    zigbee_model: ["BN1-1-03/PW"],
    model: "BN1-1-03/PW",
    vendor: "STREDA",
    description: "Outlet",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["led", 2]] }),
        light(#{ endpoint_names: ["led"], color: #{ modes: ["hs"] } }),
    ],
});
