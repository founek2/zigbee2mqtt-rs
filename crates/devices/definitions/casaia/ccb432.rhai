// CASAIA CCB432 — Rail-Din relay and energy meter
// Port of the zigbee-herdsman-converters definition (src/devices/casaia.ts, "CCB432").

device(#{
    zigbee_model: ["CCB432"],
    model: "CCB432",
    vendor: "CASAIA",
    description: "Rail-Din relay and energy meter",
    publish_duplicate_transaction: true,

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::electrical_measurement(), fz::metering(), fz::on_off()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::instantaneous_demand(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
    ],
});
