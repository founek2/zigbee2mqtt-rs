// LEDVANCE 4058075168572 — SMART+ lamp E27 tuneable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075168572").

device(#{
    zigbee_model: ["Tibea TW Z3"],
    model: "4058075168572",
    vendor: "LEDVANCE",
    description: "SMART+ lamp E27 tuneable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
