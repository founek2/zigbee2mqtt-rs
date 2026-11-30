// LEDVANCE 4058075208414 — SMART+ candle E14 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075208414").

device(#{
    zigbee_model: ["B40 TW Z3"],
    model: "4058075208414",
    vendor: "LEDVANCE",
    description: "SMART+ candle E14 tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
