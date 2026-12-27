// CTM Lyng mStikk_Outlet — mStikk OP, wall socket
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "mStikk_Outlet").

device(#{
    zigbee_model: ["mStikk Outlet", "mStikk 16A", "mStikk 25A", "Tavlerele 25A"],
    model: "mStikk_Outlet",
    vendor: "CTM Lyng",
    description: "mStikk OP, wall socket",
    ota: true,

    exposes: [
        e::power(),
        e::current(),
        e::voltage(),
        e::switch_(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentMultiplier", "acCurrentDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1, change: 100 }),
        reporting::rms_current(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
    ],
});
