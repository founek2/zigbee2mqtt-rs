// LEDVANCE 4058075364561 — Biolux HCL Panel 625 Zigbee tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075364561").

device(#{
    zigbee_model: ["PL_HCL625_01"],
    model: "4058075364561",
    vendor: "LEDVANCE",
    description: "Biolux HCL Panel 625 Zigbee tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
