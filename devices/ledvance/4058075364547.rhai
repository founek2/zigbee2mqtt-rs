// LEDVANCE 4058075364547 — Biolux HCL Panel 600 Zigbee tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075364547").

device(#{
    zigbee_model: ["PL_HCL600_01"],
    model: "4058075364547",
    vendor: "LEDVANCE",
    description: "Biolux HCL Panel 600 Zigbee tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
