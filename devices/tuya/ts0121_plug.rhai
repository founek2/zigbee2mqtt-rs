// Tuya TS0121_plug — 10A UK or 16A EU smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0121_plug").

device(#{
    zigbee_model: ["TS0121"],
    model: "TS0121_plug",
    vendor: "Tuya",
    description: "10A UK or 16A EU smart plug",
    white_label: [
        #{ vendor: "BlitzWolf", model: "BW-SHP13" },
        #{ vendor: "Connecte", model: "4500990" },
        #{ vendor: "Connecte", model: "4500991" },
        #{ vendor: "Connecte", model: "4500992" },
        #{ vendor: "Connecte", model: "4500993" },
    ],

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::enum_("power_outage_memory", access::ALL, ["on", "off", "restore"]).with_description("Recover state after power outage"),
        e::enum_("indicator_mode", access::ALL, ["off", "off/on", "on/off"]).with_description("LED indicator mode"),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering(), tuya::fz_power_outage_memory(), tuya::fz_indicator_mode()],
    to_zigbee: [tz::on_off(), tuya::tz_power_on_behavior_1(), tuya::tz_backlight_indicator_mode_1()],

    extend: [
        tuya::electricity_measurement_poll(),
        tuya::base(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acVoltageMultiplier: 1, acVoltageDivisor: 1, acCurrentMultiplier: 1, acCurrentDivisor: 1000, acPowerMultiplier: 1, acPowerDivisor: 1 }, #{ endpoint: 1 }),
        zcl::optional(zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 })),
        zcl::optional(zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 5, #{ endpoint: 1 })),
        zcl::optional(zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 50, #{ endpoint: 1 })),
        zcl::optional(zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 10, #{ endpoint: 1 })),
        zcl::read("genOnOff", ["onOff", "moesStartUpOnOff", "tuyaBacklightMode"], #{ endpoint: 1 }),
    ],
});
