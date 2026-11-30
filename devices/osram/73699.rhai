// OSRAM 73699 —  Gardenspot LED mini RGB
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "73699").

device(#{
    zigbee_model: ["Gardenspot RGB"],
    model: "73699",
    vendor: "OSRAM",
    description: " Gardenspot LED mini RGB",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false, color: #{ modes: ["xy", "hs"] } }),
    ],
});
