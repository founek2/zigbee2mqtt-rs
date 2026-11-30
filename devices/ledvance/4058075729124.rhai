// LEDVANCE 4058075729124 — SMART+ CL P40 E14 Tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729124").

device(#{
    zigbee_model: ["P40 TW T"],
    model: "4058075729124",
    vendor: "LEDVANCE",
    description: "SMART+ CL P40 E14 Tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
