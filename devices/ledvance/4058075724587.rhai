// LEDVANCE 4058075724587 — Biolux HCL Panel 1200 Zigbee tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075724587").

device(#{
    zigbee_model: ["PL HCL300x1200 01"],
    model: "4058075724587",
    vendor: "LEDVANCE",
    description: "Biolux HCL Panel 1200 Zigbee tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
