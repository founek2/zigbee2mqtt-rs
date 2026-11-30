// OSRAM 4099854461767/4099854461774 — SMART+ LED PAR16 50 GU10 - Tunable White
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4099854461767/4099854461774").

device(#{
    zigbee_model: ["PAR16 DIM 50 GU10 TW"],
    model: "4099854461767/4099854461774",
    vendor: "OSRAM",
    description: "SMART+ LED PAR16 50 GU10 - Tunable White",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
