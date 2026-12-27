// Heimgard Technologies HT-MOT-2 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heimgard_technologies.ts, "HT-MOT-2").

device(#{
    zigbee_model: ["HT-MOT-2"],
    model: "HT-MOT-2",
    vendor: "Heimgard Technologies",
    description: "Motion sensor",

    exposes: [
        e::battery(),
        e::tamper(),
        e::occupancy(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::ias_occupancy_alarm_1_report(), fz::battery()],
    to_zigbee: [tz::identify()],

    configure: [
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
