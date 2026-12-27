// Aurora Lighting AU-A1ZBPIA — Aurora smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZBPIA").

device(#{
    zigbee_model: ["SmartPlug51AU"],
    model: "AU-A1ZBPIA",
    vendor: "Aurora Lighting",
    description: "Aurora smart plug",
    endpoints: #{ "default": 2 },

    exposes: [
        e::switch_(),
        e::power(),
        e::voltage(),
        e::current(),
        e::device_temperature(),
        e::energy(),
    ],

    from_zigbee: [fz::identify(), fz::on_off(), fz::electrical_measurement(), fz::metering(), fz::device_temperature()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genIdentify", #{ endpoint: 2 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 2 }),
        zcl::bind("seMetering", #{ endpoint: 2 }),
        zcl::bind("genDeviceTempCfg", #{ endpoint: 2 }),
        reporting::on_off(#{ endpoint: 2 }),
        reporting::device_temperature(#{ endpoint: 2 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 2 }),
        reporting::rms_voltage(#{ endpoint: 2, change: 500 }),
        reporting::rms_current(#{ endpoint: 2, change: 500 }),
        reporting::active_power(#{ endpoint: 2, change: 5 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 2 }),
        reporting::instantaneous_demand(#{ endpoint: 2, change: 500 }),
    ],
});
