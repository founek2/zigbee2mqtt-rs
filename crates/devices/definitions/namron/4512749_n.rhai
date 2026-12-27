// Namron 4512749-N — Thermostat outlet socket
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512749-N").

device(#{
    zigbee_model: ["4512749-N"],
    model: "4512749-N",
    vendor: "Namron",
    description: "Thermostat outlet socket",

    exposes: [
        e::temperature(),
        e::power(),
        e::current(),
        e::voltage(),
        e::switch_(),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    from_zigbee: [fz::metering(), fz::electrical_measurement(), fz::on_off(), fz::temperature()],
    to_zigbee: [tz::on_off(), tz::power_on_behavior()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentMultiplier", "acCurrentDivisor"], #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1, min: 10, change: 10 }),
        reporting::rms_voltage(#{ endpoint: 1, min: 10, change: 20 }),
        reporting::rms_current(#{ endpoint: 1, min: 10, change: 10 }),
        reporting::active_power(#{ endpoint: 1, min: 10, change: 1 }),
    ],
});
