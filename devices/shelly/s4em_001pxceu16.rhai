// Shelly S4EM-001PXCEU16 — EM Mini Gen4
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// Wi-Fi setup over Shelly's custom cluster on endpoint 239 (profile 0xC001) is native.

device(#{
    zigbee_model: ["EM Mini"],
    model: "S4EM-001PXCEU16",
    vendor: "Shelly",
    description: "EM Mini Gen4",
    extend: [
        electricity_meter(#{ produced_energy: true, ac_frequency: true }),
        shelly::custom_clusters(),
        shelly::wifi_setup(),
        force_power_source("Mains (single phase)"),
        identify(),
    ],
});
