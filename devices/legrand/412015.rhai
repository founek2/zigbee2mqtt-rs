// Legrand 412015 — DIN power consumption module
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "412015").

device(#{
    zigbee_model: [" DIN power consumption module\u0000\u0000", " DIN power consumption module", "Smart shedder module"],
    model: "412015",
    vendor: "Legrand",
    description: "DIN power consumption module",
    white_label: [
        #{ vendor: "Legrand", model: "412172", description: "DIN power consumption module", fingerprint: [#{ model_id: " Smart shedder module" }] },
        #{ vendor: "BTicino", model: "FC80GCS", description: "DIN power consumption module" },
        #{ vendor: "BTicino", model: "F20T60A", description: "DIN power consumption module" },
    ],
    ota: true,

    exposes: [
        e::power().with_access(access::STATE_GET),
        e::numeric("power_apparent", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power"),
        e::binary("power_alarm_active", access::STATE, true, false),
        e::binary("power_alarm", access::ALL, true, false).with_description("Enable/disable the power alarm"),
    ],

    from_zigbee: [fz::identify(), fz::metering(), fz::electrical_measurement(), legrand::fz_power_alarm(), legrand::fz_cluster_fc01()],
    to_zigbee: [legrand::tz_led_mode(), legrand::tz_identify(), tz::electrical_measurement_power(), legrand::tz_power_alarm()],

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
            zcl::read("haElectricalMeasurement", ["apparentPower"], #{ endpoint: 1 }),
        ]),
        zcl::read("haElectricalMeasurement", [0xf000], #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["powerAlarmEnabled", "powerAlarmWhThreshold"], #{ endpoint: 1 }),
    ],
});
