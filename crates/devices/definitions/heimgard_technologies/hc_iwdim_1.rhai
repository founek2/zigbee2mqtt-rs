// Heimgard Technologies HC-IWDIM-1 — Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/heimgard_technologies.ts, "HC-IWDIM-1").

device(#{
    zigbee_model: ["HC-IWDIM-1"],
    model: "HC-IWDIM-1",
    vendor: "Heimgard Technologies",
    description: "Dimmer",
    ota: true,

    exposes: [
        e::light().with_brightness(),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::brightness(), fz::electrical_measurement(), fz::metering()],
    to_zigbee: [tz::on_off(), tz::light_brightness_move(), tz::light_onoff_brightness()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1, change: 2 }),
        reporting::rms_current(#{ endpoint: 1, change: 5 }),
        reporting::active_power(#{ endpoint: 1, change: 2 }),
        reporting::current_summ_delivered(#{ endpoint: 1, change: 2 }),
        reporting::on_off(#{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentMultiplier", "acCurrentDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::read("seMetering", ["unitOfMeasure", "multiplier", "divisor"], #{ endpoint: 1 }),
    ],
});
