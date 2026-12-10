// Legrand 064882 — Cable outlet with pilot wire and consumption measurement
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "064882").

device(#{
    zigbee_model: [" Cable outlet\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "064882",
    vendor: "Legrand",
    description: "Cable outlet with pilot wire and consumption measurement",
    ota: true,

    exposes: [
        e::binary("device_mode", access::ALL, "pilot_on", "pilot_off"),
        e::enum_("pilot_wire_mode", access::ALL, ["comfort", "eco", "frost_protection", "off", "comfort_-1", "comfort_-2"]).with_description("Controls the target temperature of the heater, with respect to the temperature set on that heater. Possible values: comfort (target temperature = heater set temperature) eco (target temperature = heater set temperature - 3.5°C), frost_protection (target temperature = 7 to 8°C), off (heater stops heating), and the less commonly used comfort_-1 (target temperature = heater set temperature - 1°C), comfort_-2 (target temperature = heater set temperature - 2°C),."),
        e::switch_().with_state("state", true, "Works only when the pilot wire is deactivated"),
        e::power().with_access(access::STATE_GET),
        e::numeric("power_apparent", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power"),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on. Works only when the pilot wire is deactivated").with_category("config"),
    ],

    from_zigbee: [legrand::fz_cluster_fc01(), legrand::fz_pilot_wire_mode(), fz::on_off(), fz::electrical_measurement(), fz::power_on_behavior()],
    to_zigbee: [legrand::tz_legrand_device_mode(), legrand::tz_pilot_wire_mode(), tz::on_off(), tz::electrical_measurement_power(), tz::power_on_behavior()],

    extend: [
        legrand::devices_cluster(),
        legrand::devices2_cluster(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("manuSpecificLegrandDevices2", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "apparentPower", 5, 3600, 1, #{ endpoint: 1 }),
    ],
});
