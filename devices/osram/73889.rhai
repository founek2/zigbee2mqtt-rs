// OSRAM 73889 — Smart home soft white PAR38 outdoor bulb
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "73889").

device(#{
    zigbee_model: ["LIGHTIFY PAR38 ON/OFF/DIM"],
    model: "73889",
    vendor: "OSRAM",
    description: "Smart home soft white PAR38 outdoor bulb",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
