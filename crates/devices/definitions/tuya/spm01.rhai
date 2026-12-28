// Tuya SPM01 — Smart energy monitor for 1P+N system
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SPM01").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_bcusnqt8" },
    ],
    model: "SPM01",
    vendor: "Tuya",
    description: "Smart energy monitor for 1P+N system",
    ota: true,

    exposes: [
        e::voltage(),
        e::power(),
        e::current(),
        e::energy().with_description("Total forward active energy"),
        e::produced_energy().with_description("Total reverse active energy"),
        tuya::exposes::circuit_breaker_faults(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [2, "produced_energy", "divideBy100"],
            [6, (), "phaseVariant4"],
            [9, "faults", "circuitBreakerFaults1"],
        ]),
    ],
});
