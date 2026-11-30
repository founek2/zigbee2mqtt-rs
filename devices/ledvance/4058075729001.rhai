// LEDVANCE 4058075729001 — SMART+ CL A60 E27 Tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729001").

device(#{
    zigbee_model: ["A60 TW T"],
    model: "4058075729001",
    vendor: "LEDVANCE",
    description: "SMART+ CL A60 E27 Tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
