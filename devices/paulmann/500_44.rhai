// Paulmann 500.44 — URail power supply
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "500.44").

device(#{
    zigbee_model: ["500.44"],
    model: "500.44",
    vendor: "Paulmann",
    description: "URail power supply",

    extend: [
        light(#{ color: #{ apply_red_fix: true } }),
    ],
});
