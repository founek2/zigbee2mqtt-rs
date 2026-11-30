// Hej KKZ-DO021 — Door contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hej.ts, "KKZ-DO021").

device(#{
    fingerprint: [
        #{ model_id: "RH3001", manufacturer_name: "TUYATEC-ktge2vqt" },
    ],
    model: "KKZ-DO021",
    vendor: "Hej",
    description: "Door contact sensor",

    exposes: [
        e::contact(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],
});
