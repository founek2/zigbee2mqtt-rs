// OSRAM AB32840 — LIGHTIFY LED Classic B40 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AB32840").

device(#{
    zigbee_model: ["Classic B40 TW - LIGHTIFY"],
    model: "AB32840",
    vendor: "OSRAM",
    description: "LIGHTIFY LED Classic B40 tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [150, 370], startup: false } }),
    ],
});
