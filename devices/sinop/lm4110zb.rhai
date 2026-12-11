// Sinopé LM4110ZB — Tank level monitor
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "LM4110ZB").

import "local";

device(#{
    zigbee_model: ["LM4110-ZB"],
    model: "LM4110ZB",
    vendor: "Sinopé",
    description: "Tank level monitor",

    exposes: [
        e::battery_low(),
        e::battery(),
        e::temperature(),
        e::numeric("tank_level", access::STATE).with_unit("%").with_description("Percent volume remaining in tank").with_value_min(0).with_value_max(100),
    ],

    from_zigbee: [fz::battery(), fz::temperature(), local::fz_tank_level()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genAnalogInput", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryAlarmState", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryAlarmState"], #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genAnalogInput", "presentValue", 10, 3600, 1, #{ endpoint: 1 }),
        zcl::read("genAnalogInput", ["presentValue"], #{ endpoint: 1 }),
    ],
});
