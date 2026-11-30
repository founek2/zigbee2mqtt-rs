// OSRAM AC03642 — SMART+ CLASSIC A 60 TW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC03642").

device(#{
    zigbee_model: ["CLA60 TW OSRAM"],
    model: "AC03642",
    vendor: "OSRAM",
    description: "SMART+ CLASSIC A 60 TW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
