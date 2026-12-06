// Third Reality 3RSP02028BZ — Zigbee / BLE smart plug with power
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSP02028BZ").

device(#{
    zigbee_model: ["3RSP02028BZ"],
    model: "3RSP02028BZ",
    vendor: "Third Reality",
    description: "Zigbee / BLE smart plug with power",
    ota: true,

    exposes: [
        e::switch_(),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::ac_frequency(),
        e::power(),
        e::power_factor(),
        e::energy(),
        e::current(),
        e::voltage(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering(), fz::power_on_behavior()],
    to_zigbee: [tz::on_off(), tz::power_on_behavior()],

    extend: [
        custom_cluster("3rPlugGen2SpecialCluster", 65283, #{ "resetTotalEnergy": #{ id: 0, type: 32, manufacturer_code: 4659 }, "countdownToTurnOff": #{ id: 1, type: 33, manufacturer_code: 4659 }, "countdownToTurnOn": #{ id: 2, type: 33, manufacturer_code: 4659 }, "allowBind": #{ id: 32, type: 32, manufacturer_code: 4659 }, "ledBrightness": #{ id: 16, type: 32, manufacturer_code: 4659 } }, #{ manufacturer_code: 4659 }),
        numeric(#{ name: "led_brightness", unit: "%", value_min: 0, value_max: 100, cluster: "3rPlugGen2SpecialCluster", attribute: "ledBrightness", description: "Set the brightness of LED", access: "ALL" }),
        enum_lookup(#{ name: "reset_total_energy", lookup: [["Reset", 1]], cluster: "3rPlugGen2SpecialCluster", attribute: "resetTotalEnergy", description: "Reset the sum of consumed energy", access: "ALL" }),
        numeric(#{ name: "countdown_to_turn_off", unit: "s", value_min: 0, value_max: 65535, cluster: "3rPlugGen2SpecialCluster", attribute: "countdownToTurnOff", description: "(ON-OFF)", access: "ALL" }),
        numeric(#{ name: "countdown_to_turn_on", unit: "s", value_min: 0, value_max: 65535, cluster: "3rPlugGen2SpecialCluster", attribute: "countdownToTurnOn", description: "(OFF-ON)", access: "ALL" }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 10, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 50, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 5, #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 3600000, multiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acVoltageMultiplier: 1, acVoltageDivisor: 10, acCurrentMultiplier: 1, acCurrentDivisor: 1000, acPowerMultiplier: 1, acPowerDivisor: 10 }, #{ endpoint: 1 }),
    ],
});
