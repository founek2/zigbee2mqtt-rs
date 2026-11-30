// Bouffalolab RMC002 — US plug smart socket
// Port of the zigbee-herdsman-converters definition (src/devices/bouffalo_lab.ts, "RMC002").

device(#{
    zigbee_model: ["Bouffalolab"],
    model: "RMC002",
    vendor: "Bouffalolab",
    description: "US plug smart socket",

    extend: [
        on_off(),
        force_power_source("Mains (single phase)"),
    ],
});
