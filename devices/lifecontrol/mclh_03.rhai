// LifeControl MCLH-03 — Smart socket
// Port of the zigbee-herdsman-converters definition (src/devices/lifecontrol.ts, "MCLH-03").

device(#{
    zigbee_model: ["RICI01"],
    model: "MCLH-03",
    vendor: "LifeControl",
    description: "Smart socket",

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ configure_reporting: false }),
        // electricityMeterPoll: the device doesn't report correctly, so configure only reads the
        // scale and reports currentSummDelivered; the measurements are polled (m.poll below)
        bind_cluster(#{ cluster: "haElectricalMeasurement", cluster_type: "input" }),
        extend(#{
            options: [e::measurement_poll_interval()],
            configure: [
                zcl::setup_reading("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier", "acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"]),
                zcl::setup_reading("seMetering", ["multiplier", "divisor"]),
                zcl::setup_reporting(#{ cluster: "seMetering", attribute: "currentSummDelivered", config: #{ min: "5_SECONDS", max: "1_HOUR", change: 257 }, access: "STATE_GET" }),
            ],
        }),
    ],

    // m.poll of electricityMeterPoll: every 60 s, option `measurement_poll_interval`
    poll: #{ interval: 60, option: "measurement_poll_interval", actions: [
        zcl::read("haElectricalMeasurement", ["rmsVoltage", "rmsCurrent", "activePower"], #{ endpoint: 1 }),
        zcl::read("seMetering", ["currentSummDelivered", "multiplier", "divisor"], #{ endpoint: 1 }),
    ] },
});
