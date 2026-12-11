// Profalux MAI-ZTM20C — Cover remote
// Port of the zigbee-herdsman-converters definition (src/devices/profalux.ts, "MAI-ZTM20C").

device(#{
    zigbee_model: ["MAI-ZTM20C"],
    fingerprint: [
        #{ type: "EndDevice", manufacturer_name: "Profalux", model_id: "MAI-ZTS", manufacturer_id: 4368, endpoints: [#{ id: 1, profile_id: 260, device_id: 513, input_clusters: [0, 3, 21, 64514, 64544], output_clusters: [3, 4, 5, 6, 8, 256, 64544, 64545] }, #{ id: 2, profile_id: 260, device_id: 515, input_clusters: [0, 1, 3, 9, 21, 32, 64514, 64544], output_clusters: [3, 4, 5, 25, 258, 64544, 64545] }] },
    ],
    model: "MAI-ZTM20C",
    vendor: "Profalux",
    description: "Cover remote",

    exposes: [
        e::action(["up", "down", "stop"]),
    ],

    from_zigbee: [fz::command_cover_close(), fz::command_cover_open(), fz::command_cover_stop()],

    extend: [
        battery(#{ voltage: true, voltage_to_percentage: #{ min: 2200, max: 3100 }, percentage_reporting: false }),
    ],

    configure: [
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 2 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 2 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 1, #{ endpoint: 2 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 2 }),
    ],
});
