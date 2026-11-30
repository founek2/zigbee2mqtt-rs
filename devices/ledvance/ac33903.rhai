// LEDVANCE AC33903 — SMART+ classic P 40 E14 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "AC33903").

device(#{
    zigbee_model: ["P40S TW"],
    model: "AC33903",
    vendor: "LEDVANCE",
    description: "SMART+ classic P 40 E14 tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
