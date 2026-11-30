// OSRAM AC10787 — SMART+ classic E27 TW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC10787").

device(#{
    zigbee_model: ["A60 TW Z3"],
    model: "AC10787",
    vendor: "OSRAM",
    description: "SMART+ classic E27 TW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
