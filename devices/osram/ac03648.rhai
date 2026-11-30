// OSRAM AC03648 — SMART+ spot GU5.3 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC03648").

device(#{
    zigbee_model: ["MR16 TW OSRAM"],
    model: "AC03648",
    vendor: "OSRAM",
    description: "SMART+ spot GU5.3 tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
