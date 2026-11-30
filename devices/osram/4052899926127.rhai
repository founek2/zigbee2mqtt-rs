// OSRAM 4052899926127 — Lightify mini gardenspot WT
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4052899926127").

device(#{
    zigbee_model: ["Gardenspot W"],
    model: "4052899926127",
    vendor: "OSRAM",
    description: "Lightify mini gardenspot WT",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
