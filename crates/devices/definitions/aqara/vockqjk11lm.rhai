// Aqara VOCKQJK11LM — TVOC air quality monitor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.airmonitor.acn01").
// `m.quirkAddEndpointCluster` is the `attach_input_cluster` steps of configure.

device(#{
    zigbee_model: ["lumi.airmonitor.acn01"],
    model: "VOCKQJK11LM",
    vendor: "Aqara",
    description: "TVOC air quality monitor",
    white_label: [#{ vendor: "Aqara", model: "AAQS-S01" }],
    ota: true,

    exposes: [e::device_temperature(), e::battery(), e::battery_voltage()],

    from_zigbee: [
        fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
    ],

    extend: [
        lumi::manu_specific_cluster(),
        quirk_checkin_interval("1_HOUR"),
        lumi::air_quality(),
        lumi::voc(),
        temperature(),
        humidity(),
        lumi::display_unit(),
        lumi::outage_count_restore_bind_reporting(),
        lumi::zigbee_ota(),
    ],

    configure: [
        zcl::attach_input_cluster("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::attach_input_cluster("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::attach_input_cluster("genAnalogInput", #{ endpoint: 1 }),
        zcl::attach_input_cluster("manuSpecificLumi", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
