// LEDVANCE AC33901 — SMART+ Classic B40 E14 Tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "AC33901").

device(#{
    zigbee_model: ["B40S TW"],
    model: "AC33901",
    vendor: "LEDVANCE",
    description: "SMART+ Classic B40 E14 Tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
