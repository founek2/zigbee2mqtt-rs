// Custom devices (DiY) DNCKATSD001 — DNCKAT single key wired wall dimmable light switch
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "DNCKATSD001").

device(#{
    zigbee_model: ["DNCKAT_D001"],
    model: "DNCKATSD001",
    vendor: "Custom devices (DiY)",
    description: "DNCKAT single key wired wall dimmable light switch",

    extend: [
        light(),
    ],
});
