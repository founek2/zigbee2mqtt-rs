// OSRAM 71150 — Lightify under cabinet tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "71150").

device(#{
    zigbee_model: ["LIGHTIFY Under Cabinet TW"],
    model: "71150",
    vendor: "OSRAM",
    description: "Lightify under cabinet tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
