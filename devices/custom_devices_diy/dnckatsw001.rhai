// Custom devices (DiY) DNCKATSW001 — DNCKAT single key wired wall light switch
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "DNCKATSW001").

device(#{
    zigbee_model: ["DNCKAT_S001"],
    model: "DNCKATSW001",
    vendor: "Custom devices (DiY)",
    description: "DNCKAT single key wired wall light switch",

    extend: [
        on_off(),
    ],
});
