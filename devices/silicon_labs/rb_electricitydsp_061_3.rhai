// Silicon Labs RB-ElectricityDsp-061-3 — Electricity meter
// Port of the zigbee-herdsman-converters definition (src/devices/silicon_labs.ts, "RB-ElectricityDsp-061-3").

device(#{
    zigbee_model: ["RB-ElectricityDsp-061-3"],
    model: "RB-ElectricityDsp-061-3",
    vendor: "Silicon Labs",
    description: "Electricity meter",

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(),
    ],
});
