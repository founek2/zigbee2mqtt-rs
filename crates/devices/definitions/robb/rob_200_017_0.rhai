// ROBB ROB_200-017-0 — Zigbee smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-017-0").

device(#{
    zigbee_model: ["ROB_200-017-0", "HK-PLUG-A"],
    model: "ROB_200-017-0",
    vendor: "ROBB",
    description: "Zigbee smart plug",

    exposes: [
        e::power(),
        e::current(),
        e::voltage(),
        e::switch_(),
        e::energy(),
        e::temperature(),
    ],

    from_zigbee: [fz::electrical_measurement(), fz::on_off(), fz::metering(), fz::temperature()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1 }),
        reporting::rms_current(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
    ],
});
