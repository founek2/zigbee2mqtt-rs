// OSRAM 4052899926158 — LIGHTIFY Surface Light TW
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4052899926158").

device(#{
    zigbee_model: ["Surface Light W �C LIGHTIFY"],
    model: "4052899926158",
    vendor: "OSRAM",
    description: "LIGHTIFY Surface Light TW",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
