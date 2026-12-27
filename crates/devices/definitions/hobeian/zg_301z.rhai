// HOBEIAN ZG-301Z — Wall switch module
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-301Z").

device(#{
    zigbee_model: ["ZG-301Z"],
    model: "ZG-301Z",
    vendor: "HOBEIAN",
    description: "Wall switch module",

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, on_off_countdown: true }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
    ],
});
