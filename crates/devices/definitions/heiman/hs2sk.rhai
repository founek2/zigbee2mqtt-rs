// Heiman HS2SK — Smart metering plug
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2SK").

device(#{
    zigbee_model: ["SmartPlug", "SmartPlug-EF-3.0"],
    model: "HS2SK",
    vendor: "Heiman",
    description: "Smart metering plug",
    white_label: [
        #{ vendor: "Schneider Electric", model: "CCTFR6500" },
    ],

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
        reporting::rms_voltage(#{ endpoint: 1 }),
        reporting::rms_current(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
    ],
});
