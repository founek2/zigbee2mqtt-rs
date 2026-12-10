// Legrand 412175 — DIN 3 Phases power consumption module
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "412175").

device(#{
    zigbee_model: [" 3 Phases power consumption module\u0000\u0000", " 3P power consumption module\u0000\u0000\u0000", " DIN 3Ph power consumption module", "3ph Smart shedder module"],
    model: "412175",
    vendor: "Legrand",
    description: "DIN 3 Phases power consumption module",
    white_label: [
        #{ vendor: "BTicino", model: "F40T125A", description: "Connected DIN meter for three-phase" },
    ],
    ota: true,

    exposes: [
        e::power().with_access(access::STATE_GET),
        e::numeric("power_phase_b", access::STATE_GET).with_unit("W").with_description("Instantaneous measured power on phase B"),
        e::numeric("power_phase_c", access::STATE_GET).with_unit("W").with_description("Instantaneous measured power on phase C"),
        e::numeric("power_apparent", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power"),
        e::numeric("power_apparent_phase_b", access::STATE_GET).with_unit("VA").with_description("Instantaneous measured apparent power on phase B"),
        e::numeric("power_apparent_phase_c", access::STATE_GET).with_unit("VA").with_description("Instantaneous measured apparent power on phase C"),
        e::binary("power_alarm_active", access::STATE, true, false),
        e::binary("power_alarm", access::ALL, true, false).with_description("Enable/disable the power alarm"),
    ],

    from_zigbee: [fz::identify(), fz::metering(), fz::electrical_measurement(), legrand::fz_power_alarm(), legrand::fz_cluster_fc01()],
    to_zigbee: [legrand::tz_led_mode(), tz::electrical_measurement_power(), legrand::tz_power_alarm(), legrand::tz_identify()],

    extend: [
        reconfigure_reportings_on_device_announce(),
        legrand::devices_cluster(),
        legrand::ha_electrical_measurement_cluster(),
    ],

    configure: [
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1, #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["activePower"], #{ endpoint: 1 }),
        zcl::attempt([
            zcl::report("haElectricalMeasurement", "apparentPower", 5, 3600, 1, #{ endpoint: 1 }),
            zcl::read("haElectricalMeasurement", ["apparentPowerPhB"], #{ endpoint: 1 }),
            zcl::read("haElectricalMeasurement", ["apparentPowerPhC"], #{ endpoint: 1 }),
            zcl::read("haElectricalMeasurement", ["activePowerPhB"], #{ endpoint: 1 }),
            zcl::read("haElectricalMeasurement", ["activePowerPhC"], #{ endpoint: 1 }),
        ]),
        zcl::read("haElectricalMeasurement", [0xf000], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["powerAlarmEnabled", "powerAlarmWhThreshold"], #{ endpoint: 1 }),
    ],
});
