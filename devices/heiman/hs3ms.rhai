// Heiman HS3MS — Smart motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS3MS").

device(#{
    zigbee_model: ["PIRSensor-N", "PIRSensor-N-3.0", "PIRSensor-EM", "PIRSensor-EF-3.0", "PIR_TPV13"],
    model: "HS3MS",
    vendor: "Heiman",
    description: "Smart motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
