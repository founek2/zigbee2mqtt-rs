// Mumubiz TYZGTH4CH-D1RF — 4 channel changeover contact with temperature and humidity sensing
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TYZGTH4CH-D1RF").

device(#{
    fingerprint: [
        #{ model_id: "TS000F", manufacturer_name: "_TZ3218_ya5d6wth" },
    ],
    model: "TYZGTH4CH-D1RF",
    vendor: "Mumubiz",
    description: "4 channel changeover contact with temperature and humidity sensing",
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_on_behavior2: true, on_off_countdown: true, inching_switch: true, endpoints: ["l1", "l2", "l3", "l4"] }),
        tuya::common_private_cluster(),
        tuya::dp_numeric(#{ name: "temperature", type: 2, read_only: true, scale: 10, expose: e::temperature(), dp: 102 }),
        tuya::dp_numeric(#{ name: "humidity", type: 2, read_only: true, expose: e::humidity(), dp: 103 }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
    ],
});
