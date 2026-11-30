// Enkin ZDM150 — 150W Dimmer module
// Port of the zigbee-herdsman-converters definition (src/devices/enkin.ts, "ZDM150").

device(#{
    zigbee_model: ["ZDM150"],
    model: "ZDM150",
    vendor: "Enkin",
    description: "150W Dimmer module",

    extend: [
        light(#{ power_on_behavior: false, effect: false, configure_reporting: true }),
        force_power_source("Mains (single phase)"),
    ],
});
