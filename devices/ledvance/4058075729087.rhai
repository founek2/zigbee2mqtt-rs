// LEDVANCE 4058075729087 — SMART+ CL B40 E14 Tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729087").

device(#{
    zigbee_model: ["B40 TW T"],
    model: "4058075729087",
    vendor: "LEDVANCE",
    description: "SMART+ CL B40 E14 Tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
