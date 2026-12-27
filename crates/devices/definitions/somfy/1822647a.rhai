// Somfy 1822647A — Zigbee smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1822647A").

device(#{
    zigbee_model: ["1822647"],
    model: "1822647A",
    vendor: "Somfy",
    description: "Zigbee smart plug",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 12 }),
        zcl::bind("genIdentify", #{ endpoint: 12 }),
        zcl::bind("genOnOff", #{ endpoint: 12 }),
        zcl::bind("seMetering", #{ endpoint: 12 }),
        reporting::on_off(#{ endpoint: 12, min: 1, max: 3600, change: 0 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 12 }),
        reporting::instantaneous_demand(#{ endpoint: 12 }),
        reporting::current_summ_delivered(#{ endpoint: 12 }),
        reporting::current_summ_received(#{ endpoint: 12 }),
    ],
});
