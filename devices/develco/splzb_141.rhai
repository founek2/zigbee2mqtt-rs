// Develco SPLZB-141 — Power plug
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "SPLZB-141").

device(#{
    zigbee_model: ["SPLZB-141"],
    model: "SPLZB-141",
    vendor: "Develco",
    description: "Power plug",
    ota: true,
    endpoints: #{ "default": 2 },
    to_zigbee: [tz::on_off()],

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        electricity_meter(#{ ac_frequency: true, fz_metering: develco::fz_metering() }),
        on_off(#{ power_on_behavior: false, configure_reporting: false }),
    ],

    configure: [
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
    ],
});
