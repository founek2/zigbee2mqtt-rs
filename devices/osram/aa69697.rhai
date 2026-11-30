// OSRAM AA69697 — Classic A60 RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AA69697").

device(#{
    zigbee_model: ["Classic A60 RGBW"],
    model: "AA69697",
    vendor: "OSRAM",
    description: "Classic A60 RGBW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
