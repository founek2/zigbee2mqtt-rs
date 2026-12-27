// HOBEIAN ZG-301Z-2CH — 2 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-301Z-2CH").

device(#{
    zigbee_model: ["ZG-301Z-2CH"],
    model: "ZG-301Z-2CH",
    vendor: "HOBEIAN",
    description: "2 gang switch module",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ endpoints: ["l1", "l2"], switch_type: true, power_outage_memory: true }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        reporting::on_off(#{ endpoint: 2 }),
    ],
});
