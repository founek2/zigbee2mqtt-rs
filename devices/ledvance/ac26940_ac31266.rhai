// LEDVANCE AC26940/AC31266 — Smart Zigbee outdoor plug
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "AC26940/AC31266").

device(#{
    zigbee_model: ["Outdoor Plug"],
    model: "AC26940/AC31266",
    vendor: "LEDVANCE",
    description: "Smart Zigbee outdoor plug",
    ota: true,

    extend: [
        on_off(#{ configure_reporting: true, power_on_behavior: false }),
        force_power_source("Mains (single phase)"),
    ],
});
