// LEDVANCE AC25702 — Classic E27 Tunable White
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC25702").

device(#{
    zigbee_model: ["A60 TW Value II"],
    model: "AC25702",
    vendor: "LEDVANCE",
    description: "Classic E27 Tunable White",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false } }),
    ],
});
