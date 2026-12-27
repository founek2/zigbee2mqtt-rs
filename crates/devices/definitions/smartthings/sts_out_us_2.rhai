// SmartThings STS-OUT-US-2 — Zigbee smart plug with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "STS-OUT-US-2").

device(#{
    zigbee_model: ["outletv4"],
    model: "STS-OUT-US-2",
    vendor: "SmartThings",
    description: "Zigbee smart plug with power meter",

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        zcl::optional(reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 })),
        reporting::active_power(#{ endpoint: 1 }),
        reporting::rms_current(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1, change: 10 }),
    ],
});
