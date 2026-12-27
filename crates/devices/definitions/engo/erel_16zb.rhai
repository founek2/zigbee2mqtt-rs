// ENGO EREL-16ZB — Smart relay 1x16A
// Port of the zigbee-herdsman-converters definition (src/devices/engo.ts, "EREL-16ZB").

device(#{
    fingerprint: [
        #{ model_id: "TS0002", manufacturer_name: "_TZ3218_sfjr4fnz" },
    ],
    model: "EREL-16ZB",
    vendor: "ENGO",
    description: "Smart relay 1x16A",

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, power_on_behavior2: true, indicator_mode: true, on_off_countdown: true }),
        tuya::common_private_cluster(),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
