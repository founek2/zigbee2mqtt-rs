// GE 45853GE — Plug-in smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/ge.ts, "45853GE").

device(#{
    zigbee_model: ["45853"],
    model: "45853GE",
    vendor: "GE",
    description: "Plug-in smart switch",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off(), tz::ignore("transition")],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::instantaneous_demand(#{ endpoint: 1, min: 10, change: 2 }),
    ],
});
