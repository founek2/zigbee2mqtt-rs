// OSRAM AB401130055 — LIGHTIFY Surface Light LED Tunable White
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AB401130055").

device(#{
    zigbee_model: ["Surface Light TW", "ZLO-CeilingTW-OS"],
    model: "AB401130055",
    vendor: "OSRAM",
    description: "LIGHTIFY Surface Light LED Tunable White",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
