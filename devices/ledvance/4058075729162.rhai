// LEDVANCE 4058075729162 — SMART+ PAR16 GU10 Tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729162").

device(#{
    zigbee_model: ["PAR16 TW T"],
    model: "4058075729162",
    vendor: "LEDVANCE",
    description: "SMART+ PAR16 GU10 Tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
