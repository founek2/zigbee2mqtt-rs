// Hive 1613V — Active plug
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "1613V").

device(#{
    zigbee_model: ["SLP2", "SLP2b", "SLP2c", "SLP3"],
    model: "1613V",
    vendor: "Hive",
    description: "Active plug",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 9 }),
        zcl::bind("seMetering", #{ endpoint: 9 }),
        reporting::on_off(#{ endpoint: 9 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 9 }),
        reporting::instantaneous_demand(#{ endpoint: 9 }),
        reporting::current_summ_delivered(#{ endpoint: 9 }),
    ],
});
