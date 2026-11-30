// LEDVANCE 4058075485174 — SMART+ Lighting - Classic E14 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075485174").

device(#{
    zigbee_model: ["P40 TW Value"],
    model: "4058075485174",
    vendor: "LEDVANCE",
    description: "SMART+ Lighting - Classic E14 tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
