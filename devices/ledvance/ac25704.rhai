// LEDVANCE AC25704 — Classic E14 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC25704").

device(#{
    zigbee_model: ["B40 TW Value"],
    model: "AC25704",
    vendor: "LEDVANCE",
    description: "Classic E14 tunable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color_temp: #{ startup: false } }),
    ],
});
