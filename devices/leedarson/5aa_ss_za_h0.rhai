// Leedarson 5AA-SS-ZA-H0 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "5AA-SS-ZA-H0").

device(#{
    fingerprint: [
        #{ model_id: "ZHA-PIRSensor", manufacturer_name: "Leedarson" },
    ],
    model: "5AA-SS-ZA-H0",
    vendor: "Leedarson",
    description: "Motion sensor",

    exposes: [
        e::occupancy(),
    ],

    from_zigbee: [fz::occupancy()],

    extend: [
        illuminance(),
    ],
});
