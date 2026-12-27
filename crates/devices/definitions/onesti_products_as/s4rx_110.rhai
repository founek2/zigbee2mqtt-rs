// Onesti Products AS S4RX-110 — Relax smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/onesti.ts, "S4RX-110").

device(#{
    zigbee_model: ["S4RX-110"],
    model: "S4RX-110",
    vendor: "Onesti Products AS",
    description: "Relax smart plug",
    endpoints: #{ "default": 2 },

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::device_temperature(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering(), fz::device_temperature(), fz::identify()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genIdentify", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genDeviceTempCfg", #{ endpoint: 2 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 2 }),
        zcl::bind("seMetering", #{ endpoint: 2 }),
        reporting::on_off(#{ endpoint: 2 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 2 }),
        reporting::active_power(#{ endpoint: 2 }),
        reporting::rms_current(#{ endpoint: 2 }),
        reporting::rms_voltage(#{ endpoint: 2 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 2 }),
        reporting::current_summ_delivered(#{ endpoint: 2 }),
        reporting::device_temperature(#{ endpoint: 2 }),
    ],
});
