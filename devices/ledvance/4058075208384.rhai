// LEDVANCE 4058075208384 — SMART+ Classic A60 E27 Tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075208384").

device(#{
    zigbee_model: ["A60S TW"],
    model: "4058075208384",
    vendor: "LEDVANCE",
    description: "SMART+ Classic A60 E27 Tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
