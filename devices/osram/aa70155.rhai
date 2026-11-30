// OSRAM AA70155 — LIGHTIFY LED A19 tunable white / Classic A60 TW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AA70155").

device(#{
    zigbee_model: ["LIGHTIFY A19 Tunable White", "Classic A60 TW"],
    model: "AA70155",
    vendor: "OSRAM",
    description: "LIGHTIFY LED A19 tunable white / Classic A60 TW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
