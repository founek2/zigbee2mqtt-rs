// Namron 4512763 — Zigbee movement sensor
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512763").

device(#{
    zigbee_model: ["4512763"],
    model: "4512763",
    vendor: "Namron",
    description: "Zigbee movement sensor",

    exposes: [
        e::occupancy(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],

    extend: [
        battery(#{ voltage: true, low_status: true }),
    ],
});
