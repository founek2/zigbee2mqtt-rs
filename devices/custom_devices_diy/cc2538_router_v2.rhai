// Custom devices (DiY) CC2538.ROUTER.V2 — MODKAM stick CC2538 router with temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "CC2538.ROUTER.V2").

device(#{
    zigbee_model: ["cc2538.router.v2"],
    model: "CC2538.ROUTER.V2",
    vendor: "Custom devices (DiY)",
    description: "MODKAM stick CC2538 router with temperature sensor",

    exposes: [
        e::device_temperature(),
    ],

    from_zigbee: [fz::device_temperature()],
});
