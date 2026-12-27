// NET2GRID N2G-SP — White Net2Grid power outlet switch with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/net2grid.ts, "N2G-SP").

device(#{
    zigbee_model: ["SP31           ", "SP31"],
    model: "N2G-SP",
    vendor: "NET2GRID",
    description: "White Net2Grid power outlet switch with power meter",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 10 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 10 }),
        reporting::instantaneous_demand(#{ endpoint: 10 }),
        reporting::current_summ_delivered(#{ endpoint: 10 }),
        reporting::current_summ_received(#{ endpoint: 10 }),
    ],
});
