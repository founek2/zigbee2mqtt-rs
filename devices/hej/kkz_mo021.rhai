// Hej KKZ-MO021 — PIR sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hej.ts, "KKZ-MO021").

device(#{
    fingerprint: [
        #{ model_id: "RH3040", manufacturer_name: "TUYATEC-smmlguju" },
    ],
    model: "KKZ-MO021",
    vendor: "Hej",
    description: "PIR sensor",

    exposes: [
        e::battery(),
        e::occupancy(),
    ],

    from_zigbee: [fz::battery(), fz::ias_occupancy_alarm_1()],
});
