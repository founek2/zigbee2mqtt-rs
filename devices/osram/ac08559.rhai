// OSRAM AC08559 — SMART+ Spot GU10 Multicolor
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC08559").

device(#{
    zigbee_model: ["PAR16 RGBW Z3"],
    model: "AC08559",
    vendor: "OSRAM",
    description: "SMART+ Spot GU10 Multicolor",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ range: [153, 526], startup: false }, color: #{ modes: ["hs"] } }),
    ],
});
