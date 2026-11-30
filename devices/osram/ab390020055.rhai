// OSRAM AB390020055 — Lightify tunable white controller
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AB390020055").

device(#{
    zigbee_model: ["Control box TW"],
    model: "AB390020055",
    vendor: "OSRAM",
    description: "Lightify tunable white controller",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [150, 370], startup: false } }),
    ],
});
