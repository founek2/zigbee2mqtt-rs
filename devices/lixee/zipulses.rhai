// LiXee ZiPulses — Lixee ZiPulses
// Port of the zigbee-herdsman-converters definition (src/devices/lixee.ts, "ZiPulses").

import "local";

device(#{
    zigbee_model: ["ZiPulses"],
    model: "ZiPulses",
    vendor: "LiXee",
    description: "Lixee ZiPulses",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::temperature(),
        e::numeric("multiplier", access::STATE_SET).with_description("It is necessary to press the link button to update").with_value_min(1).with_value_max(1000),
        e::numeric("divisor", access::STATE_SET).with_description("It is necessary to press the link button to update").with_value_min(1).with_value_max(1000),
        e::enum_("unitOfMeasure", access::STATE_SET, ["kWh", "m3", "ft3", "ccf", "US gl", "IMP gl", "BTUs", "L (litre)", "kPA (jauge)", "kPA (absolu)", "kPA (absolu)", "sans unité", "MJ", "kVar"]).with_label("UnitOfMeasure").with_description("It is necessary to press the link button to update"),
        e::numeric("energy", access::STATE),
    ],

    from_zigbee: [fz::battery(), fz::temperature(), fz::metering(), local::fz_zipulses()],
    to_zigbee: [local::tz_zipulses()],

    extend: [
        custom_cluster("seMetering", 1794, #{ "unitOfMeasure": #{ id: 768, type: 48 }, "multiplier": #{ id: 769, type: 34 }, "divisor": #{ id: 770, type: 34 } }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::read("seMetering", ["divisor", "unitOfMeasure", "multiplier"], #{ endpoint: 1 }),
    ],
});
