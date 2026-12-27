// Honyar U86Z13A16-ZJH(HA) — Smart Power Socket 16A (with power monitoring)
// Port of the zigbee-herdsman-converters definition (src/devices/honyar.ts, "U86Z13A16-ZJH(HA)").

device(#{
    zigbee_model: ["HY0043"],
    model: "U86Z13A16-ZJH(HA)",
    vendor: "Honyar",
    description: "Smart Power Socket 16A (with power monitoring)",

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
        reporting::rms_current(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
    ],
});
