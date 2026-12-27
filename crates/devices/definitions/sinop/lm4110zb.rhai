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
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::battery_alarm_state(#{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        zcl::report("genAnalogInput", "presentValue", 10, 3600, 1, #{ endpoint: 1 }),
        zcl::read("genAnalogInput", ["presentValue"], #{ endpoint: 1 }),
    ],
});
