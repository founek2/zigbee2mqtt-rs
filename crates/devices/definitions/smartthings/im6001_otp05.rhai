// SmartThings IM6001-OTP05 — Outlet
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "IM6001-OTP05").

device(#{
    zigbee_model: ["outlet"],
    model: "IM6001-OTP05",
    vendor: "SmartThings",
    description: "Outlet",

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
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
        reporting::rms_current(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1 }),
    ],
});
