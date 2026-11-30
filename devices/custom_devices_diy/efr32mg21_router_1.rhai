// Custom devices (DiY) EFR32MG21.Router.1 — EFR32MG21 Zigbee bridge router
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "EFR32MG21.Router.1").

device(#{
    zigbee_model: ["UT-01"],
    model: "EFR32MG21.Router.1",
    vendor: "Custom devices (DiY)",
    description: "EFR32MG21 Zigbee bridge router",

    extend: [
        force_power_source("Mains (single phase)"),
    ],
});
