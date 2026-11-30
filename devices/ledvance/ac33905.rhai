// LEDVANCE AC33905 — SMART+ spot GU10 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "AC33905").

device(#{
    zigbee_model: ["PAR16S TW"],
    model: "AC33905",
    vendor: "LEDVANCE",
    description: "SMART+ spot GU10 tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
