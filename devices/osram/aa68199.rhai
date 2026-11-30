// OSRAM AA68199 — LIGHTIFY LED PAR16 50 GU10 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AA68199").

device(#{
    zigbee_model: ["PAR16 50 TW"],
    model: "AA68199",
    vendor: "OSRAM",
    description: "LIGHTIFY LED PAR16 50 GU10 tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 370], startup: false } }),
    ],
});
