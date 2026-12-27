// Sercomm SZ-ESW01-AU — Telstra smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/sercomm.ts, "SZ-ESW01-AU").

device(#{
    zigbee_model: ["SZ-ESW01-AU"],
    model: "SZ-ESW01-AU",
    vendor: "Sercomm",
    description: "Telstra smart plug",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
        e::current(),
        e::voltage(),
    ],

    from_zigbee: [fz::on_off(), fz::metering(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::instantaneous_demand(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 1000000, multiplier: 1 }, #{ endpoint: 1 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1 }),
        reporting::rms_current(#{ endpoint: 1 }),
    ],
});
