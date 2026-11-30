// LEDVANCE 4058075181472 — SMART+ panel 60x60cm/120x30cm tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075181472").

device(#{
    zigbee_model: ["Panel TW Z3"],
    model: "4058075181472",
    vendor: "LEDVANCE",
    description: "SMART+ panel 60x60cm/120x30cm tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false } }),
    ],
});
