// LEDVANCE AC23684 — Classic E26 tunable white 9w 800 lumen
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "AC23684").

device(#{
    zigbee_model: ["CLA60 TW Value"],
    model: "AC23684",
    vendor: "LEDVANCE",
    description: "Classic E26 tunable white 9w 800 lumen",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
